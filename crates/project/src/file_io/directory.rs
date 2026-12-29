//! File operations in a directory that the caller already resolved. Use only the final
//! filename.
//! Do not resolve a directory alias again during replacement or recovery.
use std::{ffi::OsStr, fs::File, io, path::PathBuf};

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

/// Keep the directory open until the save or restoration finishes.
pub(crate) struct Directory {
    pub(crate) path: PathBuf,
    #[cfg(unix)]
    handle: File,
    #[cfg(windows)]
    guards: Vec<File>,
}

impl Directory {
    fn publication_error(&self, name: &OsStr, error: io::Error) -> crate::ProjectError {
        let path = self.path.join(name);
        if error.kind() == io::ErrorKind::AlreadyExists {
            crate::ProjectError::Conflict(path)
        } else {
            crate::ProjectError::io(&path, error)
        }
    }

    pub(crate) fn read(&self, name: &OsStr) -> io::Result<(File, std::fs::Metadata)> {
        let file = self.open_file(name)?;
        #[cfg(windows)]
        let metadata = windows::checked_metadata(&file)?;
        #[cfg(unix)]
        let metadata = file.metadata()?;
        if !metadata.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected a regular file",
            ));
        }
        Ok((file, metadata))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io::Write};

    #[test]
    fn a_directory_swap_after_the_last_check_cannot_redirect_publication() {
        let temp = tempfile::tempdir().unwrap();
        let base = temp.path().canonicalize().unwrap();
        let parent = base.join("assets");
        let moved = base.join("original");
        let other = base.join("other");
        fs::create_dir(&parent).unwrap();
        fs::create_dir(&other).unwrap();
        for dir in [&parent, &other] {
            fs::write(dir.join("blocks.bin"), [1]).unwrap();
        }
        let directory = Directory::open(&parent).unwrap();
        directory
            .persist(OsStr::new("blocks.bin"), true, |file| {
                file.write_all(&[2]).unwrap();
                file.sync_all().unwrap();
                directory.check_binding().unwrap();
                // Simulate a change between the final check and the rename.
                #[cfg(unix)]
                {
                    fs::rename(&parent, &moved).unwrap();
                    std::os::unix::fs::symlink(&other, &parent).unwrap();
                }
                #[cfg(windows)]
                assert!(fs::rename(&parent, &moved).is_err());
                Ok(())
            })
            .unwrap();
        #[cfg(unix)]
        let approved = moved;
        #[cfg(windows)]
        let approved = parent;
        assert_eq!(fs::read(approved.join("blocks.bin")).unwrap(), [2]);
        assert_eq!(fs::read(other.join("blocks.bin")).unwrap(), [1]);
        assert_eq!(fs::read_dir(other).unwrap().count(), 1);
    }
}
