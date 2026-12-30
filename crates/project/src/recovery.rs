//! Inspect and recover interrupted blockset and tileset saves.
//!
//! Inspection does not change the project. Show the report to the user before a recovery.
//! The editor never selects a recovery action automatically.
//! A journal contains both versions of each file, with a hash for each version.
//! An absent original identifies a new output. Rollback removes that output only if its bytes still match.
//!
//! ```no_run
//! use polished_map_project::recovery;
//! for report in recovery::inspect(std::path::Path::new("project"))? {
//!     println!("{} {:?}",report.journal().display(),report.files());
//! }
//! # Ok::<(),polished_map_project::ProjectError>(())
//! ```

mod journal;
mod targets;
#[cfg(test)]
mod tests;

use crate::{
    ProjectError,
    asset_paths::ProjectRoot,
    file_io::{self, Destination, Directory},
    transaction::{self, Entry, Manifest, Recovery},
};
use journal::{Checked, Copies};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

/// A decision for one complete group of files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    /// Write the remaining outputs of the interrupted save.
    Finish,
    /// Restore original files and remove new outputs of this save.
    Rollback,
}

/// Relation between a destination and the recorded copies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// The file has the original bytes.
    Original,
    /// The new output does not exist.
    Absent,
    /// The saved bytes are on disk.
    Saved,
    /// The original and saved bytes are identical.
    Unchanged,
    /// The file has another value, or a required original is missing.
    Conflict,
}

/// One destination at the time of inspection. Hashes use lowercase SHA-256.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Target {
    path: PathBuf,
    state: State,
    before_sha256: Option<String>,
    after_sha256: String,
    current_sha256: Option<String>,
}

impl Target {
    /// Destination relative to the selected project directory.
    pub fn path(&self) -> &Path {
        &self.path
    }
    /// State at inspection.
    pub fn state(&self) -> State {
        self.state
    }
    /// True if rollback must remove an output that the interrupted save created.
    pub fn remove_on_rollback(&self) -> bool {
        self.before_sha256.is_none() && self.state == State::Saved
    }
}

/// The result of one inspection. The report does not contain project file contents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
    #[serde(skip)]
    root: PathBuf,
    journal: PathBuf,
    files: Vec<Target>,
    blocked: Option<String>,
    fingerprint: Option<String>,
}

impl Report {
    /// Recovery directory relative to the selected project.
    pub fn journal(&self) -> &Path {
        &self.journal
    }
    /// Verified destination names and states in write order.
    pub fn files(&self) -> &[Target] {
        &self.files
    }
    /// Reason for manual inspection. No action is available if this returns a message.
    pub fn blocked(&self) -> Option<&str> {
        self.blocked.as_deref()
    }
    /// SHA-256 of this journal and the observed file states. This value is absent if recovery is unsafe.
    pub fn fingerprint(&self) -> Option<&str> {
        self.fingerprint.as_deref()
    }

    fn block(&mut self, reason: String) {
        self.blocked = Some(reason);
        self.fingerprint = None;
    }

    /// Apply an explicit decision after a second check of the journal and all destinations.
    /// On success, remove only the verified journal files and their empty directory.
    ///
    /// # Errors
    /// Return an error if verification fails or a file operation fails.
    /// Each replacement is atomic. If only some replacements succeed, inspect the files again.
    pub fn apply(&self, action: Action) -> Result<(), ProjectError> {
        let path = self.root.join(&self.journal);
        if self.fingerprint.is_none() {
            return Err(invalid(&path, "Recovery requires a verified report."));
        }
        let root = ProjectRoot::new(&self.root)?;
        if root.path() != self.root || !scan(&root, false)?.contains(self) {
            return Err(ProjectError::Conflict(path));
        }
        let checked = Checked::open(&root, &path)?;
        if checked.report(&root)? != *self {
            return Err(ProjectError::Conflict(path));
        }
        checked.apply(action)
    }
}

