//! Pin each directory from the volume root down. Open the reparse point
//! itself for inspection. Denying delete sharing prevents a component swap.
use super::Directory;
use std::{
    ffi::OsStr,
    fs::{self, File, OpenOptions},
    io,
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    path::{Component, Path},
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
    FILE_SHARE_READ, FILE_SHARE_WRITE,
};

fn no_reparse(file: &File) -> io::Result<()> {
    if file.metadata()?.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(io::Error::other("unexpected link in resolved destination"));
    }
    Ok(())
}

impl Directory {
    pub(crate) fn open(path: &Path) -> io::Result<Self> {
        if !path.is_absolute() || path.components().any(|c| matches!(c, Component::ParentDir)) {
            return Err(io::Error::other("expected a resolved directory"));
        }
        let mut guards = Vec::new();
        for component in path.ancestors().collect::<Vec<_>>().into_iter().rev() {
            let handle = OpenOptions::new()
                .read(true)
                .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
                .open(component)?;
            no_reparse(&handle)?;
            if !handle.metadata()?.is_dir() {
                return Err(io::ErrorKind::NotADirectory.into());
            }
            guards.push(handle);
        }
        // Each ancestor is now nonempty and its child cannot be renamed.
        // Check again in case it changed while opening the next component.
        for guard in &guards {
            no_reparse(guard)?;
        }
        Ok(Self {
            path: path.into(),
            guards,
        })
    }

    pub(crate) fn check_binding(&self) -> io::Result<()> {
        no_reparse(self.guards.last().expect("absolute directory"))
    }

    // An empty NTFS directory can acquire a reparse point in place. Deny
    // write access to the directory object itself while creating entries.
    fn lock(&self) -> io::Result<File> {
        let guard = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(&self.path)?;
        no_reparse(&guard)?;
        Ok(guard)
    }

    pub(super) fn open_file(&self, name: &OsStr) -> io::Result<File> {
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(self.path.join(name))?;
        no_reparse(&file)?;
        Ok(file)
    }

    pub(crate) fn create_file(&self, name: &OsStr) -> io::Result<File> {
        let _lock = self.lock()?;
        File::create_new(self.path.join(name))
    }

    pub(crate) fn create_dir(&self, name: &OsStr) -> io::Result<Self> {
        let _lock = self.lock()?;
        let path = self.path.join(name);
        fs::create_dir(&path)?;
        Self::open(&path)
    }

    pub(crate) fn remove_file(&self, name: &OsStr) -> io::Result<()> {
        let _lock = self.lock()?;
        fs::remove_file(self.path.join(name))
    }

    pub(crate) fn remove_dir(&self, name: &OsStr) -> io::Result<()> {
        let _lock = self.lock()?;
        fs::remove_dir(self.path.join(name))
    }

    pub(crate) fn persist(
        &self,
        name: &OsStr,
        replace: bool,
        stage: impl FnOnce(&mut File) -> Result<(), crate::ProjectError>,
    ) -> Result<(), crate::ProjectError> {
        let io = |e| crate::ProjectError::io(&self.path, e);
        // MoveFileEx needs write sharing on the destination directory.
        // Keep it nonempty with an exclusive delete-on-close file until the
        // rename finishes, even for a new output in an otherwise empty folder.
        let lock = self.lock().map_err(io)?;
        let _pin = tempfile::tempfile_in(&self.path).map_err(io)?;
        drop(lock);
        let mut temp = tempfile::NamedTempFile::new_in(&self.path).map_err(io)?;
        stage(temp.as_file_mut())?;
        let path = self.path.join(name);
        if replace {
            temp.persist(path)
        } else {
            temp.persist_noclobber(path)
        }
        .map(|_| ())
        .map_err(|e| self.publication_error(name, e.error))
    }
}
