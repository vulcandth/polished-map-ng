//! Project files for attributed blocks and raw graphics.
//! See `config.cpp`, `option-dialogs.cpp`, `colors.cpp` and `metatileset.cpp` in Polished
//! Map++. LGPL-3.0-only.
//! The two formats share edit operations, codecs and file checks. No file conversion is
//! necessary.
//!
//! Call [`crate::detect_map_format`] to select the adapter. Graphics and roofs share file
//! search, decoding and output preparation.
//! [`BlocksetDocument`] keeps offsets, attributes and collisions together. [`TilesetDocument`]
//! owns the raw graphics.
//! [`PaletteDocument`] has eight palettes per set. The core models check edits.

use crate::ProjectError;
use std::path::Path;

mod blockset;
mod events;
mod map;
mod palettes;
mod roof;
mod tileset;
pub use blockset::{BlocksetDocument, prepare_binary_save_as};
pub use events::{
    EventDocument, event_script_for_map, event_script_path, parse_event_script, warp_map_path,
};
pub use map::{
    MapDocument, MapOpenReport, discover_map, find_project_root, inspect_map_sizes, list_tilesets,
    prepare_save_as, tileset_choices, tileset_options,
};
pub use palettes::{MapPalettePlan, PaletteDocument, PaletteOptions};
pub use roof::{RoofDocument, list_roofs};
pub use tileset::TilesetDocument;

/// Read PNG, 2bpp, CHR or LZ graphics for attributed blocks.
///
/// # Errors
/// Returns an error for an invalid path, a read failure, incorrect tile data or a file above
/// the size limit.
pub fn read_tiles(
    path: &Path,
    platform: crate::PngPlatform,
) -> Result<Vec<polished_map_core::Tile>, ProjectError> {
    crate::graphics::read_tiles_for_storage(path, platform, crate::ProjectFormat::PlusPlus)
}
