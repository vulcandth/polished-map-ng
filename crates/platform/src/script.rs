//! Open saved scripts in the system application. See `main-window.cpp::view_event_script` in
//! the classic reference source.
//! LGPL-3.0-only. Open a script only on an explicit user request.
use std::{
    fmt, io,
    num::NonZeroUsize,
    path::{Path, PathBuf},
};

#[derive(Debug)]
/// A request to open a script failed a check or a system call.
pub enum ScriptOpenError {
    /// The request specified line zero. Line numbers start at one.
    InvalidLine,
    /// The resolved path is not a regular file.
    NotFile,
    /// The system could not resolve the path or start the application.
    Io(io::Error),
    /// The system application failed or the platform has no adapter.
    Platform(String),
}
impl fmt::Display for ScriptOpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLine => f.write_str("Event script line numbers start at one"),
            Self::NotFile => f.write_str("The event script is not a regular file"),
            Self::Io(e) => write!(f, "Cannot open event script: {e}"),
            Self::Platform(message) => f.write_str(message),
        }
    }
}
impl std::error::Error for ScriptOpenError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            _ => None,
        }
    }
}
impl From<io::Error> for ScriptOpenError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// A request to open the saved file. It leaves editor drafts and the file unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScriptOpenRequest {
    path: PathBuf,
    line: Option<NonZeroUsize>,
}
impl ScriptOpenRequest {
    /// Prepare a request without file access.
    ///
    /// # Errors
    /// Returns [`ScriptOpenError::InvalidLine`] if `line` is `Some(0)`.
    pub fn new(path: PathBuf, line: Option<usize>) -> Result<Self, ScriptOpenError> {
        let line = line
            .map(|line| NonZeroUsize::new(line).ok_or(ScriptOpenError::InvalidLine))
            .transpose()?;
        Ok(Self { path, line })
    }
    /// Path from the caller. The system resolves it when [`Self::open`] runs.
    pub fn path(&self) -> &Path {
        &self.path
    }
    /// Optional line number from the caller. Line numbers start at one. The native launchers
    /// pass only the path.
    pub fn line(&self) -> Option<usize> {
        self.line.map(NonZeroUsize::get)
    }

    /// Open the saved file through the system application. This call blocks. Use a worker
    /// thread.
    /// Success confirms the system request only. The editor can open later.
    ///
    /// # Errors
    /// Returns an error if the path does not resolve to a regular file or the system cannot
    /// open it.
    /// An unsupported platform also returns an error.
    pub fn open(&self) -> Result<(), ScriptOpenError> {
        let path = self.file_path()?;
        #[cfg(windows)]
        {
            super::script_windows::open(&path)
        }
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            let mut command = desktop_command(&path);
            let status = command.stdin(std::process::Stdio::null()).status()?;
            if status.success() {
                Ok(())
            } else {
                Err(ScriptOpenError::Platform(format!(
                    "The event script opener failed ({status})"
                )))
            }
        }
        #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
        {
            let _ = path;
            Err(ScriptOpenError::Platform(
                "External script editing is unsupported on this platform".into(),
            ))
        }
    }
    fn file_path(&self) -> Result<PathBuf, ScriptOpenError> {
        let path = self.path.canonicalize()?;
        if !path.is_file() {
            return Err(ScriptOpenError::NotFile);
        }
        Ok(path)
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn desktop_command(path: &Path) -> std::process::Command {
    // Use a canonical absolute path so it cannot act as an option or URL.
    // Pass it directly to keep spaces, quotes, dollar signs and non-UTF-8 bytes unchanged.
    let mut command = std::process::Command::new(if cfg!(target_os = "macos") {
        "/usr/bin/open"
    } else {
        "/usr/bin/xdg-open"
    });
    command.arg(path);
    command
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn script_requests_validate_files_and_one_based_lines_without_launching() {
        let dir = tempfile::tempdir().unwrap();
        assert!(matches!(
            ScriptOpenRequest::new(dir.path().into(), Some(0)),
            Err(ScriptOpenError::InvalidLine)
        ));
        let request = ScriptOpenRequest::new(dir.path().into(), None).unwrap();
        assert!(matches!(request.file_path(), Err(ScriptOpenError::NotFile)));
        let path = dir.path().join("map ü $ &.asm");
        let request = ScriptOpenRequest::new(path.clone(), Some(42)).unwrap();
        assert!(matches!(request.file_path(), Err(ScriptOpenError::Io(_))));
        std::fs::write(&path, "\tbg_event 0, 0, SIGN\n").unwrap();
        assert_eq!(request.line(), Some(42));
        assert_eq!(request.path(), path);
        assert!(request.file_path().unwrap().is_absolute());
    }
    #[cfg(unix)]
    #[test]
    fn desktop_arguments_preserve_non_unicode_and_shell_characters() {
        use std::{ffi::OsString, os::unix::ffi::OsStringExt};
        let path = PathBuf::from(OsString::from_vec(b"/tmp/-map '\"$;\xff.asm".to_vec()));
        let command = desktop_command(&path);
        assert_eq!(command.get_args().collect::<Vec<_>>(), [path.as_os_str()]);
        assert_eq!(
            command.get_program(),
            if cfg!(target_os = "macos") {
                "/usr/bin/open"
            } else {
                "/usr/bin/xdg-open"
            }
        );
    }
}
