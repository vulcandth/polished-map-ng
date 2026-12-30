//! Keep the manifest locked until all checked writes and cleanup finish.
use super::*;
use std::io::Seek;
use transaction::{MANIFEST, copy_name};

const MAX_MANIFEST: usize = 128 * 1024;
const MAX_COPY: usize = 8 * 1024 * 1024;

pub(super) struct Copies {
    pub before: Option<Vec<u8>>,
    pub after: Vec<u8>,
}

pub(super) struct Checked {
    journal: Recovery,
    manifest: Manifest,
    bytes: Vec<u8>,
    copies: Vec<Copies>,
    observed: Vec<Option<[u8; 32]>>,
}

fn digest(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn read_copy(
    directory: &Directory,
    name: &str,
    expected: [u8; 32],
) -> Result<Vec<u8>, ProjectError> {
    let path = directory.path.join(name);
    let (file, _) = directory
        .read(name.as_ref())
        .map_err(|e| ProjectError::io(&path, e))?;
    let bytes = file_io::read_from(file, &path, MAX_COPY)?;
    if digest(&bytes) != expected {
        return Err(invalid(&path, "The recovery copy does not match its hash."));
    }
    Ok(bytes)
}

fn check_contents(journal: &Recovery) -> Result<(), ProjectError> {
    let path = &journal.directory.path;
    let io = |e| ProjectError::io(path, e);
    journal.directory.check_binding().map_err(io)?;
    let mut expected: BTreeSet<_> = journal.files.iter().map(String::as_str).collect();
    let bad = || {
        invalid(
            path,
            "Missing or unexpected files in the recovery directory.",
        )
    };
    for item in fs::read_dir(path).map_err(io)? {
        if !expected.remove(item.map_err(io)?.file_name().to_str().ok_or_else(bad)?) {
            return Err(bad());
        }
    }
    if !expected.is_empty() {
        return Err(bad());
    }
    Ok(())
}

impl Checked {
    pub(super) fn open(project: &ProjectRoot, path: &Path) -> Result<Self, ProjectError> {
        let id = path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_prefix(transaction::PREFIX));
        if !id.is_some_and(|s| s.len() == 32 && s.bytes().all(|c| c.is_ascii_hexdigit())) {
            return Err(invalid(path, "Unrecognized recovery directory name."));
        }
        let directory = Directory::open(path).map_err(|e| ProjectError::io(path, e))?;
        let manifest_path = path.join(MANIFEST);
        let file = directory.exclusive(MANIFEST.as_ref(), false).map_err(|e| {
            invalid(
                &manifest_path,
                format!("Cannot open the manifest exclusively. Check for an active save. {e}"),
            )
        })?;
        let bytes = file_io::read_from(&file, &manifest_path, MAX_MANIFEST)?;
        let mut manifest: Manifest =
            serde_json::from_slice(&bytes).map_err(|e| invalid(&manifest_path, e.to_string()))?;
        if manifest.version != transaction::VERSION
            || manifest.purpose != transaction::PURPOSE
            || !(1..=4).contains(&manifest.entries.len())
        {
            return Err(invalid(
                path,
                "Unknown manifest version, purpose or output count.",
            ));
        }
        let mut files = Vec::new();
        let mut names = BTreeSet::new();
        for (i, e) in manifest.entries.iter_mut().enumerate() {
            // Use the asset paths again before accessing any path supplied in the manifest.
            e.target = project.on_project_share(&e.target);
            let target = &e.target;
            let relative = target
                .strip_prefix(project.path())
                .map_err(|_| invalid(path, "A target is outside the selected project."))?;
            if relative
                .components()
                .any(|c| !matches!(c, std::path::Component::Normal(_)))
                || !names.insert(relative.to_string_lossy().to_lowercase())
            {
                return Err(invalid(path, "Invalid or duplicate recovery target."));
            }
            if e.before_file != e.before_sha256.map(|_| copy_name(i, true))
                || e.after_file != copy_name(i, false)
            {
                return Err(invalid(path, "Invalid name or index for a recovery copy."));
            }
            files.extend(e.before_file.iter().cloned());
            files.push(e.after_file.clone());
        }
        files.push(MANIFEST.to_owned());
        let journal = Recovery {
            directory,
            files,
            lease: Some(file),
        };
        check_contents(&journal)?;
        let group = targets::Group::identify(project, path, &manifest.entries)?;
        let mut copies = Vec::new();
        let mut observed = Vec::new();
        for e in &manifest.entries {
            let before = e
                .before_file
                .as_deref()
                .zip(e.before_sha256)
                .map(|(name, hash)| read_copy(&journal.directory, name, hash))
                .transpose()?;
            let after = read_copy(&journal.directory, &e.after_file, e.after_sha256)?;
            copies.push(Copies { before, after });
            observed.push(file_io::optional_hash(&e.target)?);
        }
        group.validate(&manifest.entries, &copies)?;
        Ok(Self {
            journal,
            manifest,
            bytes,
            copies,
            observed,
        })
    }

    pub(super) fn report(&self, root: &ProjectRoot) -> Result<Report, ProjectError> {
        let mut files = Vec::new();
        let mut blocked = None;
        for (entry, &current) in self.manifest.entries.iter().zip(&self.observed) {
            let state = if current == Some(entry.after_sha256) {
                if current == entry.before_sha256 {
                    State::Unchanged
                } else {
                    State::Saved
                }
            } else if current == entry.before_sha256 {
                if current.is_none() {
                    State::Absent
                } else {
                    State::Original
                }
            } else {
                blocked = Some(
                    "A destination changed. Keep the journal and check the files manually.".into(),
                );
                State::Conflict
            };
            files.push(Target {
                path: relative(root, &entry.target).to_path_buf(),
                state,
                before_sha256: entry.before_sha256.map(file_io::hex_hash),
                after_sha256: file_io::hex_hash(entry.after_sha256),
                current_sha256: current.map(file_io::hex_hash),
            });
        }
        let mut report = Report {
            root: root.path().to_owned(),
            journal: relative(root, &self.journal.directory.path).to_owned(),
            files,
            blocked,
            fingerprint: None,
        };
        if report.blocked.is_none() {
            let mut hash = Sha256::new();
            hash.update(&self.bytes);
            hash.update(
                serde_json::to_vec(&report).map_err(|e| invalid(&report.journal, e.to_string()))?,
            );
            report.fingerprint = Some(file_io::hex_hash(hash.finalize().into()));
        }
        Ok(report)
    }

    fn verify_copies(&self) -> Result<(), ProjectError> {
        check_contents(&self.journal)?;
        let path = self.journal.directory.path.join(MANIFEST);
        let mut file = self.journal.lease.as_ref().expect("a locked journal");
        file.rewind().map_err(|e| ProjectError::io(&path, e))?;
        if file_io::read_from(file, &path, MAX_MANIFEST)? != self.bytes {
            return Err(ProjectError::Conflict(path));
        }
        for e in &self.manifest.entries {
            if let Some((name, hash)) = e.before_file.as_deref().zip(e.before_sha256) {
                read_copy(&self.journal.directory, name, hash)?;
            }
            read_copy(&self.journal.directory, &e.after_file, e.after_sha256)?;
        }
        Ok(())
    }

    pub(super) fn apply(self, action: Action) -> Result<(), ProjectError> {
        self.apply_with(action, |_| Ok(()))
    }

    pub(super) fn apply_with(
        self,
        action: Action,
        mut before_write: impl FnMut(usize) -> Result<(), ProjectError>,
    ) -> Result<(), ProjectError> {
        let entries = &self.manifest.entries;
        let targets = entries
            .iter()
            .map(|e| Destination::open(&e.target))
            .collect::<Result<Vec<_>, _>>()?;
        for (target, &current) in targets.iter().zip(&self.observed) {
            target.verify(current)?;
        }
        self.verify_copies()?;
        let desired = |entry: &Entry| match action {
            Action::Finish => Some(entry.after_sha256),
            Action::Rollback => entry.before_sha256,
        };
        for step in 0..entries.len() {
            let i = match action {
                Action::Finish => step,
                Action::Rollback => entries.len() - 1 - step,
            };
            if self.observed[i] == desired(&entries[i]) {
                continue;
            }
            before_write(step)?;
            let bytes = match action {
                Action::Finish => Some(&self.copies[i].after),
                Action::Rollback => self.copies[i].before.as_ref(),
            };
            if let Some(bytes) = bytes {
                targets[i].persist(self.observed[i], bytes)?;
            } else {
                targets[i].remove_if_unchanged(entries[i].after_sha256)?;
            }
        }
        for (target, e) in targets.iter().zip(entries) {
            target.verify(desired(e))?;
        }
        self.verify_copies()?;
        self.journal.clean(&targets[0].parent)
    }
}
