//! Prepare related files for a save. Each replacement is atomic. After a partial write,
//! recovery of the group can be necessary.
//! Look for changes from other programs before replacement.
use crate::{
    ProjectError,
    file_io::{Destination, Directory},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::Write,
    path::{Path, PathBuf},
};

pub(crate) struct Change {
    pub path: PathBuf,
    pub expected: Option<[u8; 32]>,
    pub bytes: Vec<u8>,
}

struct Pending<'a> {
    change: &'a Change,
    destination: Destination<'a>,
    before: Option<Vec<u8>>,
}

pub(crate) const PREFIX: &str = ".polished-map-recovery-";
pub(crate) const MANIFEST: &str = "manifest.json";
pub(crate) const VERSION: u8 = 1;
pub(crate) const PURPOSE: &str = "multi-file editor save";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Manifest {
    pub version: u8,
    pub purpose: String,
    pub entries: Vec<Entry>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Entry {
    pub target: PathBuf,
    // Version 1 requires an explicit null for each absent original.
    #[serde(deserialize_with = "Option::deserialize")]
    pub before_sha256: Option<[u8; 32]>,
    pub after_sha256: [u8; 32],
    #[serde(deserialize_with = "Option::deserialize")]
    pub before_file: Option<String>,
    pub after_file: String,
}

pub(crate) fn copy_name(index: usize, original: bool) -> String {
    let side = if original { "before" } else { "after" };
    format!("{side}-{index}.bin")
}

pub(crate) fn persist_pair(changes: &[Change]) -> Result<(), ProjectError> {
    persist_with(changes, write_change)
}

fn write_change(item: &Pending<'_>) -> Result<(), ProjectError> {
    item.destination
        .persist(item.change.expected, &item.change.bytes)
}

fn prepare(changes: &[Change]) -> Result<Vec<Pending<'_>>, ProjectError> {
    let mut pending = Vec::with_capacity(changes.len());
    for (i, change) in changes.iter().enumerate() {
        if changes[..i].iter().any(|c| c.path == change.path) {
            return Err(ProjectError::Format {
                path: change.path.clone(),
                message: "paired destinations must be different files".into(),
            });
        }
        let destination = Destination::open(&change.path)?;
        let before = destination.verify(change.expected)?.map(|s| s.bytes);
        pending.push(Pending {
            change,
            destination,
            before,
        });
    }
    Ok(pending)
}

