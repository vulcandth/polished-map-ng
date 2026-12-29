//! Map discovery, decoding, edit-state ownership and save lifecycle.
//! Adapted from pinned map.cpp/config.cpp; LGPL-3.0-only.
//! Shared filesystem services live in `file_io`; source dialect rules in `discovery`.
use crate::{
    MapMetadata, ProjectError, SaveTarget,
    asset_paths::ProjectRoot,
    codecs::parse_asm,
    discovery::{Rules, discover_context},
    file_io::{hex_hash, persist_bytes, prepare_target, read_resolved},
};
use polished_map_core::Map;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Default)]
/// Optional dimensions in map blocks; missing axes are resolved from metadata.
pub struct OpenOptions {
    /// Explicit width, validated in 1..=255 blocks.
    pub width: Option<u16>,
    /// Explicit height, validated in 1..=255 blocks.
    pub height: Option<u16>,
}

#[derive(Clone, Debug)]
/// A byte map with discovery context and guarded persistence.
///
/// The model owns edits/history; this document owns its path and observed
/// source hash. Opening never writes. Use the report-based open methods only
/// when the caller can surface ignored trailing data before adopting the map.
///
/// ```no_run
/// use std::path::Path;
/// use polished_map_core::{Command, Point};
/// use polished_map_project::{MapDocument, OpenOptions, prepare_save_as};
/// let mut doc = MapDocument::open(Path::new("maps/Route1.10x9.blk"), &OpenOptions::default())?;
/// doc.map_mut().apply(&Command::Paint { points: vec![Point { x: 0, y: 0 }], block: 2 })?;
/// let target = prepare_save_as(Path::new("maps/Route1-copy.10x9.blk"))?;
/// // Existing destinations require the caller's overwrite decision.
/// if !target.exists() {
///     doc.save_as(&target)?;
/// }
/// # Ok::<(), polished_map_project::ProjectError>(())
/// ```
pub struct MapDocument {
    path: PathBuf,
    hash: Option<[u8; 32]>,
    map: Map,
    metadata: MapMetadata,
    // Metadata retains the selected spelling for display, including UNC paths.
    project: Option<ProjectRoot>,
    rules: Rules,
    require_new_destination: bool,
}

/// Result of the original editor's prefix-loading behavior. No bytes are written.
/// `trailing_blocks` counts decoded map IDs beyond the chosen dimensions, even
/// for ASM input. The document's conflict hash covers the entire source file.
#[must_use]
#[derive(Debug)]
pub struct MapOpenReport {
    /// Loaded dimension-sized prefix; do not adopt until the report is surfaced.
    pub document: MapDocument,
    /// Decoded block IDs beyond the selected width × height.
    pub trailing_blocks: usize,
}

/// Prepare a binary-map destination; no filesystem writes occur here.
/// An omitted extension gets `.blk`, as in upstream Save As.
pub fn prepare_save_as(path: &Path) -> Result<SaveTarget, ProjectError> {
    Rules::Master.prepare_map_target(path)
}

impl Rules {
    pub(crate) fn validate_binary_path(self, path: &Path) -> Result<(), ProjectError> {
        if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|extension| self.binary_extension(extension))
        {
            return Ok(());
        }
        Err(ProjectError::Format {
            path: path.into(),
            message: format!(
                "binary maps require .{} files",
                self.binary_extensions().join(" or .")
            ),
        })
    }

    pub(crate) fn prepare_map_target(self, path: &Path) -> Result<SaveTarget, ProjectError> {
        let path = if path.extension().is_none() {
            path.with_extension(self.default_extension())
        } else {
            path.into()
        };
        self.validate_binary_path(&path)?;
        prepare_target(&path)
    }
}

fn is_assembly(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("map"))
}

/// The size inspector and document loader must interpret symlinks the same
/// way. A .map link to binary data (or the reverse) is not a conversion.
pub(crate) fn resolve_source(path: &Path) -> Result<PathBuf, ProjectError> {
    let resolved = fs::canonicalize(path).map_err(|e| ProjectError::io(path, e))?;
    validate_encoding(path, &resolved)?;
    Ok(resolved)
}

