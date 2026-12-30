use super::*;
use eframe::Storage;
use egui_kittest::Harness;

fn restore(storage: &dyn Storage) -> Harness<'_, Editor> {
    Harness::builder().build_eframe(|cc| {
        cc.storage = Some(storage);
        Editor::new(cc)
    })
}

#[test]
fn the_desktop_id_is_independent_of_the_map_format() {
    let viewport = NativeStartup::discover_ng().viewport();
    assert_eq!(
        viewport.app_id.as_deref(),
        Some("io.github.vulcandth.PolishedMapNG")
    );
    assert_eq!(KEY, "editor.preferences");
}

#[test]
fn preferences_survive_restart_with_both_capability_sets_and_separate_identity() {
    let mut storage = tests::MemoryStorage::default();
    storage.set_string(CLASSIC_KEY, r#"{"dark":true,"monochrome":true}"#.into());
    storage.set_string(PLUSPLUS_KEY, r#"{"allow_512":true}"#.into());
    let original_master = storage.get_string(CLASSIC_KEY);
    let original_plus = storage.get_string(PLUSPLUS_KEY);
    let mut h = restore(&storage);
    assert!(!h.state().dark && !h.state().monochrome && !h.state().allow_512);
    let editor = h.state_mut();
    editor.monochrome = true; // A temporary fallback must leave the preference unchanged.
    assert!(!Preferences::capture(editor).monochrome);
    editor.allow_256 = true;
    editor.allow_512 = true;
    editor.allow_priority = true;
    editor.meta128 = true;
    editor.bank_order = polished_map_core::attributed::BankOrder::Bank0First;
    editor.recent_maps.remember("master.blk".into());
    editor.recent_maps.remember("plus.ablk".into());
    // Use the same application key after a save of an attributed map.
    editor.unloaded_palettes = polished_map_project::attributed::PaletteDocument::default().into();
    assert!(editor.storage() == documents::Storage::BlockOccurrences);
    let expected = Preferences::capture(editor);
    let mut editor = std::mem::take(h.state_mut());
    drop(h);
    eframe::App::save(&mut editor, &mut storage);
    assert_eq!(storage.get_string(CLASSIC_KEY), original_master);
    assert_eq!(storage.get_string(PLUSPLUS_KEY), original_plus);
    assert!(storage.get_string(KEY).is_some());
    let h = restore(&storage);
    assert_eq!(Preferences::capture(h.state()), expected);
    assert!(h.state().loaded.is_none());
}

#[test]
fn last_palette_survives_theme_changes_restart_and_cached_storage_switches() {
    for selected in PaletteSet::ALL {
        let mut storage = tests::MemoryStorage::default();
        let mut h = restore(&storage);
        h.state_mut().unloaded_palettes.select(selected);
        h.state_mut().inactive_palettes =
            Some(polished_map_project::attributed::PaletteDocument::default().into());
        h.key_press(egui::Key::F9);
        h.run();
        assert!(h.state().dark);
        assert_eq!(h.state().palette_document().selected(), selected);
        assert_eq!(
            h.state()
                .palettes_for_open(documents::Storage::BlockOccurrences)
                .selected(),
            selected
        );
        let mut editor = std::mem::take(h.state_mut());
        drop(h);
        eframe::App::save(&mut editor, &mut storage);
        let h = restore(&storage);
        assert!(h.state().dark);
        assert_eq!(h.state().palette_document().selected(), selected);
    }
}

const CLASSIC_KEY: &str = "polished-map-ng.preferences";
const PLUSPLUS_KEY: &str = "polished-map-ng-plusplus.preferences";

#[test]
fn interface_scale_round_trips_without_changing_zoom_or_project_colors() {
    let storage = tests::MemoryStorage::default();
    let original = restore(&storage);
    assert_eq!(original.state().interface_scale, interface::Scale::Normal);
    drop(original);
    for scale in interface::Scale::ALL {
        let mut h = restore(&storage);
        h.state_mut().zoom = MapZoom::Double;
        let ctx = h.ctx.clone();
        h.state_mut().select_scale(&ctx, scale);
        h.run();
        let mut saved = tests::MemoryStorage::default();
        h.state_mut().store_preferences(&mut saved);
        let mut h = restore(&saved);
        h.run();
        assert_eq!(h.state().interface_scale, scale);
        assert_eq!(h.ctx.zoom_factor(), scale.factor());
        assert_eq!(h.state().zoom, MapZoom::Double);
        assert_eq!(h.state().palette_document().selected(), PaletteSet::Day);
    }
}

#[test]
fn theme_styles_apply_to_both_modes_and_survive_a_restart() {
    use egui_kittest::kittest::Queryable;
    let mut storage = tests::MemoryStorage::default();
    for appearance in interface::Appearance::ALL.into_iter().rev() {
        let mut h = restore(&storage);
        h.run();
        let colors = h.state().palette_document().color_snapshot();
        h.get_by_label("View").click();
        h.run();
        h.get_by_label("Theme Style").hover();
        h.run();
        h.get_by_label(appearance.label()).click();
        h.run();
        assert_eq!(h.state().appearance, appearance);
        assert_eq!(
            interface::high_contrast(&h.ctx),
            appearance == interface::Appearance::HighContrast
        );
        assert!(!h.ctx.any_popup_open());
        let mut next = tests::MemoryStorage::default();
        for _ in 0..2 {
            h.key_press(egui::Key::F9);
            h.run();
            assert_eq!(h.state().palette_document().color_snapshot(), colors);
            h.state_mut().store_preferences(&mut next);
            let mut restarted = restore(&next);
            restarted.run();
            assert_eq!(restarted.state().appearance, appearance);
            assert_eq!(restarted.state().dark, h.state().dark);
            // The harness applies its own theme after construction. Check both installed styles.
            for theme in [egui::Theme::Light, egui::Theme::Dark] {
                assert_eq!(
                    h.ctx.style_of(theme).visuals,
                    restarted.ctx.style_of(theme).visuals
                );
            }
        }
        drop(h);
        storage = next;
    }
}
