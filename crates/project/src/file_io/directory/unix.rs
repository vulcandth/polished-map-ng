//! Open one path component at a time. Reject links.
//! Use the directory descriptor for all subsequent operations, including removal of temporary
//! files.
use super::Directory;
use rustix::fs::{AtFlags, Mode, OFlags, linkat, mkdirat, openat, renameat, unlinkat};
use std::{
    ffi::OsStr,
    fs::File,
    io,
    os::unix::fs::MetadataExt,
    path::{Component, Path},
};

const NO_LINK: OFlags = OFlags::CLOEXEC.union(OFlags::NOFOLLOW);

fn open_child(dir: &File, name: &OsStr) -> io::Result<File> {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    let access = OFlags::PATH;
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    let access = OFlags::RDONLY;
    Ok(openat(
        dir,
        name,
        access | NO_LINK | OFlags::DIRECTORY,
        Mode::empty(),
    )?
    .into())
}

impl Directory {
    pub(crate) fn open(path: &Path) -> io::Result<Self> {
        let mut components = path.components();
        if components.next() != Some(Component::RootDir) {
            return Err(io::Error::other("expected an absolute directory"));
        }
        let mut handle = File::open("/")?;
        for component in components {
            let Component::Normal(name) = component else {
                return Err(io::Error::other("expected a resolved directory"));
            };
            handle = open_child(&handle, name)?;
        }
        Ok(Self {
            path: path.into(),
            handle,
        })
    }

    pub(crate) fn check_binding(&self) -> io::Result<()> {
        let current = Self::open(&self.path)?.handle.metadata()?;
        let held = self.handle.metadata()?;
        if (current.dev(), current.ino()) != (held.dev(), held.ino()) {
            return Err(io::Error::other("destination directory changed"));
        }
        Ok(())
    }

    pub(super) fn open_file(&self, name: &OsStr) -> io::Result<File> {
        let flags = NO_LINK | OFlags::RDONLY | OFlags::NONBLOCK;
        Ok(openat(&self.handle, name, flags, Mode::empty())?.into())
    }

    pub(crate) fn exclusive(&self, name: &OsStr, create: bool) -> io::Result<File> {
        let file = if create {
            self.create_file(name)?
        } else {
            self.read(name)?.0
        };
        if let Err(error) = file.try_lock() {
            if create {
                let _ = self.remove_file(name);
            }
            return Err(error.into());
        }
        Ok(file)
    }

    pub(crate) fn create_file(&self, name: &OsStr) -> io::Result<File> {
        let flags = NO_LINK | OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL;
        Ok(openat(&self.handle, name, flags, Mode::RUSR | Mode::WUSR)?.into())
    }

    pub(crate) fn create_dir(&self, name: &OsStr) -> io::Result<Self> {
        mkdirat(&self.handle, name, Mode::RWXU)?;
        let handle = openat(
            &self.handle,
            name,
            NO_LINK | OFlags::RDONLY | OFlags::DIRECTORY,
            Mode::empty(),
        )?
        .into();
        Ok(Self {
            path: self.path.join(name),
            handle,
        })
    }

    pub(crate) fn sync(&self) -> io::Result<()> {
        self.handle.sync_all()
    }

    pub(crate) fn remove_file(&self, name: &OsStr) -> io::Result<()> {
        Ok(unlinkat(&self.handle, name, AtFlags::empty())?)
    }

    pub(crate) fn remove_dir(&self, name: &OsStr) -> io::Result<()> {
        Ok(unlinkat(&self.handle, name, AtFlags::REMOVEDIR)?)
    }

    fn publish_new(&self, temp: &OsStr, name: &OsStr) -> rustix::io::Result<()> {
        // Prefer a rename that cannot replace an existing file, even on volumes without hard
        // links.
        #[cfg(any(target_os = "linux", target_os = "android", target_vendor = "apple"))]
        {
            use rustix::{
                fs::{RenameFlags, renameat_with},
                io::Errno,
            };
            match renameat_with(
                &self.handle,
                temp,
                &self.handle,
                name,
                RenameFlags::NOREPLACE,
            ) {
                Err(Errno::NOSYS | Errno::INVAL | Errno::OPNOTSUPP) => {}
                result => return result,
            }
        }
        linkat(&self.handle, temp, &self.handle, name, AtFlags::empty())?;
        let _ = self.remove_file(temp);
        Ok(())
    }

    pub(crate) fn persist(
        &self,
        name: &OsStr,
        replace: bool,
        stage: impl FnOnce(&mut File) -> Result<(), crate::ProjectError>,
    ) -> Result<(), crate::ProjectError> {
        let temp = format!(".polished-map-{:032x}.tmp", fastrand::u128(..));
        let temp = OsStr::new(&temp);
        let mut file = self
            .create_file(temp)
            .map_err(|e| crate::ProjectError::io(&self.path, e))?;
        let result = stage(&mut file).and_then(|()| {
            if replace {
                renameat(&self.handle, temp, &self.handle, name)
            } else {
                self.publish_new(temp, name)
            }
            .map_err(|e| self.publication_error(name, e.into()))
        });
        if result.is_err() {
            let _ = self.remove_file(temp);
        }
        result
    }
}