fn validate_encoding(path: &Path, resolved: &Path) -> Result<(), ProjectError> {
    if is_assembly(path) != is_assembly(resolved) {
        return Err(ProjectError::Format {
            path: path.into(),
            message: "the map link and its target disagree on assembly or binary encoding".into(),
        });
    }
    Ok(())
}

pub(crate) fn decode_map_blocks(path: &Path, bytes: Vec<u8>) -> Result<Vec<u8>, ProjectError> {
    if !is_assembly(path) {
        return Ok(bytes);
    }
    let text = std::str::from_utf8(&bytes).map_err(|e| ProjectError::Format {
        path: path.into(),
        message: e.to_string(),
    })?;
    parse_asm(text).map_err(|e| ProjectError::codec(path, e))
}

#[derive(Debug, Serialize)]
/// Read-only map status for headless inspection and JSON output.
pub struct MapSummary<'a> {
    /// Backing file path, or `None` before a first save.
    pub path: Option<&'a Path>,
    /// Width in 32-pixel map blocks.
    pub width: u8,
    /// Height in 32-pixel map blocks.
    pub height: u8,
    /// Number of block IDs, equal to width × height.
    pub block_count: usize,
    /// Game map buffer size including its six-block padding on both axes.
    pub overworld_buffer_bytes: u32,
    /// Whether the model has unsaved changes.
    pub modified: bool,
    /// Last observed file SHA-256; this is not a hash of current in-memory edits.
    pub content_hash: Option<String>,
    /// Borrowed discovery and selected asset context.
    pub metadata: &'a MapMetadata,
}

impl AsRef<crate::MapDocument> for MapDocument {
    fn as_ref(&self) -> &crate::MapDocument {
        self
    }
}

impl MapDocument {
    /// Create an unsaved zero-filled map. This never creates or overwrites a file.
    pub fn new_map(root: &Path, width: u16, height: u16) -> Result<Self, ProjectError> {
        Self::new_with_rules(root, width, height, Rules::Master)
    }

    /// Compatibility alias for [`Self::new_map`].
    ///
    /// # Errors
    /// Invalid roots or dimensions outside 1..=255 blocks are rejected.
    pub fn new_unified_map(root: &Path, width: u16, height: u16) -> Result<Self, ProjectError> {
        Self::new_map(root, width, height)
    }

    /// Preserve byte-map history while changing the selected asset model.
    /// Companion assets must be loaded/validated before the caller adopts this candidate.
    ///
    /// # Errors
    /// Rejects invalid tileset names without changing the active document.
    pub fn with_attributed_tileset(
        &self,
        name: &str,
    ) -> Result<crate::attributed::MapDocument, ProjectError> {
        Ok(crate::attributed::MapDocument::from_inner(
            self.with_storage(Rules::PlusPlus, name)?,
        ))
    }

    /// Compatibility alias for [`Self::with_attributed_tileset`].
    pub fn with_plusplus_tileset(
        &self,
        name: &str,
    ) -> Result<crate::attributed::MapDocument, ProjectError> {
        self.with_attributed_tileset(name)
    }

    pub(crate) fn with_storage(&self, rules: Rules, name: &str) -> Result<Self, ProjectError> {
        let mut document = self.clone();
        document.require_new_destination |= self.rules != rules && self.has_backing_file();
        document.rules = rules;
        document.select_tileset(name)?;
        Ok(document)
    }

    /// Update in-memory selected context only; never rewrite map headers.
    pub fn select_tileset(&mut self, name: &str) -> Result<(), ProjectError> {
        crate::graphics::validate_tileset(self.path(), name)?;
        self.metadata.tileset = Some(name.into());
        Ok(())
    }

    /// Whether an unsaved map, imported ASM, or storage change needs a destination.
    pub fn needs_save_as(&self) -> bool {
        self.require_new_destination || !self.has_backing_file() || is_assembly(&self.path)
    }

