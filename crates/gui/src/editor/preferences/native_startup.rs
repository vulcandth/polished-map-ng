//! Desktop startup. Restore preferences and window positions from the application directory.
use super::*;

#[cfg(all(test, feature = "visual-tests"))]
mod color_tests;
#[cfg(feature = "native-tests")]
pub(crate) mod native_probe;

// The desktop packages and the settings directory use the same application ID.
const APP_ID: &str = include_str!("../../../app-id.txt").trim_ascii();
// Reserve space for the palette selector and the two Roof actions. The font affects the
// selector width.
const INITIAL_SIZE: egui::Vec2 = egui::vec2(896.0, 600.0);

/// Native window and persistence configuration for Polished Map NG.
#[derive(Default)]
pub struct NativeStartup;

impl NativeStartup {
    /// Prepare the editor without an import from earlier application directories.
    pub fn discover_ng() -> Self {
        Self
    }

    /// Set the initial window dimensions. eframe restores the saved dimensions on restart.
    pub fn viewport(&self) -> egui::ViewportBuilder {
        egui::ViewportBuilder::default()
            .with_app_id(APP_ID)
            .with_icon(crate::editor::artwork::viewport_icon())
            .with_inner_size(INITIAL_SIZE)
            .with_min_inner_size(interface::MINIMUM)
    }

    /// Install native fonts. If the editor has no saved preferences, detect the system theme.
    pub fn create_editor(self, cc: &eframe::CreationContext<'_>) -> Editor {
        let fresh_theme = cc.storage.and_then(|s| s.get_string(KEY)).is_none();
        let mut editor = Editor::new_native(cc);
        #[cfg(target_os = "macos")]
        if !cc.egui_ctx.embed_viewports() {
            let ctx = cc.egui_ctx.clone();
            editor.app_menu = polished_map_platform::AppMenu::new(move || ctx.request_repaint());
        }
        if fresh_theme && editor.preferences_writable {
            editor.detect_startup_theme(&cc.egui_ctx);
        }
        editor
    }

    pub(in crate::editor) fn options(&self) -> eframe::NativeOptions {
        eframe::NativeOptions {
            viewport: self.viewport(),
            persist_window: true,
            // Keep solid RGB8 colors on the screen. The display shader has no effect on CPU
            // rendering for PNG files.
            dithering: false,
            wgpu_options: crate::editor::graphics_setup::configuration(),
            ..Default::default()
        }
    }

    /// Start the native editor.
    ///
    /// # Errors
    /// Returns an eframe error if the window system or renderer fails.
    pub fn run(self) -> eframe::Result {
        // A new document replaces the active map. Keep automatic window tabs off.
        #[cfg(target_os = "macos")]
        polished_map_platform::disable_automatic_window_tabs();
        eframe::run_native(
            WINDOW_TITLE,
            self.options(),
            Box::new(move |cc| {
                let mut editor = self.create_editor(cc);
                if let Some(path) = std::env::args_os().nth(1) {
                    editor.prepare_open(path.into());
                }
                Ok(Box::new(editor))
            }),
        )
    }
}
