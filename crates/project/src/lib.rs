//! Project search, file formats and saves for Polished Map NG.
//!
//! # Select a loader
//!
//! If the project format is unknown, start with [`detect_map_format`]. The result selects a
//! loader.
//! The loader checks the file contents. [`MapEncoding`] and [`AttributeStorage`] are
//! independent.
//! An assembly map can use either type of tile storage. Keep the same project context for
//! edits and saves.
//!
//! | Responsibility | API |
//! |---|---|
//! | Context and discovery | [`DetectedFormat`], [`discover_map`] |
//! | Classic maps/blocks/graphics | [`MapDocument`], [`BlocksetDocument`], [`ClassicTilesetDocument`] |
//! | Attributes for each tile position | [`attributed`] |
//! | Event scripts | [`EventDocument`] |
//! | Shared decoding and bounded reads | [`codecs`], [`read_bounded`] |
//! | Observed destinations and guarded writes | [`SaveTarget`], [`prepare_save_as`] |
//! | Interrupted saves | [`recovery`] |
//! | CPU Print font adapters | [`PrintFonts`], [`NativeFonts`] |
//!
//! The `plusplus` module and the `Master*` types are compatibility names.
//! Use [`attributed`] for blocks with tile attributes and [`ClassicTilesetDocument`] for tile
//! palette maps.
//!
//! # Inspect a project without a window or file changes
//!
//! ```no_run
//! use std::path::Path;
//! use polished_map_project::detect_map_format;
//! let context = detect_map_format(Path::new("maps/CherrygroveCity.ablk"), None, None)?;
//! println!("{:?}: {:?}", context.encoding(), context.format().attribute_storage());
//! # Ok::<(), polished_map_project::FormatDetectionError>(())
//! ```
//!
//! File operations and codecs return typed errors. A write checks the recorded source hashes
//! before replacement.
//! After a conflict, reload the file or ask for a new overwrite decision.
//! The editor saves each group of files independently. A later failure can leave earlier
//! groups on disk.
//!
//! This crate adapts `config.cpp`, `tiled-image.cpp`, `parse-asm.cpp`, `palette-map.cpp` and
//! `tileset.cpp` from Polished Map.
//! See `upstream.lock.toml` for the revisions. LGPL-3.0-only.

#![deny(missing_docs)]

mod asset_names;
mod asset_paths;
pub mod attributed;
mod blockset;
pub mod codecs;
mod collisions;
mod config;
mod discovery;
mod error;
mod events;
mod file_io;
mod format;
mod graphics;
mod legacy_preferences;
mod map_document;
mod map_links;
mod map_palette_plan;
mod map_sizes;
mod native_fonts;
mod palette_document;
pub mod palette_swaps;
mod palettes;
pub mod sprites;

/// Compatibility name for [`attributed`].
#[doc(hidden)]
pub use attributed as plusplus;
mod png_export;
mod png_import;
mod print_fonts;
pub mod recovery;
mod roof;
mod roof_layout;
mod tile_palettes;
mod tile_sources;
mod tileset;
mod transaction;

pub use blockset::{BlocksetDocument, prepare_blockset_save_as};
pub use collisions::{CollisionCatalog, prepare_collision_save_as};
pub use discovery::{
    MapMetadata, TilesetChoice, TilesetOptions, discover_map, find_project_root, list_tilesets,
    map_constant, map_path_with_context, tileset_choices, tileset_options,
};
pub use error::ProjectError;
pub use events::{
    EventDocument, EventScript, EventScriptError, event_script_for_map, event_script_path,
    resolve_warp_path,
};
pub use file_io::TilesetOutput;
pub use file_io::{SaveTarget, prepare_tilemap_export, read_bounded, write_tilemap_export};
pub use format::{
    AttributeStorage, DetectedFormat, FormatDetectionError, FormatEvidence, FormatEvidenceKind,
    MapEncoding, MapInput, MapInspection, OpenedMap, ProjectFormat, detect_map_format,
    detect_tileset_format, try_find_project_root,
};
pub use graphics::{
    load_classic_graphics, load_classic_map_graphics, read_tiles_for_storage, write_new_png,
    write_png, write_png_export,
};
pub use legacy_preferences::{
    LegacyPreferenceError, LegacyPreferences, LegacyUserLocation, find_legacy_plusplus_preferences,
    find_legacy_preferences,
};
pub use map_document::{MapDocument, MapOpenReport, MapSummary, OpenOptions, prepare_save_as};
pub use map_links::{
    Connection, Edge, MapDestination, map_connections, map_destination, warp_target,
};
pub use map_palette_plan::{MapPalettePlan, RoofColorImport};
pub use map_sizes::{MapSizeOptions, inspect_map_sizes};
pub use native_fonts::{FontPlatform, NativeFontFace, NativeFonts};
pub use palette_document::{PaletteDocument, prepare_palette_export};
pub use palettes::{
    ClassicGraphicsOptions, RoofPaletteLayout, parse_rgb_colors, parse_rgb_palettes,
    roof_palette_path,
};
pub use png_export::{PngExportTarget, prepare_png_export};
pub use png_import::PngPlatform;
pub use print_fonts::{PrintFontFace, PrintFonts};
pub use roof::{RoofDocument, list_roofs};
pub use roof_layout::infer_roof_palette_layout;
pub use tileset::{ClassicTileMode, ClassicTilesetDocument};

/// Compatibility aliases for the original classic graphics API.
pub use graphics::{
    load_classic_graphics as load_master_graphics,
    load_classic_map_graphics as load_master_map_graphics,
};
/// Compatibility alias for [`ClassicGraphicsOptions`].
pub use palettes::ClassicGraphicsOptions as MasterGraphicsOptions;
/// Compatibility aliases for [`ClassicTileMode`] and [`ClassicTilesetDocument`].
pub use tileset::{
    ClassicTileMode as MasterTileMode, ClassicTilesetDocument as MasterTilesetDocument,
};
