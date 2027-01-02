//! Editor preferences from the `Main_Window` constructor and `exit_cb` in the reference
//! sources.
//! LGPL-3.0-only. eframe controls storage and window placement.
use super::*;
use polished_map_core::PaletteSet;
use polished_map_project::RoofPaletteLayout;
use serde::{Deserialize, Serialize};

// The two map formats use one settings key. The application ID selects the folder.
const KEY: &str = "editor.preferences";
const MAX_BYTES: usize = 4 * 1024 * 1024;
pub(super) mod native_startup;
#[cfg(test)]
mod restart_tests;

/// Versioned settings. Documents, palette colors and temporary form data stay outside this
/// record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Preferences {
    version: u32,
    dark: bool,
    interface_scale: interface::Scale,
    appearance: interface::Appearance,
    transparent: bool,
    event_mode: bool,
    grid: bool,
    rulers: bool,
    sidebar_right: bool,
    #[serde(with = "stored_zoom")]
    zoom: MapZoom,
    ids: bool,
    hex: bool,
    layers: map_layers::Options,
    game_boy: bool,
    show_events: bool,
    show_warp_ids: bool,
    palette_set: PaletteSet,
    roof_layout: RoofPaletteLayout,
    auto_events: bool,
    auto_special_palettes: bool,
    auto_roof_colors: bool,
    allow_priority: bool,
    monochrome: bool,
    allow_256: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    allow_512: Option<bool>,
    #[serde(alias = "bank0_first", deserialize_with = "read_bank_order")]
    bank_order: polished_map_core::attributed::BankOrder,
    drag_and_drop: bool,
    overworld_map_size: u16,
    meta128: bool,
    show_priority: bool,
    print_options: polished_map_core::PrintOptions,
    blockset_print: printing::BlocksetPrint,
    resize_anchor: ResizeAnchor,
    recent_maps: recent_maps::RecentMaps,
}

// Keep the two existing values compatible. If the zoom is unknown, keep the original record
// for a newer version.
mod stored_zoom {
    use super::*;

    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Value {
        Toggle(bool),
        Percent(u16),
    }

    pub(super) fn serialize<S: serde::Serializer>(
        zoom: &MapZoom,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match zoom {
            MapZoom::Normal | MapZoom::Double => serializer.serialize_bool(zoom.enlarged()),
            MapZoom::Triple => serializer.serialize_u16(300),
            MapZoom::Quadruple => serializer.serialize_u16(400),
        }
    }

    pub(super) fn deserialize<'de, D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<MapZoom, D::Error> {
        match Value::deserialize(deserializer)? {
            Value::Toggle(value) => Ok(value.into()),
            Value::Percent(300) => Ok(MapZoom::Triple),
            Value::Percent(400) => Ok(MapZoom::Quadruple),
            Value::Percent(value) => Err(serde::de::Error::custom(format!(
                "unsupported map zoom {value}"
            ))),
        }
    }
}

impl Default for Preferences {
    fn default() -> Self {
        Self::capture(&Editor::default())
    }
}

impl Preferences {
    fn capture(editor: &Editor) -> Self {
        Self {
            version: 1,
            dark: editor.dark,
            interface_scale: editor.interface_scale,
            appearance: editor.appearance,
            transparent: editor.transparency.preferred(),
            event_mode: editor.event_ui.mode,
            grid: editor.grid,
            rulers: editor.rulers,
            sidebar_right: editor.sidebar_right,
            zoom: editor.zoom,
            ids: editor.ids,
            hex: editor.hex,
            layers: editor.layers.options,
            game_boy: editor.event_ui.game_boy,
            show_events: editor.event_ui.show,
            show_warp_ids: editor.event_ui.warp_ids,
            palette_set: editor
                .preferred_palette
                .unwrap_or_else(|| editor.palette_document().selected()),
            roof_layout: editor.roof_palette_layout,
            auto_events: editor.event_ui.auto_load,
            auto_special_palettes: editor.auto_special_palettes,
            auto_roof_colors: editor.auto_roof_colors,
            allow_priority: editor.allow_priority,
            monochrome: false,
            allow_256: editor.allow_256,
            allow_512: Some(editor.allow_512),
            bank_order: editor.bank_order,
            drag_and_drop: editor.drag_and_drop,
            overworld_map_size: editor.overworld_map_size,
            meta128: editor.meta128,
            show_priority: editor.show_priority,
            print_options: editor.print_options,
            blockset_print: editor.blockset_print,
            resize_anchor: editor.resize_anchor,
            recent_maps: editor.recent_maps.clone(),
        }
    }

