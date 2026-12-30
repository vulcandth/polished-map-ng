//! File size limits, destination checks and replacement of one file at a time. LGPL-3.0-only.
//! `transaction` handles preparation and recovery for groups of files.
mod directory;
pub(crate) use directory::Directory;

use crate::ProjectError;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

/// Destination and file state before the overwrite decision. The writer checks the content
/// again before replacement.
/// Use [`crate::prepare_save_as`] for a classic map or the target function for the applicable
/// file type.
#[derive(Clone, Debug)]
pub struct SaveTarget {
    pub(crate) path: PathBuf,
    pub(crate) hash: Option<[u8; 32]>,
}

impl SaveTarget {
    /// Detect file changes, creation or removal.
    pub(crate) fn verify(&self) -> Result<(), ProjectError> {
        if optional_hash(&self.path)? != self.hash {
            return Err(ProjectError::Conflict(self.path.clone()));
        }
        Ok(())
    }

    /// Observed destination with a canonicalized parent directory.
    pub fn path(&self) -> &Path {
        &self.path
    }
    /// True if the file existed at the time of the check.
    pub fn exists(&self) -> bool {
        self.hash.is_some()
    }
    /// Lowercase SHA-256 of the observed bytes, or `None` if absent.
    pub fn content_hash(&self) -> Option<String> {
        self.hash.map(hex_hash)
    }
}

pub(crate) fn prepare_target(path: &Path) -> Result<SaveTarget, ProjectError> {
    let filename = path.file_name().ok_or_else(|| ProjectError::Format {
        path: path.into(),
        message: "destination needs a file name".into(),
    })?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let parent = fs::canonicalize(parent).map_err(|e| ProjectError::io(parent, e))?;
    let path = parent.join(filename);
    // A native dialog confirms the selected filename. Do not follow a link at that name to a
    // different target.
    if path.is_symlink() {
        return Err(ProjectError::Format {
            path,
            message: "The destination is a link. Select the destination file directly.".into(),
        });
    }
    observe(path)
}

/// Keep this exact path. A second path search could follow a new link after confirmation.
pub(crate) fn observe(path: PathBuf) -> Result<SaveTarget, ProjectError> {
    let hash = optional_hash(&path)?;
    Ok(SaveTarget { path, hash })
}

pub(crate) fn optional_hash(path: &Path) -> Result<Option<[u8; 32]>, ProjectError> {
    Ok(Destination::open(path)?.snapshot()?.map(|s| s.hash()))
}

pub(crate) fn hex_hash(hash: [u8; 32]) -> String {
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn persist_bytes(
    path: &Path,
    expected: Option<[u8; 32]>,
    bytes: &[u8],
) -> Result<(), ProjectError> {
    Destination::open(path)?.persist(expected, bytes)
}

pub(crate) fn read_resolved(path: &Path, limit: usize) -> Result<Vec<u8>, ProjectError> {
    Destination::open(path)?.read(limit)
}

/// Keep the same directory during decoding and the second file check.
/// Use the hash of the bytes that the decoder read as the condition for a save.
pub(crate) fn read_verified<T>(
    path: PathBuf,
    limit: usize,
    decode: impl FnOnce(&Path, Vec<u8>) -> Result<T, ProjectError>,
) -> Result<(SaveTarget, T), ProjectError> {
    let destination = Destination::open(&path)?;
    let bytes = destination.read(limit)?;
    let hash = Some(Sha256::digest(&bytes).into());
    let value = decode(&path, bytes)?;
    destination.verify(hash)?;
    Ok((SaveTarget { path, hash }, value))
}

/// Decode UTF-8 text before you record the file state for a save.
pub(crate) fn read_verified_text<T>(
    path: PathBuf,
    limit: usize,
    decode: impl FnOnce(&Path, String) -> Result<T, ProjectError>,
) -> Result<(SaveTarget, T), ProjectError> {
    read_verified(path, limit, |path, bytes| {
        let text = String::from_utf8(bytes).map_err(|error| ProjectError::Format {
            path: path.into(),
            message: error.to_string(),
        })?;
        decode(path, text)
    })
}

pub(crate) struct Destination<'a> {
    pub(crate) parent: Directory,
    path: &'a Path,
    name: &'a std::ffi::OsStr,
}

