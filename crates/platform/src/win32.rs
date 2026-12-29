//! Windows paths, message fonts and the `ChooseColorW` dialog from `palette-window.cpp`.
#![allow(unsafe_code)]
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::UI::Controls::Dialogs::{
    CC_FULLOPEN, CC_RGBINIT, CHOOSECOLORW, ChooseColorW, CommDlgExtendedError,
};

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

/// Store custom colors for the life of this picker.
#[derive(Default)]
pub struct ColorPicker {
    custom_colors: [u32; 16],
}
impl ColorPicker {
    /// Open the native color dialog on the owner's UI thread. Returns `None` on cancellation.
    ///
    /// # Errors
    /// Returns an error for an unavailable or non-Windows handle or if the native dialog
    /// fails.
    pub fn choose(
        &mut self,
        owner: &impl HasWindowHandle,
        rgb: [u8; 3],
    ) -> Result<Option<[u8; 3]>, String> {
        let handle = owner.window_handle().map_err(|e| e.to_string())?;
        let RawWindowHandle::Win32(win) = handle.as_raw() else {
            return Err("A Windows window is required for the color chooser".into());
        };
        let mut options = CHOOSECOLORW {
            lStructSize: std::mem::size_of::<CHOOSECOLORW>() as u32,
            hwndOwner: win.hwnd.get() as _,
            rgbResult: u32::from(rgb[0]) | (u32::from(rgb[1]) << 8) | (u32::from(rgb[2]) << 16),
            lpCustColors: self.custom_colors.as_mut_ptr(),
            Flags: CC_FULLOPEN | CC_RGBINIT,
            ..Default::default()
        };
        // SAFETY: The options have the required ABI and size. The borrowed owner and 16
        // writable COLORREF entries stay valid throughout the synchronous call.
        // Only this call has write access to the array. The options enable no hooks or
        // templates.
        // The UI thread supplies the live palette window or the root frame for an embedded
        // dialog.
        if unsafe { ChooseColorW(&mut options) } != 0 {
            let c = options.rgbResult;
            Ok(Some([c as u8, (c >> 8) as u8, (c >> 16) as u8]))
        } else {
            // SAFETY: This thread calls the status query immediately after the dialog returns.
            // No other dialog call intervenes.
            let error = unsafe { CommDlgExtendedError() };
            if error == 0 {
                Ok(None)
            } else {
                Err(format!("Windows color chooser failed (0x{error:08X})"))
            }
        }
    }
}
