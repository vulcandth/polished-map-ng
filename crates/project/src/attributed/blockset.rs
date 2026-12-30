//! Block offsets, tile attributes and collision files from `metatileset.cpp` in Polished
//! Map++. LGPL-3.0-only.
use crate::{
    ProjectError, SaveTarget,
    asset_paths::{AssetKind, ProjectRoot, read_source},
    collisions::{CollisionDocument, validate_destination},
    file_io::{optional_hash, prepare_target},
    transaction::{Change, persist_pair},
};
use polished_map_core::attributed::AttributeBlockset;
use sha2::{Digest, Sha256};
use std::path::Path;

#[derive(Debug)]
/// Tile offsets, attributes and optional collisions that the editor saves together.
pub struct BlocksetDocument {
    offsets: SaveTarget,
    attributes: SaveTarget,
    collisions: Option<CollisionDocument>,
    blockset: AttributeBlockset,
}

/// Examine a destination for offsets or attributes. If the path has no extension, add `.bin`.
///
/// # Errors
/// Rejects other extensions, invalid paths and file access errors.
pub fn prepare_binary_save_as(path: &Path) -> Result<SaveTarget, ProjectError> {
    let path = if path.extension().is_none() {
        path.with_extension("bin")
    } else {
        path.to_path_buf()
    };
    validate_binary(&path)?;
    prepare_target(&path)
}

fn validate_binary(path: &Path) -> Result<(), ProjectError> {
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("bin"))
    {
        return Err(ProjectError::Format {
            path: path.into(),
            message: "block offsets and attributes require .bin files".into(),
        });
    }
    Ok(())
}

fn read_binary(
    project: Option<&ProjectRoot>,
    path: &Path,
) -> Result<(SaveTarget, Vec<u8>), ProjectError> {
    validate_binary(path)?;
    let (path, bytes) = read_source(project, path, 4096)?;
    Ok((
        SaveTarget {
            path,
            hash: Some(Sha256::digest(&bytes).into()),
        },
        bytes,
    ))
}

impl BlocksetDocument {
    /// Load tile offsets, attributes and optional collisions from separate files.
    ///
    /// # Errors
    /// Rejects duplicate paths, incorrect sizes, different block counts and files that the
    /// loader cannot read or decode.
    pub fn open(
        offsets: &Path,
        attributes: &Path,
        collisions: Option<&Path>,
    ) -> Result<Self, ProjectError> {
        Self::load(None, offsets, attributes, collisions)
    }

