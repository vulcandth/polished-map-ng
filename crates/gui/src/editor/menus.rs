//! Editor menus from `Main_Window::initialize` in the classic reference source. LGPL-3.0-only.
use super::*;

impl Editor {
    pub(super) fn uses_system_menu(&self) -> bool {
        #[cfg(target_os = "macos")]
        {
            self.app_menu.is_some()
        }
        #[cfg(not(target_os = "macos"))]
        {
            false
        }
    }

    #[cfg(any(target_os = "macos", test))]
    pub(super) fn system_items(
        &mut self,
        ctx: &egui::Context,
        selection: Option<&str>,
        enabled: bool,
    ) -> Vec<polished_map_platform::MenuItem> {
        let mut items = Vec::new();
        self.commands(&mut menu_popup::Menu::System {
            ctx,
            group: "",
            specs: &[],
            items: &mut items,
            selection,
            enabled,
        });
        items
    }

    #[cfg(target_os = "macos")]
    pub(super) fn sync_app_menu(&mut self, ctx: &egui::Context) {
        if let Some(mut bar) = self.app_menu.take() {
            let enabled = !self.interaction_blocked()
                && !ctx.egui_wants_keyboard_input()
                && ctx.input(|i| i.focused);
            if let Some(action) = bar.take_action()
                && enabled
            {
                self.system_items(ctx, Some(&action), true);
                ctx.request_repaint();
            }
            bar.sync(self.system_items(ctx, None, enabled && !self.interaction_blocked()));
            self.app_menu = Some(bar);
        }
    }

    pub(super) fn menu_bar(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new()
            .config(menu_popup::config())
            .ui(ui, |ui| {
                // Put all horizontal whitespace inside the clickable title.
                ui.spacing_mut().item_spacing.x = 0.0;
                let padding = menu_popup::bar_padding(ui);
                ui.spacing_mut().button_padding.x = padding;
                self.commands(&mut menu_popup::Menu::Window(ui));
            });
    }