pub(crate) struct Snapshot {
    pub(crate) bytes: Vec<u8>,
    permissions: fs::Permissions,
}

impl Snapshot {
    fn hash(&self) -> [u8; 32] {
        Sha256::digest(&self.bytes).into()
    }
}

impl<'a> Destination<'a> {
    pub(crate) fn open(path: &'a Path) -> Result<Self, ProjectError> {
        let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
            return Err(ProjectError::Format {
                path: path.into(),
                message: "destination needs a parent directory and file name".into(),
            });
        };
        let parent = Directory::open(parent).map_err(|e| ProjectError::io(parent, e))?;
        Ok(Self { parent, path, name })
    }

    fn read(&self, limit: usize) -> Result<Vec<u8>, ProjectError> {
        let (file, _) = self
            .parent
            .read(self.name)
            .map_err(|e| ProjectError::io(self.path, e))?;
        read_from(file, self.path, limit)
    }

    fn snapshot(&self) -> Result<Option<Snapshot>, ProjectError> {
        let (file, metadata) = match self.parent.read(self.name) {
            Ok(entry) => entry,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(ProjectError::io(self.path, e)),
        };
        let permissions = metadata.permissions();
        // Graphics imports allow 8 MiB. Each parser can have a lower limit.
        let bytes = read_from(file, self.path, 8 * 1024 * 1024)?;
        Ok(Some(Snapshot { bytes, permissions }))
    }

    pub(crate) fn verify(
        &self,
        expected: Option<[u8; 32]>,
    ) -> Result<Option<Snapshot>, ProjectError> {
        self.parent
            .check_binding()
            .map_err(|e| ProjectError::io(self.path, e))?;
        let snapshot = self.snapshot()?;
        if snapshot.as_ref().map(Snapshot::hash) != expected {
            return Err(ProjectError::Conflict(self.path.into()));
        }
        Ok(snapshot)
    }

    pub(crate) fn persist(
        &self,
        expected: Option<[u8; 32]>,
        bytes: &[u8],
    ) -> Result<(), ProjectError> {
        let before = self.verify(expected)?;
        self.parent.persist(self.name, before.is_some(), |file| {
            let io = |e| ProjectError::io(self.path, e);
            file.write_all(bytes).map_err(io)?;
            if let Some(snapshot) = before {
                file.set_permissions(snapshot.permissions).map_err(io)?;
            }
            file.sync_all().map_err(io)?;
            // External programs can change the file between checks.
            self.verify(expected)?;
            Ok(())
        })
    }

    pub(crate) fn remove_if_unchanged(&self, expected: [u8; 32]) -> Result<(), ProjectError> {
        self.verify(Some(expected))?;
        self.parent
            .remove_file(self.name)
            .map_err(|e| ProjectError::io(self.path, e))
    }
}

/// Read a file with a maximum of `limit` bytes.
///
/// To detect excessive length, read at most one byte beyond the limit.
///
/// # Errors
/// Returns an I/O error for an inaccessible file and a format error for a file above the
/// limit.
pub fn read_bounded(path: &Path, limit: usize) -> Result<Vec<u8>, ProjectError> {
    let file = fs::File::open(path).map_err(|e| ProjectError::io(path, e))?;
    read_from(file, path, limit)
}

pub(crate) fn read_from(
    file: impl Read,
    path: &Path,
    limit: usize,
) -> Result<Vec<u8>, ProjectError> {
    let mut bytes = Vec::new();
    file.take((limit as u64).saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| ProjectError::io(path, e))?;
    if bytes.len() > limit {
        return Err(ProjectError::Format {
            path: path.into(),
            message: format!("file exceeds {limit} bytes"),
        });
    }
    Ok(bytes)
}

