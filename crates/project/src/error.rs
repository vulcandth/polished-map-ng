//! Project errors and CLI categories. LGPL-3.0-only.
use crate::codecs::CodecError;
use polished_map_core::{BlocksetError, MapError, RasterError};
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
/// File access, format, model or save errors.
///
/// Use [`Self::code`] for the CLI JSON category. The display text gives details for the user.
/// After a conflict, reload the file or check the destination again.
pub enum ProjectError {
    #[error("{path}: {source}")]
    /// A filesystem operation failed.
    Io {
        /// File or directory for the failed operation.
        path: PathBuf,
        #[source]
        /// Underlying operating-system error.
        source: std::io::Error,
    },
    #[error("{path}: {message}")]
    /// The file, path or requested format is invalid or unsupported.
    Format {
        /// Path of the invalid input or output.
        path: PathBuf,
        /// Human-readable explanation of the failure.
        message: String,
    },
    #[error("{0} changed on disk since it was read; reload or preview again before saving")]
    /// The file changed after the previous check.
    Conflict(PathBuf),
    #[error(
        "paired save failed and could not fully roll back; recovery files are in {path}: {message}"
    )]
    /// A save failed and the writer could not restore all files.
    RecoveryRequired {
        /// Directory with the recovery files.
        path: PathBuf,
        /// Description of the failure to restore the files.
        message: String,
    },
    #[error("map dimensions are unknown; supply width/height or use Name.WxH.tileset.blk")]
    /// Neither explicit options nor metadata supplied map dimensions.
    DimensionsRequired,
    #[error(
        "{0}\nTo skip automatic special palettes, turn off Options → Auto-Load Special Palettes."
    )]
    /// The automatic import of a special palette failed.
    AutomaticSpecialPalette(#[source] Box<ProjectError>),
    #[error("this map has no backing file; use Save As")]
    /// After a new map, assembly import or format change, use Save As.
    DestinationRequired,
    #[error(transparent)]
    /// The byte-map model rejected an operation.
    Map(#[from] MapError),
    #[error(transparent)]
    /// Classic graphics validation or rendering failed.
    Raster(#[from] RasterError),
    #[error(transparent)]
    /// Classic block or collision validation failed.
    Blockset(#[from] BlocksetError),
    #[error(transparent)]
    /// The attributed model rejected the data. The variant keeps its original name for API
    /// compatibility.
    PlusPlus(#[from] polished_map_core::attributed::Error),
    #[error(transparent)]
    /// Tile pixels, attributes, or an export layout are invalid.
    Tileset(#[from] polished_map_core::TilesetError),
    #[error(transparent)]
    /// A palette address or color edit is invalid.
    Palette(#[from] polished_map_core::PaletteError),
    #[error(transparent)]
    /// An event edit violates model constraints.
    Event(#[from] polished_map_core::EventError),
}

impl ProjectError {
    pub(crate) fn io(path: &Path, source: std::io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }
    pub(crate) fn codec(path: &Path, error: CodecError) -> Self {
        Self::Format {
            path: path.into(),
            message: error.to_string(),
        }
    }
    /// Category for CLI errors in JSON.
    ///
    /// Existing clients depend on the exact category names.
    pub fn code(&self) -> &'static str {
        match self {
            Self::AutomaticSpecialPalette(source) => source.code(),
            Self::Io { .. } => "io",
            Self::Format { .. } => "format",
            Self::Conflict(_) => "conflict",
            Self::RecoveryRequired { .. } => "recovery_required",
            Self::DimensionsRequired => "dimensions_required",
            Self::DestinationRequired => "destination_required",
            Self::Map(_) => "invalid_map",
            Self::Raster(_) => "invalid_graphics",
            Self::Blockset(_) => "invalid_blockset",
            Self::PlusPlus(_) => "invalid_plusplus_data",
            Self::Tileset(_) => "invalid_tileset",
            Self::Palette(_) => "invalid_palette",
            Self::Event(_) => "invalid_event",
        }
    }
}
