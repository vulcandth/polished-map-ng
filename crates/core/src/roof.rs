//! Roof edits from `roof-window.cpp` and `Tileset::print_roof_rgb` in Polished Map.
//! LGPL-3.0-only.
use crate::{RgbImage, Tile, TileCommand, Tileset, TilesetError, UNDEFINED_PALETTE};

/// Nine roof tiles in file order. Indices 0 to 8 correspond to slots `$0A` to `$12`. Only the
/// editor view reverses the rows.
#[derive(Clone, Debug)]
pub struct Roof {
    model: Tileset,
}

impl Roof {
    /// Construct nine roof tiles with validated palette attributes.
    ///
    /// # Errors
    /// Returns a palette error for an unsupported attribute encoding.
    pub fn new(tiles: [Tile; 9], attributes: [u8; 9]) -> Result<Self, TilesetError> {
        Ok(Self {
            model: Tileset::new(tiles.into(), attributes.into())?,
        })
    }
    /// Read the nine tiles, their palette attributes and the change indicator.
    pub fn tileset(&self) -> &Tileset {
        &self.model
    }
    /// Clear the change indicator after a successful save.
    pub fn mark_saved(&mut self) {
        self.model.mark_saved();
    }
    /// Apply the base tileset attributes. Keep the current state of the change indicator for
    /// roof pixels.
    ///
    /// # Errors
    /// An invalid palette attribute leaves the roof unchanged.
    pub fn synchronize_attributes(&mut self, attributes: [u8; 9]) -> Result<(), TilesetError> {
        let modified = self.model.is_modified();
        let commands: Vec<_> = attributes
            .into_iter()
            .enumerate()
            .map(|(tile, palette)| TileCommand::Palette {
                tile: tile as u8,
                palette,
            })
            .collect();
        self.model.apply_batch(&commands)?;
        if !modified {
            self.model.mark_saved();
        }
        Ok(())
    }
    /// Apply roof edits atomically. RGB imports clip to the selected 8×8 tile.
    ///
    /// # Errors
    /// Rejects palette assignment and deletion, invalid tile indices, pixel
    /// coordinates, hues, or RGB layouts. No edits survive a failed batch.
    pub fn apply_batch(&mut self, commands: &[TileCommand]) -> Result<(), TilesetError> {
        let mut draft = self.clone();
        for command in commands {
            match command {
                TileCommand::Palette { .. } | TileCommand::Delete { .. } => {
                    return Err(TilesetError::RoofCommand);
                }
                TileCommand::ImportRgb {
                    tile,
                    width,
                    height,
                    pixels,
                    ..
                } => {
                    let mut value = draft.model.snapshot(*tile)?;
                    let (w, h) = (usize::from(*width), usize::from(*height));
                    if !(1..=2048).contains(&w)
                        || !(1..=2048).contains(&h)
                        || pixels.len() != w * h * 3
                    {
                        return Err(TilesetError::Image);
                    }
                    // The original loops use the larger of each image dimension and eight.
                    // Limit the paste to the selected tile. Keep the pixels outside the pasted
                    // area.
                    for y in 0..h.min(8) {
                        for x in 0..w.min(8) {
                            let p = (y * w + x) * 3;
                            value.pixels[y * 8 + x] = crate::pixel_edit::rgb_hue(&pixels[p..p + 3]);
                        }
                    }
                    if value.palette == UNDEFINED_PALETTE {
                        value.palette = 0;
                    }
                    draft
                        .model
                        .apply(&TileCommand::Set { tile: *tile, value })?;
                }
                _ => draft.model.apply(command)?,
            }
        }
        *self = draft;
        Ok(())
    }
    /// Render a 24×24 grayscale RGB image in file order (three tiles per row).
    pub fn export(&self) -> RgbImage {
        let mut pixels = vec![255; 24 * 24 * 3];
        for (i, tile) in self.model.tiles().iter().enumerate() {
            for (p, &hue) in tile.hues().iter().enumerate() {
                let at = ((i / 3 * 8 + p / 8) * 24 + i % 3 * 8 + p % 8) * 3;
                pixels[at..at + 3].fill([255, 85, 170, 0][usize::from(hue)]);
            }
        }
        RgbImage {
            width: 24,
            height: 24,
            pixels,
        }
    }
}
