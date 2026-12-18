//! Bounded reads, observed destinations and guarded single-file replacement.
//! LGPL-3.0-only. No map or graphics semantics belong in this module.
//! Multi-file staging/recovery is coordinated by `transaction`.
use crate::ProjectError;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

/// A destination observed before an overwrite decision. Saving rechecks its content.
/// Construct with `prepare_save_as`; fields are private so callers cannot skip observation.
#[derive(Clone, Debug)]
pub struct SaveTarget {
    pub(crate) path: PathBuf,
    pub(crate) hash: Option<[u8; 32]>,
}

impl SaveTarget {
    /// Check both contents and absence against the original observation.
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
    /// Whether a file existed when this target was observed, not a fresh disk check.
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
    let hash = optional_hash(&path)?;
    Ok(SaveTarget { path, hash })
}

pub(crate) fn optional_hash(path: &Path) -> Result<Option<[u8; 32]>, ProjectError> {
    // Graphics imports allow eight MiB; format parsers retain their own tighter
    // bounds. Observation must accept every file the corresponding parser does.
    match read_bounded(path, 8 * 1024 * 1024) {
        Ok(bytes) => Ok(Some(Sha256::digest(&bytes).into())),
        Err(ProjectError::Io { source, .. }) if source.kind() == std::io::ErrorKind::NotFound => {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

pub(crate) fn hex_hash(hash: [u8; 32]) -> String {
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn persist_bytes(
    path: &Path,
    expected: Option<[u8; 32]>,
    blocks: &[u8],
) -> Result<(), ProjectError> {
    if optional_hash(path)? != expected {
        return Err(ProjectError::Conflict(path.into()));
    }
    let parent = path.parent().ok_or_else(|| ProjectError::Format {
        path: path.into(),
        message: "no parent directory".into(),
    })?;
    let mut staged =
        tempfile::NamedTempFile::new_in(parent).map_err(|e| ProjectError::io(parent, e))?;
    if expected.is_some() {
        staged
            .as_file()
            .set_permissions(
                fs::metadata(path)
                    .map_err(|e| ProjectError::io(path, e))?
                    .permissions(),
            )
            .map_err(|e| ProjectError::io(path, e))?;
    }
    staged
        .write_all(blocks)
        .map_err(|e| ProjectError::io(path, e))?;
    staged
        .as_file()
        .sync_all()
        .map_err(|e| ProjectError::io(path, e))?;
    // Recheck immediately before replacement; external writers do not participate in a lock protocol.
    if optional_hash(path)? != expected {
        return Err(ProjectError::Conflict(path.into()));
    }
    if expected.is_some() {
        staged
            .persist(path)
            .map_err(|e| ProjectError::io(path, e.error))?;
    } else {
        staged.persist_noclobber(path).map_err(|e| {
            if e.error.kind() == std::io::ErrorKind::AlreadyExists {
                ProjectError::Conflict(path.into())
            } else {
                ProjectError::io(path, e.error)
            }
        })?;
    }
    Ok(())
}

/// Read a file without accepting more than `limit` bytes.
///
/// Reads at most one byte beyond the limit to detect oversized input.
///
/// # Errors
/// Returns an I/O error for inaccessible files and a format error when
/// the byte limit is exceeded.
pub fn read_bounded(path: &Path, limit: usize) -> Result<Vec<u8>, ProjectError> {
    let file = fs::File::open(path).map_err(|e| ProjectError::io(path, e))?;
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

/// Observe a raw tilemap destination before confirming an overwrite.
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

/// Write an approved tilemap destination, checking it has not changed.
///
/// # Errors
/// Reports invalid destinations, conflicts and I/O failures.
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
/// Read-only write preview used by tiles, roofs, and event scripts.
///
/// The historical name does not imply that every described output is graphics.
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
