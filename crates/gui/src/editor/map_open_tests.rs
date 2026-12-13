use super::*;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use polished_map_core::{ColorSlot, PaletteCommand, PaletteSet};
use std::{
    fs,
    path::Path,
    time::{Duration, Instant},
};

fn open(h: &mut Harness<'_, Editor>, path: &Path) {
    h.state_mut().prepare_open(path.to_owned());
    let form = h.state_mut().open_form.as_mut().unwrap();
    form.root = path.parent().unwrap().to_string_lossy().into_owned();
    form.tileset = "demo".into();
    form.resolve_storage();
    form.width = 2;
    form.height = 1;
    h.run();
    h.get_by_label("Open map").click();
    // Dispatch once: the active worker legitimately requests more frames than
    // Harness::run's settling budget. Wait for its completion below instead.
    h.step();
    let deadline = Instant::now() + Duration::from_secs(5);
    while h.state().loading.is_some() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
        h.step();
    }
    assert!(h.state().loading.is_none(), "open worker timed out");
    h.run();
}

#[test]
fn open_size_selector_changes_ambiguous_dimensions_and_loads_without_metadata() {
    for extension in ["blk", "MAP"] {
        let (dir, mut h) = tileset_editor_tests::fixture(false, false);
        let path = dir.path().join(format!("Shared.{extension}"));
        let bytes = if extension == "blk" {
            vec![0, 1, 0, 1, 0, 1]
        } else {
            b"\tdb 0, 1, 0, 1, 0, 1 ; six decoded bytes\n".to_vec()
        };
        fs::write(&path, &bytes).unwrap();
        h.state_mut().prepare_open(path.clone());
        let form = h.state_mut().open_form.as_mut().unwrap();
        form.tileset = "demo".into();
        form.resolve_storage();
        assert_eq!((form.width, form.height), (3, 2));
        h.run();
        assert!(h.query_by_label("Width").is_none());
        assert!(h.query_by_label("(6 B)").is_some());
        h.get_by_label("Size").click();
        h.run();
        h.get_by_label("2 x 3").click();
        h.run();
        let form = h.state().open_form.as_ref().unwrap();
        assert_eq!((form.width, form.height), (2, 3));
        h.get_by_label("Open map").click();
        h.step();
        let deadline = Instant::now() + Duration::from_secs(5);
        while h.state().loading.is_some() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
            h.step();
        }
        h.run();
        assert!(h.state().loading.is_none());
        assert!(h.state().error.is_none(), "{:?}", h.state().error);
        let map = h.state().loaded.as_ref().unwrap().document.map();
        assert_eq!((map.width(), map.height()), (2, 3));
        assert_eq!(map.blocks(), &[0, 1, 0, 1, 0, 1]);
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
}

#[test]
fn open_size_options_use_metadata_or_free_spinners_and_cancel_preserves_edits() {
    let (dir, mut h) = tileset_editor_tests::fixture(false, false);
    h.state_mut().apply(Command::Paint {
        points: vec![Point { x: 0, y: 0 }],
        block: 0,
    });
    let original_path = h
        .state()
        .loaded
        .as_ref()
        .unwrap()
        .document
        .path()
        .to_owned();
    for (name, count, expected, dropdown) in [
        ("Unknown.blk", 90, (10, 9), true),
        ("Explicit.2x2.blk", 6, (2, 2), true),
        ("Empty.blk", 0, (10, 9), false),
        ("Prime.blk", 257, (10, 9), false),
    ] {
        let path = dir.path().join(name);
        fs::write(&path, vec![0; count]).unwrap();
        h.state_mut().prepare_open(path);
        h.run();
        let form = h.state().open_form.as_ref().unwrap();
        assert_eq!((form.width, form.height), expected);
        assert_eq!(h.query_by_label("Size").is_some(), dropdown);
        assert_eq!(h.query_by_label("Width").is_some(), !dropdown);
        h.get_by_label("Cancel").click();
        h.run();
        let doc = &h.state().loaded.as_ref().unwrap().document;
        assert_eq!(doc.path(), original_path);
        assert!(doc.map().can_undo());
    }
    h.state_mut().prepare_new_in(dir.path().to_owned());
    h.run();
    let form = h.state().open_form.as_ref().unwrap();
    assert_eq!((form.width, form.height), (10, 9));
    assert!(h.query_by_label("Size").is_none());
    assert!(h.query_by_label("Width").is_some());
}

