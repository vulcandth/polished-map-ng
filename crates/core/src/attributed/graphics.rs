//! Raw tile data for attributed blocks. The code adapts `deep-tile.cpp`, `tileset-window.cpp`,
//! `metatileset.cpp` and `image.cpp` from Polished Map++. LGPL-3.0-only.
//!
//! The two formats share the pixel operations and the map and Print code. Each format keeps
//! its own rules for tile attributes and definition flags.
use super::{AttributeBlockset, BankOrder, Error, TileReference};
use crate::{
    Map, Palette, Point, RasterError, RgbImage, Tile, TilesetError, UNDEFINED_COLORS, pixel_edit,
};
use serde::{Deserialize, Serialize};

const MONOCHROME: Palette = [[255; 3], [85; 3], [170; 3], [0; 3]];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
/// A copy of one tile and its definition flag for serialization. The block stores the
/// attributes independently.
pub struct RawTileSnapshot {
    /// 64 hue indices from 0 to 3 in row order. The command checks each value.
    pub pixels: Vec<u8>,
    /// True if the tile has a definition for previews and export.
    pub defined: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
/// Changes to pixels and definition flags. The operations keep the palette and flips of each
/// tile position.
pub enum RawTileCommand {
    /// Restore the pixels and definition flag of one tile.
    Set {
        /// Loaded raw tile index in graphics-sheet order.
        tile: u16,
        /// Replacement pixels and definition flag.
        value: RawTileSnapshot,
    },
    /// Paint selected pixel coordinates in one tile.
    Paint {
        /// Loaded raw tile index in graphics-sheet order.
        tile: u16,
        /// Pixel coordinates within the 8×8 tile.
        points: Vec<Point>,
        /// Destination hue in 0–3.
        hue: u8,
    },
    /// Flood-fill a connected hue region within one tile.
    Fill {
        /// Loaded raw tile index in graphics-sheet order.
        tile: u16,
        /// Seed pixel coordinate within the 8×8 tile.
        at: Point,
        /// Destination hue in 0–3.
        hue: u8,
    },
    /// Replace every occurrence of one hue in a tile.
    Replace {
        /// Loaded raw tile index in graphics-sheet order.
        tile: u16,
        /// Hue to replace, in 0–3.
        from: u8,
        /// Replacement hue in 0–3.
        to: u8,
    },
    /// Exchange two hue indices within a tile.
    SwapHues {
        /// Loaded raw tile index in graphics-sheet order.
        tile: u16,
        /// First hue in 0–3.
        a: u8,
        /// Second hue in 0–3.
        b: u8,
    },
    /// Copy pixels and definition state between two loaded tiles.
    Copy {
        /// Source raw tile index.
        from: u16,
        /// Destination raw tile index.
        to: u16,
    },
    /// Exchange pixels and definition state between two loaded tiles.
    Swap {
        /// First raw tile index.
        a: u16,
        /// Second raw tile index.
        b: u16,
    },
    /// Clear all pixels. Set the definition flag to false.
    Delete {
        /// Loaded raw tile index in graphics-sheet order.
        tile: u16,
    },
    /// Convert RGB pixels to tile hues within the enabled sheet area.
    ImportRgb {
        /// Loaded raw tile index in graphics-sheet order.
        tile: u16,
        /// Image width in pixels (1 to 2048).
        width: u16,
        /// Image height in pixels (1 to 2048).
        height: u16,
        /// RGB bytes in row order. The length must equal width × height × 3.
        pixels: Vec<u8>,
        #[serde(default)]
        /// Permit an import into all 32 rows. The default limit is 16 rows.
        allow_512: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// A sheet of 1 to 512 tiles with a definition flag for each tile. The sheet stores no
/// palettes.
pub struct RawTileset {
    tiles: Vec<Tile>,
    defined: Vec<bool>,
    modified: bool,
}

impl RawTileset {
    /// Create a sheet with no unsaved changes.
    ///
    /// # Errors
    /// Returns [`Error::GraphicsLength`] if the count is outside 1 to 512 or the number of
    /// flags differs.
    pub fn new(tiles: Vec<Tile>, defined: Vec<bool>) -> Result<Self, Error> {
        if tiles.is_empty() || tiles.len() > 512 || tiles.len() != defined.len() {
            return Err(Error::GraphicsLength);
        }
        Ok(Self {
            tiles,
            defined,
            modified: false,
        })
    }
    /// Raw tiles in graphics-sheet order.
    pub fn tiles(&self) -> &[Tile] {
        &self.tiles
    }
    /// One definition flag for each tile in [`Self::tiles`].
    pub fn defined(&self) -> &[bool] {
        &self.defined
    }
    /// True if the sheet has an edit since the last save or load.
    pub fn is_modified(&self) -> bool {
        self.modified
    }
    /// After a successful save, clear the change indicator.
    pub fn mark_saved(&mut self) {
        self.modified = false;
    }
    fn index(&self, id: u16) -> Result<usize, Error> {
        if usize::from(id) < self.tiles.len() {
            Ok(usize::from(id))
        } else {
            Err(Error::TileIndex(id))
        }
    }
    /// Copy one tile for a draft or the clipboard.
    ///
    /// # Errors
    /// Returns [`Error::TileIndex`] if the sheet does not contain the tile.
    pub fn snapshot(&self, tile: u16) -> Result<RawTileSnapshot, Error> {
        let i = self.index(tile)?;
        Ok(RawTileSnapshot {
            pixels: self.tiles[i].hues().to_vec(),
            defined: self.defined[i],
        })
    }
    /// Apply a command batch to a copy. Replace the sheet only if all commands succeed.
    ///
    /// # Errors
    /// Invalid indices, hues or image data leave the original sheet unchanged.
    pub fn apply_batch(&mut self, commands: &[RawTileCommand]) -> Result<(), Error> {
        let mut draft = self.clone();
        for c in commands {
            draft.apply(c)?;
        }
        *self = draft;
        Ok(())
    }
    /// Apply one pixel command. A successful command sets the change indicator even if the
    /// data stays the same.
    ///
    /// # Errors
    /// Invalid indices, hues or image data leave the original sheet unchanged.
    pub fn apply(&mut self, command: &RawTileCommand) -> Result<(), Error> {
        match command {
            RawTileCommand::Set { tile, value } => {
                let i = self.index(*tile)?;
                self.tiles[i] = pixel_edit::from_pixels(&value.pixels)?;
                self.defined[i] = value.defined;
            }
            RawTileCommand::Paint { tile, points, hue } => {
                let i = self.index(*tile)?;
                self.tiles[i] = pixel_edit::paint(&self.tiles[i], points, *hue)?;
                self.defined[i] = true;
            }
            RawTileCommand::Fill { tile, at, hue } => {
                let i = self.index(*tile)?;
                self.tiles[i] = pixel_edit::fill(&self.tiles[i], *at, *hue)?;
                self.defined[i] = true;
            }
            RawTileCommand::Replace { tile, from, to }
            | RawTileCommand::SwapHues {
                tile,
                a: from,
                b: to,
            } => {
                let i = self.index(*tile)?;
                self.tiles[i] = pixel_edit::replace(
                    &self.tiles[i],
                    *from,
                    *to,
                    matches!(command, RawTileCommand::SwapHues { .. }),
                )?;
                self.defined[i] = true;
            }
            RawTileCommand::Copy { from, to } => {
                let from = self.index(*from)?;
                let to = self.index(*to)?;
                self.tiles[to] = self.tiles[from].clone();
                self.defined[to] = self.defined[from];
            }
            RawTileCommand::Swap { a, b } => {
                let a = self.index(*a)?;
                let b = self.index(*b)?;
                self.tiles.swap(a, b);
                self.defined.swap(a, b);
            }
            RawTileCommand::Delete { tile } => {
                let i = self.index(*tile)?;
                self.tiles[i] = pixel_edit::from_pixels(&[0; 64])?;
                self.defined[i] = false;
            }
            RawTileCommand::ImportRgb {
                tile,
                width,
                height,
                pixels,
                allow_512,
            } => self.import_rgb(*tile, *width, *height, pixels, *allow_512)?,
        }
        self.modified = true;
        Ok(())
    }
    fn import_rgb(
        &mut self,
        tile: u16,
        width: u16,
        height: u16,
        rgb: &[u8],
        allow_512: bool,
    ) -> Result<(), Error> {
        let i = self.index(tile)?;
        let (w, h) = (usize::from(width), usize::from(height));
        if !(1..=2048).contains(&w) || !(1..=2048).contains(&h) || rgb.len() != w * h * 3 {
            return Err(TilesetError::Image.into());
        }
        let (ox, oy) = (i % 16, i / 16);
        let mut pixels: Vec<_> = self.tiles.iter().map(|t| *t.hues()).collect();
        let mut defined = self.defined.clone();
        for py in 0..h.min((32 - oy) * 8) {
            let ty = oy + py / 8;
            if ty >= if allow_512 { 32 } else { 16 } {
                continue;
            }
            for px in 0..w.min((16 - ox) * 8) {
                let index = ty * 16 + ox + px / 8;
                if index >= pixels.len() {
                    return Err(Error::TileIndex(index as u16));
                }
                let p = (py * w + px) * 3;
                pixels[index][(py % 8) * 8 + px % 8] = pixel_edit::rgb_hue(&rgb[p..p + 3]);
                if px % 8 == 0 && py % 8 == 0 {
                    defined[index] = true;
                }
            }
        }
        self.tiles = pixels
            .iter()
            .map(|p| pixel_edit::from_pixels(p))
            .collect::<Result<_, _>>()?;
        self.defined = defined;
        Ok(())
    }
    /// Clear the definition flag for each unused blank tile, even at index zero or inside the
    /// sheet. The pixels and change indicator stay the same.
    pub fn trim_unused(&mut self, blocks: &AttributeBlockset, order: BankOrder) {
        let mut used = [false; 512];
        for (offsets, attrs) in blocks.offsets().blocks().iter().zip(blocks.attributes()) {
            for (&o, &a) in offsets.iter().zip(attrs) {
                used[usize::from(TileReference::from_bytes(o, a).index(order))] = true;
            }
        }
        for (i, tile) in self.tiles.iter().enumerate() {
            if !used[i] && tile.hues().iter().all(|&h| h == 0) {
                self.defined[i] = false;
            }
        }
    }
    /// Render a monochrome tile preview. An undefined tile uses the diagnostic colors.
    ///
    /// # Errors
    /// Returns [`Error::TileIndex`] if the tile is outside the sheet.
    pub fn render_tile(&self, id: u16) -> Result<RgbImage, Error> {
        let i = self.index(id)?;
        let palette = if self.defined[i] {
            MONOCHROME
        } else {
            UNDEFINED_COLORS
        };
        Ok(RgbImage {
            width: 8,
            height: 8,
            pixels: self.tiles[i]
                .hues()
                .iter()
                .flat_map(|&h| palette[usize::from(h)])
                .collect(),
        })
    }
    /// Export tiles in sheet order with white padding. Without an explicit count, the scan
    /// stops at the last defined tile in the specified range.
    ///
    /// # Errors
    /// Returns a layout error for an empty region or a region outside the sheet.
    pub fn export_region(&self, offset: usize, count: Option<usize>) -> Result<RgbImage, Error> {
        let tail = self
            .defined
            .get(offset..)
            .ok_or(TilesetError::ExportLayout)?;
        let n = count.unwrap_or_else(|| tail.iter().rposition(|&d| d).map_or(0, |i| i + 1));
        if n == 0 || n > tail.len() {
            return Err(TilesetError::ExportLayout.into());
        }
        let height = n.div_ceil(16) * 8;
        let mut pixels = vec![255; 128 * height * 3];
        for (i, tile) in self.tiles[offset..offset + n].iter().enumerate() {
            for (p, &hue) in tile.hues().iter().enumerate() {
                let at = ((i / 16 * 8 + p / 8) * 128 + i % 16 * 8 + p % 8) * 3;
                pixels[at..at + 3].copy_from_slice(&MONOCHROME[usize::from(hue)]);
            }
        }
        Ok(RgbImage {
            width: 128,
            height: height as u32,
            pixels,
        })
    }
}

/// CPU renderer for the canvas and Print. It applies the palette and flips for each tile
/// position in a block.
#[derive(Clone, Debug)]
pub struct Graphics {
    raw: RawTileset,
    blocks: AttributeBlockset,
    palettes: [Palette; 8],
    preview: Option<crate::palette_swaps::PalettePreview>,
    order: BankOrder,
    roof: Option<[Tile; 9]>,
}
// A map cell contains two rows of two tiles in a four-tile row.
fn block_cell(slot: usize) -> usize {
    slot / 8 * 2 + slot % 4 / 2
}

impl Graphics {
    /// Combine validated raw tiles, block references and eight RGB palettes for rendering.
    pub fn new(
        raw: RawTileset,
        blocks: AttributeBlockset,
        palettes: [Palette; 8],
        order: BankOrder,
    ) -> Self {
        Self {
            raw,
            blocks,
            palettes,
            order,
            roof: None,
            preview: None,
        }
    }
    /// Overlay nine roof tiles at raw indices 0x0a–0x12 during rendering.
    pub fn with_roof(mut self, roof: [Tile; 9]) -> Self {
        self.roof = Some(roof);
        self
    }
    /// Set the map and Print preview. The block editor and sidebar retain their original colors.
    pub fn set_preview(&mut self, preview: Option<crate::palette_swaps::PalettePreview>) {
        self.preview = preview;
    }
    /// Number of block definitions available to the renderer.
    pub fn block_count(&self) -> usize {
        self.blocks.attributes().len()
    }
    /// Return 16 occurrence priority flags, or `None` when the block is absent.
    pub fn block_priorities(&self, id: u8) -> Option<[bool; 16]> {
        self.blocks
            .block(id)
            .ok()
            .map(|tiles| tiles.map(|t| t.priority()))
    }
    /// Render a 32 × 32 block. A missing ID gives the empty block image.
    ///
    /// The shared renderer interface permits errors. This implementation always returns an
    /// image.
    pub fn render_block(&self, id: u8) -> Result<RgbImage, RasterError> {
        self.render_cells(id, None, [0; 4])
    }
    /// True if a preview changes a palette that this block uses.
    /// If the result is false, the renderer can use the normal block image.
    pub fn uses_preview(
        &self,
        id: u8,
        preview: &crate::palette_swaps::PalettePreview,
        states: [u8; 4],
    ) -> bool {
        self.blocks.block(id).is_ok_and(|tiles| {
            tiles.into_iter().enumerate().any(|(slot, tile)| {
                let palette = self.palettes[usize::from(tile.palette())];
                preview.resolve(tile.palette(), palette, states[block_cell(slot)]) != palette
            })
        })
    }

    /// Render one block with an explicit preview and cell states from that preview.
    ///
    /// # Errors
    /// Propagates raster errors. A missing block uses the empty block image.
    pub fn render_cells(
        &self,
        id: u8,
        preview: Option<&crate::palette_swaps::PalettePreview>,
        states: [u8; 4],
    ) -> Result<RgbImage, RasterError> {
        let Ok(tiles) = self.blocks.block(id) else {
            return Ok(crate::raster::empty_block());
        };
        let mut pixels = vec![0; 32 * 32 * 3];
        for (slot, t) in tiles.into_iter().enumerate() {
            let state = states[block_cell(slot)];
            let tile = self.tile_pixels(t, preview, state);
            for y in 0..8 {
                let at = ((slot / 4 * 8 + y) * 32 + slot % 4 * 8) * 3;
                pixels[at..at + 24].copy_from_slice(&tile[y * 24..y * 24 + 24]);
            }
        }
        Ok(RgbImage {
            width: 32,
            height: 32,
            pixels,
        })
    }
    /// Render one tile in the block editor with the same roof, palette, undefined colors and
    /// flips as the map.
    pub fn render_tile(&self, tile: TileReference) -> RgbImage {
        RgbImage {
            width: 8,
            height: 8,
            pixels: self.tile_pixels(tile, None, 0).to_vec(),
        }
    }
    fn tile_pixels(
        &self,
        t: TileReference,
        preview: Option<&crate::palette_swaps::PalettePreview>,
        state: u8,
    ) -> [u8; 192] {
        let mut pixels = [0; 192];
        let index = usize::from(t.index(self.order));
        let roof = self
            .roof
            .as_ref()
            .and_then(|r| index.checked_sub(0x0a).and_then(|i| r.get(i)));
        let tile = roof.or_else(|| self.raw.tiles.get(index));
        let defined = roof.is_some() || self.raw.defined.get(index).copied().unwrap_or(false);
        let palette = if defined {
            let p = self.palettes[usize::from(t.palette())];
            preview.map_or(p, |v| v.resolve(t.palette(), p, state))
        } else {
            UNDEFINED_COLORS
        };
        for y in 0..8 {
            for x in 0..8 {
                let sx = if t.x_flip() { 7 - x } else { x };
                let sy = if t.y_flip() { 7 - y } else { y };
                let hue = tile.map_or(0, |t| t.hues()[sy * 8 + sx]);
                let at = (y * 8 + x) * 3;
                pixels[at..at + 3].copy_from_slice(&palette[usize::from(hue)]);
            }
        }
        pixels
    }
    /// Make the complete map from block images with the shared CPU renderer.
    ///
    /// # Errors
    /// Returns errors from the shared renderer.
    pub fn render_map(&self, map: &Map) -> Result<RgbImage, RasterError> {
        crate::raster::render_map(self, map)
    }
    /// Render the blocks in ID order with 16 columns and black padding.
    ///
    /// # Errors
    /// Returns a raster error if the renderer cannot make a block image.
    pub fn render_metatileset(&self) -> Result<RgbImage, RasterError> {
        crate::raster::render_sheet(self, self.block_count())
    }

    /// Render a map with optional overlays and text masks from the caller.
    ///
    /// # Errors
    /// Invalid text masks, raster errors or an image outside the size limits can stop the
    /// operation.
    pub fn render_print<F>(
        &self,
        map: &Map,
        events: Option<&crate::Events>,
        options: crate::PrintOptions,
        style: crate::PrintStyle,
        rasterize: F,
    ) -> Result<RgbImage, crate::PrintError>
    where
        F: FnMut(crate::PrintFont, &str) -> Result<crate::PrintTextMask, crate::PrintError>,
    {
        crate::printing::render_print(self, map, events, options, style, rasterize)
    }
}
impl crate::raster::BlockRaster for Graphics {
    fn preview(&self) -> Option<&crate::palette_swaps::PalettePreview> {
        self.preview.as_ref()
    }
    fn render_variant(&self, id: u8, states: [u8; 4]) -> Result<RgbImage, RasterError> {
        self.render_cells(id, self.preview.as_ref(), states)
    }
    fn render_block(&self, id: u8) -> Result<RgbImage, RasterError> {
        self.render_block(id)
    }
    fn block_priorities(&self, id: u8) -> Option<[bool; 16]> {
        self.block_priorities(id)
    }
}
