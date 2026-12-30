//! Map search, decoding, edit state and saves from `map.cpp` and `config.cpp`. LGPL-3.0-only.
//! `file_io` handles files. `discovery` reads the project metadata.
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
/// Optional map dimensions in blocks. The loader uses metadata for each missing dimension.
pub struct OpenOptions {
    /// Explicit width from 1 to 255 blocks.
    pub width: Option<u16>,
    /// Explicit height from 1 to 255 blocks.
    pub height: Option<u16>,
}

#[derive(Clone, Debug)]
/// Block IDs, project data and file state for one map.
///
/// The model owns edits and history. The document stores the path and source hash. An open
/// operation makes no file changes.
/// If you use a method that returns a report, tell the user about trailing data before you
/// accept the map.
///
/// ```no_run
/// use std::path::Path;
/// use polished_map_core::{Command, Point};
/// use polished_map_project::{MapDocument, OpenOptions, prepare_save_as};
/// let mut doc = MapDocument::open(Path::new("maps/Route1.10x9.blk"), &OpenOptions::default())?;
/// doc.map_mut().apply(&Command::Paint { points: vec![Point { x: 0, y: 0 }], block: 2 })?;
/// let target = prepare_save_as(Path::new("maps/Route1-copy.10x9.blk"))?;
/// // Ask before you replace an existing file.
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
    // Keep the selected path for display, including UNC names.
    project: Option<ProjectRoot>,
    rules: Rules,
    require_new_destination: bool,
}

/// Map data and count of trailing block IDs.
///
/// `trailing_blocks` counts decoded IDs beyond the chosen dimensions, including assembly
/// input.
/// The hash covers the complete source file. The report makes no file changes.
#[must_use]
#[derive(Debug)]
pub struct MapOpenReport {
    /// Map with the specified dimensions. Report any trailing bytes before you use the
    /// document.
    pub document: MapDocument,
    /// Decoded block IDs beyond the selected width × height.
    pub trailing_blocks: usize,
}

/// Examine a binary map destination without a write. If the path has no extension, add `.blk`.
///
/// # Errors
/// Rejects invalid paths, unsupported extensions and file access errors.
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

pub(crate) const MAX_MAP_BYTES: usize = 4 * 1024 * 1024;

/// The size check and the map loader must interpret links the same way.
/// Reject a link between a `.map` assembly file and binary data in either direction.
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
    /// Game map buffer size with three blocks of padding on each side.
    pub overworld_buffer_bytes: u32,
    /// True if the model has unsaved changes.
    pub modified: bool,
    /// SHA-256 of the source file at the last check. Excludes unsaved edits.
    pub content_hash: Option<String>,
    /// Reference to project metadata and the current asset selection.
    pub metadata: &'a MapMetadata,
}

impl AsRef<crate::MapDocument> for MapDocument {
    fn as_ref(&self) -> &crate::MapDocument {
        self
    }
}

impl MapDocument {
    /// Create an unsaved map with all block IDs set to zero. The function makes no file
    /// changes.
    ///
    /// # Errors
    /// Rejects an invalid project root or a dimension outside 1 to 255 blocks.
    pub fn new_map(root: &Path, width: u16, height: u16) -> Result<Self, ProjectError> {
        Self::new_with_rules(root, width, height, Rules::Master)
    }

    /// Make a copy for an attributed tileset. Keep the map bytes and history.
    /// Load and check the companion files before you use the copy.
    ///
    /// # Errors
    /// Rejects an invalid tileset name. The active document stays unchanged.
    pub fn with_attributed_tileset(
        &self,
        name: &str,
    ) -> Result<crate::attributed::MapDocument, ProjectError> {
        Ok(crate::attributed::MapDocument::from_inner(
            self.with_storage(Rules::PlusPlus, name)?,
        ))
    }

    /// Compatibility alias for [`Self::with_attributed_tileset`].
    ///
    /// # Errors
    /// Rejects an invalid tileset name.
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

    /// Change the selected tileset in memory. Keep the project headers unchanged.
    ///
    /// # Errors
    /// Rejects an invalid tileset name.
    pub fn select_tileset(&mut self, name: &str) -> Result<(), ProjectError> {
        crate::graphics::validate_tileset(self.path(), name)?;
        self.metadata.tileset = Some(name.into());
        Ok(())
    }

    /// True if you must specify the destination for a new map, assembly import or format
    /// change.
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

    /// Open a map with automatic project detection. The block count must equal the width times
    /// the height.
    ///
    /// # Errors
    /// Rejects file access errors, incorrect data, unknown or invalid dimensions and a
    /// different block count.
    pub fn open(path: &Path, options: &OpenOptions) -> Result<Self, ProjectError> {
        Self::open_in_project(path, options, None)
    }

    /// Open a map with an optional project root. The block count must equal the width times
    /// the height.
    ///
    /// Explicit dimensions take priority over metadata in the two project layouts.
    ///
    /// # Errors
    /// Rejects invalid paths, read errors, incorrect data, invalid dimensions and a different
    /// block count.
    pub fn open_in_project(
        path: &Path,
        options: &OpenOptions,
        root: Option<&Path>,
    ) -> Result<Self, ProjectError> {
        Ok(Self::read_in_project(path, options, root, false, Rules::Master)?.document)
    }

