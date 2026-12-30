//! Attributed maps from `config.cpp`, `option-dialogs.cpp` and `Map::{read,write}_blocks` in
//! Polished Map++.
//! The two formats share project search, map edits and file checks. Each format has its own
//! output extensions. LGPL-3.0-only.
use crate::{MapMetadata, MapSizeOptions, OpenOptions, ProjectError, SaveTarget, discovery::Rules};
use polished_map_core::Map;
use std::path::Path;

/// Shared project search for callers of the attributed API.
pub use crate::discovery::{
    discover_map, find_project_root, list_tilesets, tileset_choices, tileset_options,
};

/// Examine a binary map destination. If the path has no extension, add `.ablk`.
///
/// # Errors
/// Rejects extensions other than `.ablk` and `.blk`, invalid paths and file access errors.
pub fn prepare_save_as(path: &Path) -> Result<SaveTarget, ProjectError> {
    Rules::PlusPlus.prepare_map_target(path)
}

/// Suggest dimension pairs for an `.ablk` or `.blk` file.
///
/// # Errors
/// Rejects other extensions, invalid preferred dimensions, or bounded-read failures.
pub fn inspect_map_sizes(
    path: &Path,
    preferred: Option<(u16, u16)>,
) -> Result<MapSizeOptions, ProjectError> {
    Rules::PlusPlus.validate_binary_path(path)?;
    crate::inspect_map_sizes(path, preferred)
}

#[derive(Clone, Debug)]
/// Map document for blocks with separate tile attributes.
///
/// [`crate::MapDocument`] handles edits and saves. This type checks the attributed paths.
/// It does not convert associated files.
pub struct MapDocument {
    pub(super) inner: crate::MapDocument,
}

#[must_use]
#[derive(Debug)]
/// Map data and the number of trailing bytes that the caller must report.
pub struct MapOpenReport {
    /// Map with the specified dimensions. Report any trailing bytes before you use the
    /// document.
    pub document: MapDocument,
    /// Decoded block IDs beyond the selected width × height.
    pub trailing_blocks: usize,
}

impl AsRef<crate::MapDocument> for MapDocument {
    fn as_ref(&self) -> &crate::MapDocument {
        &self.inner
    }
}

impl MapDocument {
    pub(crate) fn from_inner(inner: crate::MapDocument) -> Self {
        Self { inner }
    }
    /// Make a copy for a classic tileset. Keep the map bytes and history.
    /// Specify the destination of the copy. This operation does not convert assets.
    ///
    /// # Errors
    /// Rejects an invalid tileset name.
    pub fn with_classic_tileset(&self, name: &str) -> Result<crate::MapDocument, ProjectError> {
        self.inner.with_storage(Rules::Master, name)
    }
    /// Change the selected tileset in memory. Keep the project headers unchanged.
    ///
    /// # Errors
    /// Rejects an invalid asset name.
    pub fn select_tileset(&mut self, name: &str) -> Result<(), ProjectError> {
        self.inner.select_tileset(name)
    }
    /// True if you must specify the destination for a new map, assembly import or format
    /// change.
    pub fn needs_save_as(&self) -> bool {
        self.inner.needs_save_as()
    }

    /// Create an unsaved map with the attributed project rules.
    ///
    /// # Errors
    /// Rejects an invalid project root or a dimension outside 1 to 255 blocks.
    pub fn new_map(root: &Path, width: u16, height: u16) -> Result<Self, ProjectError> {
        Ok(Self {
            inner: crate::MapDocument::new_with_rules(root, width, height, Rules::PlusPlus)?,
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
    /// Explicit dimensions take priority over metadata. Use [`Self::import_asm_with_report`]
    /// for assembly source.
    ///
    /// # Errors
    /// Rejects invalid paths, read errors, incorrect data, invalid dimensions and a different
    /// block count.
    pub fn open_in_project(
        path: &Path,
        options: &OpenOptions,
        root: Option<&Path>,
    ) -> Result<Self, ProjectError> {
        Rules::PlusPlus.validate_binary_path(path)?;
        Ok(Self {
            inner: crate::MapDocument::read_in_project(
                path,
                options,
                root,
                false,
                Rules::PlusPlus,
            )?
            .document,
        })
    }
    /// Open a binary map or import a read-only `.map` file. Report trailing bytes before you
    /// use the map.
    ///
    /// # Errors
    /// Rejects invalid paths, unreadable data, invalid dimensions and too few blocks.
    pub fn open_in_project_with_report(
        path: &Path,
        options: &OpenOptions,
        root: Option<&Path>,
    ) -> Result<MapOpenReport, ProjectError> {
        Self::open_target_with_report(path, options, root, None)
    }
    /// Open the selected destination with its script label and shared block data.
    ///
    /// # Errors
    /// Rejects invalid files, dimensions and associations that changed after selection.
    pub fn open_target_with_report(
        path: &Path,
        options: &OpenOptions,
        root: Option<&Path>,
        target: Option<&crate::MapDestination>,
    ) -> Result<MapOpenReport, ProjectError> {
        let report =
            crate::MapDocument::read_target(path, options, root, true, Rules::PlusPlus, target)?;
        Ok(MapOpenReport {
            document: Self {
                inner: report.document,
            },
            trailing_blocks: report.trailing_blocks,
        })
    }
    /// Import a `.map` assembly file within the input size limit. Use Save As to select a
    /// binary destination.
    ///
    /// # Errors
    /// Rejects other extensions, read errors, invalid data and invalid dimensions.
    pub fn import_asm_with_report(
        path: &Path,
        options: &OpenOptions,
        root: Option<&Path>,
    ) -> Result<MapOpenReport, ProjectError> {
        if !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("map"))
        {
            return Err(ProjectError::Format {
                path: path.into(),
                message: "ASM map imports require a .map file".into(),
            });
        }
        Self::open_in_project_with_report(path, options, root)
    }
    /// Source path or the proposed path for a new map without a file.
    pub fn path(&self) -> &Path {
        self.inner.path()
    }
    /// True if the document has a source hash.
    pub fn has_backing_file(&self) -> bool {
        self.inner.has_backing_file()
    }
    /// Read the block grid and its edit history.
    pub fn map(&self) -> &Map {
        self.inner.map()
    }
    /// Edit the map in memory with commands and resize operations.
    pub fn map_mut(&mut self) -> &mut Map {
        self.inner.map_mut()
    }
    /// Project and map options from the last search and user selection. This call does not
    /// read files.
    pub fn metadata(&self) -> &MapMetadata {
        self.inner.metadata()
    }
    /// Get the map status and a reference to its metadata for serialization.
    pub fn summary(&self) -> crate::MapSummary<'_> {
        self.inner.summary()
    }
    /// SHA-256 of the source file at the last check, or `None` for a map without a file.
    pub fn content_hash(&self) -> Option<String> {
        self.inner.content_hash()
    }
    /// Save changes through the common map writer.
    ///
    /// # Errors
    /// Returns an error if Save As is necessary, the source changed or file access fails.
    /// Keeps unsaved changes on failure.
    pub fn save(&mut self) -> Result<(), ProjectError> {
        self.inner.save()
    }
    /// Write binary blocks to the destination from [`prepare_save_as`]. Adopt its project
    /// context after a successful write.
    ///
    /// # Errors
    /// Rejects unsupported extensions, changes to the destination, project search errors and
    /// file access errors.
    pub fn save_as(&mut self, target: &SaveTarget) -> Result<(), ProjectError> {
        self.inner.save_as(target)
    }
}
