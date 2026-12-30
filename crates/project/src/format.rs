//! Automatic project detection for Polished Map NG.
//!
//! For the asset search sequence, see the two `config.cpp` revisions in `upstream.lock.toml`.
//! The two formats can use `Makefile`, `main.asm` and `.blk`. Project markers locate the root
//! only.
//! Detection makes no file changes. A load error does not start another parser.
#![deny(missing_docs)]

mod input;
pub use input::{MapInput, OpenedMap};

use std::path::{Path, PathBuf};

use serde::Serialize;
use thiserror::Error;

use crate::{
    MapMetadata, ProjectError,
    asset_paths::{AssetKind, ProjectRoot, is_file},
    discovery::{Discovery, TilesetChoice, discover_context},
};

/// Map asset format, independent of the application settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectFormat {
    /// Classic palettes for each tile. The public API and JSON keep the original name.
    Master,
    /// Two tile banks with attributes for each tile in a block. The public API and JSON keep
    /// the original name.
    PlusPlus,
}

/// Location of palette, flip and priority data. The default is one bank with a palette map.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AttributeStorage {
    /// A palette map associates a palette and priority with each tile.
    #[default]
    TilePaletteMap,
    /// An attribute file stores the palette, bank, flips and priority for each tile position
    /// in a block.
    BlockOccurrences,
}

/// Map data format. The two tile formats permit assembly imports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MapEncoding {
    /// One raw block ID per byte.
    Binary,
    /// Block IDs from supported assembly data statements.
    Assembly,
}

impl AttributeStorage {
    /// Binary map extensions without the dot. New and Save As use the first extension by
    /// default.
    /// For an assembly import, specify a binary destination.
    pub fn binary_extensions(self) -> &'static [&'static str] {
        match self {
            Self::TilePaletteMap => &["blk"],
            Self::BlockOccurrences => &["ablk", "blk"],
        }
    }

    /// Preferred binary suffix for a new map, without a leading dot.
    pub fn default_extension(self) -> &'static str {
        self.binary_extensions()[0]
    }

    /// Physical tile capacity before editor settings narrow the visible range.
    pub fn tile_capacity(self) -> usize {
        match self {
            Self::TilePaletteMap => 256,
            Self::BlockOccurrences => 512,
        }
    }
}

impl ProjectFormat {
    /// Valid binary map suffixes, with the preferred one first.
    pub fn binary_extensions(self) -> &'static [&'static str] {
        self.attribute_storage().binary_extensions()
    }

    pub(crate) fn binary_extension(self, extension: &str) -> bool {
        self.binary_extensions()
            .iter()
            .any(|suffix| suffix.eq_ignore_ascii_case(extension))
    }

    pub(crate) fn default_extension(self) -> &'static str {
        self.attribute_storage().default_extension()
    }

    /// Location of the attributes for this format. It is independent of the map encoding.
    pub fn attribute_storage(self) -> AttributeStorage {
        match self {
            Self::Master => AttributeStorage::TilePaletteMap,
            Self::PlusPlus => AttributeStorage::BlockOccurrences,
        }
    }

    /// Maximum number of tiles for the format. Editor settings can limit the available range.
    pub fn tile_capacity(self) -> usize {
        self.attribute_storage().tile_capacity()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
/// Why a file indicates a particular format.
pub enum FormatEvidenceKind {
    /// A format-specific map suffix, such as `.ablk`.
    MapExtension,
    /// A discovered tile-palette map.
    PaletteMap,
    /// A discovered block-attribute companion file.
    OccurrenceAttributes,
    /// A classic `.bst` or assembly `.CEL` blockset.
    LegacyBlockset,
    /// Binary block definitions without tile attributes can indicate classic monochrome data.
    /// A palette map is optional.
    UnattributedBlocks,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
/// A file and its role in the choice of loader.
pub struct FormatEvidence {
    /// Storage model indicated by this fact.
    pub format: ProjectFormat,
    /// Why the file indicates that storage model.
    pub kind: FormatEvidenceKind,
    /// File that supplied the evidence.
    pub path: PathBuf,
}

/// The result selects a loader. The loader must check all file contents. Do not retry with a
/// different format on failure.
#[derive(Debug)]
pub struct DetectedFormat {
    format: ProjectFormat,
    encoding: MapEncoding,
    metadata: MapMetadata,
    evidence: Vec<FormatEvidence>,
}

impl DetectedFormat {
    /// Selected format before the loader reads the assets.
    pub fn format(&self) -> ProjectFormat {
        self.format
    }
    /// Encoding of the map bytes.
    pub fn encoding(&self) -> MapEncoding {
        self.encoding
    }
    /// Project root, dimensions and asset selection.
    pub fn metadata(&self) -> &MapMetadata {
        &self.metadata
    }
    /// File evidence for diagnostics.
    pub fn evidence(&self) -> &[FormatEvidence] {
        &self.evidence
    }
}

#[derive(Debug, Error)]
/// Missing, inconsistent or unreadable project data. The caller must resolve the error before
/// a load.
pub enum FormatDetectionError {
    #[error(transparent)]
    /// Discovery or file inspection failed.
    Project(#[from] ProjectError),
    #[error("{path}: choose a project folder and tileset to identify this map's attribute storage")]
    /// The caller must supply more project or tileset information to determine the format.
    ContextRequired {
        /// Map or tileset with insufficient data.
        path: PathBuf,
    },
    #[error(
        "{path}: metadata identifies different tilesets ({master} and {plusplus}); choose the intended tileset"
    )]
    /// Supported metadata dialects disagree about the selected tileset.
    ConflictingTilesets {
        /// Map with conflicting metadata.
        path: PathBuf,
        /// Tileset selected by the classic metadata rules.
        master: String,
        /// Tileset from the attributed metadata rules.
        plusplus: String,
    },
    #[error(
        "{path}: conflicting classic and attributed assets; check the project folder and selected tileset"
    )]
    /// The selected files indicate incompatible storage models.
    ConflictingEvidence {
        /// Map or tileset under inspection.
        path: PathBuf,
        /// Conflicting evidence for the error message.
        evidence: Vec<FormatEvidence>,
    },
}

