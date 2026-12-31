//! Session construction, defaults and initial egui configuration. LGPL-3.0-only.
use super::*;

impl Default for Editor {
    fn default() -> Self {
        Self {
            inactive_palettes: None,
            allow_512: false,
            bank_order: Default::default(),
            last_window_title: None,
            #[cfg(target_os = "macos")]
            app_menu: None,
            native_fonts: None,
            updates: Default::default(),
            about: None,
            help_window: Default::default(),
            event_ui: event_workflows::EventUi::default(),
            loaded: None,
            pending_open: None,
            pending_map_warning: None,
            pending_palette_warnings: Vec::new(),
            open_palette_warning: None,
            layers: Default::default(),
            textures: Vec::new(),
            loading: None,
            print_worker: None,
            print_clipboard: None,
            print_form: None,
            print_options: Default::default(),
            blockset_print: Default::default(),
            print_request: None,
            print_success: None,
            open_form: None,
            resize_form: None,
            overworld_form: None,
            overworld_map_size: 1300,
            overworld_warning: None,
            history: Default::default(),
            save_ui: Default::default(),
            meta128: false,
            block_form: None,
            tileset_form: None,
            palette_form: None,
            roof_choice_form: None,
            confirm_roof_change: false,
            tileset_choice_form: None,
            confirm_tileset_change: false,
            pending_tileset_reload: false,
            unloaded_palettes: Default::default(),
            monochrome: false,
            allow_256: false,
            drag_and_drop: true,
            pending_palette_load: None,
            pending_roof_colors: None,
            roof_color_success: None,
            roof_palette_layout: polished_map_project::RoofPaletteLayout::default(),
            auto_special_palettes: true,
            auto_roof_colors: true,
            allow_priority: false,
            show_priority: true,
            preferences_writable: true,
            recent_maps: recent_maps::RecentMaps::default(),
            startup_theme: None,
            block_count_form: None,
            block_count_default: default_value::DefaultValue::new(1),
            block_count_windows_buttons: cfg!(target_os = "windows"),
            block_clipboard: None,
            occurrence_brush_attributes: [false; 3],
            paste_shortcut_handled: false,
            sidebar_drag: None,
            sidebar_drag_press: None,
            sidebar_press: None,
            block_hotkeys: Default::default(),
            sidebar_reveal: None,
            reset_sidebar_scroll: false,
            resize_anchor: ResizeAnchor::default(),
            reset_canvas_scroll: false,
            initial_canvas_scroll: false,
            canvas_zoom: MapZoom::Normal,
            wheel_zoom: Default::default(),
            canvas_scroll: Vec2::ZERO,
            canvas_pan: Default::default(),
            sidebar_pan: Default::default(),
            sidebar_scroll: 0.0,
            roof_choices_available: false,
            error: None,
            selected: 0,
            stroke: Vec::new(),
            zoom: MapZoom::Normal,
            rulers: false,
            sidebar_right: false,
            unused_blocks: false,
            unused_tiles: false,
            duplicate_tiles: false,
            duplicate_blocks: false,
            signed_marker: None,
            preferred_palette: None,
            ids: false,
            hex: false,
            ruler_scroll: Vec2::ZERO,
            ruler_cursor: None,
            grid: true,
            dark: false,
            interface_scale: Default::default(),
            appearance: Default::default(),
            canvas_scale: 1.,
            scale_changed: false,
            transparency: Default::default(),
            pending_document: None,
            discard_windows_buttons: cfg!(target_os = "windows"),
            exit_approved: false,
            status: identity::WELCOME.into(),
        }
    }
}

impl Editor {
    /// Start the editor with the platform fonts.
    pub fn new_native(cc: &eframe::CreationContext<'_>) -> Self {
        let mut editor = Self::new(cc);
        editor.native_fonts = Some(fonts::install_native(&cc.egui_ctx));
        editor
    }

    /// Compatibility alias for [`Self::new`].
    pub fn new_ng(cc: &eframe::CreationContext<'_>) -> Self {
        Self::new(cc)
    }

    /// Start a test session with attributed palettes and no map.
    #[cfg(test)]
    pub(super) fn with_attributed_palettes(cc: &eframe::CreationContext<'_>) -> Self {
        let mut editor = Self::new(cc);
        editor.unloaded_palettes =
            polished_map_project::attributed::PaletteDocument::default().into();
        editor
    }

    /// Start the editor with the supplied fonts. Open and New detect the format of each map.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        fonts::install_bundled(&cc.egui_ctx);
        let mut editor = Self::default();
        editor.restore_preferences(cc.storage);
        cc.egui_ctx.options_mut(|options| {
            // Reserve the zoom keys for map scale and block shortcuts. Keep automatic display
            // scale changes.
            options.zoom_with_keyboard = false;
            // Keep Control-wheel and Command-wheel out of the ordinary scroll animation.
            options.input_options.zoom_modifier = egui::Modifiers::COMMAND | egui::Modifiers::CTRL;
            // egui can close the focused window at the end of the pass even when the menu
            // disables Quit.
            // Send all exit requests through the document checks.
            options.quit_shortcuts.clear();
        });
        // The application setting takes priority over the egui memory from a previous session.
        cc.egui_ctx.set_zoom_factor(editor.interface_scale.factor());
        cc.egui_ctx.set_theme(if editor.dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });
        // Use the desktop text size before the first frame, including with fallback fonts.
        fonts::configure_text(&cc.egui_ctx);
        widgets::configure(&cc.egui_ctx);
        cc.egui_ctx.add_plugin(pointer::ControlClick::default());
        if editor.appearance != interface::Appearance::Standard {
            editor.select_appearance(&cc.egui_ctx, editor.appearance);
        }
        cc.egui_ctx.all_styles_mut(|s| {
            s.spacing.item_spacing = Vec2::new(4.0, 2.0);
            s.spacing.button_padding = Vec2::new(4.0, 2.0);
            s.interaction.selectable_labels = false;
        });
        editor
    }
}
