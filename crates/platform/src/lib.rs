//! Narrow platform interop for native dialogs, window opacity and script editing.
//! LGPL-3.0-only. GUI, project and core crates retain their unsafe-code prohibition.
#![deny(missing_docs)]

#[cfg(target_os = "macos")]
mod app_menu;
#[cfg(target_os = "macos")]
pub use app_menu::AppMenu;

/// Opt out of automatic AppKit tabs for this process. Call on the main thread
/// before creating the first editor window so companion windows follow suit.
#[cfg(target_os = "macos")]
pub fn disable_automatic_window_tabs() {
    if let Some(main) = objc2_foundation::MainThreadMarker::new() {
        objc2_app_kit::NSWindow::setAllowsAutomaticWindowTabbing(false, main);
    }
}

/// A menu snapshot from the editor. Submenus own their displayed children.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct MenuItem {
    /// Stable action identity, independent of the item's current position.
    pub id: String,
    /// Display label, including any ellipsis.
    pub title: String,
    /// Control, Command, Shift and Option symbols followed by the key, or empty.
    pub shortcut: String,
    /// Optional 16 by 16 toolbar artwork in row-major RGBA order.
    pub icon: Option<&'static [u8; 1024]>,
    /// Optional 32 by 32 straight-alpha RGBA representation of the same 16-point icon.
    pub icon_2x: Option<&'static [u8; 4096]>,
    /// Whether the active document and modal state allow this command.
    pub enabled: bool,
    /// Checked or selected in the current document.
    pub checked: bool,
    /// Draw a separator after this item.
    pub divider: bool,
    /// Empty for leaf commands.
    pub children: Vec<Self>,
}

mod legacy_home;
mod opacity;
mod script;
pub use legacy_home::legacy_macos_home;
pub use opacity::{OpacityError, WindowOpacity, set_window_opacity};
pub use script::{ScriptOpenError, ScriptOpenRequest};
#[cfg(windows)]
mod script_windows;
#[cfg(windows)]
mod win32;
#[cfg(windows)]
pub use win32::ColorPicker;

/// Windows' configured message-box font family, as used by upstream themes.cpp.
/// On macOS use the system control font. Other systems use ordered fallbacks.
pub fn message_font_family() -> Option<String> {
    #[cfg(windows)]
    {
        win32::message_font_family()
    }
    #[cfg(target_os = "macos")]
    {
        let font = objc2_app_kit::NSFont::systemFontOfSize(0.0);
        eprintln!(
            "AppKit system UI: {} at {} pt",
            font.fontName(),
            font.pointSize()
        );
        font.familyName().map(|s| s.to_string())
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        None
    }
}

/// Current Windows roaming profile, using the same redirected-folder lookup as
/// pinned FLTK. Read-only; does not create folders. Other platforms return None.
pub fn legacy_roaming_appdata() -> Option<std::path::PathBuf> {
    #[cfg(windows)]
    {
        win32::legacy_roaming_appdata()
    }
    #[cfg(not(windows))]
    {
        None
    }
}