/// Find the nearest parent with `Makefile`, `makefile`, `main.asm`, `layout.link` or `polished-map.cfg`.
/// An explicit root in [`detect_map_format`] skips this search. Returns `None` if no marker
/// exists.
///
/// # Errors
/// Returns an error if the current directory or a project marker is inaccessible.
pub fn try_find_project_root(map: &Path) -> Result<Option<PathBuf>, ProjectError> {
    let absolute = if map.is_absolute() {
        map.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| ProjectError::io(map, e))?
            .join(map)
    };
    for ancestor in absolute.ancestors().skip(1) {
        for marker in [
            "Makefile",
            "makefile",
            "main.asm",
            "layout.link",
            crate::config::NAME,
        ] {
            if is_file(&ancestor.join(marker))? {
                return Ok(Some(ancestor.into()));
            }
        }
    }
    Ok(None)
}

/// Determine the format from map metadata or the selected tileset.
/// For a result with attributes, missing or incorrect data must stop the load.
///
/// # Errors
/// Reports project search errors, insufficient evidence or conflicting metadata and assets.
pub fn detect_map_format(
    map: &Path,
    root: Option<&Path>,
    tileset: Option<&str>,
) -> Result<DetectedFormat, FormatDetectionError> {
    MapInspection::read(map, root)?.detect(tileset)
}

/// Map headers, dimensions and labeled tilesets from one search. Use this result to initialize
/// the Open dialog.
/// Read the project again when the user confirms the selection.
pub struct MapInspection {
    map: PathBuf,
    encoding: MapEncoding,
    extension_format: Option<ProjectFormat>,
    discovered: Discovery,
}

impl MapInspection {
    /// Read a map's context, with an optional explicit project directory.
    ///
    /// # Errors
    /// Returns an error for unsupported map names or unreadable project data.
    pub fn read(map: &Path, root: Option<&Path>) -> Result<Self, ProjectError> {
        Self::read_target(map, root, None)
    }

    /// Inspect the intended map when a connection or warp uses shared block data.
    ///
    /// # Errors
    /// Returns a discovery error if the project changed or the file association is invalid.
    pub fn read_target(
        map: &Path,
        root: Option<&Path>,
        target: Option<&crate::MapDestination>,
    ) -> Result<Self, ProjectError> {
        let extension = map
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let (encoding, extension_format) = match extension.as_str() {
            "ablk" => (MapEncoding::Binary, Some(ProjectFormat::PlusPlus)),
            "map" => (MapEncoding::Assembly, None),
            "blk" | "" => (MapEncoding::Binary, None),
            _ => {
                return Err(ProjectError::Format {
                    path: map.into(),
                    message: "maps require .blk, .ablk or .map input".into(),
                });
            }
        };
        Ok(Self {
            map: map.into(),
            encoding,
            extension_format,
            discovered: discover_context(map, root, target)?,
        })
    }