    /// Load the specified map dimensions and report blocks beyond the limit as in
    /// `Map::read_blocks` and `Map::read_asm_blocks`.
    /// Report data beyond the limit to the user before you accept the document.
    /// To reject a different block count, use [`Self::open`] or [`Self::open_in_project`].
    ///
    /// # Errors
    /// Rejects invalid paths, read or decode errors, missing or invalid dimensions and too few
    /// blocks.
    pub fn open_in_project_with_report(
        path: &Path,
        options: &OpenOptions,
        root: Option<&Path>,
    ) -> Result<MapOpenReport, ProjectError> {
        Self::read_in_project(path, options, root, true, Rules::Master)
    }

    pub(crate) fn read_in_project(
        path: &Path,
        options: &OpenOptions,
        root: Option<&Path>,
        allow_trailing: bool,
        rules: Rules,
    ) -> Result<MapOpenReport, ProjectError> {
        Self::read_target(path, options, root, allow_trailing, rules, None)
    }

    /// Open a selected destination. Preserve its label when maps share a block file.
    ///
    /// # Errors
    /// Rejects invalid files, dimensions and associations that changed after selection.
    pub fn open_target_with_report(
        path: &Path,
        options: &OpenOptions,
        root: Option<&Path>,
        target: Option<&crate::MapDestination>,
    ) -> Result<MapOpenReport, ProjectError> {
        Self::read_target(path, options, root, true, Rules::Master, target)
    }

    pub(crate) fn read_target(
        path: &Path,
        options: &OpenOptions,
        root: Option<&Path>,
        allow_trailing: bool,
        rules: Rules,
        target: Option<&crate::MapDestination>,
    ) -> Result<MapOpenReport, ProjectError> {
        let resolved = resolve_source(path)?;
        Self::validate_source(path, &resolved, rules)?;
        let bytes = read_resolved(&resolved, MAX_MAP_BYTES)?;
        let discovery = discover_context(&resolved, root, target)?;
        Self::decode_input(
            resolved,
            bytes,
            options,
            allow_trailing,
            rules,
            discovery.project,
            discovery.metadata,
        )
    }

    pub(crate) fn validate_source(
        path: &Path,
        resolved: &Path,
        rules: Rules,
    ) -> Result<(), ProjectError> {
        if !is_assembly(path) {
            rules.validate_binary_path(path)?;
            rules.validate_binary_path(resolved)?;
        }
        Ok(())
    }

    pub(crate) fn decode_input(
        path: PathBuf,
        bytes: Vec<u8>,
        options: &OpenOptions,
        allow_trailing: bool,
        rules: Rules,
        project: Option<ProjectRoot>,
        metadata: MapMetadata,
    ) -> Result<MapOpenReport, ProjectError> {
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
            project,
            rules,
            require_new_destination: false,
        };
        Ok(MapOpenReport {
            document,
            trailing_blocks,
        })
    }
    /// Source path or the proposed path for a new map without a file.
    pub fn path(&self) -> &Path {
        &self.path
    }
    /// Physical project directory from the last open or save. Use this directory for asset
    /// searches.
    /// Metadata keeps the original path for display.
    ///
    /// # Errors
    /// Returns an error if the map has no project or the directory is inaccessible without a
    /// new link.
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
    /// True if the document has a source hash. This call does not check the file again.
    pub fn has_backing_file(&self) -> bool {
        self.hash.is_some()
    }
    /// Read the block grid and its edit history.
    pub fn map(&self) -> &Map {
        &self.map
    }
    /// Project and map options from the last search and user selection. This call does not
    /// read files.
    pub fn metadata(&self) -> &MapMetadata {
        &self.metadata
    }
    /// Edit the map in memory with commands and resize operations.
    pub fn map_mut(&mut self) -> &mut Map {
        &mut self.map
    }
    /// Get the map status and a reference to its metadata for serialization.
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
    /// SHA-256 of the source file at the last check, or `None` for a map without a file.
    pub fn content_hash(&self) -> Option<String> {
        self.hash.map(hex_hash)
    }

    /// Save to a checked destination. If a file already exists, ask before replacement.
    /// The document takes the new path only after a successful write.
    ///
    /// # Errors
    /// Rejects unsupported extensions, a changed destination, project search errors and file
    /// access errors.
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
        // Keep the selected tileset and map attributes. Update the project root if the
        // destination has one.
        if let Some(project) = project {
            self.metadata.root = Some(project.path().to_owned());
            self.project = Some(project);
        }
        self.map.mark_saved();
        Ok(())
    }

    /// Before a save, validate the source. This also applies to a map without edits. Write
    /// only the map file.
    ///
    /// # Errors
    /// Returns an error if Save As is necessary, the source changed or file access fails.
    pub fn save(&mut self) -> Result<(), ProjectError> {
        if self.require_new_destination {
            return Err(ProjectError::DestinationRequired);
        }
        let expected = self.hash.ok_or(ProjectError::DestinationRequired)?;
        // Assembly is an input format. To protect the source, use a different binary
        // destination.
        if is_assembly(&self.path) {
            return Err(ProjectError::Format {
                path: self.path.clone(),
                message: format!(
                    "ASM map import requires a .{} Save As destination",
                    self.rules.default_extension()
                ),
            });
        }
        let current = read_resolved(&self.path, MAX_MAP_BYTES)?;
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
