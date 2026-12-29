//! Classic tile edits from `tileset-window.cpp` and removal of unused tiles from
//! `metatileset.cpp` in Polished Map. The hue order is WHITE, DARK, LIGHT, BLACK.
//! LGPL-3.0-only.
use crate::{Blockset, Palette, Point, RgbImage, Tile};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Palette attribute 9 marks an unassigned tile.
pub const UNDEFINED_PALETTE: u8 = 9;
/// Diagnostic RGB colors used to display unassigned tiles.
pub const UNDEFINED_COLORS: Palette = [
    [0xab, 0xcd, 0xef],
    [0x45, 0x67, 0x89],
    [0x78, 0x9a, 0xbc],
    [0x12, 0x34, 0x56],
];

#[derive(Debug, Error, PartialEq, Eq)]
/// Invalid tile data, edit coordinates, or export layout.
pub enum TilesetError {
    #[error("roof editing does not support palette assignment or deletion")]
    /// The command changes palette ownership or deletes a roof tile.
    RoofCommand,
    #[error("expected 1..=256 tiles and one palette attribute per tile")]
    /// Tile and attribute counts must match and be in 1..=256.
    Length,
    #[error("tile {0} is outside the tileset")]
    /// The requested tile slot is absent.
    Tile(u8),
    #[error("pixel ({0}, {1}) is outside the 8×8 tile")]
    /// A pixel lies outside its 8×8 tile.
    Coordinate(u16, u16),
    #[error("hue {0} is outside 0..=3")]
    /// A pixel hue is outside 0..=3.
    Hue(u8),
    #[error("invalid palette attribute {0}; expected 0..=9 or 128..=135")]
    /// An attribute is neither 0..=9 nor a priority palette in 128..=135.
    Palette(u8),
    #[error("tile replacement needs exactly 64 pixels")]
    /// A replacement does not contain exactly 64 valid hues.
    Pixels,
    #[error("image paste needs 1..=2048 pixels per axis and exactly width × height × 3 RGB bytes")]
    /// RGB dimensions or packed byte count are invalid.
    Image,
    #[error("tileset export is empty or its source layout would write outside the image")]
    /// An export is empty or cannot fit the requested slot layout.
    ExportLayout,
}

/// A copy includes the palette and priority as in `Tile::copy`. The editor keeps the source ID
/// independently because an exchange uses the current source tile.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TileSnapshot {
    /// 64 hue indices in row order. The command checks the values.
    pub pixels: Vec<u8>,
    /// Palette/priority attribute with the same encoding as [`Tileset`].
    pub palette: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
