//! Platform interfaces for menus, windows, dialogs, fonts, preferences and scripts.
//! LGPL-3.0-only.
//! The GUI, project and core crates forbid unsafe code.
#![deny(missing_docs)]

#[cfg(target_os = "macos")]
mod app_menu;
#[cfg(target_os = "macos")]
pub use app_menu::AppMenu;

/// Disable automatic AppKit window tabs for this process. Call on the main thread before the
/// first editor window opens.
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
    /// Optional 16 × 16 toolbar image in row-major RGBA order.
    pub icon: Option<&'static [u8; 1024]>,
    /// Optional 32 × 32 straight-alpha RGBA image for the same 16-point icon.
    pub icon_2x: Option<&'static [u8; 4096]>,
    /// True if the active document and modal state allow this command.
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

/// Return the Windows message box font family or the macOS system control font family.
/// If the query fails or the system has no adapter, return `None`. The caller can select a
/// fallback font.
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

/// Find the Windows roaming application data folder for original preferences. Follow folder
/// redirection. Do not create a directory.
/// Returns `None` on other platforms or if the search fails.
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