    pub(crate) fn new_with_rules(
        root: &Path,
        width: u16,
        height: u16,
        rules: Rules,
    ) -> Result<Self, ProjectError> {
        let map = Map::blank(width, height)?;
        let project = ProjectRoot::new(root)?;
        let root = project.path().to_owned();
        Ok(Self {
            path: root.join(format!("NewMap.{}", rules.default_extension())),
            rules,
            require_new_destination: false,
            hash: None,
            map,
            project: Some(project),
            metadata: MapMetadata {
                root: Some(root),
                ..Default::default()
            },
        })
    }

    /// Open an exact-length map with automatically discovered project context.
    ///
    /// # Errors
    /// I/O, decoding, unknown/invalid dimensions, and a decoded block count
    /// that differs from width × height cause failure.
    pub fn open(path: &Path, options: &OpenOptions) -> Result<Self, ProjectError> {
        Self::open_in_project(path, options, None)
    }

    /// Open an exact-length map with an optional explicit project root.
    ///
    /// Explicit dimensions override metadata in either supported project layout.
    ///
    /// # Errors
    /// Invalid paths, reads, decoded bytes, dimensions, or length are rejected.
    pub fn open_in_project(
        path: &Path,
        options: &OpenOptions,
        root: Option<&Path>,
    ) -> Result<Self, ProjectError> {
        Ok(Self::read_in_project(path, options, root, false, Rules::Master)?.document)
    }

    /// Load the dimension-sized prefix and report extra decoded blocks, matching
    /// master Map::read_blocks/read_asm_blocks. Callers must surface the report
    /// before publishing the document. Short input and invalid dimensions fail.
    /// Use `open`/`open_in_project` when an exact-length input is required.
    pub fn open_in_project_with_report(
        path: &Path,
        options: &OpenOptions,
        root: Option<&Path>,
    ) -> Result<MapOpenReport, ProjectError> {
        Self::read_in_project(path, options, root, true, Rules::Master)
    }

    /// Compatibility alias for [`Self::open_in_project_with_report`].
    pub fn open_unified_in_project_with_report(
        path: &Path,
        options: &OpenOptions,
        root: Option<&Path>,
    ) -> Result<MapOpenReport, ProjectError> {
        Self::open_in_project_with_report(path, options, root)
    }

    pub(crate) fn read_in_project(
        path: &Path,
        options: &OpenOptions,
        root: Option<&Path>,
        allow_trailing: bool,
        rules: Rules,
    ) -> Result<MapOpenReport, ProjectError> {
        let resolved = resolve_source(path)?;
        if !is_assembly(path) {
            rules.validate_binary_path(path)?;
            rules.validate_binary_path(&resolved)?;
        }
        let path = resolved;
        let bytes = read_resolved(&path, 4 * 1024 * 1024)?;
        let discovery = discover_context(&path, root)?;
        let metadata = discovery.metadata;
        let dimensions = metadata.dimensions;
        let width = options
            .width
            .or(dimensions.map(|d| d.0))
            .ok_or(ProjectError::DimensionsRequired)?;
        let height = options
            .height
            .or(dimensions.map(|d| d.1))
            .ok_or(ProjectError::DimensionsRequired)?;
        let hash = Sha256::digest(&bytes).into();
        let mut blocks = decode_map_blocks(&path, bytes)?;
        let mut trailing_blocks = 0;
        if allow_trailing && (1..=255).contains(&width) && (1..=255).contains(&height) {
            let expected = usize::from(width) * usize::from(height);
            trailing_blocks = blocks.len().saturating_sub(expected);
            blocks.truncate(expected);
        }
        let document = Self {
            hash: Some(hash),
            map: Map::from_bytes(width, height, blocks)?,
            path,
            metadata,
            project: discovery.project,
            rules,
            require_new_destination: false,
        };
        Ok(MapOpenReport {
            document,
            trailing_blocks,
        })
    }
    /// Backing path, or a suggested NewMap.blk path if `has_backing_file` is false.
    pub fn path(&self) -> &Path {
        &self.path
    }
    /// Physical project directory chosen when this map was opened or saved.
    /// Use this for asset lookups. Metadata keeps the original path for display.
    ///
    /// # Errors
    /// Returns an error for a standalone map or if the directory is no longer
    /// reachable at the resolved location without following a new link.
    pub fn project_root(&self) -> Result<&Path, ProjectError> {
        Ok(self.project()?.path())
    }