fn persist_with(
    changes: &[Change],
    write: impl FnMut(&Pending<'_>) -> Result<(), ProjectError>,
) -> Result<(), ProjectError> {
    let pending = prepare(changes)?;
    let Some(first) = pending.first() else {
        return Ok(());
    };
    let parent = &first.destination.parent;
    let mut recovery = Recovery::create(parent)?;
    let result = recovery
        .stage(&pending)
        .and_then(|()| publish(&pending, &recovery.directory.path, write));
    // Keep recovery copies if restoration fails or the process stops.
    // Otherwise remove only the entries that this operation created through the original
    // directory handles.
    if !matches!(result, Err(ProjectError::RecoveryRequired { .. })) {
        let _ = recovery.clean(parent);
    }
    result
}

pub(crate) struct Recovery {
    pub directory: Directory,
    pub files: Vec<String>,
    // Keep an exclusive lock from the first manifest byte until publication or recovery ends.
    pub lease: Option<File>,
}

impl Recovery {
    fn create(parent: &Directory) -> Result<Self, ProjectError> {
        let name = format!("{PREFIX}{:032x}", fastrand::u128(..));
        let directory = parent
            .create_dir(name.as_ref())
            .map_err(|e| ProjectError::io(&parent.path, e))?;
        Ok(Self {
            directory,
            files: Vec::new(),
            lease: None,
        })
    }
    pub(crate) fn clean(self, parent: &Directory) -> Result<(), ProjectError> {
        let path = self.directory.path.clone();
        let check = |e| ProjectError::io(&path, e);
        self.directory.check_binding().map_err(check)?;
        let mut lease = self.lease;
        for file in self.files {
            if file == MANIFEST {
                drop(lease.take());
            }
            self.directory.remove_file(file.as_ref()).map_err(check)?;
        }
        drop(lease);
        drop(self.directory);
        parent.check_binding().map_err(check)?;
        parent
            .remove_dir(path.file_name().expect("journal directory"))
            .map_err(check)
    }

    fn write(&mut self, name: &str, bytes: &[u8]) -> Result<(), ProjectError> {
        let path = self.directory.path.join(name);
        let mut file = if name == MANIFEST {
            self.directory.exclusive(name.as_ref(), true)
        } else {
            self.directory.create_file(name.as_ref())
        }
        .map_err(|e| ProjectError::io(&path, e))?;
        self.files.push(name.to_owned());
        file.write_all(bytes)
            .and_then(|()| file.sync_all())
            .map_err(|e| ProjectError::io(&path, e))?;
        if name == MANIFEST {
            self.lease = Some(file);
        }
        Ok(())
    }

    fn stage(&mut self, pending: &[Pending<'_>]) -> Result<(), ProjectError> {
        let mut entries = Vec::with_capacity(pending.len());
        for (i, item) in pending.iter().enumerate() {
            let before_file = if let Some(bytes) = &item.before {
                let name = copy_name(i, true);
                self.write(&name, bytes)?;
                Some(name)
            } else {
                None
            };
            let after_file = copy_name(i, false);
            self.write(&after_file, &item.change.bytes)?;
            entries.push(Entry {
                target: item.change.path.clone(),
                before_sha256: item.change.expected,
                after_sha256: Sha256::digest(&item.change.bytes).into(),
                before_file,
                after_file,
            });
        }
        // Serialize directly so that an invalid path returns an error and permits cleanup. The
        // json! macro can panic here.
        let manifest = serde_json::to_vec_pretty(&Manifest {
            version: VERSION,
            purpose: PURPOSE.into(),
            entries,
        })
        .map_err(|e| ProjectError::Format {
            path: self.directory.path.clone(),
            message: e.to_string(),
        })?;
        self.write(MANIFEST, &manifest)?;
        #[cfg(unix)]
        self.directory
            .sync()
            .map_err(|e| ProjectError::io(&self.directory.path, e))?;
        Ok(())
    }
}

fn publish(
    pending: &[Pending<'_>],
    recovery: &Path,
    mut write: impl FnMut(&Pending<'_>) -> Result<(), ProjectError>,
) -> Result<(), ProjectError> {
    // Validate all parent directories and content hashes again after preparation and before
    // the first write.
    for item in pending {
        item.destination.verify(item.change.expected)?;
    }
    for (i, item) in pending.iter().enumerate() {
        if let Err(error) = write(item) {
            let mut rollback_error = None;
            for prior in pending[..i].iter().rev() {
                let expected = Sha256::digest(&prior.change.bytes).into();
                let result = if let Some(bytes) = &prior.before {
                    prior.destination.persist(Some(expected), bytes)
                } else {
                    prior.destination.remove_if_unchanged(expected)
                };
                if let Err(e) = result {
                    rollback_error = Some(e.to_string());
                }
            }
            if let Some(rollback) = rollback_error {
                return Err(ProjectError::RecoveryRequired {
                    path: recovery.into(),
                    message: format!("{error}; rollback: {rollback}"),
                });
            }
            return Err(error);
        }
    }
    Ok(())
}

/// Stop after a specified number of replacements. Return the actual journal with its lock.
#[cfg(test)]
pub(crate) fn interrupt(changes: &[Change], writes: usize) -> Recovery {
    let pending = prepare(changes).unwrap();
    let mut journal = Recovery::create(&pending[0].destination.parent).unwrap();
    journal.stage(&pending).unwrap();
    for item in &pending[..writes] {
        write_change(item).unwrap();
    }
    journal
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_io::optional_hash;
    use std::fs;

    #[cfg(any(unix, windows))]
    #[test]
    fn unrepresentable_manifest_path_fails_without_writing_or_leaving_backups() {
        #[cfg(unix)]
        let leaf = {
            use std::os::unix::ffi::OsStringExt;
            std::ffi::OsString::from_vec(vec![0xff])
        };
        #[cfg(windows)]
        let leaf = {
            use std::os::windows::ffi::OsStringExt;
            std::ffi::OsString::from_wide(&[0xd800])
        };
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let first = root.join("blocks.bin");
        fs::write(&first, [1]).unwrap();
        let changes = [first.clone(), root.join(leaf)].map(|path| Change {
            expected: optional_hash(&path).unwrap(),
            path,
            bytes: vec![2],
        });
        assert!(matches!(
            persist_pair(&changes),
            Err(ProjectError::Format { .. })
        ));
        assert_eq!(fs::read(first).unwrap(), [1]);
        assert_eq!(fs::read_dir(root).unwrap().count(), 1);
    }

    #[test]
    fn third_write_failure_rolls_back_replaced_and_new_files() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let a = root.join("before.png");
        let b = root.join("main.png");
        let c = root.join("after.png");
        fs::write(&a, [1]).unwrap();
        fs::write(&c, [3]).unwrap();
        let changes: Vec<_> = [&a, &b, &c]
            .into_iter()
            .map(|path| Change {
                path: path.clone(),
                expected: optional_hash(path).unwrap(),
                bytes: vec![8],
            })
            .collect();
        let mut count = 0;
        let result = persist_with(&changes, |item| {
            count += 1;
            if count == 3 {
                fs::write(&c, [9]).unwrap();
            }
            write_change(item)
        });
        assert!(matches!(result, Err(ProjectError::Conflict(_))));
        assert_eq!(fs::read(a).unwrap(), [1]);
        assert!(!b.exists());
        assert_eq!(fs::read(c).unwrap(), [9]);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    }

    #[test]
    fn failure_removes_new_first_destination_and_duplicate_targets_never_write() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let a = root.join("a.bin");
        let b = root.join("b.bin");
        let changes = [
            Change {
                path: a.clone(),
                expected: None,
                bytes: vec![3],
            },
            Change {
                path: b.clone(),
                expected: None,
                bytes: vec![4],
            },
        ];
        let mut count = 0;
        let result = persist_with(&changes, |item| {
            count += 1;
            if count == 2 {
                return Err(ProjectError::Conflict(b.clone()));
            }
            write_change(item)
        });
        assert!(result.is_err());
        assert!(!a.exists());
        assert!(!b.exists());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
        let changes = [
            Change {
                path: a.clone(),
                expected: None,
                bytes: vec![3],
            },
            Change {
                path: a.clone(),
                expected: None,
                bytes: vec![4],
            },
        ];
        assert!(persist_pair(&changes).is_err());
        assert!(!a.exists());
    }
    #[test]
    fn second_write_failure_restores_first_and_preserves_external_writer() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let a = root.join("a.bin");
        let b = root.join("b.bin");
        fs::write(&a, [1]).unwrap();
        fs::write(&b, [2]).unwrap();
        let changes = [
            Change {
                path: a.clone(),
                expected: optional_hash(&a).unwrap(),
                bytes: vec![3],
            },
            Change {
                path: b.clone(),
                expected: optional_hash(&b).unwrap(),
                bytes: vec![4],
            },
        ];
        let mut count = 0;
        let result = persist_with(&changes, |item| {
            count += 1;
            if count == 2 {
                fs::write(&b, [9]).unwrap();
            }
            write_change(item)
        });
        assert!(matches!(result, Err(ProjectError::Conflict(_))));
        assert_eq!(fs::read(a).unwrap(), [1]);
        assert_eq!(fs::read(b).unwrap(), [9]);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    }
    #[test]
    fn failed_rollback_keeps_recovery_files_and_never_clobbers_new_external_data() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let a = root.join("a.bin");
        let b = root.join("b.bin");
        fs::write(&a, [1]).unwrap();
        fs::write(&b, [2]).unwrap();
        let changes = [
            Change {
                path: a.clone(),
                expected: optional_hash(&a).unwrap(),
                bytes: vec![3],
            },
            Change {
                path: b.clone(),
                expected: optional_hash(&b).unwrap(),
                bytes: vec![4],
            },
        ];
        let mut count = 0;
        let result = persist_with(&changes, |item| {
            count += 1;
            if count == 2 {
                fs::write(&a, [8]).unwrap();
                return Err(ProjectError::Conflict(b.clone()));
            }
            write_change(item)
        });
        let Err(ProjectError::RecoveryRequired { path, .. }) = result else {
            panic!("expected recovery files");
        };
        assert_eq!(fs::read(a).unwrap(), [8]);
        assert_eq!(fs::read(b).unwrap(), [2]);
        assert_eq!(fs::read(path.join("before-0.bin")).unwrap(), [1]);
        assert_eq!(fs::read(path.join("after-1.bin")).unwrap(), [4]);
        assert!(path.join("manifest.json").is_file());
    }
}