/// Examine a tilemap destination before the overwrite decision. If the path has no extension,
/// add `.tilemap`.
///
/// # Errors
/// Rejects other extensions and inaccessible destinations.
pub fn prepare_tilemap_export(path: &Path) -> Result<SaveTarget, ProjectError> {
    let mut path = path.to_owned();
    if path.extension().is_none() {
        path.set_extension("tilemap");
    }
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("tilemap"))
    {
        return Err(ProjectError::Format {
            path,
            message: "Use a .tilemap destination".into(),
        });
    }
    prepare_target(&path)
}

/// Write raw bytes to a confirmed `.tilemap` destination. Validate the target again before
/// replacement.
///
/// # Errors
/// Rejects invalid destinations, conflicts and file access errors.
pub fn write_tilemap_export(target: &SaveTarget, data: &[u8]) -> Result<(), ProjectError> {
    if !target
        .path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("tilemap"))
    {
        return Err(ProjectError::Format {
            path: target.path.clone(),
            message: "Expected .tilemap".into(),
        });
    }
    persist_bytes(&target.path, target.hash, data)
}

#[test]
fn verified_reads_bind_to_the_decoded_bytes_and_enforce_the_parser_limit() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().canonicalize().unwrap().join("source");
    fs::write(&path, b"old").unwrap();

    let (source, text) = read_verified_text(path.clone(), 3, |_, text| Ok(text)).unwrap();
    assert_eq!(text, "old");
    source.verify().unwrap();
    let oversized = read_verified(path.clone(), 2, |_, _| -> Result<(), _> {
        panic!("oversized input reached the decoder")
    });
    assert!(matches!(oversized, Err(ProjectError::Format { .. })));

    let changed = read_verified(path.clone(), 3, |source, bytes| {
        assert_eq!(bytes, b"old");
        fs::write(source, b"new").unwrap();
        Ok(())
    });
    assert!(matches!(changed, Err(ProjectError::Conflict(p)) if p == path));
    assert_eq!(fs::read(path).unwrap(), b"new");
}

#[test]
fn tilemap_export_checks_extension_and_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    assert!(prepare_tilemap_export(&dir.path().join("a.blk")).is_err());
    let target = prepare_tilemap_export(&dir.path().join("a")).unwrap();
    write_tilemap_export(&target, &[1; 16]).unwrap();
    assert!(write_tilemap_export(&target, &[2; 16]).is_err());
    let target = prepare_tilemap_export(target.path()).unwrap();
    assert!(target.exists());
    write_tilemap_export(&target, &[3; 16]).unwrap();
    assert_eq!(fs::read(target.path()).unwrap(), [3; 16]);
}

#[derive(Debug, serde::Serialize)]
/// Preview of one file in a proposed save.
///
/// Tiles, roofs and event scripts use this type. A preview makes no file changes.
pub struct TilesetOutput {
    /// Destination file.
    pub path: PathBuf,
    /// Observed SHA-256, or `None` if the destination was absent.
    pub previous_hash: Option<String>,
    /// SHA-256 of the proposed encoded bytes.
    pub content_hash: String,
    /// Encoded output length in bytes.
    pub bytes: usize,
}

impl TilesetOutput {
    pub(crate) fn preview(path: &Path, previous: Option<[u8; 32]>, bytes: &[u8]) -> Self {
        Self {
            path: path.to_owned(),
            previous_hash: previous.map(hex_hash),
            content_hash: hex_hash(Sha256::digest(bytes).into()),
            bytes: bytes.len(),
        }
    }
}

impl From<&crate::transaction::Change> for TilesetOutput {
    fn from(change: &crate::transaction::Change) -> Self {
        Self::preview(&change.path, change.expected, &change.bytes)
    }
}

#[cfg(test)]
mod preview_tests {
    use super::*;
    #[test]
    fn preview_describes_exact_encoded_bytes_and_absent_destinations() {
        let change = crate::transaction::Change {
            path: "example".into(),
            expected: None,
            bytes: b"abc".to_vec(),
        };
        let preview = TilesetOutput::from(&change);
        assert_eq!(preview.path, change.path);
        assert_eq!(preview.previous_hash, None);
        assert_eq!(preview.bytes, 3);
        assert_eq!(
            preview.content_hash,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            TilesetOutput::preview(&change.path, Some([0xab; 32]), &[]).previous_hash,
            Some("ab".repeat(32))
        );
    }
}