    pub(super) fn commands(&mut self, ui: &mut menu_popup::Menu<'_>) {
        let ctx = ui.ctx().clone();
        ui.group("File", |ui| {
            if ui.action(true, "New…") {
                self.request_document(&ctx, DocumentAction::New);
            }
            if ui.action(true, "Open…") {
                self.request_document(&ctx, DocumentAction::Open);
            }
            self.recent_menu(ui);
            let loaded = self.loaded.is_some();
            if ui.action(loaded, "Close") {
                self.request_document(&ctx, DocumentAction::Close);
            }
            let loaded = self.loaded.is_some();
            if ui.action(loaded, "Save") {
                self.save();
            }
            if ui.action(loaded, "Save As…") {
                self.save_as();
            }
            if ui.action(loaded, "Save Map") {
                self.save_map();
            }
            let blocks = self.has_blockset();
            if ui.action(blocks, "Save Blockset") {
                self.save_blockset();
            }
            if ui.action(self.can_edit_tiles(), "Save Tileset") {
                self.save_tileset();
            }
            if ui.action(self.can_edit_roof(), "Save Roof") {
                self.save_roof();
            }
            if ui.action(loaded && self.print_available(), "Print…") {
                self.prepare_print();
            }
            if ui.action(blocks && self.print_available(), "Print Blockset…") {
                self.prepare_blockset_print();
            }
            if ui.action(blocks, "Export Tilemap…")
                && let Some(loaded) = &self.loaded
            {
                match loaded.export_tilemap() {
                    Ok(Some(path)) => self.status = format!("Exported {}", path.display()),
                    Ok(None) => {}
                    Err(error) => self.error = Some(error),
                }
            }
            if ui.action(true, "Exit") {
                self.request_document(&ctx, DocumentAction::Exit);
            }
        });
        ui.group("Data", |ui| {
            self.event_data_menu(ui);
            if ui.action(true, "Load Palettes…") {
                self.choose_palettes(&ctx);
            }
            if ui.action(true, "Export Palettes…") {
                self.export_palettes();
            }
            if ui.action(self.can_load_roof_colors(), "Load Roof Colors") {
                self.request_roof_colors(&ctx);
            }
        });
        ui.group("Edit", |ui| {
            for (label, redo) in [("Undo", false), ("Redo", true)] {
                if ui.action(self.can_history(redo), label) {
                    self.navigate_history(&ctx, redo);
                }
            }
            self.block_menu(ui);
        });
        ui.group("View", |ui| {
            ui.checkbox(true, &mut self.grid, "Grid");
            ui.checkbox(true, &mut self.rulers, "Rulers");
            if ui.checkbox(true, &mut self.zoom.enlarged(), "Zoom") {
                self.zoom = self.zoom.toggled();
            }
            ui.child("Map Scale", |ui| {
                for (command, _, level) in self.zoom.steps() {
                    if ui.action(level.is_some(), command.name)
                        && let Some(level) = level
                    {
                        self.zoom = level;
                    }
                }
                for level in MapZoom::ALL {
                    if ui.radio(self.zoom == level, level.label()) {
                        self.zoom = level;
                        ui.close();
                    }
                }
            });
            ui.child("Interface Scale", |ui| {
                for scale in interface::Scale::ALL {
                    if ui.radio(self.interface_scale == scale, scale.label()) {
                        self.select_scale(&ctx, scale);
                        ui.close();
                    }
                }
            });
            ui.checkbox(true, &mut self.ids, "Block IDs");
            ui.checkbox(true, &mut self.hex, "Hexadecimal");
            let mut visible = self.priority_visible();
            if ui.checkbox(self.can_show_priority(), &mut visible, "Show Priority") {
                self.show_priority = visible;
            }
            ui.checkbox(true, &mut self.event_ui.game_boy, "Game Boy Screen");
            ui.checkbox(true, &mut self.event_ui.show, "Show Events");
            ui.checkbox(true, &mut self.event_ui.warp_ids, "Show Warp IDs");
            ui.checkbox(true, &mut self.layers.options.sprites, "Object Sprites");
            ui.checkbox(true, &mut self.layers.options.connections, "Connections");
            let swaps = self.loaded.as_ref().and_then(Loaded::palette_swaps);
            let mut enabled = swaps.is_some() && self.layers.options.swaps;
            if ui.checkbox(swaps.is_some(), &mut enabled, "Palette Swaps") {
                self.layers.options.swaps = enabled;
            }
            let mut bounds = swaps.is_some() && self.layers.options.swap_bounds;
            if ui.checkbox(swaps.is_some(), &mut bounds, "Palette Swap Bounds") {
                self.layers.options.swap_bounds = bounds;
                self.event_ui.cancel_drag();
            }
            let available = enabled && swaps.is_some_and(|p| p.has_overcast());
            let mut overcast = available && self.layers.options.overcast;
            if ui.checkbox(available, &mut overcast, "Overcast") {
                self.layers.options.overcast = overcast;
            }
            ui.child("Palettes", |ui| self.palette_set_menu(ui, true));
            ui.checkbox(
                self.loaded.is_some(),
                &mut self.unused_blocks,
                "Mark Unused Blocks",
            );
            ui.checkbox(
                self.has_tileset_assets(),
                &mut self.unused_tiles,
                "Mark Unused Tiles",
            );
            ui.checkbox(
                self.has_blockset(),
                &mut self.duplicate_blocks,
                "Mark Duplicate Blocks",
            );
            ui.checkbox(
                self.has_tileset_assets(),
                &mut self.duplicate_tiles,
                "Mark Duplicate Tiles",
            );
            ui.child("Theme Style", |ui| {
                for style in interface::Appearance::ALL {
                    if ui.radio(self.appearance == style, style.label()) {
                        self.select_appearance(&ctx, style);
                        ui.close();
                    }
                }
            });
            if ui.checkbox(true, &mut self.dark, "Dark Theme") {
                self.apply_theme_choice(&ctx);
            }
            self.transparency.menu(ui);
            super::fullscreen::menu(ui);
        });
        ui.group("Mode", |ui| {
            if ui.radio(!self.event_ui.mode, "Blocks") {
                self.set_event_mode(false);
                ui.close();
            }
            if ui.radio(self.event_ui.mode, "Events") {
                self.set_event_mode(true);
                ui.close();
            }
            if ui.action(true, "Switch Mode") {
                self.set_event_mode(!self.event_ui.mode);
            }
        });
        ui.group("Tools", |ui| {
            let blocks = self.has_blockset();
            if ui.action(blocks, "Resize Blockset…") {
                self.prepare_block_count();
            }
            if ui.action(self.loaded.is_some(), "Resize Map…") {
                self.prepare_resize();
            }
            let change = self.has_tileset_assets();
            if ui.action(change, "Change Tileset…") {
                self.request_tileset_change();
            }
            let tiles = self.can_edit_tiles();
            if ui.action(tiles, "Edit Tileset…") {
                self.prepare_tileset();
            }
            if ui.action(self.can_change_roof(), "Change Roof…") {
                self.request_roof_change();
            }
            if ui.action(self.can_edit_roof(), "Edit Roof…") {
                self.prepare_roof();
            }
            if ui.action(true, "Edit Current Palettes…") {
                self.prepare_palettes();
            }
            let can_edit = self
                .loaded
                .as_ref()
                .and_then(Loaded::editable_swaps)
                .is_some();
            if ui.action(can_edit, "Edit Palette Swap Bounds…") {
                self.open_swap_bounds(None);
            }
        });
        let attributed = self.storage() == documents::Storage::BlockOccurrences;
        let has_context = self.loaded.is_some();
        ui.group("Options", |ui| {
            let enabled = has_context && !attributed;

            // Attributed tiles always support priority. Keep the classic preference for the
            // next classic color tileset.
            let mut allowed = self.can_show_priority();
            if ui.checkbox(
                enabled && self.supports_classic_priority(),
                &mut allowed,
                "Tile Priority",
            ) {
                self.allow_priority = allowed;
                if let Some(tileset) = self.loaded.as_mut().and_then(|l| l.tileset.as_mut()) {
                    tileset.set_allow_priority(allowed);
                }
            }
            if ui.checkbox(enabled, &mut self.allow_256, "256 Tiles") {
                self.request_tile_mode_reload(&ctx);
            }
            if ui.checkbox(has_context && attributed, &mut self.allow_512, "512 Tiles") {
                self.request_tile_mode_reload(&ctx);
            }
            use polished_map_core::attributed::BankOrder;
            ui.child_enabled(has_context && attributed, "VRAM Bank Order", |ui| {
                for (order, label) in [
                    (BankOrder::Bank1First, "A-C-D-B (Polished Crystal)"),
                    (BankOrder::Bank0First, "A-C-B-D"),
                    (BankOrder::Contiguous, "A-B-C-D (Contiguous)"),
                ] {
                    if ui.radio(self.bank_order == order, label) {
                        if order != self.bank_order
                            && let Err(e) = self.change_bank_order(&ctx, order)
                        {
                            self.error = Some(e);
                        }
                        ui.close();
                    }
                }
            });
            self.roof_palette_menu(ui);
            ui.checkbox(true, &mut self.event_ui.auto_load, "Auto-Load Events");
            ui.checkbox(
                true,
                &mut self.auto_special_palettes,
                "Auto-Load Special Palettes",
            );
            ui.checkbox(true, &mut self.auto_roof_colors, "Auto-Load Roof Colors");
            ui.checkbox(true, &mut self.sidebar_right, "Blocks on Right");
            if ui.checkbox(true, &mut self.drag_and_drop, "Drag and Drop") {
                self.cancel_sidebar_gesture();
            }
            if ui.action(true, "Overworld Map Size…") {
                self.prepare_overworld();
            }
        });
        ui.group("Help", |ui| {
            if ui.action(true, "Help") {
                self.help_window.open();
            }
            if ui.action(true, "Check for Updates…") {
                self.updates.check(&ctx);
            }
            if ui.action(true, "About") {
                self.about = Some(Default::default());
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{
        Harness,
        kittest::{NodeT, Queryable},
    };

    #[test]
    fn mac_shift_command_z_redoes_once_with_undo_still_available() {
        let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
        h.ctx.set_os(egui::os::OperatingSystem::Mac);
        for (x, block) in [(0, 1), (1, 0)] {
            h.state_mut().apply(Command::Paint {
                points: vec![Point { x, y: 0 }],
                block,
            });
        }
        h.run();
        let command = pointer::MAC_COMMAND;
        for (mods, key, blocks) in [
            (command, egui::Key::Z, [1, 1]),
            (command, egui::Key::Y, [1, 1]),
            (command | egui::Modifiers::SHIFT, egui::Key::Z, [1, 0]),
            (command, egui::Key::Z, [1, 1]),
        ] {
            h.key_press_modifiers(mods, key);
            h.run();
            assert_eq!(
                h.state().loaded.as_ref().unwrap().document.map().blocks(),
                blocks
            );
        }
    }

    #[test]
    fn native_commands_share_checks_shortcuts_and_disabled_guards() {
        let mut h = Harness::builder().build_eframe(|cc| Editor::new(cc));
        let ctx = h.ctx.clone();
        let editor = h.state_mut();
        let items = editor.system_items(&ctx, Some("Tools/Resize Map…"), true);
        assert!(editor.resize_form.is_none());
        assert_eq!(items.len(), 8);
        let find = |id: &str| {
            items
                .iter()
                .flat_map(|g| &g.children)
                .find(|i| i.id == id)
                .unwrap()
        };
        assert!(!find("File/Save").enabled);
        fn assert_text_only(items: &[polished_map_platform::MenuItem]) {
            for item in items {
                assert!(
                    item.icon.is_none() && item.icon_2x.is_none(),
                    "{}",
                    item.title
                );
                assert_text_only(&item.children);
            }
        }
        assert_text_only(&items);
        let palettes = items
            .iter()
            .find(|g| g.title == "View")
            .unwrap()
            .children
            .iter()
            .find(|item| item.title == "Palettes")
            .unwrap();
        assert!(!palettes.children.is_empty());
        for id in [
            "File/Close",
            "File/Exit",
            "Mode/Switch Mode",
            "Help/Help",
            "Tools/Edit Current Palettes…",
        ] {
            assert!(!find(id).title.is_empty());
        }
        assert!(!find("File/Close").enabled);
        assert!(!find("View/Mark Unused Blocks").enabled);
        assert!(!find("View/Mark Unused Tiles").enabled);
        assert!(!find("View/Mark Unused Tiles").divider);
        assert!(!find("View/Mark Duplicate Blocks").enabled);
        assert!(!find("View/Mark Duplicate Tiles").enabled);
        assert!(find("View/Mark Duplicate Tiles").divider);
        assert!(find("Options/Blocks on Right").enabled);
        assert!(!find("Options/Blocks on Right").divider);
        assert_eq!(find("Tools/Change Tileset…").shortcut, "⇧⌘T");
        assert_eq!(find("Tools/Change Roof…").shortcut, "⇧⌘F");
        assert_eq!(find("Edit/Redo").shortcut, "⇧⌘Z");
        assert_eq!(find("View/Full Screen").shortcut, "⌃⌘F");
        assert_eq!(find("View/Show Warp IDs").shortcut, "⌘3");
        assert_eq!(find("View/Hexadecimal").shortcut, "⌘4");
        assert_eq!(find("File/Exit").shortcut, "⌘Q");
        let initial = editor.grid;
        assert_eq!(find("View/Grid").checked, initial);
        editor.system_items(&ctx, Some("View/Grid"), false);
        assert_eq!(editor.grid, initial);
        editor.system_items(&ctx, Some("View/Grid"), true);
        assert_ne!(editor.grid, initial);
        editor.system_items(&ctx, Some("Palettes/Night"), true);
        assert_eq!(
            editor.palette_document().selected(),
            polished_map_core::PaletteSet::Nite
        );
        editor.system_items(&ctx, Some("Help/About"), true);
        assert!(editor.about.is_some());
    }

    fn open_theme(h: &mut Harness<'_, Editor>) {
        h.get_by_label("View").click();
        h.run();
        assert!(h.query_by_label("Dark appearance").is_none());
        assert!(
            h.get_by_label("Dark Theme").rect().bottom()
                <= h.get_by_role_and_label(egui::Role::CheckBox, "Transparent")
                    .rect()
                    .top()
        );
    }

    fn check_theme(h: &Harness<'_, Editor>, dark: bool) {
        assert_eq!(
            h.get_by_role_and_label(egui::Role::CheckBox, "Dark Theme")
                .accesskit_node()
                .toggled(),
            Some(if dark {
                egui::accesskit::Toggled::True
            } else {
                egui::accesskit::Toggled::False
            })
        );
        assert_eq!(
            h.ctx
                .style_of(if dark {
                    egui::Theme::Dark
                } else {
                    egui::Theme::Light
                })
                .visuals
                .dark_mode,
            dark
        );
        assert_eq!(
            h.ctx.theme(),
            if dark {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            }
        );
    }

    #[test]
    fn theme_checkbox_keyboard_and_pointer_choices_preserve_document_and_palette_edits() {
        use polished_map_core::{ColorSlot, PaletteCommand, PaletteSet};
        let (dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
        h.state_mut().apply(Command::Paint {
            points: vec![Point { x: 0, y: 0 }],
            block: 1,
        });
        let before = h
            .state()
            .loaded
            .as_ref()
            .unwrap()
            .document
            .map()
            .blocks()
            .to_vec();
        h.state_mut()
            .loaded
            .as_mut()
            .unwrap()
            .tileset
            .as_mut()
            .unwrap()
            .palettes_mut()
            .apply_batch(&[PaletteCommand::SetRgb {
                slot: ColorSlot {
                    set: PaletteSet::Custom,
                    palette: 0,
                    hue: 0,
                },
                rgb: [17, 34, 51],
            }])
            .unwrap();
        let palettes = h.state().palette_document().content_hash();
        let textures: Vec<_> = h
            .state()
            .textures
            .iter()
            .map(egui::TextureHandle::id)
            .collect();
        #[cfg(feature = "visual-tests")]
        let mut snapshots = egui_kittest::SnapshotResults::new();
        for (dark, _capture_snapshot) in [(true, true), (false, true), (true, false)] {
            open_theme(&mut h);
            check_theme(&h, h.state().dark);
            let name = "Dark Theme";
            if dark {
                h.get_by_label(name).focus();
                h.run();
                h.key_press(egui::Key::Enter);
            } else {
                h.get_by_label(name).click();
            }
            h.run();
            assert_eq!(h.state().dark, dark);
            assert!(
                h.query_by_label("Dark Theme").is_none(),
                "selection closes the menus"
            );
            assert_eq!(h.state().palette_document().content_hash(), palettes);
            assert!(h.state().palette_document().is_modified());
            let loaded = h.state().loaded.as_ref().unwrap();
            assert_eq!(loaded.document.map().blocks(), before);
            assert!(loaded.document.map().is_modified() && loaded.document.map().can_undo());
            assert_eq!(
                h.state()
                    .textures
                    .iter()
                    .map(egui::TextureHandle::id)
                    .collect::<Vec<_>>(),
                textures
            );
            open_theme(&mut h);
            check_theme(&h, dark);
            h.remove_cursor();
            h.run();
            #[cfg(feature = "visual-tests")]
            if _capture_snapshot {
                snapshots.add(h.try_snapshot(if dark {
                    "theme-checkbox-dark"
                } else {
                    "theme-checkbox-light"
                }));
            }
            h.key_press(egui::Key::Escape);
            h.key_press(egui::Key::Escape);
            h.run();
        }
        assert_eq!(
            std::fs::read(dir.path().join("Map.2x1.blk")).unwrap(),
            [0, 1]
        );
        h.state_mut().prepare_resize();
        h.run();
        assert!(h.get_by_label("View").accesskit_node().is_disabled());
        h.get_by_label("Cancel").click();
        h.run();
        h.state_mut().close_map();
        h.run();
        open_theme(&mut h);
        h.get_by_label("Dark Theme").click();
        h.run();
        assert!(!h.state().dark && h.state().loaded.is_none());
        open_theme(&mut h);
        check_theme(&h, false);
        #[cfg(feature = "visual-tests")]
        snapshots.unwrap();
    }

    #[test]
    fn source_menu_groups_keep_commands_in_order_and_guard_unavailable_data() {
        let mut h = Harness::builder()
            .with_size(Vec2::new(800.0, 600.0))
            .build_eframe(|cc| Editor::new(cc));
        let mut right = 0.0;
        for name in [
            "File", "Data", "Edit", "View", "Mode", "Tools", "Options", "Help",
        ] {
            let rect = h.get_by_label(name).rect();
            assert!(rect.left() >= right, "{name}");
            assert!(
                rect.top() >= 0.0 && rect.bottom() <= geometry::MENU_HEIGHT,
                "{name}"
            );
            right = rect.right();
        }
        for (menu, names) in [
            (
                "File",
                &[
                    "Close",
                    "Save",
                    "Save As…",
                    "Save Map",
                    "Save Blockset",
                    "Save Tileset",
                    "Save Roof",
                    "Print…",
                    "Print Blockset…",
                    "Export Tilemap…",
                ][..],
            ),
            (
                "Edit",
                &["Undo", "Redo", "Copy Block", "Paste Block", "Swap Block"][..],
            ),
            (
                "Tools",
                &[
                    "Resize Blockset…",
                    "Resize Map…",
                    "Edit Tileset…",
                    "Edit Roof…",
                ][..],
            ),
        ] {
            h.get_by_label(menu).click();
            h.run();
            let mut bottom = 0.0;
            for name in names {
                let node = h.get_by_role_and_label(egui::Role::MenuItem, name);
                assert!(node.accesskit_node().is_disabled(), "{name}");
                assert!(node.rect().top() >= bottom, "{name}");
                bottom = node.rect().bottom();
            }
            if menu == "File" {
                assert!(h.query_by_label("Load Event Script…").is_none());
                assert!(
                    !h.get_by_role_and_label(egui::Role::MenuItem, "Exit")
                        .accesskit_node()
                        .is_disabled()
                );
            }
            if menu == "Edit" {
                assert!(h.query_by_label("Resize Blockset…").is_none());
            }
            if menu == "Tools" {
                assert!(
                    !h.get_by_label("Edit Current Palettes…")
                        .accesskit_node()
                        .is_disabled()
                );
                assert!(h.query_by_label("Auto-Load Events").is_none());
            }
            h.key_press(egui::Key::Escape);
            h.run();
        }
        h.get_by_label("Data").click();
        h.run();
        let mut bottom = 0.0;
        for name in [
            "Load Event Script…",
            "Save Event Script",
            "View Event Script",
            "Reload Event Script",
            "Unload Event Script",
            "Load Palettes…",
            "Export Palettes…",
            "Load Roof Colors",
        ] {
            let node = h.get_by_label(name);
            assert!(node.rect().top() >= bottom, "{name}");
            bottom = node.rect().bottom();
            assert_eq!(
                node.accesskit_node().is_disabled(),
                name.contains("Event Script") || name == "Load Roof Colors",
                "{name}"
            );
        }
        h.key_press(egui::Key::Escape);
        h.run();
        h.get_by_label("Options").click();
        h.run();
        h.get_by_label("Auto-Load Events").click();
        h.run();
        assert!(!h.state().event_ui.auto_load);
        assert!(!h.state().is_modified());
    }

    #[test]
    fn edit_history_and_mode_menu_actions_use_existing_state_transitions() {
        let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
        // The map is open but its group is unknown.
        h.get_by_label("Data").click();
        h.run();
        assert!(
            h.get_by_label("Load Roof Colors")
                .accesskit_node()
                .is_disabled()
        );
        h.key_press(egui::Key::Escape);
        h.run();
        h.state_mut().apply(Command::Paint {
            points: vec![Point { x: 0, y: 0 }],
            block: 1,
        });
        h.run();
        for (name, expected) in [("Undo", 0), ("Redo", 1)] {
            h.get_by_label("Edit").click();
            h.run();
            h.get_by_role_and_label(egui::Role::MenuItem, name).click();
            h.run();
            assert_eq!(
                h.state().loaded.as_ref().unwrap().document.map().blocks(),
                [expected, 1]
            );
        }
        for (name, mode) in [("Events", true), ("Blocks", false), ("Switch Mode", true)] {
            h.get_by_label("Mode").click();
            h.run();
            h.get_by_label(name).click();
            h.run();
            assert_eq!(h.state().event_ui.mode, mode);
            assert!(h.state().event_ui.drag.is_none());
            assert_eq!(
                h.state().loaded.as_ref().unwrap().document.map().blocks(),
                [1, 1]
            );
            assert!(h.state().loaded.as_ref().unwrap().document.map().can_undo());
        }
        h.get_by_label("Mode").click();
        h.run();
        assert_eq!(
            h.get_by_label("Events").accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::True)
        );
        assert_eq!(
            h.get_by_label("Blocks").accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::False)
        );
        h.key_press(egui::Key::Escape);
        h.run();
        #[cfg(feature = "visual-tests")]
        let mut snapshots = egui_kittest::SnapshotResults::new();
        #[cfg(feature = "visual-tests")]
        for menu in [
            "File", "Data", "Edit", "View", "Mode", "Tools", "Options", "Help",
        ] {
            h.get_by_label(menu).click();
            h.remove_cursor();
            h.run();
            snapshots.add(snapshot::check(
                &mut h,
                &format!("main-menu-{}", menu.to_lowercase()),
            ));
            h.key_press(egui::Key::Escape);
            h.run();
        }
        #[cfg(feature = "visual-tests")]
        snapshots.unwrap();
    }
}
