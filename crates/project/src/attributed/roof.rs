//! Roof files from `roof-window.cpp` and `Config` in Polished Map++. LGPL-3.0-only.
//! The two formats share pixel edits and PNG output. Attributed roof tiles contain hues and a
//! definition flag.
use crate::{PngPlatform, ProjectError, SaveTarget, TilesetOutput};
use polished_map_core::{
    Tile, TileCommand, TileSnapshot, TilesetError,
    attributed::{Error, RawTileCommand, RawTileSnapshot},
};
use std::path::Path;

pub use crate::list_roofs;

#[derive(Clone, Debug)]
/// Nine roof tiles with input and PNG output paths.
///
/// The editor saves roof pixels independently of base tiles, maps and palettes.
pub struct RoofDocument {
    inner: crate::RoofDocument,
}

impl RoofDocument {
    /// Discover and load exactly nine raw roof tiles.
    ///
    /// # Errors
    /// Rejects invalid names, read/decode failures, incorrect tile counts, and
    /// files that change during observation.
    pub fn open_in_project(
        root: &Path,
        name: &str,
        platform: PngPlatform,
    ) -> Result<Self, ProjectError> {
        Ok(Self {
            inner: crate::RoofDocument::open_in_project_with_png_platform(
                root, name, [0; 9], platform,
            )?,
        })
    }
    /// Selected roof asset name without its graphics extension.
    pub fn name(&self) -> &str {
        self.inner.name()
    }
    /// Input path and hash. After a save, the PNG output becomes the source.
    pub fn source(&self) -> &SaveTarget {
        self.inner.source()
    }
    /// Observed PNG destination used by [`Self::save`].
    pub fn output(&self) -> &SaveTarget {
        self.inner.output()
    }
    /// Hash the input and output records and PNG options. Exclude unsaved pixels.
    pub fn content_hash(&self) -> String {
        self.inner.content_hash()
    }
    /// True if roof pixels have unsaved edits.
    pub fn is_modified(&self) -> bool {
        self.inner.roof().tileset().is_modified()
    }
    /// Copy all nine tiles in file order.
    pub fn tiles(&self) -> [Tile; 9] {
        std::array::from_fn(|i| self.inner.roof().tileset().tiles()[i].clone())
    }
    /// Copy one roof tile.
    ///
    /// # Errors
    /// Rejects an index outside 0 to 8.
    pub fn snapshot(&self, tile: u16) -> Result<RawTileSnapshot, ProjectError> {
        let i = index(tile)?;
        Ok(RawTileSnapshot {
            pixels: self.inner.roof().tileset().snapshot(i)?.pixels,
            defined: true,
        })
    }
    /// Render one roof tile as an 8 × 8 grayscale image.
    ///
    /// # Errors
    /// Rejects an index outside 0 to 8.
    pub fn render_tile(&self, tile: u16) -> Result<polished_map_core::RgbImage, ProjectError> {
        Ok(self
            .inner
            .roof()
            .tileset()
            .render_tile(index(tile)?, &[[[255; 3], [85; 3], [170; 3], [0; 3]]; 9])?)
    }
    /// Render a 24×24 grayscale sheet, three tiles per row in file order.
    pub fn export(&self) -> polished_map_core::RgbImage {
        self.inner.roof().export()
    }
    /// Apply pixel commands to the roof as one edit. Clip an image paste to the selected tile.
    ///
    /// # Errors
    /// Rejects deletion, undefined tiles, indices outside 0 to 8 and incorrect pixel or image
    /// data.
    pub fn apply_batch(&mut self, commands: &[RawTileCommand]) -> Result<(), ProjectError> {
        let commands = commands
            .iter()
            .map(convert)
            .collect::<Result<Vec<_>, _>>()?;
        self.inner.roof_mut().apply_batch(&commands)?;
        Ok(())
    }
    /// Describe the PNG output without a file or state change. Returns `None` if the roof has
    /// no edits.
    ///
    /// # Errors
    /// Returns an error for file changes, read errors or PNG encoding failures.
    pub fn preview_save(&self) -> Result<Option<TilesetOutput>, ProjectError> {
        self.inner.preview_save()
    }
    /// Save roof edits to PNG. The file checks also apply to a save without edits.
    ///
    /// # Errors
    /// File changes, encoding errors and file access errors leave the edits in memory.
    pub fn save(&mut self) -> Result<(), ProjectError> {
        self.inner.save()
    }
}

fn index(tile: u16) -> Result<u8, ProjectError> {
    if tile < 9 {
        Ok(tile as u8)
    } else {
        Err(Error::TileIndex(tile).into())
    }
}
fn convert(command: &RawTileCommand) -> Result<TileCommand, ProjectError> {
    Ok(match command {
        RawTileCommand::Set { tile, value } => {
            if !value.defined {
                return Err(TilesetError::RoofCommand.into());
            }
            TileCommand::Set {
                tile: index(*tile)?,
                value: TileSnapshot {
                    pixels: value.pixels.clone(),
                    palette: 0,
                },
            }
        }
        RawTileCommand::Paint { tile, points, hue } => TileCommand::Paint {
            tile: index(*tile)?,
            points: points.clone(),
            hue: *hue,
        },
        RawTileCommand::Fill { tile, at, hue } => TileCommand::Fill {
            tile: index(*tile)?,
            at: *at,
            hue: *hue,
        },
        RawTileCommand::Replace { tile, from, to } => TileCommand::Replace {
            tile: index(*tile)?,
            from: *from,
            to: *to,
        },
        RawTileCommand::SwapHues { tile, a, b } => TileCommand::SwapHues {
            tile: index(*tile)?,
            a: *a,
            b: *b,
        },
        RawTileCommand::Copy { from, to } => TileCommand::Copy {
            from: index(*from)?,
            to: index(*to)?,
        },
        RawTileCommand::Swap { a, b } => TileCommand::Swap {
            a: index(*a)?,
            b: index(*b)?,
        },
        RawTileCommand::Delete { .. } => return Err(TilesetError::RoofCommand.into()),
        RawTileCommand::ImportRgb {
            tile,
            width,
            height,
            pixels,
            ..
        } => TileCommand::ImportRgb {
            tile: index(*tile)?,
            width: *width,
            height: *height,
            pixels: pixels.clone(),
            allow_256: true,
        },
    })
}
