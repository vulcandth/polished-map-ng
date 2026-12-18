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
            pending_recent: None,
            #[cfg(windows)]
            native_color_request: None,
            #[cfg(windows)]
            native_color_picker: polished_map_platform::ColorPicker::default(),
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
            signed_marker: None,
            preferred_palette: None,
            ids: false,
            hex: false,
            ruler_scroll: Vec2::ZERO,
            ruler_cursor: None,
            grid: true,
            dark: false,
            transparency: Default::default(),
            confirm_discard: false,
            pending_exit: false,
            pending_close: false,
            pending_new: false,
            discard_windows_buttons: cfg!(target_os = "windows"),
            exit_approved: false,
            status: "Open a map to begin. Polished Map NG development build.".into(),
        }
    }
}

impl Editor {
    /// Native application startup: choose the reference's installed font roles.
    pub fn new_native(cc: &eframe::CreationContext<'_>) -> Self {
        let mut editor = Self::new(cc);
        editor.native_fonts = Some(fonts::install_native(&cc.egui_ctx));
        editor
    }

    /// Compatibility alias for the default NG editor.
    pub fn new_ng(cc: &eframe::CreationContext<'_>) -> Self {
        Self::new(cc)
    }

    /// Start a test session with attributed palettes before loading a map.
    #[cfg(test)]
    pub(super) fn with_attributed_palettes(cc: &eframe::CreationContext<'_>) -> Self {
        let mut editor = Self::new(cc);
        editor.unloaded_palettes =
            polished_map_project::attributed::PaletteDocument::default().into();
        editor
    }

    /// Construct the editor with deterministic fonts. Open and New detect storage per map.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        fonts::install_bundled(&cc.egui_ctx);
        let mut editor = Self::default();
        editor.restore_preferences(cc.storage);
        // Ctrl+= belongs to map zoom and Ctrl+0 to block assignment. Letting
        // egui consume the remaining UI-zoom shortcuts creates one-way scaling.
        // OS DPI scaling remains automatic.
        cc.egui_ctx
            .options_mut(|options| options.zoom_with_keyboard = false);
        // Recover a scale persisted by the old one-way shortcut.
        cc.egui_ctx.set_zoom_factor(1.0);
        cc.egui_ctx.set_theme(if editor.dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });
        // Embedded fixtures use a host-independent type scale. Native startup installs the OS roles.
        fonts::configure_text(&cc.egui_ctx, false);
        widgets::configure(&cc.egui_ctx);
        cc.egui_ctx.add_plugin(pointer::ControlClick::default());
        cc.egui_ctx.all_styles_mut(|s| {
            set_surfaces(&mut s.visuals);
            s.spacing.item_spacing = Vec2::new(4.0, 2.0);
            s.spacing.button_padding = Vec2::new(4.0, 2.0);
            s.spacing.scroll.bar_width = widgets::scrollbar::WIDTH;
            // update_layout reserves exactly Fl::scrollbar_size(), without a gap.
            s.spacing.scroll.bar_inner_margin = 0.0;
            s.spacing.scroll.floating = false;
            s.spacing.scroll.foreground_color = false;
            s.interaction.selectable_labels = false;
        });
        editor
    }
}

// Window chrome only. Project colors, print pixels and control states are independent.
fn set_surfaces(v: &mut egui::Visuals) {
    let (panel, field) = if v.dark_mode {
        (Color32::from_gray(35), Color32::from_rgb(22, 22, 29))
    } else {
        (Color32::from_gray(240), Color32::from_gray(250))
    };
    v.panel_fill = panel;
    v.window_fill = panel;
    v.extreme_bg_color = field;
}

#[test]
fn softened_surfaces_retain_text_and_selection_contrast() {
    for mut v in [egui::Visuals::light(), egui::Visuals::dark()] {
        let text = v.text_color();
        let selection = v.selection;
        set_surfaces(&mut v);
        assert_ne!(v.extreme_bg_color, v.panel_fill);
        assert_eq!(selection, v.selection);
        assert_eq!(text, v.text_color());
        for bg in [v.panel_fill, v.extreme_bg_color] {
            let luminance = |c: Color32| egui::Rgba::from(c).intensity() + 0.05;
            let (a, b) = (luminance(text), luminance(bg));
            assert!(a.max(b) / a.min(b) >= 4.5);
        }
    }
}