    fn apply(self, editor: &mut Editor) {
        editor.dark = self.dark;
        editor.interface_scale = self.interface_scale;
        editor.appearance = self.appearance;
        editor.transparency.restore(self.transparent);
        editor.event_ui.mode = self.event_mode;
        editor.grid = self.grid;
        editor.rulers = self.rulers;
        editor.sidebar_right = self.sidebar_right;
        editor.zoom = self.zoom;
        editor.ids = self.ids;
        editor.hex = self.hex;
        editor.layers.options = self.layers;
        editor.event_ui.game_boy = self.game_boy;
        editor.event_ui.show = self.show_events;
        editor.event_ui.warp_ids = self.show_warp_ids;
        editor.unloaded_palettes.select(self.palette_set);
        editor.roof_palette_layout = self.roof_layout;
        editor.event_ui.auto_load = self.auto_events;
        editor.auto_special_palettes = self.auto_special_palettes;
        editor.auto_roof_colors = self.auto_roof_colors;
        editor.allow_priority = self.allow_priority;
        editor.allow_256 = self.allow_256;
        editor.allow_512 = self.allow_512.unwrap_or(false);
        editor.bank_order = self.bank_order;
        editor.drag_and_drop = self.drag_and_drop;
        editor.overworld_map_size = self.overworld_map_size;
        editor.meta128 = self.meta128;
        editor.show_priority = self.show_priority;
        editor.print_options = self.print_options;
        editor.blockset_print = self.blockset_print;
        editor.resize_anchor = self.resize_anchor;
        editor.recent_maps = self.recent_maps;
    }
}

impl Editor {
    pub(super) fn restore_preferences(&mut self, storage: Option<&dyn eframe::Storage>) {
        let Some(raw) = storage.and_then(|storage| storage.get_string(KEY)) else {
            return;
        };
        let decoded = (raw.len() <= MAX_BYTES)
            .then(|| serde_json::from_str::<Preferences>(&raw).ok())
            .flatten()
            .filter(|settings| {
                settings.version == 1 && (1..=4096).contains(&settings.overworld_map_size)
            });
        if let Some(settings) = decoded {
            settings.apply(self);
        } else {
            // Keep an invalid record or a record from a newer version unchanged.
            self.preferences_writable = false;
            self.status = "Preferences could not be restored; using defaults and preserving the saved record.".into();
        }
    }