#[test]
fn open_asset_selectors_use_numbered_labels_default_roof_and_root_refresh() {
    let (dir, mut h) = tileset_editor_tests::fixture(false, false);
    let root = dir.path();
    fs::create_dir_all(root.join("constants")).unwrap();
    fs::write(
        root.join("constants/tileset_constants.asm"),
        "\tconst TILESET_JOHTO\n",
    )
    .unwrap();
    fs::write(root.join("gfx/tilesets/01.2bpp"), [0; 16]).unwrap();
    fs::create_dir_all(root.join("gfx/tilesets/roofs")).unwrap();
    fs::write(root.join("gfx/tilesets/roofs/roof2.2bpp"), [0; 144]).unwrap();
    let path = root.join("Shared.2x1.johto.blk");
    fs::write(&path, [0, 0]).unwrap();
    h.state_mut().prepare_open(path);
    h.run();
    let form = h.state().open_form.as_ref().unwrap();
    assert_eq!(form.tileset, "01");
    assert!(form.roof.is_empty());
    h.get_by_role_and_label(egui::Role::ComboBox, "Tileset")
        .click();
    h.run();
    assert!(h.query_by_label("01: JOHTO").is_some());
    h.get_by_label("demo").click();
    h.run();
    assert_eq!(h.state().open_form.as_ref().unwrap().tileset, "demo");
    h.get_by_role_and_label(egui::Role::ComboBox, "Roof")
        .click();
    h.run();
    h.get_by_label("roof2").click();
    h.run();
    assert_eq!(h.state().open_form.as_ref().unwrap().roof, "roof2");
    h.get_by_role_and_label(egui::Role::ComboBox, "Roof")
        .click();
    h.run();
    h.get_by_label("(none)").click();
    h.run();
    assert!(h.state().open_form.as_ref().unwrap().roof.is_empty());
    // A root change cannot submit choices from the previous project.
    let other = tempfile::tempdir().unwrap();
    h.state_mut().open_form.as_mut().unwrap().root = other.path().to_string_lossy().into_owned();
    h.run();
    assert!(h.get_by_label("Open map").accesskit_node().is_disabled());
    h.get_by_label("Reload project options").click();
    h.run();
    assert!(h.get_by_label("Open map").accesskit_node().is_disabled());
    assert!(
        h.get_by_role_and_label(egui::Role::ComboBox, "Roof")
            .accesskit_node()
            .is_disabled()
    );
    assert!(h.state().open_form.as_ref().unwrap().tilesets.is_empty());
    h.get_by_label("Cancel").click();
    h.run();
    h.state_mut().prepare_new_in(root.to_owned());
    h.run();
    assert_eq!(h.state().open_form.as_ref().unwrap().tileset, "01");
    assert!(h.state().open_form.as_ref().unwrap().roof.is_empty());
}