/// Commands for a classic tileset or a roof with nine tiles.
///
/// Use [`Tileset::apply`] or [`Roof::apply_batch`](crate::Roof::apply_batch).
pub enum TileCommand {
    /// Replace all pixels and the attribute.
    Set {
        /// Destination tile slot.
        tile: u8,
        /// Replacement data. The command checks for 64 valid hues.
        value: TileSnapshot,
    },
    /// Paint individual pixels with one hue.
    Paint {
        /// Destination tile slot.
        tile: u8,
        /// Pixel positions inside the 8×8 tile.
        points: Vec<Point>,
        /// Hue index in 0..=3.
        hue: u8,
    },
    /// Fill the connected pixels of the initial hue. Only horizontal and vertical neighbors
    /// count.
    Fill {
        /// Destination tile slot.
        tile: u8,
        /// Initial pixel in the 8 × 8 tile.
        at: Point,
        /// Replacement hue in 0..=3.
        hue: u8,
    },
    /// Replace every matching hue in one tile.
    Replace {
        /// Destination tile slot.
        tile: u8,
        /// Hue to replace, in 0..=3.
        from: u8,
        /// Replacement hue, in 0..=3.
        to: u8,
    },
    /// Exchange two hue indices throughout one tile.
    SwapHues {
        /// Destination tile slot.
        tile: u8,
        /// First hue, in 0..=3.
        a: u8,
        /// Second hue, in 0..=3.
        b: u8,
    },
    /// Assign the palette and priority attribute.
    Palette {
        /// Destination tile slot.
        tile: u8,
        /// Attribute encoded as described by [`Tileset`].
        palette: u8,
    },
    /// Copy pixels and attribute from a live source slot.
    Copy {
        /// Source tile slot.
        from: u8,
        /// Destination tile slot.
        to: u8,
    },
    /// Exchange pixels and attributes between two slots.
    Swap {
        /// First tile slot.
        a: u8,
        /// Second tile slot.
        b: u8,
    },
    /// Clear the pixels and remove the palette assignment.
    Delete {
        /// Destination tile slot.
        tile: u8,
    },
    /// Convert RGB data to tile hues at the selected tile in the grid.
    ImportRgb {
        /// Top-left destination tile slot in a 16-column grid.
        tile: u8,
        /// Image width in pixels, 1..=2048.
        width: u16,
        /// Image height in pixels, 1..=2048.
        height: u16,
        /// RGB8 in row order. The length must equal width × height × 3 bytes.
        pixels: Vec<u8>,
        #[serde(default)]
        /// Use all tile slots. A value of `false` skips the reserved classic slots.
        allow_256: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// A set of 1 to 256 tiles with palette and priority attributes and a change indicator.
///
/// Pixel hues follow the order white, dark, light and black. Values 0 to 7 select game
/// palettes. Value 8 selects monochrome. Value 9 means no assignment. Bit 7 adds priority to
/// game palettes. The editor manages undo independently.
pub struct Tileset {
    tiles: Vec<Tile>,
    attributes: Vec<u8>,
    modified: bool,
}

fn palette(value: u8) -> Result<(), TilesetError> {
    if value <= 9 || (0x80..=0x87).contains(&value) {
        Ok(())
    } else {
        Err(TilesetError::Palette(value))
    }
}

/// Get the colors of a classic tile or roof preview. The priority bit has no effect on RGB.
/// Monochrome replaces assigned colors. Unassigned tiles keep [`UNDEFINED_COLORS`].
///
/// # Errors
/// Returns [`TilesetError::Palette`] for an invalid palette or priority byte.
pub fn tile_palette(
    attribute: u8,
    colors: &[Palette; 9],
    monochrome: bool,
) -> Result<Palette, TilesetError> {
    palette(attribute)?;
    Ok(match attribute {
        UNDEFINED_PALETTE => UNDEFINED_COLORS,
        _ if monochrome => colors[8],
        _ => colors[usize::from(attribute & 0x0f)],
    })
}

impl Tileset {
    /// Create a tileset with no unsaved changes.
    ///
    /// # Errors
    /// Rejects a tile count outside 1 to 256, an incorrect number of attributes or invalid
    /// palette and priority values.
    pub fn new(tiles: Vec<Tile>, attributes: Vec<u8>) -> Result<Self, TilesetError> {
        if tiles.is_empty() || tiles.len() > 256 || tiles.len() != attributes.len() {
            return Err(TilesetError::Length);
        }
        for &a in &attributes {
            palette(a)?;
        }
        Ok(Self {
            tiles,
            attributes,
            modified: false,
        })
    }
    /// Tiles in slot sequence. Each tile has 64 valid hue indices.
    pub fn tiles(&self) -> &[Tile] {
        &self.tiles
    }
    /// One palette/priority byte per tile, in the same order as [`Self::tiles`].
    pub fn attributes(&self) -> &[u8] {
        &self.attributes
    }
    /// True if an edit has succeeded since construction or [`Self::mark_saved`].
    pub fn is_modified(&self) -> bool {
        self.modified
    }
    /// Clear the change indicator after a successful save of the tile data.
    pub fn mark_saved(&mut self) {
        self.modified = false;
    }
    /// Copy a tile and its palette/priority byte.
    ///
    /// # Errors
    /// Returns [`TilesetError::Tile`] when the slot is absent.
    pub fn snapshot(&self, tile: u8) -> Result<TileSnapshot, TilesetError> {
        let index = self.index(tile)?;
        Ok(TileSnapshot {
            pixels: self.tiles[index].hues().to_vec(),
            palette: self.attributes[index],
        })
    }
    fn index(&self, tile: u8) -> Result<usize, TilesetError> {
        let index = usize::from(tile);
        if index < self.tiles.len() {
            Ok(index)
        } else {
            Err(TilesetError::Tile(tile))
        }
    }
    /// Apply a whole batch atomically, with no undo history.
    ///
    /// # Errors
    /// Any invalid command leaves the complete tileset unchanged.
    pub fn apply_batch(&mut self, commands: &[TileCommand]) -> Result<(), TilesetError> {
        let mut draft = self.clone();
        for command in commands {
            draft.apply(command)?;
        }
        *self = draft;
        Ok(())
    }
    /// Apply one edit. Success sets the change indicator even if the data stays the same. An
    /// import converts RGB data to tile hues and clips it at the bank edges.
    ///
    /// # Errors
    /// Invalid slots, coordinates, hues, attributes or RGB layouts leave the tileset
    /// unchanged.
    pub fn apply(&mut self, command: &TileCommand) -> Result<(), TilesetError> {
        match command {
            TileCommand::Set { tile, value } => {
                let index = self.index(*tile)?;
                palette(value.palette)?;
                self.tiles[index] = crate::pixel_edit::from_pixels(&value.pixels)?;
                self.attributes[index] = value.palette;
            }
            TileCommand::Paint {
                tile,
                points,
                hue: value,
            } => {
                let index = self.index(*tile)?;
                self.tiles[index] = crate::pixel_edit::paint(&self.tiles[index], points, *value)?;
            }
            TileCommand::Fill {
                tile,
                at,
                hue: value,
            } => {
                let index = self.index(*tile)?;
                self.tiles[index] = crate::pixel_edit::fill(&self.tiles[index], *at, *value)?;
            }
            TileCommand::Replace { tile, from, to }
            | TileCommand::SwapHues {
                tile,
                a: from,
                b: to,
            } => {
                let index = self.index(*tile)?;
                self.tiles[index] = crate::pixel_edit::replace(
                    &self.tiles[index],
                    *from,
                    *to,
                    matches!(command, TileCommand::SwapHues { .. }),
                )?;
            }
            TileCommand::Palette {
                tile,
                palette: value,
            } => {
                let index = self.index(*tile)?;
                palette(*value)?;
                self.attributes[index] = *value;
            }
            TileCommand::Copy { from, to } => {
                let from = self.index(*from)?;
                let to = self.index(*to)?;
                self.tiles[to] = self.tiles[from].clone();
                self.attributes[to] = self.attributes[from];
            }
            TileCommand::Swap { a, b } => {
                let a = self.index(*a)?;
                let b = self.index(*b)?;
                self.tiles.swap(a, b);
                self.attributes.swap(a, b);
            }
            TileCommand::Delete { tile } => {
                let index = self.index(*tile)?;
                self.tiles[index] = Tile::new([0; 64]).map_err(|_| TilesetError::Pixels)?;
                self.attributes[index] = UNDEFINED_PALETTE;
            }
            TileCommand::ImportRgb {
                tile,
                width,
                height,
                pixels,
                allow_256,
            } => {
                self.import_rgb(*tile, *width, *height, pixels, *allow_256)?;
            }
        }
        self.modified = true;
        Ok(())
    }

    fn import_rgb(
        &mut self,
        tile: u8,
        width: u16,
        height: u16,
        rgb: &[u8],
        allow_256: bool,
    ) -> Result<(), TilesetError> {
        self.index(tile)?;
        let (w, h) = (usize::from(width), usize::from(height));
        if !(1..=2048).contains(&w) || !(1..=2048).contains(&h) || rgb.len() != w * h * 3 {
            return Err(TilesetError::Image);
        }
        let (ox, oy) = (usize::from(tile) % 16, usize::from(tile) / 16);
        let mut pixels: Vec<_> = self.tiles.iter().map(|t| *t.hues()).collect();
        let mut attributes = self.attributes.clone();
        for py in 0..h.min((16 - oy) * 8) {
            let mut ty = oy + py / 8;
            if !allow_256 {
                if oy < 6 && ty >= 6 {
                    ty += 2;
                }
                if oy < 14 && ty >= 14 {
                    ty += 2;
                }
            }
            if ty >= 16 {
                continue;
            }
            for px in 0..w.min((16 - ox) * 8) {
                let id = ty * 16 + ox + px / 8;
                if id >= pixels.len() {
                    return Err(TilesetError::Tile(id as u8));
                }
                let p = (py * w + px) * 3;
                pixels[id][(py % 8) * 8 + px % 8] = crate::pixel_edit::rgb_hue(&rgb[p..p + 3]);
                if px % 8 == 0 && py % 8 == 0 && attributes[id] == UNDEFINED_PALETTE {
                    attributes[id] = 0;
                }
            }
        }
        self.tiles = pixels
            .into_iter()
            .map(|p| Tile::new(p).map_err(|_| TilesetError::Pixels))
            .collect::<Result<_, _>>()?;
        self.attributes = attributes;
        Ok(())
    }

    /// Remove palette assignments from the end of the sheet. Stop at tile zero or a defined
    /// tile with pixels or a block reference. The operation keeps the original pixels.
    pub fn trim_unused(&mut self, blocks: &Blockset) {
        let mut used = [false; 256];
        for &id in blocks.blocks().iter().flatten() {
            used[usize::from(id)] = true;
        }
        for i in (1..self.tiles.len()).rev() {
            if self.attributes[i] != UNDEFINED_PALETTE
                && (self.tiles[i].hues().iter().any(|&h| h != 0) || used[i])
            {
                break;
            }
            self.attributes[i] = UNDEFINED_PALETTE;
        }
    }

    /// Render an 8 × 8 tile with the supplied nine palettes.
    ///
    /// Unassigned tiles use [`UNDEFINED_COLORS`]. Priority has no effect on RGB.
    ///
    /// # Errors
    /// Returns [`TilesetError::Tile`] if the slot is absent.
    pub fn render_tile(&self, tile: u8, colors: &[Palette; 9]) -> Result<RgbImage, TilesetError> {
        let index = self.index(tile)?;
        let palette = tile_palette(self.attributes[index], colors, false)?;
        Ok(RgbImage {
            width: 8,
            height: 8,
            pixels: self.tiles[index]
                .hues()
                .iter()
                .flat_map(|&h| palette[usize::from(h)])
                .collect(),
        })
    }
}