    /// Header and filename hints, including any unambiguous tileset match.
    pub fn metadata(&self) -> &MapMetadata {
        &self.discovered.metadata
    }

    /// Available names and display labels in selector order.
    pub fn tilesets(&self) -> &[TilesetChoice] {
        &self.discovered.choices
    }

    /// Examine the files for the selected tileset or the name from the project.
    ///
    /// # Errors
    /// Reports conflicting, missing or inaccessible data. The caller can show the available
    /// names from the initial search.
    pub fn detect(self, tileset: Option<&str>) -> Result<DetectedFormat, FormatDetectionError> {
        let Self {
            map,
            encoding,
            extension_format,
            discovered,
        } = self;
        let mut metadata = discovered.metadata;
        if let Some(name) = tileset {
            metadata.tileset = Some(name.to_owned());
        } else if let Some((master, plusplus)) = discovered.conflicting_tilesets {
            return Err(FormatDetectionError::ConflictingTilesets {
                path: map,
                master,
                plusplus,
            });
        }
        let mut evidence = Vec::new();
        if let Some(format) = extension_format {
            evidence.push(FormatEvidence {
                format,
                kind: FormatEvidenceKind::MapExtension,
                path: map.clone(),
            });
        }
        if let (Some(project), Some(root), Some(name)) = (
            discovered.project,
            metadata.root.as_deref(),
            metadata.tileset.as_deref(),
        ) {
            collect_asset_evidence(&project, root, name, &mut evidence)?;
        }
        Ok(DetectedFormat {
            format: consistent_format(&map, &evidence)?,
            encoding,
            metadata,
            evidence,
        })
    }
}

/// Determine the tileset format independently of the current map name. This operation makes no
/// file changes.
///
/// # Errors
/// Returns an error for missing, inconsistent or inaccessible asset data.
pub fn detect_tileset_format(
    root: &Path,
    tileset: &str,
) -> Result<ProjectFormat, FormatDetectionError> {
    let mut evidence = Vec::new();
    collect_asset_evidence(&ProjectRoot::new(root)?, root, tileset, &mut evidence)?;
    consistent_format(&root.join(tileset), &evidence)
}

fn consistent_format(
    path: &Path,
    evidence: &[FormatEvidence],
) -> Result<ProjectFormat, FormatDetectionError> {
    let format = evidence
        .first()
        .map(|e| e.format)
        .ok_or_else(|| FormatDetectionError::ContextRequired { path: path.into() })?;
    if evidence.iter().any(|e| e.format != format) {
        return Err(FormatDetectionError::ConflictingEvidence {
            path: path.into(),
            evidence: evidence.to_vec(),
        });
    }
    Ok(format)
}

fn collect_asset_evidence(
    project: &ProjectRoot,
    root: &Path,
    tileset: &str,
    evidence: &mut Vec<FormatEvidence>,
) -> Result<(), ProjectError> {
    let evidence_path = |kind: AssetKind| -> Result<_, ProjectError> {
        let Some(path) = kind.existing(project, tileset)? else {
            return Ok(None);
        };
        project.resolve(&path)?;
        Ok(Some(project.display_path(&path, Some(root))))
    };
    let attributes = evidence_path(AssetKind::Attributes)?;
    let blocks = evidence_path(AssetKind::ClassicBlocks)?;
    for (path, format, kind) in [
        (
            attributes.clone(),
            ProjectFormat::PlusPlus,
            FormatEvidenceKind::OccurrenceAttributes,
        ),
        (
            evidence_path(AssetKind::PaletteMap)?,
            ProjectFormat::Master,
            FormatEvidenceKind::PaletteMap,
        ),
    ] {
        if let Some(path) = path {
            evidence.push(FormatEvidence { format, kind, path });
        }
    }
    if let Some(path) = blocks {
        let legacy = path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("bst") || ext.eq_ignore_ascii_case("cel"));
        if legacy || attributes.is_none() {
            evidence.push(FormatEvidence {
                format: ProjectFormat::Master,
                kind: if legacy {
                    FormatEvidenceKind::LegacyBlockset
                } else {
                    FormatEvidenceKind::UnattributedBlocks
                },
                path,
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
