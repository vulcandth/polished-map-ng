//! Automatic project context for the unified editor.
//!
//! Asset evidence follows both pinned config.cpp implementations (see
//! upstream.lock.toml). Root markers locate a project, not its format: both
//! project families can contain Makefile and main.asm. A .blk is also shared.
//! Detection never writes or falls back to another parser after a load error.
#![deny(missing_docs)]

use std::path::{Path, PathBuf};

use serde::Serialize;
use thiserror::Error;

use crate::{
    MapMetadata, ProjectError,
    asset_paths::{AssetKind, is_file},
    discovery::discover_unified_context,
};

/// The on-disk attribute model, independent of application identity/preferences.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectFormat {
    /// Classic per-tile palettes; the historical name is retained in the public API/JSON.
    Master,
    /// Per-occurrence attributes with two tile banks; public API/JSON retain the old name.
    PlusPlus,
}

/// Where the project stores palette, flip and priority information.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AttributeStorage {
    /// Palette and priority are associated with a raw tile through a palette map.
    TilePaletteMap,
    /// Each tile occurrence stores palette, bank, flips and priority in a companion row.
    BlockOccurrences,
}

/// Map byte decoding is independent of tileset attribute storage. In particular,
/// master's ASM import is useful in the unified application with either model.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MapEncoding {
    /// One raw block ID per byte.
    Binary,
    /// Block IDs decoded from supported assembly data directives.
    Assembly,
}

impl ProjectFormat {
    /// Attribute ownership implied by this format, independent of map encoding.
    pub fn attribute_storage(self) -> AttributeStorage {
        match self {
            Self::Master => AttributeStorage::TilePaletteMap,
            Self::PlusPlus => AttributeStorage::BlockOccurrences,
        }
    }

    /// Physical tile capacity; editing limits/settings can be narrower.
    pub fn tile_capacity(self) -> usize {
        match self {
            Self::Master => 256,
            Self::PlusPlus => 512,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
/// Reason a file contributes evidence for a storage model.
pub enum FormatEvidenceKind {
    /// A format-specific map suffix, such as `.ablk`.
    MapExtension,
    /// A discovered tile-palette map.
    PaletteMap,
    /// A discovered block-attribute companion file.
    OccurrenceAttributes,
    /// A classic `.bst` or assembly `.CEL` blockset.
    LegacyBlockset,
    /// Binary block definitions without an occurrence-attribute companion are
    /// also valid master monochrome data; a palette map is not required.
    UnattributedBlocks,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
/// One discovered fact used to select a loader or explain a conflict.
pub struct FormatEvidence {
    /// Storage model indicated by this fact.
    pub format: ProjectFormat,
    /// Why the file indicates that storage model.
    pub kind: FormatEvidenceKind,
    /// File that supplied the evidence.
    pub path: PathBuf,
}

/// Detection is context, not validation of the assets' contents. The chosen
/// loader must still validate all data, and must not retry another format.
#[derive(Debug)]
pub struct DetectedFormat {
    format: ProjectFormat,
    encoding: MapEncoding,
    metadata: MapMetadata,
    evidence: Vec<FormatEvidence>,
}

impl DetectedFormat {
    /// Selected storage model; its contents have not yet been decoded.
    pub fn format(&self) -> ProjectFormat {
        self.format
    }
    /// How the selected map bytes must be decoded.
    pub fn encoding(&self) -> MapEncoding {
        self.encoding
    }
    /// Resolved root, dimensions and selected asset context.
    pub fn metadata(&self) -> &MapMetadata {
        &self.metadata
    }
    /// Facts considered during detection, retained for diagnostics.
    pub fn evidence(&self) -> &[FormatEvidence] {
        &self.evidence
    }
}

#[derive(Debug, Error)]
/// Missing, contradictory or unreadable context; no fallback interpretation is applied.
pub enum FormatDetectionError {
    #[error(transparent)]
    /// Discovery or file inspection failed.
    Project(#[from] ProjectError),
    #[error("{path}: choose a project folder and tileset to identify this map's attribute storage")]
    /// No decisive asset evidence; the caller must supply project/tileset context.
    ContextRequired {
        /// Map or tileset whose context is insufficient.
        path: PathBuf,
    },
    #[error(
        "{path}: metadata identifies different tilesets ({master} and {plusplus}); choose the intended tileset"
    )]
    /// Supported metadata dialects disagree about the selected tileset.
    ConflictingTilesets {
        /// Map whose metadata disagrees.
        path: PathBuf,
        /// Tileset selected by the classic metadata rules.
        master: String,
        /// Tileset selected by the extended metadata rules.
        plusplus: String,
    },
    #[error(
        "{path}: conflicting master and plusplus asset evidence; check the project folder and selected tileset"
    )]
    /// The selected files indicate incompatible storage models.
    ConflictingEvidence {
        /// Map or tileset under inspection.
        path: PathBuf,
        /// Conflicting facts; retained so callers can explain the ambiguity.
        evidence: Vec<FormatEvidence>,
    },
}

/// Nearest ancestor containing any supported root marker. An explicit root in
/// `detect_map_format` bypasses this search. IO failures are never treated as
/// evidence that an ancestor or asset does not exist.
pub fn find_unified_project_root(map: &Path) -> Result<Option<PathBuf>, ProjectError> {
    let absolute = if map.is_absolute() {
        map.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| ProjectError::io(map, e))?
            .join(map)
    };
    for ancestor in absolute.ancestors().skip(1) {
        for marker in ["Makefile", "makefile", "main.asm", "layout.link"] {
            if is_file(&ancestor.join(marker))? {
                return Ok(Some(ancestor.into()));
            }
        }
    }
    Ok(None)
}

