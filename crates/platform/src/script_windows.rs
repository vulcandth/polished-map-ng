//! Open saved event scripts with the Windows file association. LGPL-3.0-only.
//! This module controls all pointers and the COM lifetime.
#![allow(unsafe_code)]
use crate::ScriptOpenError;
use std::{
    ffi::{OsStr, OsString},
    os::windows::ffi::OsStrExt,
    path::Path,
    ptr,
};
use windows_sys::Win32::{
    System::Com::{
        COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
    },
    UI::Shell::ShellExecuteW,
};

struct Apartment;
impl Apartment {
    fn new() -> Result<Self, ScriptOpenError> {
        // SAFETY: The reserved argument is null. The worker initializes its own STA.
        // Drop balances each successful call, including S_FALSE.
        let result = unsafe {
            CoInitializeEx(
                ptr::null(),
                (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32,
            )
        };
        if result < 0 {
            return Err(ScriptOpenError::Platform(format!(
                "Cannot initialize the Windows script opener (0x{result:08X})"
            )));
        }
        Ok(Self)
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: A successful CoInitializeEx creates this guard. It stays on the same thread
        // for the synchronous open call.
        unsafe { CoUninitialize() };
    }
}

fn shell_path(path: &Path) -> Result<OsString, ScriptOpenError> {
    use std::path::{Component, Prefix};
    let mut components = path.components();
    let mut result = match components.next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            Prefix::VerbatimDisk(letter) => {
                std::path::PathBuf::from(format!("{}:\\", char::from(letter)))
            }
            Prefix::VerbatimUNC(server, share) => {
                let mut value = OsString::from("\\\\");
                value.push(server);
                value.push("\\");
                value.push(share);
                std::path::PathBuf::from(value)
            }
            Prefix::Disk(_) | Prefix::UNC(_, _) => return Ok(path.as_os_str().to_owned()),
            _ => {
                return Err(ScriptOpenError::Platform(
                    "Unsupported Windows event script path".into(),
                ));
            }
        },
        _ => {
            return Err(ScriptOpenError::Platform(
                "An absolute Windows event script path is required".into(),
            ));
        }
    };
    for component in components {
        if component != Component::RootDir {
            result.push(component);
        }
    }
    Ok(result.into_os_string())
}

fn wide(value: &OsStr) -> Result<Vec<u16>, ScriptOpenError> {
    let mut value: Vec<_> = value.encode_wide().collect();
    if value.contains(&0) || value.len() >= 32767 {
        return Err(ScriptOpenError::Platform(
            "Invalid or overlong Windows script opener argument".into(),
        ));
    }
    value.push(0);
    Ok(value)
}

pub(super) fn open(path: &Path) -> Result<(), ScriptOpenError> {
    let filename = wide(&shell_path(path)?)?;
    // Use the default association for ASM. Request the edit verb for other extensions to
    // prevent execution of a selected program.
    let assembly = path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("asm"));
    let edit_verb = wide(OsStr::new("edit"))?;
    let verb = if assembly {
        ptr::null()
    } else {
        edit_verb.as_ptr()
    };
    let _apartment = Apartment::new()?;
    // SAFETY: Each string has a length limit and a final NUL. It stays valid for the complete
    // call.
    // A null owner is valid. The worker uses no GUI handle. COM stays active until the call
    // returns.
    // The value 1 means SW_SHOWNORMAL.
    let result = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            verb,
            filename.as_ptr(),
            ptr::null(),
            ptr::null(),
            1,
        )
    } as isize;
    if result > 32 {
        Ok(())
    } else {
        Err(ScriptOpenError::Platform(format!(
            "Windows could not open the event script (ShellExecute error {result}); check the file association"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::ffi::OsStringExt;
    #[test]
    fn windows_shell_paths_are_lossless_and_bounded() {
        for (source, expected) in [
            (r"\\?\C:\map ü\a.asm", r"C:\map ü\a.asm"),
            (r"\\?\UNC\server\share\a.asm", r"\\server\share\a.asm"),
        ] {
            assert_eq!(shell_path(Path::new(source)).unwrap(), expected);
        }
        assert!(wide(OsStr::new("bad\0file")).is_err());
        assert!(wide(&OsString::from("a".repeat(32767))).is_err());
        let unpaired = OsString::from_wide(&[0xd800]);
        assert_eq!(wide(&unpaired).unwrap(), [0xd800, 0]);
    }
}
