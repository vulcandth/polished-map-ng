//! Desktop entry point. Only NG's own preferences and geometry are restored.
use super::*;

#[cfg(all(test, feature = "visual-tests"))]
mod color_tests;
#[cfg(feature = "native-tests")]
pub(crate) mod native_probe;

// The desktop packages and the settings directory use the same application ID.
const APP_ID: &str = include_str!("../../../app-id.txt").trim_ascii();
// Allow for the font-dependent palette selector and both Roof actions.
const INITIAL_SIZE: egui::Vec2 = egui::vec2(896.0, 600.0);

/// Native window and persistence configuration for Polished Map NG.
#[derive(Default)]
pub struct NativeStartup;

impl NativeStartup {
    /// Prepare NG without importing either legacy editor's preferences.
    pub fn discover_ng() -> Self {
        Self
    }

    /// Initial geometry for the first run. eframe restores saved geometry on restart.
    pub fn viewport(&self) -> egui::ViewportBuilder {
        egui::ViewportBuilder::default()
            .with_app_id(APP_ID)
            .with_icon(crate::editor::artwork::viewport_icon())
            .with_inner_size(INITIAL_SIZE)
            .with_min_inner_size([335.0, 262.0])
    }

    /// Install native fonts and detect the OS theme only on first launch.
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

    fn options(&self) -> eframe::NativeOptions {
        eframe::NativeOptions {
            viewport: self.viewport(),
            persist_window: true,
            // Preserve flat RGB8 regions in this pixel editor. The display
            // shader is independent of the CPU renderer used for PNG output.
            dithering: false,
            wgpu_options: crate::editor::graphics_setup::configuration(),
            ..Default::default()
        }
    }

    /// Run Polished Map NG with native platform/window setup.
    pub fn run(self) -> eframe::Result {
        // Opening a document replaces the active map. There is no tab model.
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
