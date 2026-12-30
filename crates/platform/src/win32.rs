//! Windows paths and system message fonts.
#![allow(unsafe_code)]

pub(super) fn legacy_roaming_appdata() -> Option<std::path::PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::UI::Shell::{CSIDL_APPDATA, SHGFP_TYPE_CURRENT, SHGetFolderPathW};
    let mut buffer = [0u16; 260];
    // SAFETY: This synchronous query has a writable MAX_PATH buffer. Null handles select the
    // current user.
    // The flags exclude CSIDL_FLAG_CREATE, so the query cannot create data.
    let result = unsafe {
        SHGetFolderPathW(
            std::ptr::null_mut(),
            CSIDL_APPDATA as i32,
            std::ptr::null_mut(),
            SHGFP_TYPE_CURRENT as u32,
            buffer.as_mut_ptr(),
        )
    };
    if result != 0 {
        return None;
    }
    let end = buffer.iter().position(|&c| c == 0)?;
    (end > 0).then(|| std::ffi::OsString::from_wide(&buffer[..end]).into())
}

pub(super) fn message_font_family() -> Option<String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        NONCLIENTMETRICSW, SPI_GETNONCLIENTMETRICS, SystemParametersInfoW,
    };
    // SAFETY: NONCLIENTMETRICSW contains only integers and LOGFONT fields. Zero initializes
    // these fields.
    // Set cbSize to the required ABI size before the call.
    let mut metrics: NONCLIENTMETRICSW = unsafe { std::mem::zeroed() };
    metrics.cbSize = std::mem::size_of::<NONCLIENTMETRICSW>() as u32;
    // SAFETY: The aligned, writable output stays valid for the synchronous query.
    // The call uses no callback, owner or flags that store changes.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETNONCLIENTMETRICS,
            metrics.cbSize,
            (&mut metrics as *mut NONCLIENTMETRICSW).cast(),
            0,
        )
    };
    if ok == 0 {
        return None;
    }
    let name = &metrics.lfMessageFont.lfFaceName;
    let length = name.iter().position(|c| *c == 0)?;
    (length > 0)
        .then(|| String::from_utf16(&name[..length]).ok())
        .flatten()
}
