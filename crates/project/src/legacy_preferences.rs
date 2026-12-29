//! Read original Polished Map preferences. The editor does not import them at startup.
//! See the two `preferences.cpp` revisions and `Fl_Preferences` in FLTK 1.4.5. LGPL-3.0-only
//! adaptation. See `NOTICE.md`.
use std::{
    collections::BTreeMap,
    ffi::OsStr,
    path::{Path, PathBuf},
};

const MAX_BYTES: usize = 4 * 1024 * 1024;
const FILE_NAME: &str = "Polished Map.prefs";

#[derive(Debug, thiserror::Error)]
/// Failure to find, read or decode an original FLTK preferences file.
pub enum LegacyPreferenceError {
    #[error("could not read legacy preferences: {0}")]
    /// A bounded source read failed.
    Read(#[from] crate::ProjectError),
    #[error("could not inspect legacy preference path: {0}")]
    /// A check of the possible preferences paths failed.
    Io(#[from] std::io::Error),
    #[error("invalid legacy preferences: {0}")]
    /// The file or requested value violates the supported FLTK format.
    Invalid(&'static str),
}

/// Platform paths for the original preferences. The caller supplies the paths so that tests
/// can use different files.
pub enum LegacyUserLocation {
    /// Windows roaming application-data location.
    Windows {
        /// Roaming AppData directory, if known.
        roaming_appdata: Option<PathBuf>,
    },
    /// macOS user-home location.
    Mac {
        /// User home directory, if known.
        home: Option<PathBuf>,
    },
    /// Unix user-home and XDG configuration locations.
    Unix {
        /// User home directory, if known.
        home: Option<PathBuf>,
        /// Explicit XDG configuration directory. The default uses the home directory.
        xdg_config_home: Option<PathBuf>,
    },
}

/// Use the first preferences file beside the executable. On Unix, FLTK selects the vendor
/// directory before the file.
/// If `XDG/Rangi` exists, the search skips the home directory's `.fltk/Rangi` even if the
/// first directory has no preferences file.
///
/// # Errors
/// Returns an error if a path check fails.
pub fn find_legacy_preferences(
    executable_dir: &Path,
    user: &LegacyUserLocation,
) -> Result<Option<PathBuf>, LegacyPreferenceError> {
    find_for(executable_dir, user, "polishedmap.prefs", FILE_NAME)
}

/// Find Polished Map++ preferences with the original application names and FLTK directory
/// rules.
/// The search excludes the classic preferences file.
///
/// # Errors
/// Returns an error if a path check fails.
pub fn find_legacy_plusplus_preferences(
    executable_dir: &Path,
    user: &LegacyUserLocation,
) -> Result<Option<PathBuf>, LegacyPreferenceError> {
    find_for(
        executable_dir,
        user,
        "polishedmap-plusplus.prefs",
        "Polished Map++.prefs",
    )
}

fn find_for(
    executable_dir: &Path,
    user: &LegacyUserLocation,
    exe_name: &str,
    file_name: &str,
) -> Result<Option<PathBuf>, LegacyPreferenceError> {
    for name in [exe_name, file_name] {
        let path = executable_dir.join(name);
        if path.try_exists()? {
            return Ok(Some(path));
        }
    }
    let root = match user {
        LegacyUserLocation::Windows { roaming_appdata } => roaming_appdata.clone(),
        LegacyUserLocation::Mac { home } => home.as_ref().map(|p| p.join("Library/Preferences")),
        LegacyUserLocation::Unix {
            home,
            xdg_config_home,
        } => {
            let current = xdg_config_home
                .as_ref()
                .filter(|p| !p.as_os_str().is_empty())
                .map(|p| expand_home(p, home.as_deref()))
                .or_else(|| home.as_ref().map(|p| p.join(".config")));
            let current_vendor_exists = match &current {
                Some(p) => p.join("Rangi").try_exists()?,
                None => false,
            };
            let old = home.as_ref().map(|p| p.join(".fltk"));
            let old_vendor_exists = match &old {
                Some(p) => p.join("Rangi").try_exists()?,
                None => false,
            };
            if !current_vendor_exists && old_vendor_exists {
                old
            } else {
                current
            }
        }
    };
    let Some(root) = root else {
        return Ok(None);
    };
    let path = root.join("Rangi").join(file_name);
    Ok(path.try_exists()?.then_some(path))
}

// Expand only the tokens that FLTK recognizes. Keep the native path units without a shell or
// Unicode conversion.
fn expand_home(path: &Path, home: Option<&Path>) -> PathBuf {
    let Some(home) = home else {
        return path.to_owned();
    };
    #[cfg(unix)]
    fn units(s: &OsStr) -> Vec<u16> {
        use std::os::unix::ffi::OsStrExt;
        s.as_bytes().iter().map(|&b| u16::from(b)).collect()
    }
    #[cfg(windows)]
    fn units(s: &OsStr) -> Vec<u16> {
        use std::os::windows::ffi::OsStrExt;
        s.encode_wide().collect()
    }
    let mut value = units(path.as_os_str());
    let home = units(home.as_os_str());
    if value.starts_with(&[b'~' as u16, b'/' as u16]) {
        value.splice(..1, home.iter().copied());
    }
    for token in ["${HOME}", "$HOME/"] {
        let needle: Vec<_> = token.encode_utf16().collect();
        if let Some(index) = value.windows(needle.len()).position(|v| v == needle) {
            let len = if token.ends_with('/') {
                needle.len() - 1
            } else {
                needle.len()
            };
            value.splice(index..index + len, home.iter().copied());
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        std::ffi::OsString::from_vec(value.into_iter().map(|v| v as u8).collect()).into()
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        std::ffi::OsString::from_wide(&value).into()
    }
}

/// Read-only access to values in the root group. Other groups and unknown keys have no effect
/// on the supported fields.
#[derive(Debug, Default)]
pub struct LegacyPreferences(BTreeMap<String, Vec<u8>>);

impl LegacyPreferences {
    /// Read and parse a preferences file without a file change.
    ///
    /// # Errors
    /// Returns an error for a read failure, a file above 4 MiB or unsupported FLTK syntax.
    pub fn read(path: &Path) -> Result<Self, LegacyPreferenceError> {
        Self::parse(&crate::read_bounded(path, MAX_BYTES)?)
    }

    /// Decode the root group with the FLTK continuation rules.
    ///
    /// # Errors
    /// Rejects excessive length, NUL bytes, invalid headers, groups or keys, and continuations
    /// without a previous entry.
    pub fn parse(bytes: &[u8]) -> Result<Self, LegacyPreferenceError> {
        use LegacyPreferenceError::Invalid;
        if bytes.len() > MAX_BYTES || bytes.contains(&0) {
            return Err(Invalid("oversized file or embedded NUL"));
        }
        let mut lines = bytes
            .split(|&b| b == b'\n')
            .map(|line| line.strip_suffix(b"\r").unwrap_or(line));
        if lines.next() != Some(b"; FLTK preferences file format 1.0".as_slice())
            || !lines.next().is_some_and(|s| s.starts_with(b"; vendor:"))
            || !lines
                .next()
                .is_some_and(|s| s.starts_with(b"; application:"))
        {
            return Err(Invalid("missing or unsupported FLTK header"));
        }
        let mut result = Self::default();
        let mut root = true;
        let mut previous: Option<String> = None;
        for line in lines {
            if line.len() > 1022 || line.contains(&b'\r') {
                return Err(Invalid("invalid physical line length or carriage return"));
            }
            if line.is_empty() {
                continue;
            }
            if line.starts_with(b"[") {
                if !line.ends_with(b"]") {
                    return Err(Invalid("unterminated group"));
                }
                root = line == b"[.]";
                previous = None;
                continue;
            }
            if !root {
                continue;
            }
            if matches!(line[0], b';' | b'#') {
                previous = None;
                continue;
            }
            if let Some(continuation) = line.strip_prefix(b"+") {
                let key = previous.as_ref().ok_or(Invalid("orphan continuation"))?;
                result
                    .0
                    .get_mut(key)
                    .expect("key inserted before continuation")
                    .extend_from_slice(continuation);
                continue;
            }
            let (key, value) = match line.iter().position(|&b| b == b':') {
                Some(i) => (&line[..i], &line[i + 1..]),
                None => (line, b"".as_slice()),
            };
            if key.is_empty() || key.len() > 127 || !key.iter().all(|b| b.is_ascii_graphic()) {
                return Err(Invalid("invalid key"));
            }
            let key = String::from_utf8(key.to_vec()).map_err(|_| Invalid("non-ASCII key"))?;
            result.0.insert(key.clone(), value.to_vec());
            previous = Some(key);
        }
        Ok(result)
    }

    /// Read a decimal prefix as in `atoi`. Use `default` for a missing key. A nonnumeric value
    /// gives zero.
    ///
    /// # Errors
    /// Returns an error if the prefix exceeds the `i32` range.
    pub fn integer(&self, key: &str, default: i32) -> Result<i32, LegacyPreferenceError> {
        let Some(raw) = self.0.get(key) else {
            return Ok(default);
        };
        let raw = raw.trim_ascii_start();
        let sign = usize::from(matches!(raw.first(), Some(b'+' | b'-')));
        let end = sign
            + raw[sign..]
                .iter()
                .take_while(|c| c.is_ascii_digit())
                .count();
        if end == sign {
            return Ok(0);
        } // FLTK uses atoi, including prefix parsing.
        std::str::from_utf8(&raw[..end])
            .ok()
            .and_then(|s| s.parse().ok())
            .ok_or(LegacyPreferenceError::Invalid("integer overflow"))
    }

    /// Decode an escaped recent file path. Returns `None` for an empty or missing value.
    ///
    /// # Errors
    /// Rejects invalid escapes, NUL bytes and non-UTF-8 Windows paths. Unix paths keep the
    /// original bytes.
    pub fn path(&self, key: &str) -> Result<Option<PathBuf>, LegacyPreferenceError> {
        let Some(raw) = self.0.get(key) else {
            return Ok(None);
        };
        let bytes = decode_text(raw)?;
        if bytes.is_empty() {
            return Ok(None);
        }
        if bytes.contains(&0) {
            return Err(LegacyPreferenceError::Invalid("NUL in recent path"));
        }
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt;
            Ok(Some(std::ffi::OsString::from_vec(bytes).into()))
        }
        #[cfg(windows)]
        {
            Ok(Some(
                String::from_utf8(bytes)
                    .map_err(|_| LegacyPreferenceError::Invalid("non-UTF-8 Windows path"))?
                    .into(),
            ))
        }
    }
}

fn decode_text(raw: &[u8]) -> Result<Vec<u8>, LegacyPreferenceError> {
    let mut value = Vec::with_capacity(raw.len());
    let mut bytes = raw.iter().copied();
    while let Some(b) = bytes.next() {
        if b != b'\\' {
            value.push(b);
            continue;
        }
        value.push(match bytes.next() {
            Some(b'\\') => b'\\',
            Some(b'n') => b'\n',
            Some(b'r') => b'\r',
            Some(first @ b'0'..=b'3') => {
                let (Some(second @ b'0'..=b'7'), Some(third @ b'0'..=b'7')) =
                    (bytes.next(), bytes.next())
                else {
                    return Err(LegacyPreferenceError::Invalid("incomplete octal escape"));
                };
                (first - b'0') * 64 + (second - b'0') * 8 + (third - b'0')
            }
            _ => return Err(LegacyPreferenceError::Invalid("invalid text escape")),
        });
    }
    Ok(value)
}

#[cfg(test)]
mod tests;
