//! GUI-independent editing and rasterization.
//!
//! # Start here
//!
//! - [`Map`] and [`Command`] edit block IDs with a limit on undo and redo.
//! - [`Blockset`], [`Tileset`] and [`Graphics`] support classic tile palettes.
//! - [`attributed`] stores a palette, bank, flips and priority for each tile position in a block.
//! - [`Events`] and [`PaletteBank`] supply event and color operations.
//! - [`PrintOptions`] and [`PrintTextMask`] control CPU exports with fonts from the caller.
//!
//! This crate uses no file access, windows or graphics device. The `polished_map_project`
//! crate reads and writes the files. The public interfaces are experimental.
//!
//! # A map edit with undo
//!
//! ```
//! use polished_map_core::{Command, Map, Point};
//! let mut map = Map::blank(10, 9)?;
//! let at = Point { x: 2, y: 3 };
//! map.apply(&Command::Paint { points: vec![at], block: 7 })?;
//! assert_eq!(map.block(at)?, 7);
//! map.undo();
//! assert_eq!(map.block(at)?, 0);
//! # Ok::<(), polished_map_core::MapError>(())
//! ```
//!
//! This crate adapts Rangi42/polished-map sources at the revision in `upstream.lock.toml`. The
//! original files are `map.cpp`, `main-window.cpp`, `tile.h`,
//! `colors.h`, `colors.cpp` and `metatile.h`.
//! Copyright 2026 Polished Map NG contributors. LGPL-3.0-only.

#![deny(missing_docs)]

pub mod attributed;
mod blockset;
mod duplicates;
pub mod event_catalog;
mod events;
mod map;
pub mod palette_swaps;
mod palettes;
mod pixel_edit;
pub mod sprites;
mod tilemap;

/// Compatibility name for the attributed module.
#[doc(hidden)]
pub use attributed as plusplus;
mod printing;
mod priority;
mod raster;
mod roof;
mod tileset;
mod tileset_export;
mod warp_label;

pub use blockset::{BlockBrush, BlockCommand, Blockset, BlocksetError, CollisionRow};
pub use events::{Event, EventCommand, EventDefinition, EventError, EventKind, Events};
pub use map::{Command, Map, MapError, Point, ResizeAnchor};
pub use palettes::{
    ColorSlot, PaletteBank, PaletteCommand, PaletteError, PaletteSet, pack_rgb555, unpack_rgb555,
};
pub use printing::{
    BlocksetLayout, PrintError, PrintFont, PrintOptions, PrintStyle, PrintTextMask,
};
pub use priority::PriorityPattern;
pub use raster::{Graphics, Palette, RasterError, RgbImage, Tile, day_palettes};
pub use roof::Roof;
pub use tileset::{
    TileCommand, TileSnapshot, Tileset, TilesetError, UNDEFINED_COLORS, UNDEFINED_PALETTE,
    tile_palette,
};
pub use warp_label::{WarpDigit, WarpIdLabel};
