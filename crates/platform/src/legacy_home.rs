//! Read-only home directory search for original Mac preferences.
//! See `Fl_cocoa.mm::getUserPreferencesDirectory` in FLTK 1.4.5 and `upstream.lock.toml`.
use std::path::PathBuf;

/// Look for the macOS home directory in `HOME`, `NSHomeDirectory` and the real user's account
/// record, in that order.
/// Returns `None` on other systems or if the search fails.
pub fn legacy_macos_home() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        select(
            std::env::var_os("HOME").map(PathBuf::from),
            || {
                Some(PathBuf::from(
                    objc2_foundation::NSHomeDirectory().to_string(),
                ))
            },
            native::passwd_home,
        )
    }
    #[cfg(not(target_os = "macos"))]
    None
}

#[cfg(any(target_os = "macos", test))]
fn select(
    home: Option<PathBuf>,
    foundation: impl FnOnce() -> Option<PathBuf>,
    passwd: impl FnOnce() -> Option<PathBuf>,
) -> Option<PathBuf> {
    let exists = |p: &PathBuf| !p.as_os_str().is_empty() && p.exists();
    home.filter(exists)
        .or_else(|| foundation().filter(exists))
        .or_else(passwd)
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
mod native {
    use super::*;
    use std::{
        ffi::{CStr, OsString},
        os::unix::ffi::OsStringExt,
    };

    pub(super) fn passwd_home() -> Option<PathBuf> {
        // getpwuid_r writes into storage that the caller owns. This avoids the shared buffer
        // of getpwuid.
        // Limit retries for large entries.
        let mut buffer = vec![0_u8; 1024];
        loop {
            let mut entry = std::mem::MaybeUninit::<libc::passwd>::uninit();
            let mut result = std::ptr::null_mut();
            // SAFETY: The entry, result and writable buffer of the specified length stay valid
            // throughout the call.
            // Before access, make sure that the call succeeds and the result is non-null.
            let error = unsafe {
                libc::getpwuid_r(
                    libc::getuid(),
                    entry.as_mut_ptr(),
                    buffer.as_mut_ptr().cast(),
                    buffer.len(),
                    &mut result,
                )
            };
            if error == libc::ERANGE && buffer.len() < 1024 * 1024 {
                buffer.resize(buffer.len() * 2, 0);
                continue;
            }
            if error != 0 || result.is_null() {
                return None;
            }
            // SAFETY: A successful getpwuid_r initializes entry. Its pw_dir points to a
            // NUL-terminated string in the buffer.
            // Copy that string before the buffer expires.
            let directory = unsafe { entry.assume_init().pw_dir };
            if directory.is_null() {
                return None;
            }
            let bytes = unsafe { CStr::from_ptr(directory) }.to_bytes().to_vec();
            return (!bytes.is_empty()).then(|| PathBuf::from(OsString::from_vec(bytes)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_fallbacks_are_ordered_existing_and_lazy() {
        let valid = tempfile::tempdir().unwrap();
        let path = valid.path().to_path_buf();
        assert_eq!(
            select(
                Some(path.clone()),
                || panic!("valid HOME wins"),
                || panic!("valid HOME wins")
            ),
            Some(path.clone())
        );
        for home in [None, Some(PathBuf::new()), Some(path.join("missing"))] {
            assert_eq!(
                select(
                    home.clone(),
                    || Some(path.clone()),
                    || panic!("Foundation wins")
                ),
                Some(path.clone())
            );
            assert_eq!(
                select(
                    home,
                    || Some(path.join("also-missing")),
                    || Some(path.clone())
                ),
                Some(path.clone())
            );
        }
        assert_eq!(select(None, || None, || None), None);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn native_macos_home_fallbacks_without_environment_mutation() {
        let home = select(
            Some(PathBuf::from("/nonexistent-polished-map-home")),
            || {
                Some(PathBuf::from(
                    objc2_foundation::NSHomeDirectory().to_string(),
                ))
            },
            native::passwd_home,
        )
        .unwrap();
        assert!(home.is_dir());
        assert!(native::passwd_home().unwrap().is_dir());
    }
}