/// Check for journal names without reading the saved copies.
/// Use this check before a background inspection of the project assets.
///
/// # Errors
/// Return an error if project discovery or a directory check fails.
pub fn has_journals(root: &Path) -> Result<bool, ProjectError> {
    Ok(!discover(&ProjectRoot::new(root)?, false)?.is_empty())
}

/// Check the standard and configured output directories when a project opens.
/// This function does not traverse the project tree.
///
/// # Errors
/// Return an error if project discovery or a directory check fails.
pub fn inspect_assets(root: &Path) -> Result<Vec<Report>, ProjectError> {
    scan(&ProjectRoot::new(root)?, false)
}

/// Search a selected project for recovery directories, including exports in other folders.
/// Skip hidden subtrees and links. Report unrecognized exports for manual inspection.
///
/// # Errors
/// Return an error for an invalid project, a directory error or a search above the safety limits.
pub fn inspect(root: &Path) -> Result<Vec<Report>, ProjectError> {
    scan(&ProjectRoot::new(root)?, true)
}

fn scan(root: &ProjectRoot, recursive: bool) -> Result<Vec<Report>, ProjectError> {
    let mut reports = Vec::new();
    for path in discover(root, recursive)? {
        let result = Checked::open(root, &path).and_then(|check| check.report(root));
        reports.push(result.unwrap_or_else(|e| Report {
            root: root.path().to_path_buf(),
            journal: relative(root, &path).to_path_buf(),
            files: Vec::new(),
            blocked: Some(e.to_string()),
            fingerprint: None,
        }));
    }
    for i in 0..reports.len() {
        let (earlier, rest) = reports.split_at_mut(i);
        let current = &mut rest[0];
        for other in earlier {
            if current
                .files
                .iter()
                .any(|a| other.files.iter().any(|b| a.path == b.path))
            {
                for report in [&mut *current, other] {
                    report.block(
                        "Two journals refer to the same destination. Check both saves manually."
                            .into(),
                    );
                }
            }
        }
    }
    Ok(reports)
}

fn discover(root: &ProjectRoot, recursive: bool) -> Result<BTreeSet<PathBuf>, ProjectError> {
    let mut pending = if recursive {
        BTreeSet::from([root.path().to_owned()])
    } else {
        targets::folders(root)
    };
    let mut result = BTreeSet::new();
    let mut count = 0;
    let mut dirs = 0;
    let limit = || {
        invalid(
            root.path(),
            "The project exceeds the recovery search limit.",
        )
    };
    while let Some(folder) = pending.pop_first() {
        dirs += 1;
        if dirs > 8192 || relative(root, &folder).components().count() > 48 {
            return Err(limit());
        }
        if !recursive && folder != root.path() {
            match fs::canonicalize(&folder) {
                Ok(real) if real != folder => continue,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => return Err(ProjectError::io(&folder, e)),
                _ => {}
            }
        }
        let io = |e| ProjectError::io(&folder, e);
        let guard = Directory::open(&folder).map_err(io)?;
        for entry in fs::read_dir(&folder).map_err(io)? {
            count += 1;
            if count > 200_000 {
                return Err(limit());
            }
            let entry = entry.map_err(io)?;
            let file_name = entry.file_name();
            let name = file_name.to_string_lossy();
            if name.starts_with(transaction::PREFIX) {
                if result.len() >= 32 {
                    return Err(limit());
                }
                result.insert(entry.path());
            } else if recursive && !name.starts_with('.') && entry.file_type().map_err(io)?.is_dir()
            {
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
                    if entry.metadata().map_err(io)?.file_attributes()
                        & FILE_ATTRIBUTE_REPARSE_POINT
                        != 0
                    {
                        continue;
                    }
                }
                pending.insert(entry.path());
            }
        }
        guard.check_binding().map_err(io)?;
    }
    Ok(result)
}

fn relative<'a>(root: &ProjectRoot, path: &'a Path) -> &'a Path {
    path.strip_prefix(root.path())
        .expect("a checked project path")
}

fn invalid(path: &Path, message: impl Into<String>) -> ProjectError {
    ProjectError::Format {
        path: path.into(),
        message: message.into(),
    }
}