/// Inventory both graphics layouts without choosing storage from the first item.
pub fn unified_tileset_choices(root: &Path) -> Result<Vec<crate::TilesetChoice>, ProjectError> {
    Ok(crate::discovery::unified_tileset_options(root, None)?
        .choices()
        .to_vec())
}

/// Determine the storage model using the map's actual metadata or an explicitly
/// selected *tileset*, never a global mode or the first directory-list entry.
/// Missing/broken attributes do not trigger a fallback after choosing plusplus.
pub fn detect_map_format(
    map: &Path,
    root: Option<&Path>,
    tileset: Option<&str>,
) -> Result<DetectedFormat, FormatDetectionError> {
    let extension = map
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let extension_format = match extension.as_str() {
        "ablk" => Some(ProjectFormat::PlusPlus),
        "map" | "blk" | "" => None,
        _ => {
            return Err(ProjectError::Format {
                path: map.into(),
                message: "maps require .blk, .ablk or .map input".into(),
            }
            .into());
        }
    };
    let root = match root {
        Some(root) => Some(root.to_path_buf()),
        None => find_unified_project_root(map)?,
    };
    let discovered = discover_unified_context(map, root.as_deref())?;
    let mut metadata = discovered.metadata;
    let selected = if let Some(name) = tileset {
        Some(name.to_owned())
    } else if let Some((master, plusplus)) = discovered.conflicting_tilesets {
        return Err(FormatDetectionError::ConflictingTilesets {
            path: map.into(),
            master,
            plusplus,
        });
    } else {
        metadata.tileset.clone()
    };
    let mut evidence = Vec::new();
    if let Some(format) = extension_format {
        evidence.push(FormatEvidence {
            format,
            kind: FormatEvidenceKind::MapExtension,
            path: map.into(),
        });
    }
    if let (Some(root), Some(tileset)) = (root.as_deref(), selected.as_deref()) {
        collect_asset_evidence(root, tileset, &mut evidence)?;
    }
    let format = consistent_format(map, &evidence)?;
    if selected.is_some() {
        metadata.tileset = selected;
    }
    Ok(DetectedFormat {
        format,
        encoding: if extension == "map" {
            MapEncoding::Assembly
        } else {
            MapEncoding::Binary
        },
        metadata,
        evidence,
    })
}

/// Resolve a tileset independently of the currently open map's filename.
/// Used when changing assets; no companion file is converted or written.
pub fn detect_tileset_format(
    root: &Path,
    tileset: &str,
) -> Result<ProjectFormat, FormatDetectionError> {
    let mut evidence = Vec::new();
    collect_asset_evidence(root, tileset, &mut evidence)?;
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
    root: &Path,
    tileset: &str,
    evidence: &mut Vec<FormatEvidence>,
) -> Result<(), ProjectError> {
    let attributes = AssetKind::Attributes.existing(root, tileset)?;
    let blocks = AssetKind::ClassicBlocks.existing(root, tileset)?;
    for (path, format, kind) in [
        (
            attributes.clone(),
            ProjectFormat::PlusPlus,
            FormatEvidenceKind::OccurrenceAttributes,
        ),
        (
            AssetKind::PaletteMap.existing(root, tileset)?,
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
