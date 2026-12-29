//! PNG destinations for the Print commands.
use crate::{ProjectError, SaveTarget};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

/// PNG destination before the overwrite decision. Screenshots can exceed the usual 8 MiB asset
/// limit.
/// The hash calculation reads up to 256 MiB of file content.
#[derive(Clone, Debug)]
pub struct PngExportTarget {
    pub(crate) observed: SaveTarget,
    extension_added: bool,
}

impl PngExportTarget {
    /// Resolved PNG destination after any extension addition.
    pub fn path(&self) -> &Path {
        self.observed.path()
    }
    /// True if the destination existed at observation time.
    pub fn exists(&self) -> bool {
        self.observed.exists()
    }
    /// SHA-256 of the observed destination, or `None` when absent.
    pub fn content_hash(&self) -> Option<String> {
        self.observed.content_hash()
    }
    /// True if the function added an extension. If the new path exists, confirm that
    /// destination independently.
    pub fn extension_added(&self) -> bool {
        self.extension_added
    }
}

/// Examine the destination without permission to replace it. If the filename contains no dot,
/// add `.png`.
/// Keep any existing suffix or initial dot. The output format is always PNG.
///
/// # Errors
/// Rejects an invalid path, a file above 256 MiB and file access errors.
pub fn prepare_png_export(path: &Path) -> Result<PngExportTarget, ProjectError> {
    let name = path.file_name().ok_or_else(|| ProjectError::Format {
        path: path.into(),
        message: "destination needs a file name".into(),
    })?;
    let extension_added = !name.as_encoded_bytes().contains(&b'.');
    let mut filename = name.to_os_string();
    if extension_added {
        filename.push(".png");
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let parent = fs::canonicalize(parent).map_err(|e| ProjectError::io(parent, e))?;
    let path = parent.join(filename);
    let hash = png_hash(&path)?;
    Ok(PngExportTarget {
        observed: SaveTarget { path, hash },
        extension_added,
    })
}

pub(crate) fn png_hash(path: &Path) -> Result<Option<[u8; 32]>, ProjectError> {
    let mut file = match fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(ProjectError::io(path, e)),
    };
    let mut hash = Sha256::new();
    let mut total = 0u64;
    let mut buffer = [0; 8192];
    loop {
        let size = file
            .read(&mut buffer)
            .map_err(|e| ProjectError::io(path, e))?;
        if size == 0 {
            break;
        }
        total += size as u64;
        if total > 256 * 1024 * 1024 {
            return Err(ProjectError::Format {
                path: PathBuf::from(path),
                message: "PNG export destination exceeds 256 MiB".into(),
            });
        }
        hash.update(&buffer[..size]);
    }
    Ok(Some(hash.finalize().into()))
}
