//! Validated classic graphics and shared CPU map composition. LGPL-3.0-only.
use thiserror::Error;

use crate::Map;

/// Internal hue order is WHITE, DARK, LIGHT, BLACK, as in upstream colors.h.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tile([u8; 64]);

impl Tile {
    /// Validate one tile's 64 row-major hue indices.
    ///
    /// # Errors
    /// Returns [`RasterError::Hue`] if any hue is outside 0–3.
    pub fn new(hues: [u8; 64]) -> Result<Self, RasterError> {
        if let Some(&hue) = hues.iter().find(|&&h| h > 3) {
            return Err(RasterError::Hue(hue));
        }
        Ok(Self(hues))
    }
    /// 64 row-major hue indices in the internal WHITE, DARK, LIGHT, BLACK order.
    pub fn hues(&self) -> &[u8; 64] {
        &self.0
    }
}

/// Four RGB8 colors in internal hue order: white, dark, light, black.
pub type Palette = [[u8; 3]; 4];

/// RGB data in row-major order, independent of an image library or GPU.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RgbImage {
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Packed RGB8 bytes with no row padding; constructors/renderers produce width × height × 3 bytes.
    /// External consumers must validate publicly constructed records before indexing.
    pub pixels: Vec<u8>,
}

#[derive(Debug, Error, PartialEq, Eq)]
/// Invalid pixel/graphics data supplied to the CPU renderer.
pub enum RasterError {
    #[error("invalid hue {0}; expected 0..=3")]
    /// A hue index is outside 0–3.
    Hue(u8),
    #[error("expected 1..=256 tiles and one palette per tile")]
    /// Tile count is outside 1–256 or has no matching per-tile palette.
    TileCount,
    #[error("expected 1..=256 metatiles")]
    /// Block count is outside 1–256.
    MetatileCount,
    #[error("metatile references missing tile {0}")]
    /// A block or rendering request references a tile that was not loaded.
    MissingTile(u8),
    #[error("expected one priority flag per tile")]
    /// Priority flags do not correspond one-to-one with tiles.
    PriorityCount,
}

#[derive(Clone, Debug)]
/// Classic CPU renderer with a palette and optional priority flag per raw tile.
/// Uses validated block references; attributed rendering lives in [`crate::attributed::Graphics`].
pub struct Graphics {
    tiles: Vec<Tile>,
    palettes: Vec<Palette>,
    metatiles: Vec<[u8; 16]>,
    priorities: Vec<bool>,
}

impl Graphics {
    /// Validate raw tiles, per-tile palettes and 4×4 block definitions.
    ///
    /// # Errors
    /// Rejects invalid tile/block counts, mismatched palette counts, and missing tile references.
    pub fn new(
        tiles: Vec<Tile>,
        palettes: Vec<Palette>,
        metatiles: Vec<[u8; 16]>,
    ) -> Result<Self, RasterError> {
        if tiles.is_empty() || tiles.len() > 256 || tiles.len() != palettes.len() {
            return Err(RasterError::TileCount);
        }
        if metatiles.is_empty() || metatiles.len() > 256 {
            return Err(RasterError::MetatileCount);
        }
        for &id in metatiles.iter().flatten() {
            if usize::from(id) >= tiles.len() {
                return Err(RasterError::MissingTile(id));
            }
        }
        Ok(Self {
            priorities: vec![false; tiles.len()],
            tiles,
            palettes,
            metatiles,
        })
    }

    /// Number of available block definitions.
    pub fn block_count(&self) -> usize {
        self.metatiles.len()
    }

    /// Attach rendering overlay flags without changing tile colors.
    ///
    /// # Errors
    /// Requires one flag per loaded tile.
    pub fn with_tile_priorities(mut self, priorities: Vec<bool>) -> Result<Self, RasterError> {
        if priorities.len() != self.tiles.len() {
            return Err(RasterError::PriorityCount);
        }
        self.priorities = priorities;
        Ok(self)
    }

    /// Priority for a loaded tile; absent tile IDs report `false`.
    pub fn tile_priority(&self, id: u8) -> bool {
        self.priorities
            .get(usize::from(id))
            .copied()
            .unwrap_or(false)
    }

    /// Undefined block IDs have no overlay, matching the source's EMPTY_RGB path.
    pub fn block_priorities(&self, id: u8) -> Option<[bool; 16]> {
        self.metatiles
            .get(usize::from(id))
            .map(|tiles| tiles.map(|tile| self.tile_priority(tile)))
    }

    /// Replace block definitions only after every tile reference validates.
    ///
    /// # Errors
    /// A missing tile reference leaves the current renderer unchanged.
    pub fn replace_blocks(&mut self, blocks: &crate::Blockset) -> Result<(), RasterError> {
        for &id in blocks.blocks().iter().flatten() {
            if usize::from(id) >= self.tiles.len() {
                return Err(RasterError::MissingTile(id));
            }
        }
        self.metatiles = blocks.blocks().to_vec();
        Ok(())
    }