#[test]
fn oversized_map_warns_after_palette_choice_and_acknowledgment_publishes_only_the_prefix() {
    #[cfg(feature = "visual-tests")]
    let mut snapshots = egui_kittest::SnapshotResults::new();
    for (extension, key) in [
        ("blk", None),
        ("blk", Some(egui::Key::Enter)),
        ("MAP", Some(egui::Key::Escape)),
    ] {
        let (dir, mut h) = tileset_editor_tests::fixture(false, false);
        h.state_mut().apply(Command::Paint {
            points: vec![Point { x: 0, y: 0 }],
            block: 1,
        });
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
        let palette_hash = h.state().palette_document().content_hash();
        let before = h
            .state()
            .loaded
            .as_ref()
            .unwrap()
            .document
            .path()
            .to_owned();
        let history = h.state().recent_maps.clone();
        let path = dir.path().join(format!("Trailing.2x1.{extension}"));
        let bytes = if extension == "blk" {
            vec![1, 0, 1, 1]
        } else {
            b"\tdb $01, $00, $01, $01 ; preserve\n".to_vec()
        };
        fs::write(&path, &bytes).unwrap();
        open(&mut h, &path);
        assert!(h.state().pending_open.is_some() && h.state().pending_map_warning.is_none());
        h.get_by_label("Skip").click();
        h.run();
        assert!(h.state().error.is_none(), "{:?}", h.state().error);
        let warning = h.state().pending_map_warning.as_deref().unwrap();
        assert!(warning.contains(&format!(
            "Trailing.2x1.{extension} contains 4 decoded blocks"
        )));
        assert!(warning.contains("2 × 1 dimensions require 2"));
        assert_eq!(h.state().loaded.as_ref().unwrap().document.path(), before);
        assert_eq!(h.state().recent_maps, history);
        assert_eq!(
            h.state().loaded.as_ref().unwrap().document.map().blocks(),
            [1, 1]
        );
        assert!(h.state().loaded.as_ref().unwrap().document.map().can_undo());
        assert!(h.get_by_label("File").accesskit_node().is_disabled());
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
        h.run();
        assert_eq!(
            h.state().loaded.as_ref().unwrap().document.map().blocks(),
            [1, 1]
        );
        assert_eq!(fs::read(&path).unwrap(), bytes);
        #[cfg(feature = "visual-tests")]
        if key.is_none() {
            h.remove_cursor();
            h.run();
            snapshots.add(h.try_snapshot("map-length-warning"));
        }
        if let Some(key) = key {
            h.key_press(key);
        } else {
            h.get_by_label("OK").click();
        }
        h.run();
        assert!(h.state().pending_map_warning.is_none() && h.state().pending_open.is_none());
        let map = h.state().loaded.as_ref().unwrap().document.map();
        assert_eq!(map.blocks(), [1, 0]);
        assert!(!map.is_modified() && !map.can_undo());
        assert_ne!(h.state().recent_maps, history);
        assert_eq!(h.state().palette_document().content_hash(), palette_hash);
        assert!(h.state().palette_document().is_modified());
        assert_eq!(fs::read(&path).unwrap(), bytes);
        if extension == "blk" {
            // Main_Window::save_map(false) leaves a clean map alone, then
            // writes the dimension-sized prefix after an actual edit.
            h.state_mut().save_map();
            h.run();
            assert_eq!(fs::read(&path).unwrap(), bytes);
            h.state_mut().apply(Command::Paint {
                points: vec![Point { x: 0, y: 0 }],
                block: 0,
            });
            h.state_mut().save_map();
            h.run();
            assert_eq!(fs::read(&path).unwrap(), [0, 0]);
            assert!(h.state().error.is_none());
        }
        assert!(h.state().pending_map_warning.is_none());
    }
    #[cfg(feature = "visual-tests")]
    snapshots.unwrap();
}

#[test]
fn size_warning_identifies_asm_declarations_and_explicit_overrides() {
    let path = Path::new("project/maps/Town.ablk");
    let metadata = polished_map_project::MapMetadata {
        root: Some("project".into()),
        dimensions_source: Some("project/constants/map_constants.asm".into()),
        dimensions: Some((2, 3)),
        ..Default::default()
    };
    let message = map_loading::size_message(path, &metadata, (3, 3), 8);
    assert!(message.contains("Town.ablk contains 8 decoded blocks"));
    assert!(message.contains("selected 3 × 3 dimensions require 9"));
    assert!(message.contains("map_constants.asm declares 2 × 3"));
}

#[test]
fn short_map_preserves_the_current_document_and_exact_length_opens_without_warning() {
    let (dir, mut h) = tileset_editor_tests::fixture(false, false);
    let before = h
        .state()
        .loaded
        .as_ref()
        .unwrap()
        .document
        .path()
        .to_owned();
    let history = h.state().recent_maps.clone();
    let path = dir.path().join("Next.2x1.blk");
    fs::write(&path, [1]).unwrap();
    open(&mut h, &path);
    assert!(
        h.state()
            .error
            .as_ref()
            .unwrap()
            .contains("Next.2x1.blk contains 1 decoded block")
    );
    assert!(h.state().pending_open.is_none() && h.state().pending_map_warning.is_none());
    assert_eq!(h.state().loaded.as_ref().unwrap().document.path(), before);
    assert_eq!(h.state().recent_maps, history);
    h.get_by_label("OK").click();
    h.run();
    fs::write(&path, [1, 0]).unwrap();
    open(&mut h, &path);
    assert!(h.state().error.is_none() && h.state().pending_map_warning.is_none());
    assert!(h.state().pending_open.is_none());
    assert_eq!(
        h.state().loaded.as_ref().unwrap().document.map().blocks(),
        [1, 0]
    );
    assert_eq!(fs::read(&path).unwrap(), [1, 0]);
}
