//! Classic blocks from `config.cpp` and `metatileset.cpp` in the reference source.
use crate::{
    ProjectError, SaveTarget,
    asset_paths::{AssetKind, ProjectRoot, read_source},
    codecs,
    collisions::{CollisionDocument, validate_destination},
    file_io::{optional_hash, persist_bytes, prepare_target},
    transaction::{Change, persist_pair},
};
use polished_map_core::Blockset;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

#[derive(Debug)]
/// Block definitions and optional collision data that the editor saves together.
pub struct BlocksetDocument {
    path: PathBuf,
    hash: [u8; 32],
    blockset: Blockset,
    collisions: Option<CollisionDocument>,
}

/// Examine a binary block destination. If the path has no extension, add `.bin`.
///
/// # Errors
/// Rejects extensions other than `.bin` and `.bst`, invalid paths and read errors.
pub fn prepare_blockset_save_as(path: &Path) -> Result<SaveTarget, ProjectError> {
    let path = if path.extension().is_none() {
        path.with_extension("bin")
    } else {
        path.to_path_buf()
    };
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("bin") || e.eq_ignore_ascii_case("bst"))
    {
        return Err(ProjectError::Format {
            path,
            message: "choose a .bin or .bst destination for binary block definitions".into(),
        });
    }
    prepare_target(&path)
}

impl BlocksetDocument {
    /// Load 1 to 256 blocks of 16 tile IDs from a binary file or `.cel` assembly.
    ///
    /// # Errors
    /// Rejects unreadable or oversized files, incorrect assembly and invalid block lengths.
    pub fn open(path: &Path) -> Result<Self, ProjectError> {
        Self::open_with_collisions(path, None)
    }

