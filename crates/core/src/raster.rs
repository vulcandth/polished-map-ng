//! Validated classic graphics and shared CPU map composition. LGPL-3.0-only.
use thiserror::Error;

use crate::Map;

/// The internal order is WHITE, DARK, LIGHT, BLACK, as in the original `colors.h`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tile([u8; 64]);

impl Tile {
    /// Validate the 64 hue indices of a tile one row at a time.
    ///
    /// # Errors
    /// Returns [`RasterError::Hue`] if a hue is outside 0 to 3.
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

/// Four RGB8 colors in the order white, dark, light and black.
pub type Palette = [[u8; 3]; 4];

/// RGB data in row-major order, independent of an image library or GPU.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RgbImage {
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Packed RGB8 bytes without row padding. Renderers supply width × height × 3 bytes.
    /// Validate the length of external data before access by index.
    pub pixels: Vec<u8>,
}

#[derive(Debug, Error, PartialEq, Eq)]
/// Invalid pixel/graphics data supplied to the CPU renderer.
pub enum RasterError {
    #[error("invalid hue {0}; expected 0..=3")]
    /// A hue index is outside 0–3.
    Hue(u8),
    #[error("expected 1..=256 tiles and one palette per tile")]
    /// A tile count outside 1 to 256 or a different number of palettes.
    TileCount,
    #[error("expected 1..=256 metatiles")]
    /// Block count is outside 1–256.
    MetatileCount,
    #[error("metatile references missing tile {0}")]
    /// A block or render request refers to a missing tile.
    MissingTile(u8),
    #[error("expected one priority flag per tile")]
    /// The number of priority flags differs from the tile count.
    PriorityCount,
}

#[derive(Clone, Debug)]
/// Classic CPU renderer with a palette and optional priority flag for each tile. See
/// [`crate::attributed::Graphics`] for attributes at each position in a block.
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

    /// Set overlay flags for the renderer. Keep the tile colors.
    ///
    /// # Errors
    /// Returns an error if the number of flags differs from the number of loaded tiles.
    pub fn with_tile_priorities(mut self, priorities: Vec<bool>) -> Result<Self, RasterError> {
        if priorities.len() != self.tiles.len() {
            return Err(RasterError::PriorityCount);
        }
        self.priorities = priorities;
        Ok(self)
    }

    /// Priority for a tile. A missing ID gives `false`.
    pub fn tile_priority(&self, id: u8) -> bool {
        self.priorities
            .get(usize::from(id))
            .copied()
            .unwrap_or(false)
    }

    /// A missing block has no overlay, as in the original `EMPTY_RGB` case.
    pub fn block_priorities(&self, id: u8) -> Option<[bool; 16]> {
        self.metatiles
            .get(usize::from(id))
            .map(|tiles| tiles.map(|tile| self.tile_priority(tile)))
    }

    /// Replace block definitions only after a check of all tile references.
    ///
    /// # Errors
    /// A missing tile leaves the current renderer unchanged.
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

    /// Render a block for the map or sidebar. A missing ID gives the empty block image.
    ///
    /// The shared renderer interface permits errors. This implementation always returns an
    /// image.
    pub fn render_block(&self, block: u8) -> Result<RgbImage, RasterError> {
        let Some(metatile) = self.metatiles.get(usize::from(block)) else {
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

    /// Render a map with 32 × 32 pixels per block. The map dimensions limit the image size.
    /// The output excludes editor borders and overlays.
    ///
    /// # Errors
    /// Returns block errors from the shared renderer.
    pub fn render_map(&self, map: &Map) -> Result<RgbImage, RasterError> {
        render_map(self, map)
    }
    /// Render the blocks in ID order with 16 columns and black padding.
    ///
    /// # Errors
    /// Returns a raster error if the renderer cannot make a block image.
    pub fn render_metatileset(&self) -> Result<RgbImage, RasterError> {
        crate::raster::render_sheet(self, self.block_count())
    }
}

pub(crate) trait BlockRaster {
    fn preview(&self) -> Option<&crate::palette_swaps::PalettePreview> {
        None
    }
    fn render_variant(&self, id: u8, _states: [u8; 4]) -> Result<RgbImage, RasterError> {
        self.render_block(id)
    }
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
/// Limit the number of decoded blocks even on maps with many rectangle intersections.
#[derive(Default)]
pub(crate) struct BlockCache(std::collections::BTreeMap<(u8, [u8; 4]), RgbImage>);
impl BlockCache {
    pub(crate) fn get(
        &mut self,
        source: &impl BlockRaster,
        id: u8,
        x: usize,
        y: usize,
    ) -> Result<&RgbImage, RasterError> {
        let states = source.preview().map_or([0; 4], |p| p.block_states(x, y));
        if self.0.len() >= 1024 {
            self.0.clear();
        }
        if let std::collections::btree_map::Entry::Vacant(slot) = self.0.entry((id, states)) {
            slot.insert(source.render_variant(id, states)?);
        }
        Ok(&self.0[&(id, states)])
    }
}
pub(crate) fn render_map(source: &impl BlockRaster, map: &Map) -> Result<RgbImage, RasterError> {
    if source.preview().is_some() {
        let mut cache = BlockCache::default();
        let width = usize::from(map.width()) * 32;
        let height = usize::from(map.height()) * 32;
        let mut pixels = vec![0; width * height * 3];
        for (i, &id) in map.blocks().iter().enumerate() {
            let x = i % usize::from(map.width());
            let y = i / usize::from(map.width());
            let block = cache.get(source, id, x, y)?;
            for line in 0..32 {
                let at = ((y * 32 + line) * width + x * 32) * 3;
                pixels[at..at + 96].copy_from_slice(&block.pixels[line * 96..line * 96 + 96]);
            }
        }
        return Ok(RgbImage {
            width: width as u32,
            height: height as u32,
            pixels,
        });
    }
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

/// Default Day colors and the white special palette from Polished Map. The RGB5 conversion
/// uses `channel * 33 / 4`.
pub fn day_palettes() -> [Palette; 9] {
    *crate::PaletteBank::default().colors(crate::PaletteSet::Day)
}