    pub(super) fn store_preferences(&mut self, storage: &mut dyn eframe::Storage) {
        if !self.preferences_writable {
            return;
        }
        match serde_json::to_string(&Preferences::capture(self)) {
            Ok(raw) if raw.len() <= MAX_BYTES => storage.set_string(KEY, raw),
            Ok(_) => {
                self.status =
                    "Preferences exceed the storage limit; preserving the saved record.".into()
            }
            Err(error) => self.status = format!("Could not encode preferences: {error}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;
    use polished_map_core::{ColorSlot, PaletteCommand};
    use std::collections::BTreeMap;

    #[derive(Default)]
    pub(super) struct MemoryStorage {
        values: BTreeMap<String, String>,
        writes: usize,
    }
    impl eframe::Storage for MemoryStorage {
        fn get_string(&self, key: &str) -> Option<String> {
            self.values.get(key).cloned()
        }
        fn set_string(&mut self, key: &str, value: String) {
            self.values.insert(key.into(), value);
            self.writes += 1;
        }
        fn remove_string(&mut self, key: &str) {
            self.values.remove(key);
        }
        fn flush(&mut self) {}
    }
    fn restore(storage: &dyn eframe::Storage) -> Harness<'_, Editor> {
        Harness::builder()
            .with_size(Vec2::new(800.0, 600.0))
            .build_eframe(|cc| {
                cc.storage = Some(storage);
                Editor::new(cc)
            })
    }

    #[test]
    fn theme_checkbox_choices_reuse_v1_preferences_and_restore_the_selected_theme() {
        use egui_kittest::kittest::{NodeT, Queryable};
        let mut storage = MemoryStorage::default();
        for dark in [true, false] {
            let mut h = restore(&storage);
            h.get_by_label("View").click();
            h.run();
            h.get_by_role_and_label(egui::Role::CheckBox, "Dark Theme")
                .click();
            h.run();
            let mut editor = std::mem::take(h.state_mut());
            drop(h);
            eframe::App::save(&mut editor, &mut storage);
            let value: serde_json::Value = serde_json::from_str(&storage.values[KEY]).unwrap();
            assert_eq!(value["version"], 1);
            assert_eq!(value["dark"], dark);
            let theme = if dark {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            };
            // The harness sets its theme after CreationContext. Test the initial theme in the
            // factory. Use that theme for the test.
            let mut h = Harness::builder()
                .with_size(Vec2::new(800.0, 600.0))
                .with_theme(theme)
                .build_eframe(|cc| {
                    cc.storage = Some(&storage);
                    let editor = Editor::new(cc);
                    assert_eq!(cc.egui_ctx.theme(), theme);
                    editor
                });
            assert_eq!(h.state().dark, dark);
            assert_eq!(
                h.ctx.theme(),
                if dark {
                    egui::Theme::Dark
                } else {
                    egui::Theme::Light
                }
            );
            h.get_by_label("View").click();
            h.run();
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
        }
    }

    // This record has the complete set of fields from the 1.0.0 settings test.
    fn release_settings(recent: &std::path::Path) -> serde_json::Value {
        serde_json::json!({
            "version": 1, "dark": true, "transparent": false, "event_mode": true, "grid": false,
            "rulers": true, "sidebar_right": true, "zoom": true, "ids": true, "hex": true,
            "game_boy": true, "show_events": false, "show_warp_ids": false,
            "palette_set": "custom", "roof_layout": "morn_day_nite_custom",
            "auto_events": false, "auto_special_palettes": false, "auto_roof_colors": false,
            "allow_priority": true,
            "monochrome": false, "allow_256": true, "bank0_first": false, "allow_512": false,
            "drag_and_drop": false,
            "overworld_map_size": 4096, "meta128": false,
            "show_priority": false,
            "print_options": {"grid":true,"ids":true,"priority":true,"events":true,"warp_ids":true},
            "blockset_print": {"layout":"wrapped","grid":false,"ids":true},
            "resize_anchor": "bottom_right",
            "recent_maps": [{"utf8": recent}],
        })
    }

    #[test]
    fn settings_from_1_0_0_keep_their_values_after_save_and_restart() {
        let dir = tempfile::tempdir().unwrap();
        let recent = dir.path().join("Map.2x1.blk");
        std::fs::write(&recent, [0, 1]).unwrap();
        let mut old = release_settings(&recent.canonicalize().unwrap());
        old["bank0_first"] = true.into();
        let mut source = MemoryStorage::default();
        source.values.insert(KEY.into(), old.to_string());
        let mut h = restore(&source);
        assert_eq!(source.writes, 0);
        assert!(h.state().preferences_writable);
        assert_eq!(h.state().layers.options, map_layers::Options::default());
        let mut saved = MemoryStorage::default();
        eframe::App::save(h.state_mut(), &mut saved);
        let new: serde_json::Value = serde_json::from_str(&saved.values[KEY]).unwrap();
        assert_eq!(new["bank_order"], "bank0_first");
        assert!(new.get("bank0_first").is_none());
        old.as_object_mut().unwrap().remove("bank0_first");
        for (name, value) in old.as_object().unwrap() {
            assert_eq!(new.get(name), Some(value), "{name}");
        }
        let reopened = restore(&saved);
        assert_eq!(
            Preferences::capture(reopened.state()),
            Preferences::capture(h.state())
        );
    }

    #[test]
    fn shutdown_settings_restore_at_startup_without_documents_colors_or_transient_state() {
        let (dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
        h.key_press_modifiers(egui::Modifiers::CTRL, egui::Key::Num7);
        h.run();
        assert_eq!(h.state().block_hotkeys.digit(0), Some(7));
        let editor = h.state_mut();
        editor.dark = true;
        editor.event_ui.mode = true;
        editor.layers.options.swap_bounds = true;
        editor.grid = false;
        editor.rulers = true;
        editor.sidebar_right = true;
        editor.zoom = true.into();
        editor.ids = true;
        editor.hex = true;
        editor.event_ui.game_boy = true;
        editor.event_ui.show = false;
        editor.event_ui.warp_ids = false;
        editor.event_ui.auto_load = false;
        editor.auto_special_palettes = false;
        editor.auto_roof_colors = false;
        editor.show_priority = false;
        editor.monochrome = true;
        editor.preferred_palette = Some(PaletteSet::Custom);
        editor.allow_256 = true;
        editor.drag_and_drop = false;
        editor.overworld_map_size = 4096;
        editor.blockset_print = printing::BlocksetPrint {
            layout: polished_map_core::BlocksetLayout::Wrapped,
            grid: false,
            ids: true,
        };
        editor.print_options = polished_map_core::PrintOptions {
            grid: true,
            ids: true,
            priority: true,
            events: true,
            warp_ids: true,
        };
        editor.roof_palette_layout = RoofPaletteLayout::MornDayNiteCustom;
        editor.resize_anchor = ResizeAnchor::BottomRight;
        let palettes = editor
            .loaded
            .as_mut()
            .unwrap()
            .tileset
            .as_mut()
            .unwrap()
            .palettes_mut();
        palettes
            .apply_batch(&[PaletteCommand::SetRgb {
                slot: ColorSlot {
                    set: PaletteSet::Custom,
                    palette: 0,
                    hue: 0,
                },
                rgb: [17, 34, 51],
            }])
            .unwrap();
        palettes.select(PaletteSet::Custom);
        editor.copy_block();
        editor.apply(Command::Paint {
            points: vec![Point { x: 0, y: 0 }],
            block: 1,
        });
        editor.canvas_scroll = Vec2::new(250.0, 90.0);
        editor.prepare_resize();
        let mut storage = MemoryStorage::default();
        eframe::App::save(editor, &mut storage);
        assert_eq!(storage.writes, 1);
        let value: serde_json::Value = serde_json::from_str(&storage.values[KEY]).unwrap();
        let recent = dir.path().join("Map.2x1.blk").canonicalize().unwrap();
        let mut expected = release_settings(&recent);
        expected.as_object_mut().unwrap().remove("bank0_first");
        expected["bank_order"] = "bank1_first".into();
        expected["appearance"] = "standard".into();
        expected["interface_scale"] = "normal".into();
        expected["layers"] = serde_json::json!({
            "swaps": true, "swap_bounds": true, "overcast": false, "connections": true, "sprites": true
        });
        assert_eq!(value, expected);
        let restored = restore(&storage);
        let editor = restored.state();
        assert_eq!(restored.ctx.theme(), egui::Theme::Dark);
        assert_eq!(
            Preferences::capture(editor),
            Preferences::capture(h.state())
        );
        assert!(editor.loaded.is_none() && editor.block_clipboard.is_none());
        assert_eq!(editor.block_hotkeys.digit(0), None);
        assert_eq!(editor.sidebar_reveal, None);
        assert!(editor.resize_form.is_none() && editor.textures.is_empty());
        assert_eq!(editor.canvas_scroll, Vec2::ZERO);
        assert!(!editor.is_modified() && !editor.palette_document().is_modified());
        assert_eq!(
            editor.palette_document().color_snapshot(),
            PaletteSet::ALL
                .into_iter()
                .map(|set| polished_map_core::PaletteBank::default()
                    .colors(set)
                    .to_vec())
                .collect::<Vec<_>>()
        );
        assert_eq!(storage.writes, 1, "startup does not write preferences");
        assert_eq!(
            std::fs::read(dir.path().join("Map.2x1.blk")).unwrap(),
            [0, 1]
        );
        assert_eq!(
            eframe::App::auto_save_interval(editor),
            std::time::Duration::MAX
        );
        assert!(!eframe::App::persist_egui_memory(editor));
    }

    #[test]
    fn zoom_settings_accept_legacy_toggles_and_preserve_unknown_scales() {
        let mut storage = MemoryStorage::default();
        for (zoom, raw) in [
            (MapZoom::Normal, "false"),
            (MapZoom::Double, "true"),
            (MapZoom::Triple, "300"),
            (MapZoom::Quadruple, "400"),
        ] {
            storage.values.insert(
                KEY.into(),
                format!(r#"{{"version":1,"zoom":{raw},"grid":false}}"#),
            );
            let mut editor = Editor::default();
            editor.restore_preferences(Some(&storage));
            assert!(!editor.grid);
            assert_eq!(editor.zoom, zoom);
            editor.store_preferences(&mut storage);
            let value: serde_json::Value = serde_json::from_str(&storage.values[KEY]).unwrap();
            assert_eq!(value["zoom"].to_string(), raw);
        }
        let future = r#"{"version":1,"zoom":500,"grid":false}"#;
        storage.values.insert(KEY.into(), future.into());
        let mut editor = Editor::default();
        editor.restore_preferences(Some(&storage));
        assert_eq!(editor.zoom, MapZoom::Normal);
        editor.store_preferences(&mut storage);
        assert_eq!(storage.values[KEY], future);
        assert_eq!(storage.writes, 4);
    }

    #[test]
    fn missing_fields_use_source_defaults_and_all_saved_enum_values_round_trip() {
        let mut storage = MemoryStorage::default();
        storage
            .values
            .insert(KEY.into(), r#"{"version":1,"hex":true}"#.into());
        let restored = restore(&storage);
        let editor = restored.state();
        assert!(editor.hex && editor.grid);
        assert_eq!(editor.blockset_print, printing::BlocksetPrint::default());
        assert!(!editor.dark && !editor.rulers && !editor.zoom.enlarged() && !editor.ids);
        assert!(!editor.event_ui.mode && !editor.event_ui.game_boy);
        assert!(editor.event_ui.show && editor.event_ui.warp_ids && editor.event_ui.auto_load);
        assert!(editor.layers.options.sprites && editor.layers.options.swaps);
        assert!(!editor.layers.options.swap_bounds);
        assert!(editor.auto_special_palettes && editor.auto_roof_colors);
        assert!(!editor.allow_priority);
        assert!(!editor.monochrome && !editor.allow_256);
        assert!(editor.drag_and_drop);
        assert_eq!(editor.overworld_map_size, 1300);
        assert!(editor.show_priority);
        assert_eq!(
            editor.print_options,
            polished_map_core::PrintOptions::default()
        );
        assert_eq!(editor.palette_document().selected(), PaletteSet::Day);
        assert_eq!(editor.roof_palette_layout, RoofPaletteLayout::DayNite);
        assert_eq!(editor.resize_anchor, ResizeAnchor::Center);
        drop(restored);
        for layout in [
            RoofPaletteLayout::Custom,
            RoofPaletteLayout::DayNite,
            RoofPaletteLayout::MornDayNite,
            RoofPaletteLayout::DayNiteCustom,
            RoofPaletteLayout::MornDayNiteCustom,
        ] {
            for set in PaletteSet::ALL {
                for anchor in ResizeAnchor::ALL {
                    let mut editor = Editor {
                        roof_palette_layout: layout,
                        resize_anchor: anchor,
                        ..Default::default()
                    };
                    editor.unloaded_palettes.select(set);
                    eframe::App::save(&mut editor, &mut storage);
                    let mut next = Editor::default();
                    next.restore_preferences(Some(&storage));
                    assert_eq!(next.roof_palette_layout, layout);
                    assert_eq!(next.resize_anchor, anchor);
                    assert_eq!(next.palette_document().selected(), set);
                }
            }
        }
    }

    #[test]
    fn malformed_oversized_and_future_records_are_preserved_instead_of_overwritten() {
        for raw in [
            "{".into(),
            r#"{"version":2,"hex":true}"#.into(),
            r#"{"version":1,"grid":"yes"}"#.into(),
            r#"{"version":1,"palette_set":"unknown"}"#.into(),
            r#"{"version":1,"roof_layout":99}"#.into(),
            r#"{"version":1,"resize_anchor":"sideways"}"#.into(),
            r#"{"version":1,"new_feature":true}"#.into(),
            r#"{"print_options":{"grid":"yes"}}"#.into(),
            r#"{"print_options":{"future":true}}"#.into(),
            r#"{"overworld_map_size":0}"#.into(),
            r#"{"overworld_map_size":4097}"#.into(),
            r#"{"overworld_map_size":65536}"#.into(),
            r#"{"recent_maps":[{"utf8":""}]}"#.into(),
            r#"{"recent_maps":[{"utf8":"a"},{"utf8":"a"}]}"#.into(),
            " ".repeat(MAX_BYTES + 1),
        ] {
            let mut storage = MemoryStorage::default();
            storage.values.insert(KEY.into(), raw.clone());
            storage.values.insert("unrelated".into(), "keep".into());
            let mut restored = restore(&storage);
            assert_eq!(
                Preferences::capture(restored.state()),
                Preferences::default()
            );
            assert!(!restored.state().preferences_writable);
            assert!(restored.state().status.contains("preserving"));
            restored.state_mut().hex = true;
            // Release the storage reference before the restored editor saves its settings.
            let mut editor = std::mem::take(restored.state_mut());
            drop(restored);
            eframe::App::save(&mut editor, &mut storage);
            assert_eq!(storage.writes, 0);
            assert_eq!(storage.values[KEY], raw);
            assert_eq!(storage.values["unrelated"], "keep");
        }
    }

    #[test]
    fn opacity_preference_survives_failed_startup_application_and_tracks_accepted_changes() {
        let mut storage = MemoryStorage::default();
        storage
            .values
            .insert(KEY.into(), r#"{"version":1,"transparent":true}"#.into());
        let mut h = restore(&storage);
        h.state_mut().dispatch_transparency(|opacity| {
            assert_eq!(opacity, polished_map_platform::WindowOpacity::Transparent);
            Err(polished_map_platform::OpacityError::Unsupported(
                "unsupported desktop",
            ))
        });
        let mut editor = std::mem::take(h.state_mut());
        drop(h);
        eframe::App::save(&mut editor, &mut storage);
        let saved: serde_json::Value = serde_json::from_str(&storage.values[KEY]).unwrap();
        assert_eq!(
            saved["transparent"], true,
            "keep intent when changing desktop backends"
        );
        let mut h = restore(&storage);
        h.state_mut().dispatch_transparency(|_| Ok(()));
        h.state_mut().transparency.toggle();
        h.state_mut().dispatch_transparency(|opacity| {
            assert_eq!(opacity, polished_map_platform::WindowOpacity::Opaque);
            Ok(())
        });
        let mut editor = std::mem::take(h.state_mut());
        drop(h);
        eframe::App::save(&mut editor, &mut storage);
        let saved: serde_json::Value = serde_json::from_str(&storage.values[KEY]).unwrap();
        assert_eq!(saved["transparent"], false);
        let mut h = restore(&storage);
        h.state_mut()
            .dispatch_transparency(|_| panic!("opaque startup should not touch native styles"));
    }

    #[test]
    fn long_recent_paths_restore_without_opening_files_and_clear_survives_restart() {
        let mut editor = Editor::default();
        // Ten long paths exceed 16 KiB. Restore the paths without file access so that
        // disconnected drives work.
        for i in 0..10 {
            editor
                .recent_maps
                .remember(format!("{i}/{}/Map.blk", "a".repeat(4000)).into());
        }
        let mut storage = MemoryStorage::default();
        eframe::App::save(&mut editor, &mut storage);
        assert!(storage.values[KEY].len() > 16 * 1024);
        let mut restored = restore(&storage);
        assert_eq!(restored.state().recent_maps, editor.recent_maps);
        assert!(restored.state().loaded.is_none() && restored.state().open_form.is_none());
        let mut editor = std::mem::take(restored.state_mut());
        drop(restored);
        editor.recent_maps = recent_maps::RecentMaps::default();
        eframe::App::save(&mut editor, &mut storage);
        let next = restore(&storage);
        assert_eq!(next.state().recent_maps, recent_maps::RecentMaps::default());
    }
}

fn read_bank_order<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<polished_map_core::attributed::BankOrder, D::Error> {
    use polished_map_core::attributed::BankOrder;
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Stored {
        Order(BankOrder),
        Legacy(Option<bool>),
    }
    Ok(match Stored::deserialize(deserializer)? {
        Stored::Order(order) => order,
        Stored::Legacy(Some(true)) => BankOrder::Bank0First,
        Stored::Legacy(_) => BankOrder::Bank1First,
    })
}
#[test]
fn previous_bank_settings_and_contiguous_order_round_trip() {
    use polished_map_core::attributed::BankOrder;
    for (record, expected) in [
        (r#"{"bank0_first":true}"#, BankOrder::Bank0First),
        (r#"{"bank0_first":false}"#, BankOrder::Bank1First),
        (r#"{"bank_order":"contiguous"}"#, BankOrder::Contiguous),
    ] {
        let prefs: Preferences = serde_json::from_str(record).unwrap();
        assert_eq!(prefs.bank_order, expected);
        let json = serde_json::to_string(&prefs).unwrap();
        assert_eq!(
            serde_json::from_str::<Preferences>(&json)
                .unwrap()
                .bank_order,
            expected
        );
    }
}