    fn load(
        project: Option<&ProjectRoot>,
        path: &Path,
        collisions: Option<&Path>,
    ) -> Result<Self, ProjectError> {
        let (path, raw) = read_source(project, path, 4 * 1024 * 1024)?;
        let hash = Sha256::digest(&raw).into();
        let bytes = if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("cel"))
        {
            let text = std::str::from_utf8(&raw).map_err(|e| ProjectError::Format {
                path: path.clone(),
                message: e.to_string(),
            })?;
            codecs::parse_asm(text).map_err(|e| ProjectError::codec(&path, e))?
        } else {
            raw
        };
        let mut blockset = Blockset::from_bytes(&bytes)?;
        let collisions = collisions
            .map(|p| CollisionDocument::open(project, p, blockset.blocks().len()))
            .transpose()?;
        if let Some(collision) = &collisions {
            blockset = blockset.with_collisions(collision.rows())?;
        }
        Ok(Self {
            path,
            hash,
            blockset,
            collisions,
        })
    }
    /// Find and check the block definitions and optional collision data.
    ///
    /// # Errors
    /// Returns an error for invalid names, links outside the project, file access errors or
    /// inconsistent data.
    pub fn open_in_project(root: &Path, tileset: &str) -> Result<Self, ProjectError> {
        let project = ProjectRoot::new(root)?;
        Self::load(
            Some(&project),
            &AssetKind::ClassicBlocks.path(project.path(), tileset)?,
            AssetKind::Collisions
                .existing(project.path(), tileset)?
                .as_deref(),
        )
    }
    /// Load blocks and optional collision rows. If the file has collision data, each block
    /// must have one row.
    ///
    /// # Errors
    /// Rejects read or format errors and different block and collision counts.
    pub fn open_with_collisions(
        path: &Path,
        collisions: Option<&Path>,
    ) -> Result<Self, ProjectError> {
        Self::load(None, path, collisions)
    }
    /// Observed collision source path, if loaded.
    pub fn collision_path(&self) -> Option<&Path> {
        self.collisions.as_ref().map(|c| c.path.as_path())
    }
    /// SHA-256 of the collision file at the last check, if the document has collision data.
    pub fn collision_hash(&self) -> Option<String> {
        self.collisions
            .as_ref()
            .map(|c| crate::file_io::hex_hash(c.hash))
    }
    /// True if the document has a collision file that uses packed bytes.
    pub fn binary_collisions(&self) -> bool {
        self.collisions.as_ref().is_some_and(|c| c.is_binary())
    }
    /// Path of the block definition file.
    pub fn path(&self) -> &Path {
        &self.path
    }
    /// Read the validated blocks and any attached collision rows.
    pub fn blockset(&self) -> &Blockset {
        &self.blockset
    }
    /// Edit through the block commands. A save includes attached collision data.
    pub fn blockset_mut(&mut self) -> &mut Blockset {
        &mut self.blockset
    }
    /// SHA-256 of the block definition file at the last check. Excludes unsaved edits.
    pub fn content_hash(&self) -> String {
        crate::file_io::hex_hash(self.hash)
    }
    /// True if you must specify a binary destination for the imported `.cel` assembly.
    pub fn needs_save_as(&self) -> bool {
        self.path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("cel"))
    }
    /// Validate the block and optional collision files again.
    ///
    /// # Errors
    /// Returns an I/O error or [`ProjectError::Conflict`] for a file change.
    pub fn verify_unchanged(&self) -> Result<(), ProjectError> {
        if optional_hash(&self.path)? != Some(self.hash) {
            return Err(ProjectError::Conflict(self.path.clone()));
        }
        if let Some(collision) = &self.collisions
            && optional_hash(&collision.path)? != Some(collision.hash)
        {
            return Err(ProjectError::Conflict(collision.path.clone()));
        }
        Ok(())
    }
    /// Save modified blocks and attached collisions.
    ///
    /// The file checks also apply to a save without edits. If a replacement fails, the writer
    /// tries to restore the original files.
    /// Only a successful save clears the modified state.
    ///
    /// # Errors
    /// Rejects changes to the files, invalid output layouts and file access errors. If
    /// restoration fails, the error identifies the recovery files.
    pub fn save(&mut self) -> Result<(), ProjectError> {
        if self.needs_save_as() {
            return Err(ProjectError::Format {
                path: self.path.clone(),
                message: "ASM blockset import requires a binary Save As destination".into(),
            });
        }
        if !self.blockset.is_modified() {
            return self.verify_unchanged();
        }
        let collision_target = self.collisions.as_ref().map(|c| SaveTarget {
            path: c.path.clone(),
            hash: Some(c.hash),
        });
        self.save_to(
            &SaveTarget {
                path: self.path.clone(),
                hash: Some(self.hash),
            },
            collision_target.as_ref(),
        )
    }
    /// Save blocks without collisions to a binary destination.
    ///
    /// # Errors
    /// Rejects attached collisions, unsupported extensions, changes to the destination and
    /// file access errors.
    /// For blocks with collisions, use [`Self::save_as_pair`].
    pub fn save_as(&mut self, target: &SaveTarget) -> Result<(), ProjectError> {
        if self.collisions.is_some() {
            return Err(ProjectError::Format{path:target.path.clone(),message:"this blockset has collisions; choose a paired collision destination with save_as_pair".into()});
        }
        self.save_to(target, None)
    }
    /// Save blocks and attached collisions to the specified destinations.
    ///
    /// # Errors
    /// Rejects incompatible layouts, duplicate or changed destinations and file access errors.
    /// If restoration fails, the error identifies the recovery files.
    pub fn save_as_pair(
        &mut self,
        target: &SaveTarget,
        collision_target: &SaveTarget,
    ) -> Result<(), ProjectError> {
        self.save_to(target, Some(collision_target))
    }
    fn save_to(
        &mut self,
        target: &SaveTarget,
        collision_target: Option<&SaveTarget>,
    ) -> Result<(), ProjectError> {
        // A map operation can also create a SaveTarget. Validate the file extension again.
        if !target
            .path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("bin") || e.eq_ignore_ascii_case("bst"))
        {
            return Err(ProjectError::Format {
                path: target.path.clone(),
                message: "binary blocksets require .bin or .bst".into(),
            });
        }
        let bytes = self.blockset.bytes();
        let saved_collision = match (&self.collisions, collision_target) {
            (Some(collision), Some(collision_target)) => {
                validate_destination(&collision_target.path, collision.is_binary())?;
                let rows = self
                    .blockset
                    .collisions()
                    .ok_or(polished_map_core::BlocksetError::CollisionLayout)?;
                let encoded = collision.encode(rows)?;
                let saved = CollisionDocument::from_bytes(
                    collision_target.path.clone(),
                    encoded.clone(),
                    rows.len(),
                )?;
                persist_pair(&[
                    Change {
                        path: target.path.clone(),
                        expected: target.hash,
                        bytes: bytes.clone(),
                    },
                    Change {
                        path: collision_target.path.clone(),
                        expected: collision_target.hash,
                        bytes: encoded,
                    },
                ])?;
                Some(saved)
            }
            (None, None) => {
                persist_bytes(&target.path, target.hash, &bytes)?;
                None
            }
            _ => return Err(polished_map_core::BlocksetError::CollisionLayout.into()),
        };
        self.path.clone_from(&target.path);
        self.hash = Sha256::digest(&bytes).into();
        self.blockset.mark_saved();
        self.collisions = saved_collision;
        Ok(())
    }
}