    /// Render one 8×8 tile with its assigned RGB palette.
    ///
    /// # Errors
    /// Returns [`RasterError::MissingTile`] for an unloaded ID.
    pub fn render_tile(&self, id: u8) -> Result<RgbImage, RasterError> {
        let tile = self
            .tiles
            .get(usize::from(id))
            .ok_or(RasterError::MissingTile(id))?;
        let palette = &self.palettes[usize::from(id)];
        Ok(RgbImage {
            width: 8,
            height: 8,
            pixels: tile
                .hues()
                .iter()
                .flat_map(|&h| palette[usize::from(h)])
                .collect(),
        })
    }

    /// Render a single metatile, used by both canvas and sidebar texture caches.
    /// Absent block IDs render the source-compatible empty block.
    /// This adapter currently has no error-producing branch; the result type matches
    /// the shared rendering interface.
    pub fn render_block(&self, block: u8) -> Result<RgbImage, RasterError> {
        let Some(metatile) = self.metatiles.get(usize::from(block)) else {
            // draw_metatile uses EMPTY_RGB for IDs beyond the loaded blockset.
            return Ok(empty_block());
        };
        let mut pixels = vec![0; 32 * 32 * 3];
        for (slot, &tile_id) in metatile.iter().enumerate() {
            let tile = &self.tiles[usize::from(tile_id)];
            let palette = &self.palettes[usize::from(tile_id)];
            for (pixel, &hue) in tile.0.iter().enumerate() {
                let x = (slot % 4) * 8 + pixel % 8;
                let y = (slot / 4) * 8 + pixel / 8;
                let offset = (y * 32 + x) * 3;
                pixels[offset..offset + 3].copy_from_slice(&palette[usize::from(hue)]);
            }
        }
        Ok(RgbImage {
            width: 32,
            height: 32,
            pixels,
        })
    }

    /// Render at native resolution; allocation is bounded by the validated map dimensions.
    /// The result uses 32×32 pixels per map block, without editor borders/overlays.
    ///
    /// # Errors
    /// Propagates block-raster errors from the shared compositor.
    pub fn render_map(&self, map: &Map) -> Result<RgbImage, RasterError> {
        render_map(self, map)
    }
    /// Render every defined block in ID order, 16 columns wide, with black padding.
    ///
    /// # Errors
    /// Returns the raster error if a block cannot be rendered.
    pub fn render_metatileset(&self) -> Result<RgbImage, RasterError> {
        crate::raster::render_sheet(self, self.block_count())
    }
}

pub(crate) trait BlockRaster {
    fn render_block(&self, id: u8) -> Result<RgbImage, RasterError>;
    fn block_priorities(&self, id: u8) -> Option<[bool; 16]>;
}
impl BlockRaster for Graphics {
    fn render_block(&self, id: u8) -> Result<RgbImage, RasterError> {
        self.render_block(id)
    }
    fn block_priorities(&self, id: u8) -> Option<[bool; 16]> {
        self.block_priorities(id)
    }
}
pub(crate) fn empty_block() -> RgbImage {
    RgbImage {
        width: 32,
        height: 32,
        pixels: [0xab, 0xcd, 0xef].repeat(32 * 32),
    }
}
pub(crate) fn render_map(source: &impl BlockRaster, map: &Map) -> Result<RgbImage, RasterError> {
    let blocks: Vec<_> = (0..256)
        .map(|i| source.render_block(i as u8))
        .collect::<Result<_, _>>()?;
    Ok(compose(&blocks, map.blocks(), usize::from(map.width())))
}

pub(crate) fn render_sheet(
    source: &impl BlockRaster,
    count: usize,
) -> Result<RgbImage, RasterError> {
    if !(1..=256).contains(&count) {
        return Err(RasterError::MetatileCount);
    }
    let ids: Vec<_> = (0..count).map(|id| id as u8).collect();
    let blocks = ids
        .iter()
        .map(|&id| source.render_block(id))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(compose(&blocks, &ids, 16))
}

fn compose(blocks: &[RgbImage], ids: &[u8], columns: usize) -> RgbImage {
    let width = columns * 32;
    let height = ids.len().div_ceil(columns) * 32;
    let mut pixels = vec![0; width * height * 3];
    for (i, &id) in ids.iter().enumerate() {
        let bx = i % columns;
        let by = i / columns;
        for y in 0..32 {
            let start = ((by * 32 + y) * width + bx * 32) * 3;
            pixels[start..start + 96]
                .copy_from_slice(&blocks[usize::from(id)].pixels[y * 96..y * 96 + 96]);
        }
    }
    RgbImage {
        width: width as u32,
        height: height as u32,
        pixels,
    }
}

/// Upstream DAY colors, including its exact five-bit expansion (channel * 33 / 4).
/// Default Day game palettes plus the source white-only special palette.
pub fn day_palettes() -> [Palette; 9] {
    *crate::PaletteBank::default().colors(crate::PaletteSet::Day)
}