    pub(crate) fn project(&self) -> Result<&ProjectRoot, ProjectError> {
        let project = self.project.as_ref().ok_or_else(|| ProjectError::Format {
            path: self.path.clone(),
            message: "project root is required for graphics".into(),
        })?;
        project.verify()?;
        Ok(project)
    }

    pub(crate) fn rules(&self) -> Rules {
        self.rules
    }
    /// Whether a source hash was observed; this does not recheck file existence.
    pub fn has_backing_file(&self) -> bool {
        self.hash.is_some()
    }
    /// Read the validated block grid and edit/history state.
    pub fn map(&self) -> &Map {
        &self.map
    }
    /// Discovered and selected context; it is not a live filesystem query.
    pub fn metadata(&self) -> &MapMetadata {
        &self.metadata
    }
    /// Edit the in-memory map through its validated command and resize APIs.
    pub fn map_mut(&mut self) -> &mut Map {
        &mut self.map
    }
    /// Borrow document metadata and collect the serializable map status.
    pub fn summary(&self) -> MapSummary<'_> {
        MapSummary {
            path: self.has_backing_file().then_some(&self.path),
            width: self.map.width(),
            height: self.map.height(),
            block_count: self.map.blocks().len(),
            overworld_buffer_bytes: self.map.overworld_buffer_bytes(),
            modified: self.map.is_modified(),
            content_hash: self.content_hash(),
            metadata: &self.metadata,
        }
    }
    /// SHA-256 of the last observed backing file, or `None` for an unsaved map.
    pub fn content_hash(&self) -> Option<String> {
        self.hash.map(hex_hash)
    }

    /// Save to a reviewed target, updating this document only after replacement succeeds.
    /// Existing targets require the caller's overwrite decision after preparation.
    pub fn save_as(&mut self, target: &SaveTarget) -> Result<(), ProjectError> {
        self.rules.validate_binary_path(&target.path)?;
        let project = crate::try_find_project_root(&target.path)?
            .as_deref()
            .map(ProjectRoot::new)
            .transpose()?;
        persist_bytes(&target.path, target.hash, self.map.blocks())?;
        self.path.clone_from(&target.path);
        self.hash = Some(Sha256::digest(self.map.blocks()).into());
        self.require_new_destination = false;
        // Keep loaded map attributes/tileset; moving to another project changes the root.
        if let Some(project) = project {
            self.metadata.root = Some(project.path().to_owned());
            self.project = Some(project);
        }
        self.map.mark_saved();
        Ok(())
    }

    /// Replace one file after a content conflict check. This is not a multi-file transaction.
    pub fn save(&mut self) -> Result<(), ProjectError> {
        if self.require_new_destination {
            return Err(ProjectError::DestinationRequired);
        }
        let expected = self.hash.ok_or(ProjectError::DestinationRequired)?;
        // ASM import is allowed, but silently writing binary over its source is unsafe.
        if is_assembly(&self.path) {
            return Err(ProjectError::Format {
                path: self.path.clone(),
                message: format!(
                    "ASM map import requires a .{} Save As destination",
                    self.rules.default_extension()
                ),
            });
        }
        let current = read_resolved(&self.path, 4 * 1024 * 1024)?;
        let hash: [u8; 32] = Sha256::digest(&current).into();
        if hash != expected {
            return Err(ProjectError::Conflict(self.path.clone()));
        }
        if !self.map.is_modified() {
            return Ok(());
        }
        persist_bytes(&self.path, Some(expected), self.map.blocks())?;
        self.hash = Some(Sha256::digest(self.map.blocks()).into());
        self.map.mark_saved();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_and_resolved_map_must_agree_about_encoding() {
        for (source, resolved, valid) in [
            ("Alias.map", "Original.MAP", true),
            ("Alias.ablk", "Original.blk", true),
            ("Alias.map", "Original.blk", false),
            ("Alias.ablk", "Original.map", false),
        ] {
            assert_eq!(
                validate_encoding(Path::new(source), Path::new(resolved)).is_ok(),
                valid
            );
        }
    }
}