    fn load(
        project: Option<&ProjectRoot>,
        offsets: &Path,
        attributes: &Path,
        collisions: Option<&Path>,
    ) -> Result<Self, ProjectError> {
        let (offsets, bytes) = read_binary(project, offsets)?;
        let (attributes, attrs) = read_binary(project, attributes)?;
        let mut blockset = AttributeBlockset::from_project_bytes(
            &bytes,
            &attrs,
            project.is_some_and(|p| p.config().tile_attribute_bit4),
        )?;
        let collisions = collisions
            .map(|p| CollisionDocument::open(project, p, blockset.offsets().blocks().len()))
            .transpose()?;
        if offsets.path == attributes.path
            || collisions
                .as_ref()
                .is_some_and(|c| c.path == offsets.path || c.path == attributes.path)
        {
            return Err(ProjectError::Format {
                path: offsets.path,
                message: "offsets, attributes and collisions must be distinct files".into(),
            });
        }
        if let Some(c) = &collisions {
            blockset = blockset.with_collisions(c.rows())?;
        }
        Ok(Self {
            offsets,
            attributes,
            collisions,
            blockset,
        })
    }
    /// Find and check the block definitions and optional collision data.
    ///
    /// # Errors
    /// Returns an error for invalid names, links outside the project, file access errors or
    /// inconsistent data.
    pub fn open_in_project(root: &Path, tileset: &str) -> Result<Self, ProjectError> {
        let project = ProjectRoot::new(root)?;
        let root = &project;
        let offsets = AssetKind::AttributedBlocks.path(root, tileset)?;
        let attributes = AssetKind::Attributes.path(root, tileset)?;
        let collision = AssetKind::Collisions.existing(root, tileset)?;
        Self::load(Some(&project), &offsets, &attributes, collision.as_deref())
    }
    /// Path of the tile offset file.
    pub fn path(&self) -> &Path {
        &self.offsets.path
    }
    /// Path of the file with one attribute byte for each tile position in a block.
    pub fn attribute_path(&self) -> &Path {
        &self.attributes.path
    }
    /// Observed collision source path, if loaded.
    pub fn collision_path(&self) -> Option<&Path> {
        self.collisions.as_ref().map(|c| c.path.as_path())
    }
    /// Read the validated blocks and any attached collision rows.
    pub fn blockset(&self) -> &AttributeBlockset {
        &self.blockset
    }
    /// Edit through the block commands. A save includes attached collision data.
    pub fn blockset_mut(&mut self) -> &mut AttributeBlockset {
        &mut self.blockset
    }
    /// Validate the offset, attribute and optional collision files again.
    ///
    /// # Errors
    /// Returns an I/O error or [`ProjectError::Conflict`] for a file change.
    pub fn verify_unchanged(&self) -> Result<(), ProjectError> {
        for (path, hash) in [
            (&self.offsets.path, self.offsets.hash),
            (&self.attributes.path, self.attributes.hash),
        ]
        .into_iter()
        .chain(self.collisions.iter().map(|c| (&c.path, Some(c.hash))))
        {
            if optional_hash(path)? != hash {
                return Err(ProjectError::Conflict(path.clone()));
            }
        }
        Ok(())
    }
    /// Save modified blocks, attributes and attached collision data.
    ///
    /// The file checks also apply to a save without edits. If a replacement fails, the writer
    /// tries to restore the original files.
    /// Only a successful save clears the modified state.
    ///
    /// # Errors
    /// Rejects file changes, invalid output layouts and file access errors. If restoration
    /// fails, the error identifies the recovery files.
    pub fn save(&mut self) -> Result<(), ProjectError> {
        if !self.blockset.is_modified() {
            return self.verify_unchanged();
        }
        let collision = self.collisions.as_ref().map(|c| SaveTarget {
            path: c.path.clone(),
            hash: Some(c.hash),
        });
        self.save_as(
            &self.offsets.clone(),
            &self.attributes.clone(),
            collision.as_ref(),
        )
    }
    /// Save offsets and attributes to separate binary files. Supply a collision target only if
    /// the document has collision data.
    ///
    /// # Errors
    /// Rejects invalid formats, inconsistent collision data, duplicate or changed destinations
    /// and file access errors.
    pub fn save_as(
        &mut self,
        offsets: &SaveTarget,
        attributes: &SaveTarget,
        collision: Option<&SaveTarget>,
    ) -> Result<(), ProjectError> {
        validate_binary(&offsets.path)?;
        validate_binary(&attributes.path)?;
        let bytes = self.blockset.offsets().bytes();
        let attrs = self.blockset.attribute_bytes();
        let mut changes = vec![
            Change {
                path: offsets.path.clone(),
                expected: offsets.hash,
                bytes: bytes.clone(),
            },
            Change {
                path: attributes.path.clone(),
                expected: attributes.hash,
                bytes: attrs.clone(),
            },
        ];
        let saved_collision = match (&self.collisions, collision) {
            (Some(source), Some(target)) => {
                validate_destination(&target.path, source.is_binary())?;
                let rows = self
                    .blockset
                    .offsets()
                    .collisions()
                    .ok_or(polished_map_core::BlocksetError::CollisionLayout)?;
                let encoded = source.encode(rows)?;
                let saved = CollisionDocument::from_bytes(
                    target.path.clone(),
                    encoded.clone(),
                    rows.len(),
                )?;
                changes.push(Change {
                    path: target.path.clone(),
                    expected: target.hash,
                    bytes: encoded,
                });
                Some(saved)
            }
            (None, None) => None,
            _ => return Err(polished_map_core::BlocksetError::CollisionLayout.into()),
        };
        persist_pair(&changes)?;
        self.offsets = SaveTarget {
            path: offsets.path.clone(),
            hash: Some(Sha256::digest(&bytes).into()),
        };
        self.attributes = SaveTarget {
            path: attributes.path.clone(),
            hash: Some(Sha256::digest(&attrs).into()),
        };
        self.collisions = saved_collision;
        self.blockset.mark_saved();
        Ok(())
    }
}
