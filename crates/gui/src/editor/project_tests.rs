//! Test project and format detection through Open, New and the load workers.
use super::*;
use documents::Storage;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use polished_map_core::{ColorSlot, PaletteCommand, PaletteSet};
use std::{fs, path::Path};

mod collisions;
mod gestures;
mod marks;
mod real_assets;
mod swap_bounds;

const PINNED_PROJECTS: [(&str, &str, &str, Storage); 5] = [
    (
        "POLISHED_MAP_POKERED",
        "PalletTown",
        "blk",
        Storage::TilePaletteMap,
    ),
    (
        "POLISHED_MAP_POKEYELLOW",
        "PalletTown",
        "blk",
        Storage::TilePaletteMap,
    ),
    (
        "POLISHED_MAP_POKEGOLD",
        "NewBarkTown",
        "blk",
        Storage::TilePaletteMap,
    ),
    (
        "POLISHED_MAP_POKECRYSTAL",
        "NewBarkTown",
        "blk",
        Storage::TilePaletteMap,
    ),
    (
        "POLISHED_CRYSTAL_FIXTURE",
        "NewBarkTown",
        "ablk",
        Storage::BlockOccurrences,
    ),
];

fn editor() -> Harness<'static, Editor> {
    editor_at_scale(1.0)
}

fn editor_at_scale(scale: f32) -> Harness<'static, Editor> {
    Harness::builder()
        .with_pixels_per_point(scale)
        .with_size(Vec2::new(800.0, 600.0))
        .with_max_steps(16)
        .with_theme(egui::Theme::Light)
        .build_eframe(|cc| Editor::new(cc))
}

/// Create a directory alias without Windows Developer Mode.
#[cfg(any(unix, windows))]
pub(super) fn link_directory(target: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    {
        let output = std::process::Command::new("cmd.exe")
            .args(["/D", "/C", "mklink", "/J"])
            .arg(link.components().collect::<PathBuf>())
            .arg(target.components().collect::<PathBuf>())
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }
}

fn fixture() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    for name in ["gfx/tilesets", "data/tilesets", "maps"] {
        fs::create_dir_all(root.join(name)).unwrap();
    }
    fs::write(root.join("main.asm"), "; mixed-format project\n").unwrap();
    for (map, tileset, extension) in [("Classic", "classic", "blk"), ("Modern", "modern", "ablk")] {
        fs::write(
            root.join(format!("{map}.2x1.{tileset}.{extension}")),
            [0, 1],
        )
        .unwrap();
        fs::write(
            root.join(format!("gfx/tilesets/{tileset}.2bpp")),
            [0, 255].repeat(8 * 16),
        )
        .unwrap();
        fs::write(
            root.join(format!("data/tilesets/{tileset}_metatiles.bin")),
            [[0; 16], [1; 16]].concat(),
        )
        .unwrap();
        fs::write(
            root.join(format!("maps/{map}.asm")),
            "\twarp 0, 0, 1, OTHER\n\tpokemon_event 1, 0, PIKACHU\n",
        )
        .unwrap();
    }
    fs::write(
        root.join("gfx/tilesets/classic_palette_map.asm"),
        "\ttilepal 0, GRAY, RED, GREEN, TEXT\n",
    )
    .unwrap();
    fs::write(
        root.join("data/tilesets/modern_attributes.bin"),
        [[0; 16], [1; 16]].concat(),
    )
    .unwrap();
    dir
}

fn submit(h: &mut Harness<'_, Editor>) {
    h.run();
    h.key_press(egui::Key::Enter);
    h.step();
    map_loading::wait_for_load(h);
}

fn open(h: &mut Harness<'_, Editor>, path: &Path, storage: Storage) {
    h.state_mut().prepare_open(path.into());
    let form = h.state().open_form.as_ref().unwrap_or_else(|| {
        panic!(
            "{}: expected Open options, got {:?}",
            path.display(),
            h.state().error
        )
    });
    assert!(form.ready(), "{:?}", form.detection_error);
    assert!(form.storage == storage);
    submit(h);
    // For edited palettes in the cache, keep the usual import prompt.
    for _ in 0..4 {
        if h.state().pending_open.is_none() {
            break;
        }
        h.get_by_label("Skip").click();
        h.run();
    }
    assert!(h.state().error.is_none(), "{:?}", h.state().error);
    assert!(
        h.state().storage() == storage,
        "{}: status={}, pending={}, warning={:?}, form={}",
        path.display(),
        h.state().status,
        h.state().pending_open.is_some(),
        h.state().pending_map_warning,
        h.state().open_form.is_some()
    );
    assert!(
        h.state()
            .last_window_title
            .as_ref()
            .unwrap()
            .contains("Polished Map NG")
    );
}

fn color(h: &mut Harness<'_, Editor>, rgb: [u8; 3]) {
    let ctx = h.ctx.clone();
    let mut palettes = h.state().palette_document().to_owned();
    palettes
        .apply_batch(&[PaletteCommand::SetRgb {
            slot: ColorSlot {
                set: PaletteSet::Day,
                palette: 0,
                hue: 1,
            },
            rgb,
        }])
        .unwrap();
    h.state_mut().commit_palettes(&ctx, palettes).unwrap();
}

#[test]
fn ng_history_tracks_attributed_drafts_and_clears_on_reopen() {
    let mut h = editor();
    let dir = fixture();
    let ctx = h.ctx.clone();
    open(
        &mut h,
        &dir.path().join("Modern.2x1.modern.ablk"),
        Storage::BlockOccurrences,
    );
    assert!(h.state_mut().apply_block_commands(
        &ctx,
        &[polished_map_core::BlockCommand::Copy { from: 0, to: 1 }]
    ));
    h.state_mut().test_tile_edit(&ctx, false);
    color(&mut h, [24, 32, 88]);
    for _ in 0..3 {
        h.state_mut().navigate_history(&ctx, false);
    }
    assert!(!h.state().palette_document().is_modified());
    assert!(!h.state().is_modified());
    assert!(h.state().can_history(true));
    open(
        &mut h,
        &dir.path().join("Classic.2x1.classic.blk"),
        Storage::TilePaletteMap,
    );
    assert!(!h.state().can_history(true));
}

fn choose_tileset(h: &mut Harness<'_, Editor>, from: &str, to: &str) {
    h.state_mut().request_tileset_change();
    h.run();
    h.get_by_label(from).click();
    h.run();
    h.get_by_label(to).scroll_to_me();
    h.run();
    h.get_by_label(to).click();
    h.run();
    choice_preview::wait_for_preview(h);
    h.get_by_label("Selected graphics preview");
    h.get_by_label("OK").click();
    h.run();
}

#[test]
fn native_print_copy_works_after_automatic_storage_changes() {
    let dir = fixture();
    let mut h = editor();
    for (filename, storage) in [
        ("Classic.2x1.classic.blk", Storage::TilePaletteMap),
        ("Modern.2x1.modern.ablk", Storage::BlockOccurrences),
    ] {
        open(&mut h, &dir.path().join(filename), storage);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::P);
        h.run();
        assert!(h.state().print_form.is_some());
        // egui-winit converts Ctrl+C or Cmd+C to Copy. The key and modifier releases can
        // arrive in the same frame.
        h.input_mut().events.extend([
            egui::Event::Copy,
            egui::Event::Key {
                key: egui::Key::C,
                physical_key: Some(egui::Key::C),
                pressed: false,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            },
            egui::Event::ModifiersChanged(egui::Modifiers::NONE),
        ]);
        h.run();
        assert!(
            h.state().print_request.is_some(),
            "native Print Copy ignored"
        );
        assert!(h.state().print_form.is_some());
        assert!(h.state().block_clipboard.is_none());
        assert!(!h.state().is_modified());
        h.state_mut().print_request = None;
        h.state_mut().print_form = None;
    }
}

#[test]
fn tileset_change_adapts_both_ways_preserving_map_events_and_palette_sessions() {
    let dir = fixture();
    let root = dir.path();
    let mut h = editor();
    let path = root.join("Classic.2x1.classic.blk");
    open(&mut h, &path, Storage::TilePaletteMap);
    color(&mut h, [17, 34, 51]);
    let classic_colors = h.state().palette_document().color_snapshot();
    h.state_mut().apply(Command::Paint {
        points: vec![Point { x: 0, y: 0 }],
        block: 1,
    });
    h.state_mut()
        .loaded
        .as_mut()
        .unwrap()
        .document
        .map_mut()
        .undo();
    let events = h
        .state_mut()
        .loaded
        .as_mut()
        .unwrap()
        .events
        .as_mut()
        .unwrap();
    events
        .apply(&[polished_map_core::EventCommand::Move {
            index: 0,
            x: 1,
            y: 0,
        }])
        .unwrap();
    let event_edits = events.script().events().clone();
    choose_tileset(&mut h, "classic", "modern");
    assert!(h.state().error.is_none(), "{:?}", h.state().error);
    assert!(h.state().storage() == Storage::BlockOccurrences);
    color(&mut h, [68, 85, 102]);
    let attributed_colors = h.state().palette_document().color_snapshot();
    let doc = &mut h.state_mut().loaded.as_mut().unwrap().document;
    assert!(doc.map().can_redo());
    doc.map_mut().redo();
    assert_eq!(doc.map().blocks(), [1, 1]);
    assert!(doc.needs_save_as());
    assert!(doc.save().is_err());
    assert_eq!(doc.default_extension(), "ablk");
    choose_tileset(&mut h, "modern", "classic");
    assert!(h.state().error.is_none(), "{:?}", h.state().error);
    assert!(h.state().storage() == Storage::TilePaletteMap);
    assert_eq!(
        h.state().palette_document().color_snapshot(),
        classic_colors
    );
    assert!(h.state().loaded.as_ref().unwrap().document.map().can_undo());
    choose_tileset(&mut h, "classic", "modern");
    assert_eq!(
        h.state().palette_document().color_snapshot(),
        attributed_colors
    );
    let loaded = h.state_mut().loaded.as_mut().unwrap();
    assert_eq!(
        loaded.events.as_ref().unwrap().script().events(),
        &event_edits
    );
    loaded.document.save_as(&root.join("Copy.ablk")).unwrap();
    assert!(!loaded.document.needs_save_as());
    assert_eq!(fs::read(root.join("Copy.ablk")).unwrap(), [1, 1]);
    assert_eq!(fs::read(path).unwrap(), [0, 1]);
    assert_eq!(
        fs::read(root.join("data/tilesets/modern_attributes.bin")).unwrap(),
        [[0; 16], [1; 16]].concat()
    );
}

#[test]
fn palette_swap_data_follows_the_storage_and_the_destination_project() {
    let source = fixture();
    let root = source.path();
    fs::write(
        root.join("gfx/tilesets/bg_tiles.pal"),
        "\tRGB 31,31,31\n\tRGB 16,16,16\n\tRGB 8,8,8\n\tRGB 0,0,0\n".repeat(32),
    )
    .unwrap();
    let script = "\tcallback MAPCALLBACK_CMDQUEUE, Setup\nSetup:\n\tusepaletteswap .List\n\tendcallback\n.List:\n\tpaletteswap 0,2,0,1,PAL_BG_RED,PAL_BG_WATER,NULL\n\tdb -1\n";
    fs::write(root.join("maps/Classic.asm"), script).unwrap();
    let mut h = editor();
    open(
        &mut h,
        &root.join("Classic.2x1.classic.blk"),
        Storage::TilePaletteMap,
    );
    let active =
        |h: &Harness<'_, Editor>| h.state().loaded.as_ref().unwrap().layers.swaps.is_some();
    assert!(!active(&h));
    choose_tileset(&mut h, "classic", "modern");
    assert!(active(&h), "{:?}", h.state().open_palette_warning);
    choose_tileset(&mut h, "modern", "classic");
    assert!(!active(&h));
    choose_tileset(&mut h, "classic", "modern");
    assert!(active(&h));
    let other = fixture();
    let output = other.path().join("Classic.2x1.modern.ablk");
    h.state_mut().save_as_path(output.clone());
    assert!(h.state().error.is_none(), "{:?}", h.state().error);
    assert!(!active(&h));
    assert_eq!(fs::read(&output).unwrap(), [0, 1]);
    assert_eq!(
        fs::read_to_string(root.join("maps/Classic.asm")).unwrap(),
        script
    );
}

#[test]
fn storage_change_save_suggestion_reopens_with_the_selected_assets() {
    let dir = fixture();
    let mut h = editor();
    for (name, from, to, source_profile, target_profile) in [
        (
            "Classic",
            "classic",
            "modern",
            Storage::TilePaletteMap,
            Storage::BlockOccurrences,
        ),
        (
            "Modern",
            "modern",
            "classic",
            Storage::BlockOccurrences,
            Storage::TilePaletteMap,
        ),
    ] {
        let source = dir.path().join(format!(
            "{name}.2x1.{from}.{}",
            source_profile.default_extension()
        ));
        open(&mut h, &source, source_profile);
        h.state_mut().apply(Command::Paint {
            points: vec![Point { x: 0, y: 0 }],
            block: 1,
        });
        choose_tileset(&mut h, from, to);
        let doc = &mut h.state_mut().loaded.as_mut().unwrap().document;
        let suggested = doc.save_path_suggestion();
        doc.save_as(&suggested).unwrap();
        open(&mut h, &suggested, target_profile);
        let doc = &h.state().loaded.as_ref().unwrap().document;
        assert_eq!(doc.metadata().tileset.as_deref(), Some(to));
        assert_eq!(doc.map().blocks(), [1, 1]);
        assert_eq!(doc.save_path_suggestion(), doc.path());
        assert_eq!(fs::read(source).unwrap(), [0, 1]);
    }
}

#[test]
fn compound_tileset_save_suggestion_reopens_without_context_correction() {
    let dir = fixture();
    let root = dir.path();
    fs::rename(
        root.join("gfx/tilesets/modern.2bpp"),
        root.join("gfx/tilesets/modern.common.2bpp"),
    )
    .unwrap();
    fs::write(root.join("gfx/tilesets/common.2bpp"), [0; 16 * 16]).unwrap();
    let source = root.join("Classic.2x1.classic.blk");
    let mut h = editor();
    open(&mut h, &source, Storage::TilePaletteMap);
    h.state_mut().apply(Command::Paint {
        points: vec![Point { x: 0, y: 0 }],
        block: 1,
    });
    choose_tileset(&mut h, "classic", "modern.common");
    let doc = &mut h.state_mut().loaded.as_mut().unwrap().document;
    let suggested = doc.save_path_suggestion();
    assert_eq!(suggested.file_name().unwrap(), "Classic.2x1.modern.ablk");
    doc.save_as(&suggested).unwrap();
    open(&mut h, &suggested, Storage::BlockOccurrences);
    let doc = &h.state().loaded.as_ref().unwrap().document;
    assert_eq!(doc.metadata().tileset.as_deref(), Some("modern.common"));
    assert_eq!(doc.map().blocks(), [1, 1]);
    assert_eq!(fs::read(source).unwrap(), [0, 1]);
}

#[test]
fn failed_cross_storage_tileset_change_preserves_all_live_domains() {
    let dir = fixture();
    let mut h = editor();
    open(
        &mut h,
        &dir.path().join("Classic.2x1.classic.blk"),
        Storage::TilePaletteMap,
    );
    color(&mut h, [17, 34, 51]);
    let colors = h.state().palette_document().color_snapshot();
    h.state_mut().apply(Command::Paint {
        points: vec![Point { x: 0, y: 0 }],
        block: 1,
    });
    fs::write(dir.path().join("data/tilesets/modern_attributes.bin"), [0]).unwrap();
    choose_tileset(&mut h, "classic", "modern");
    assert!(h.state().error.is_some());
    assert!(h.state().storage() == Storage::TilePaletteMap);
    assert_eq!(h.state().palette_document().color_snapshot(), colors);
    assert!(h.state().inactive_palettes.is_none());
    let loaded = h.state().loaded.as_ref().unwrap();
    assert_eq!(loaded.document.map().blocks(), [1, 1]);
    assert!(loaded.document.map().can_undo());
    assert_eq!(loaded.tileset_location().unwrap().1, "classic");
    assert!(!loaded.document.needs_save_as());
}

#[test]
fn cross_storage_change_obeys_unsaved_asset_cancel_and_discard() {
    let dir = fixture();
    let mut h = editor();
    open(
        &mut h,
        &dir.path().join("Classic.2x1.classic.blk"),
        Storage::TilePaletteMap,
    );
    h.state_mut()
        .loaded
        .as_mut()
        .unwrap()
        .tileset
        .as_mut()
        .unwrap()
        .apply_batch(&[polished_map_core::TileCommand::Paint {
            tile: 0,
            points: vec![Point { x: 0, y: 0 }],
            hue: 3,
        }])
        .unwrap();
    h.state_mut().request_tileset_change();
    h.run();
    assert!(h.state().confirm_tileset_change);
    h.get_by_label("Cancel").click();
    h.run();
    assert!(h.state().tileset_choice_form.is_none());
    assert!(
        h.state()
            .loaded
            .as_ref()
            .unwrap()
            .tileset
            .as_ref()
            .unwrap()
            .tileset()
            .is_modified()
    );
    h.state_mut().request_tileset_change();
    h.run();
    h.get_by_label("Change Tileset").click();
    h.run();
    choice_preview::choose_and_accept(&mut h, "classic", "modern");
    assert!(h.state().error.is_none(), "{:?}", h.state().error);
    assert!(h.state().storage() == Storage::BlockOccurrences);
    assert!(!dir.path().join("gfx/tilesets/classic.png").exists());
}

#[test]
fn cross_storage_change_warns_and_keeps_optional_roof_color_failure() {
    let dir = fixture();
    let root = dir.path();
    fs::create_dir_all(root.join("constants")).unwrap();
    fs::create_dir_all(root.join("data/maps")).unwrap();
    fs::write(
        root.join("constants/map_constants.asm"),
        "\tnewgroup\n\tmap_const CLASSIC, 2, 1\n",
    )
    .unwrap();
    fs::write(
        root.join("data/maps/maps.asm"),
        "map Classic, TILESET_CLASSIC, TOWN, SOMEWHERE, 0, 0, PALETTE_DAY\n",
    )
    .unwrap();
    fs::write(root.join("Classic.blk"), [0, 1]).unwrap();
    let mut h = editor();
    h.state_mut().auto_roof_colors = false;
    open(&mut h, &root.join("Classic.blk"), Storage::TilePaletteMap);
    h.state_mut().auto_roof_colors = true;
    choose_tileset(&mut h, "classic", "modern");
    assert!(h.state().error.is_none(), "{:?}", h.state().error);
    assert!(h.state().storage() == Storage::BlockOccurrences);
    assert!(
        h.state()
            .open_palette_warning
            .as_ref()
            .unwrap()
            .contains("Roof colors were not loaded")
    );
    assert_eq!(
        h.state().loaded.as_ref().unwrap().document.map().blocks(),
        [0, 1]
    );
}

#[test]
fn chr_assets_roof_previews_and_reload_use_the_same_source_policy() {
    let dir = fixture();
    let root = dir.path();
    fs::create_dir_all(root.join("MAPDATA")).unwrap();
    let chr = "\tdb 255,0,255,0,255,0,255,0,255,0,255,0,255,0,255,0\n";
    fs::write(root.join("MAPDATA/modern.CHR"), chr.repeat(16)).unwrap();
    fs::remove_file(root.join("gfx/tilesets/modern.2bpp")).unwrap();
    fs::write(root.join("data/tilesets/modern_collision.bin"), [1; 8]).unwrap();
    fs::create_dir_all(root.join("gfx/tilesets/roofs")).unwrap();
    fs::write(root.join("gfx/tilesets/roofs/legacy.CHR"), chr.repeat(9)).unwrap();
    let map = root.join("Modern.2x1.modern.ablk");
    fs::write(&map, [0, 1]).unwrap();
    let mut h = editor();
    open(&mut h, &map, Storage::BlockOccurrences);
    assert!(h.state().can_change_roof());
    h.state_mut().request_roof_change();
    h.run();
    h.get_by_label("(none)").click();
    h.run();
    h.get_by_label("legacy").click();
    h.run();
    choice_preview::wait_for_preview(&mut h);
    h.get_by_label("Selected graphics preview");
    h.get_by_label("OK").click();
    h.run();
    assert!(h.state().error.is_none(), "{:?}", h.state().error);
    h.state_mut().apply(Command::Paint {
        points: vec![Point { x: 0, y: 0 }],
        block: 1,
    });
    let ctx = h.ctx.clone();
    h.state_mut().request_tile_mode_reload(&ctx);
    let loaded = h.state().loaded.as_ref().unwrap();
    let assets = loaded.attributed_assets.as_ref().unwrap();
    assert_eq!(assets.roof.as_ref().unwrap().name(), "legacy");
    assert!(
        assets.tiles.sources()[0]
            .path()
            .ends_with("MAPDATA/modern.CHR")
    );
    assert!(
        assets
            .blocks
            .collision_path()
            .unwrap()
            .ends_with("modern_collision.bin")
    );
    assert_eq!(loaded.document.map().blocks(), [1, 1]);
    assert!(loaded.document.map().can_undo());
    assert!(!root.join("MAPDATA/modern.png").exists());
    assert!(!root.join("gfx/tilesets/roofs/legacy.png").exists());
    // MAPDATA exists, but the selected classic asset is under gfx.
    open(
        &mut h,
        &root.join("Classic.2x1.classic.blk"),
        Storage::TilePaletteMap,
    );
    assert!(!h.state().palette_monochrome());
}

#[test]
fn alternating_documents_preserves_palette_sessions_and_uses_union_events() {
    let dir = fixture();
    let mut h = editor();
    let classic = dir.path().join("Classic.2x1.classic.blk");
    let modern = dir.path().join("Modern.2x1.modern.ablk");
    open(&mut h, &classic, Storage::TilePaletteMap);
    color(&mut h, [17, 34, 51]);
    let classic_colors = h.state().palette_document().color_snapshot();
    open(&mut h, &modern, Storage::BlockOccurrences);
    assert_eq!(
        h.state().palette_document().colors(PaletteSet::Day).len(),
        8
    );
    color(&mut h, [68, 85, 102]);
    let attributed_colors = h.state().palette_document().color_snapshot();
    for (path, storage, colors) in [
        (&classic, Storage::TilePaletteMap, &classic_colors),
        (&modern, Storage::BlockOccurrences, &attributed_colors),
    ] {
        open(&mut h, path, storage);
        assert_eq!(&h.state().palette_document().color_snapshot(), colors);
        let loaded = h.state().loaded.as_ref().unwrap();
        assert_eq!(
            loaded
                .events
                .as_ref()
                .unwrap()
                .script()
                .events()
                .entries()
                .len(),
            2
        );
        assert!(!loaded.document.map().can_undo());
        h.state_mut().apply(Command::Paint {
            points: vec![Point { x: 0, y: 0 }],
            block: 1,
        });
        let target = dir
            .path()
            .join(format!("saved.{}", storage.default_extension()));
        let loaded = h.state_mut().loaded.as_mut().unwrap();
        loaded.document.save_as(&target).unwrap();
        assert_eq!(fs::read(target).unwrap(), [1, 1]);
        h.state_mut().close_map();
        assert_eq!(&h.state().palette_document().color_snapshot(), colors);
    }
    assert_eq!(fs::read(classic).unwrap(), [0, 1]);
    assert_eq!(fs::read(modern).unwrap(), [0, 1]);
}

#[test]
fn replacing_or_closing_a_map_releases_old_event_targets_and_scroll_state() {
    let dir = fixture();
    let mut h = editor();
    let mut next = editor();
    open(
        &mut h,
        &dir.path().join("Classic.2x1.classic.blk"),
        Storage::TilePaletteMap,
    );
    open(
        &mut next,
        &dir.path().join("Modern.2x1.modern.ablk"),
        Storage::BlockOccurrences,
    );
    let editor = h.state_mut();
    for replacing in [true, false] {
        editor.event_ui.mode = true;
        editor.event_ui.change = Some(event_workflows::EventChange::Unload);
        editor.event_ui.hovered_event = Some(1);
        editor.event_ui.drag = Some(0);
        editor.event_ui.screen = Some(Rect::EVERYTHING);
        editor.paste_shortcut_handled = true;
        editor.canvas_scroll = Vec2::splat(128.0);
        editor.ruler_scroll = Vec2::splat(128.0);
        if replacing {
            editor.pending_open = next.state_mut().loaded.take();
            editor.advance_open_palettes(&egui::Context::default());
            assert!(editor.storage() == Storage::BlockOccurrences);
            assert!(editor.loaded.as_ref().unwrap().events.is_some());
        } else {
            editor.close_map();
        }
        assert!(editor.event_ui.mode);
        assert!(editor.event_ui.change.is_none());
        assert!(editor.event_ui.hovered_event.is_none());
        assert!(editor.event_ui.drag.is_none());
        assert!(editor.event_ui.screen.is_none());
        assert!(!editor.paste_shortcut_handled);
        assert_eq!(editor.canvas_scroll, Vec2::ZERO);
        assert_eq!(editor.ruler_scroll, Vec2::ZERO);
        assert_eq!(editor.initial_canvas_scroll, replacing);
        assert_eq!(editor.reset_canvas_scroll, !replacing);
    }
}

#[test]
fn failed_or_cancelled_open_preserves_active_document_and_history() {
    let dir = fixture();
    let mut h = editor();
    let classic = dir.path().join("Classic.2x1.classic.blk");
    let modern = dir.path().join("Modern.2x1.modern.ablk");
    open(&mut h, &classic, Storage::TilePaletteMap);
    color(&mut h, [17, 34, 51]);
    let colors = h.state().palette_document().color_snapshot();
    h.state_mut().apply(Command::Paint {
        points: vec![Point { x: 0, y: 0 }],
        block: 1,
    });
    h.state_mut().prepare_open(modern.clone());
    h.run();
    h.get_by_label("Cancel").click();
    h.run();
    assert!(h.state().open_form.is_none());
    // The format is attributed. The selected attribute file contains errors.
    fs::write(dir.path().join("data/tilesets/modern_attributes.bin"), [0]).unwrap();
    h.state_mut().prepare_open(modern);
    submit(&mut h);
    assert!(h.state().error.is_some());
    assert!(h.state().storage() == Storage::TilePaletteMap);
    assert_eq!(h.state().palette_document().color_snapshot(), colors);
    let doc = &h.state().loaded.as_ref().unwrap().document;
    assert_eq!(doc.path(), classic.canonicalize().unwrap());
    assert_eq!(doc.map().blocks(), [1, 1]);
    assert!(doc.map().can_undo());
}

#[test]
fn unchanged_dialogs_and_undo_preserve_the_saved_state() {
    let dir = fixture();
    for (path, storage) in [
        ("Classic.2x1.classic.blk", Storage::TilePaletteMap),
        ("Modern.2x1.modern.ablk", Storage::BlockOccurrences),
    ] {
        let mut h = editor();
        open(&mut h, &dir.path().join(path), storage);
        let ctx = h.ctx.clone();
        for dialog in ["palette", "block", "tileset", "event"] {
            match dialog {
                "palette" => h.state_mut().prepare_palettes(),
                "block" => h.state_mut().prepare_block(&ctx),
                "tileset" => h.state_mut().prepare_tileset(),
                _ => h
                    .state_mut()
                    .event_action(event_workflows::EventAction::Options(0), &ctx),
            }
            h.run();
            h.get_by_label("OK").click();
            h.run();
            assert!(!h.state().is_modified(), "{dialog}");
            assert!(!h.state().palette_document().is_modified(), "{dialog}");
        }
        h.state_mut().apply(Command::Paint {
            points: vec![Point { x: 0, y: 0 }],
            block: 1,
        });
        assert!(h.state().is_modified());
        assert!(
            h.state_mut()
                .loaded
                .as_mut()
                .unwrap()
                .document
                .map_mut()
                .undo()
        );
        assert!(!h.state().is_modified());
        assert!(
            h.state_mut()
                .loaded
                .as_mut()
                .unwrap()
                .document
                .map_mut()
                .redo()
        );
        assert!(h.state().is_modified());
    }
}

#[test]
fn monochrome_and_priority_follow_each_tileset() {
    let dir = fixture();
    let root = dir.path();
    for (source, target) in [
        ("gfx/tilesets/classic.2bpp", "gfx/tilesets/legacy.2bpp"),
        (
            "data/tilesets/classic_metatiles.bin",
            "data/tilesets/legacy_metatiles.bin",
        ),
    ] {
        fs::copy(root.join(source), root.join(target)).unwrap();
    }
    let legacy = root.join("Legacy.2x1.legacy.blk");
    fs::write(&legacy, [0, 1]).unwrap();
    let classic = root.join("Classic.2x1.classic.blk");
    let mut h = editor();
    open(&mut h, &legacy, Storage::TilePaletteMap);
    assert!(h.state().palette_monochrome());
    h.state_mut().allow_priority = true;
    let before = h.state().show_priority;
    h.key_press_modifiers(
        egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        egui::Key::P,
    );
    h.run();
    assert_eq!(before, h.state().show_priority);
    assert!(
        h.get_by_label("Show Priority")
            .accesskit_node()
            .is_disabled()
    );
    h.get_by_label("Options").click();
    h.run();
    assert!(h.query_by_label("Monochrome").is_none());
    assert!(
        h.get_by_label("Tile Priority")
            .accesskit_node()
            .is_disabled()
    );
    h.key_press(egui::Key::Escape);
    h.run();
    open(&mut h, &classic, Storage::TilePaletteMap);
    assert!(!h.state().palette_monochrome());
    assert!(h.state().can_show_priority());
    let modern = root.join("Modern.2x1.modern.ablk");
    // Attributed tiles have priority data even if the classic option was off.
    h.get_by_label("Options").click();
    h.run();
    h.get_by_label("Tile Priority").click();
    h.run();
    for (file, storage, capable, editable) in [
        (&modern, Storage::BlockOccurrences, true, false),
        (&legacy, Storage::TilePaletteMap, false, false),
        (&modern, Storage::BlockOccurrences, true, false),
        (&classic, Storage::TilePaletteMap, true, true),
    ] {
        open(&mut h, file, storage);
        // Classic priority is optional until the project supplies priority tiles.
        let allowed = capable && (!editable || h.state().allow_priority);
        let checked = |value| {
            Some(if value {
                egui::accesskit::Toggled::True
            } else {
                egui::accesskit::Toggled::False
            })
        };
        let button = h.get_by_role_and_label(egui::Role::Button, "Show Priority");
        assert_eq!(button.accesskit_node().is_disabled(), !allowed);
        assert_eq!(
            button.accesskit_node().toggled(),
            checked(allowed && before)
        );
        h.get_by_label("View").click();
        h.run();
        let item = h.get_by_role_and_label(egui::Role::CheckBox, "Show Priority");
        assert_eq!(item.accesskit_node().is_disabled(), !allowed);
        assert_eq!(item.accesskit_node().toggled(), checked(allowed && before));
        h.key_press(egui::Key::Escape);
        h.run();
        h.get_by_label("Options").click();
        h.run();
        let option = h.get_by_label("Tile Priority");
        assert_eq!(option.accesskit_node().is_disabled(), !editable);
        assert_eq!(option.accesskit_node().toggled(), checked(allowed));
        h.key_press(egui::Key::Escape);
        h.run();
    }
}

#[test]
fn new_map_uses_selected_assets_and_shared_map_requires_actual_context() {
    let dir = fixture();
    let mut h = editor();
    for (tileset, storage) in [
        ("modern", Storage::BlockOccurrences),
        ("classic", Storage::TilePaletteMap),
    ] {
        h.state_mut().prepare_new_in(dir.path().into());
        let form = h.state_mut().open_form.as_mut().unwrap();
        form.tileset = tileset.into();
        form.resolve_storage();
        assert!(form.ready());
        assert!(form.storage == storage);
        submit(&mut h);
        assert!(h.state().error.is_none(), "{:?}", h.state().error);
        let doc = &h.state().loaded.as_ref().unwrap().document;
        assert!(!doc.has_backing_file());
        assert!(doc.storage() == storage);
        assert_eq!(doc.path().extension().unwrap(), storage.default_extension());
        let suggested = doc.save_path_suggestion();
        h.state_mut()
            .loaded
            .as_mut()
            .unwrap()
            .document
            .save_as(&suggested)
            .unwrap();
        open(&mut h, &suggested, storage);
        assert_eq!(
            h.state()
                .loaded
                .as_ref()
                .unwrap()
                .document
                .metadata()
                .tileset
                .as_deref(),
            Some(tileset)
        );
    }
    let path = dir.path().join("Shared.blk");
    fs::write(&path, [0, 1]).unwrap();
    h.state_mut().prepare_open(path);
    let form = h.state().open_form.as_ref().unwrap();
    assert!(!form.ready() && form.tileset.is_empty());
    assert!(form.detection_error.is_some());
    let ctx = h.ctx.clone();
    let form = h.state_mut().open_form.take().unwrap();
    h.state_mut().start_load(form, &ctx);
    assert!(h.state().loading.is_none());
    assert!(!h.state().open_form.as_ref().unwrap().ready());
    // Dismiss the error from the invalid selection. Use the Open dialog for the corrected
    // selection.
    assert!(h.state_mut().error.take().is_some());
    let form = h.state_mut().open_form.as_mut().unwrap();
    form.tileset = "modern".into();
    form.resolve_storage();
    assert!(form.ready());
    submit(&mut h);
    let document = &h.state().loaded.as_ref().unwrap().document;
    assert!(document.storage() == Storage::BlockOccurrences);
    assert_eq!(document.metadata().tileset.as_deref(), Some("modern"));
}

#[test]
fn asm_map_uses_occurrence_assets_and_saves_only_to_explicit_binary_target() {
    let dir = fixture();
    let mut h = editor();
    let path = dir.path().join("Source.2x1.modern.map");
    let source = b"\tdb 0, 1 ; source remains untouched\n";
    fs::write(&path, source).unwrap();
    // An assembly import has no binary map header. Select its tileset explicitly.
    h.state_mut().prepare_open(path.clone());
    let form = h.state_mut().open_form.as_mut().unwrap();
    form.tileset = "modern".into();
    form.resolve_storage();
    assert!(form.ready());
    submit(&mut h);
    assert!(h.state().storage() == Storage::BlockOccurrences);
    assert!(h.state().error.is_none(), "{:?}", h.state().error);
    h.state_mut().apply(Command::Paint {
        points: vec![Point { x: 0, y: 0 }],
        block: 1,
    });
    let document = &mut h.state_mut().loaded.as_mut().unwrap().document;
    assert!(document.save().is_err());
    let target = document.save_path_suggestion();
    document.save_as(&target).unwrap();
    assert_eq!(fs::read(&target).unwrap(), [1, 1]);
    open(&mut h, &target, Storage::BlockOccurrences);
    assert_eq!(
        h.state().loaded.as_ref().unwrap().document.map().blocks(),
        [1, 1]
    );
    assert_eq!(fs::read(path).unwrap(), source);
}

#[test]
#[ignore = "requires all five pinned project fixture environment variables"]
fn pinned_projects_alternate_open_edit_save_and_reopen() {
    let mut h = editor();
    let output = tempfile::tempdir().unwrap();
    for (variable, name, extension, storage) in PINNED_PROJECTS.into_iter().cycle().take(10) {
        let root = PathBuf::from(std::env::var_os(variable).expect("set pinned project fixture"));
        let path = root.join(format!("maps/{name}.{extension}"));
        let original = fs::read(&path).unwrap();
        open(&mut h, &path, storage);
        assert_eq!(
            h.state().palette_monochrome(),
            matches!(variable, "POLISHED_MAP_POKERED" | "POLISHED_MAP_POKEYELLOW"),
            "{variable}: only Gen 1 should use automatic monochrome fallback"
        );
        assert_eq!(
            h.state().loaded.as_ref().unwrap().document.map().blocks(),
            original
        );
        let block = if original[0] == 0 { 1 } else { 0 };
        h.state_mut().apply(Command::Paint {
            points: vec![Point { x: 0, y: 0 }],
            block,
        });
        let target = output.path().join(format!("{name}.{extension}"));
        let doc = &mut h.state_mut().loaded.as_mut().unwrap().document;
        let expected = doc.map().blocks().to_vec();
        doc.save_as(&target).unwrap();
        assert_eq!(fs::read(&target).unwrap(), expected);
        h.state_mut().prepare_open(target);
        let form = h.state_mut().open_form.as_mut().unwrap();
        form.root = root.to_string_lossy().into_owned();
        form.refresh_choices().unwrap();
        assert!(form.ready(), "{:?}", form.detection_error);
        submit(&mut h);
        assert!(h.state().error.is_none(), "{:?}", h.state().error);
        assert_eq!(
            h.state().loaded.as_ref().unwrap().document.map().blocks(),
            expected
        );
        assert_eq!(fs::read(path).unwrap(), original);
    }
}

#[test]
#[ignore = "requires pinned POLISHED_MAP_POKERED and POLISHED_MAP_POKEYELLOW"]
fn pinned_projects_short_gen1_map_requires_explicit_size_choice() {
    for variable in ["POLISHED_MAP_POKERED", "POLISHED_MAP_POKEYELLOW"] {
        let root = PathBuf::from(std::env::var_os(variable).expect("set pinned project fixture"));
        let path = root.join("maps/UndergroundPathNorthSouth.blk");
        let original = fs::read(&path).unwrap();
        let mut h = editor();
        h.state_mut().prepare_open(path.clone());
        let form = h.state().open_form.as_ref().unwrap();
        assert_eq!((form.width, form.height), (4, 24));
        submit(&mut h);
        let message = h.state().error.as_deref().unwrap();
        assert!(message.contains("UndergroundPathNorthSouth.blk contains 92 decoded blocks"));
        assert!(message.contains("4 × 24 dimensions require 96"));
        assert!(message.contains("map_constants.asm declares 4 × 24"));
        assert!(h.state().loaded.is_none());
        h.state_mut().error = None;
        h.state_mut().prepare_open(path.clone());
        h.run();
        h.get_by_label("Size").click();
        h.run();
        h.get_by_label("4 x 23").click();
        h.run();
        submit(&mut h);
        assert!(h.state().error.is_none(), "{:?}", h.state().error);
        let map = h.state().loaded.as_ref().unwrap().document.map();
        assert_eq!((map.width(), map.height()), (4, 23));
        assert_eq!(map.blocks(), original);
        assert_eq!(fs::read(path).unwrap(), original);
    }
}

#[test]
fn options_keep_both_format_groups_and_disable_inapplicable_actions() {
    let dir = fixture();
    let mut h = editor();
    for storage in [
        None,
        Some(Storage::TilePaletteMap),
        Some(Storage::BlockOccurrences),
    ] {
        if let Some(storage) = storage {
            let path = if storage == Storage::TilePaletteMap {
                "Classic.2x1.classic.blk"
            } else {
                "Modern.2x1.modern.ablk"
            };
            open(&mut h, &dir.path().join(path), storage);
            let loaded = h.state().loaded.as_ref().unwrap();
            assert_eq!(
                h.state().last_window_title.as_deref(),
                Some(
                    format!(
                        "{} [{}] - {}",
                        path,
                        loaded.document.metadata().root.as_ref().unwrap().display(),
                        WINDOW_TITLE
                    )
                    .as_str()
                )
            );
        }
        h.get_by_label("Options").click();
        h.run();
        for (label, family) in [
            ("Tile Priority", Storage::TilePaletteMap),
            ("256 Tiles", Storage::TilePaletteMap),
            ("512 Tiles", Storage::BlockOccurrences),
        ] {
            assert_eq!(
                h.get_by_label(label).accesskit_node().is_disabled(),
                storage != Some(family),
                "{label}"
            );
        }
        h.key_press(egui::Key::Escape);
        h.run();
    }
}

#[test]
fn project_options_align_labels_controls_and_keep_roof_override_on_cancel() {
    #[cfg(feature = "visual-tests")]
    let mut snapshots = egui_kittest::SnapshotResults::new();
    for (dark, windows, scale) in [
        (false, false, 1.0),
        (true, false, 1.0),
        (false, true, 2.0),
        (true, true, 2.0),
    ] {
        let dir = fixture();
        let mut h = editor();
        h.set_pixels_per_point(scale);
        h.ctx.data_mut(|d| {
            d.insert_temp(egui::Id::unique("test-map-options-windows"), windows);
        });
        h.state_mut().dark = dark;
        h.ctx.set_theme(if dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });
        h.state_mut()
            .prepare_open(dir.path().join("Modern.2x1.modern.ablk"));
        h.run();
        h.get_by_label("Project options").click();
        h.run();
        let label = h.get_by_label("Roof palettes:").rect();
        let control = h
            .get_by_role_and_label(egui::Role::ComboBox, "Roof palettes")
            .rect();
        assert!(label.right() < control.left());
        assert!((label.center().y - control.center().y).abs() < 2.0);
        let folder = h
            .get_by_role_and_label(egui::Role::TextInput, "Project folder:")
            .rect();
        assert!((folder.left() - control.left()).abs() < 1.0);
        assert!(h.get_by_label("Browse…").rect().left() >= folder.right());
        assert!(control.bottom() < 600.0);
        let right = h
            .state()
            .open_form
            .as_ref()
            .unwrap()
            .client_bounds
            .unwrap()
            .right();
        for rect in [control, folder, h.get_by_label("Browse…").rect()] {
            assert!(
                right - rect.right() >= 9.5,
                "missing right padding: {right}, {rect:?}"
            );
        }
        // Keep local paths out of reference images.
        h.state_mut().open_form.as_mut().unwrap().root = "example-project".into();
        h.state_mut().open_form.as_mut().unwrap().choices_root = "example-project".into();
        h.remove_cursor();
        h.run();
        #[cfg(feature = "visual-tests")]
        if !windows {
            snapshots.add(h.try_snapshot(format!(
                "project-options-{}",
                if dark { "dark" } else { "light" }
            )));
        }
        let original = h.state().roof_palette_layout;
        h.get_by_role_and_label(egui::Role::ComboBox, "Roof palettes")
            .scroll_to_me();
        h.run();
        h.get_by_role_and_label(egui::Role::ComboBox, "Roof palettes")
            .click();
        h.run();
        h.get_by_label("Custom").click();
        h.run();
        h.key_press(egui::Key::Escape);
        h.run();
        assert!(h.state().open_form.is_none());
        assert_eq!(h.state().roof_palette_layout, original);
    }
    #[cfg(feature = "visual-tests")]
    snapshots.unwrap();
}

#[test]
fn open_exposes_context_and_keeps_roof_override_transactional() {
    let dir = fixture();
    fs::create_dir_all(dir.path().join("constants")).unwrap();
    fs::write(
        dir.path().join("constants/map_constants.asm"),
        "\tnewgroup A\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("gfx/tilesets/roofs.pal"),
        format!(
            "; morn/day, nite, eve\n{}",
            "\tRGB 1,2,3, 4,5,6\n".repeat(6)
        ),
    )
    .unwrap();
    let mut h = editor();
    let original = h.state().roof_palette_layout;
    h.state_mut()
        .prepare_open(dir.path().join("Modern.2x1.modern.ablk"));
    let form = h.state().open_form.as_ref().unwrap();
    assert!(form.detected_context.contains("512-tile"));
    assert_eq!(
        form.roof_layout,
        Some(polished_map_project::RoofPaletteLayout::DayNiteCustom)
    );
    h.run();
    h.key_press(egui::Key::Escape);
    h.run();
    assert_eq!(h.state().roof_palette_layout, original);
    h.state_mut()
        .prepare_open(dir.path().join("Classic.2x1.classic.blk"));
    assert!(
        h.state()
            .open_form
            .as_ref()
            .unwrap()
            .detected_context
            .contains("256-tile")
    );
    h.state_mut().open_form.as_mut().unwrap().roof_layout =
        Some(polished_map_project::RoofPaletteLayout::Custom);
    submit(&mut h);
    assert_eq!(
        h.state().roof_palette_layout,
        polished_map_project::RoofPaletteLayout::Custom
    );
}

fn palette_fixture() -> tempfile::TempDir {
    let dir = fixture();
    let root = dir.path();
    fs::create_dir_all(root.join("data/maps")).unwrap();
    fs::create_dir_all(root.join("constants")).unwrap();
    fs::write(
        root.join("constants/map_constants.asm"),
        "\tnewgroup\n\tmap_const MODERN, 2, 1\n\tmap_const CLASSIC, 2, 1\n",
    )
    .unwrap();
    dir
}

#[test]
fn review_palette_round_trips_leave_the_manual_outdoor_choice_intact() {
    let dir = palette_fixture();
    let root = dir.path();
    let table = root.join("data/maps/maps.asm");
    let indoor = root.join("Modern.2x1.modern.ablk");
    let outdoor = root.join("Classic.2x1.classic.blk");
    let mut h = editor();
    h.state_mut().auto_roof_colors = false;
    for (env, pal, expected) in [
        ("TOWN", "PALETTE_AUTO", PaletteSet::Day),
        ("CAVE", "PALETTE_NITE", PaletteSet::Nite),
    ] {
        fs::write(&table, format!("map Modern, TILESET_MODERN, INDOOR, LANDMARK_NEXT, MUSIC, FALSE, PALETTE_AUTO\nmap Classic, TILESET_CLASSIC, {env}, LANDMARK_TEST, MUSIC, FALSE, {pal}\n")).unwrap();
        if expected == PaletteSet::Nite {
            h.state_mut().preferred_palette = Some(PaletteSet::Custom);
            fs::write(
                indoor.with_extension("pal"),
                "\tRGB 1,1,1, 1,1,1, 1,1,1, 1,1,1\n".repeat(8),
            )
            .unwrap();
        }
        open(&mut h, &indoor, Storage::BlockOccurrences);
        assert_eq!(
            h.state().palette_document().selected(),
            if expected == PaletteSet::Day {
                PaletteSet::Indoor
            } else {
                PaletteSet::Custom
            }
        );
        open(&mut h, &outdoor, Storage::TilePaletteMap);
        assert_eq!(h.state().palette_document().selected(), expected);
    }
}

#[test]
fn explicit_day_and_landmark_evening_survive_warp_and_recent_open() {
    let dir = palette_fixture();
    let root = dir.path();
    fs::write(
        root.join("data/maps/maps.asm"),
        "map Modern, TILESET_MODERN, INDOOR, SIGN_BUILDING, PARK, MUSIC, FALSE, PALETTE_DAY\n\
         map Classic, TILESET_CLASSIC, GATE, LANDMARK_NEXT, MUSIC, FALSE, PALETTE_AUTO\n",
    )
    .unwrap();
    // Each set has a different red value. The landmark replaces four groups. Indoor must come
    // from the base table.
    for (file, sets) in [("bg_tiles", 5), ("park", 4)] {
        let mut table = String::new();
        for (index, name) in ["morn", "day", "nite", "eve", "indoor"]
            .iter()
            .take(sets)
            .enumerate()
        {
            let v = index + if sets == 5 { 1 } else { 11 };
            table.push_str(&format!("; {name}\n"));
            table.push_str(&format!("\tRGB {v},0,0, {v},0,0, {v},0,0, {v},0,0\n").repeat(8));
        }
        fs::write(root.join(format!("gfx/tilesets/{file}.pal")), table).unwrap();
    }
    let modern = root.join("Modern.2x1.modern.ablk");
    let classic = root.join("Classic.2x1.classic.blk");
    let mut h = editor();
    let ctx = h.ctx.clone();
    let check = |h: &Harness<'_, Editor>, name: &str, red: u8| {
        assert_eq!(
            h.get_by_label("Map palette set")
                .accesskit_node()
                .value()
                .as_deref(),
            Some(name)
        );
        let loaded = h.state().loaded.as_ref().unwrap();
        let map = loaded.document.map();
        assert_eq!(
            loaded.graphics.render_block(0).unwrap().pixels[..3],
            [red, 0, 0]
        );
        assert_eq!(
            loaded.graphics.render_map(map).unwrap().pixels[..3],
            [red, 0, 0]
        );
        assert!(!map.is_modified());
    };
    for special in [true, false, true] {
        h.state_mut().auto_special_palettes = special;
        let day = if special { 99 } else { 16 };
        open(&mut h, &modern, Storage::BlockOccurrences);
        check(&h, "Day", day);
        h.get_by_label("View").click();
        h.run();
        h.get_by_label("Palettes").click();
        h.run();
        assert_eq!(
            h.get_by_label("Day").accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::True)
        );
        h.get_by_label("Custom").click();
        h.run();
        check(&h, "Custom", if special { 115 } else { 33 });
        h.get_by_label("Map palette set").click();
        h.run();
        h.get_by_label("Indoor").click();
        h.run();
        check(&h, "Indoor", 41);
        h.state_mut().open_warp(classic.clone(), &ctx);
        map_loading::wait_for_load(&mut h);
        check(&h, "Indoor", 41);
        h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::Num2);
        submit(&mut h);
        check(&h, "Day", day);
        open(&mut h, &classic, Storage::TilePaletteMap);
        h.state_mut().open_warp(modern.clone(), &ctx);
        map_loading::wait_for_load(&mut h);
        check(&h, "Day", day);
    }
}

#[test]
#[ignore = "requires pinned POLISHED_CRYSTAL_FIXTURE"]
fn review_real_palette_warp_destinations() {
    let source = PathBuf::from(std::env::var_os("POLISHED_CRYSTAL_FIXTURE").unwrap());
    let root = source;
    let mut h = editor();
    for (map, expected) in [
        ("DragonsDenB1F", PaletteSet::Nite),
        ("DragonShrine", PaletteSet::Custom),
        ("DragonsDenB1F", PaletteSet::Nite),
        ("CeladonCity", PaletteSet::Day),
        ("CeladonUniversity1F", PaletteSet::Day),
        ("CeladonCity", PaletteSet::Day),
    ] {
        open(
            &mut h,
            &root.join(format!("maps/{map}.ablk")),
            Storage::BlockOccurrences,
        );
        assert_eq!(h.state().palette_document().selected(), expected, "{map}");
    }
    let doc = &h.state().loaded.as_ref().unwrap().document;
    let target =
        polished_map_project::map_destination(doc, "SAFARI_ZONE_WEST_REST_HOUSE_2").unwrap();
    assert!(target.path().ends_with("maps/SafariZoneRestHouse.ablk"));
    let ctx = h.ctx.clone();
    h.state_mut().open_warp(target, &ctx);
    map_loading::wait_for_load(&mut h);
    assert!(h.state().error.is_none(), "{:?}", h.state().error);
    let meta = h.state().loaded.as_ref().unwrap().document.metadata();
    assert_eq!(meta.name, "SafariZoneWestRestHouse2");
    assert_eq!(h.state().palette_document().selected(), PaletteSet::Day);
    // The test project uses the same Facility, Safari Zone and Day options as
    // SafariZoneWestSecretHouse.
    let palettes = h.state().palette_document();
    assert_eq!(palettes.colors(PaletteSet::Indoor)[0][0], [247, 231, 214]);
    assert_eq!(palettes.colors(PaletteSet::Custom)[0][0], [255, 173, 115]);
    assert_eq!(palettes.colors(PaletteSet::Custom)[3][0], [132, 173, 189]);
    assert_eq!(palettes.colors(PaletteSet::Custom)[3][2], [0, 123, 173]);
}

#[test]
fn review_resize_shortcut_and_right_sidebar_hit_testing() {
    let dir = fixture();
    let mut h = editor();
    open(
        &mut h,
        &dir.path().join("Classic.2x1.classic.blk"),
        Storage::TilePaletteMap,
    );
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::E);
    h.run();
    assert!(h.state().resize_form.is_some());
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(!h.state().is_modified());
    h.get_by_label("Options").click();
    h.run();
    h.get_by_label("Blocks on Right").click();
    h.run();
    assert!(h.state().sidebar_right);
    for zoom in [false, true] {
        h.state_mut().zoom = zoom.into();
        h.state_mut().rulers = true;
        h.run();
        let layout = geometry::Layout::new(800., 600., zoom, true, 16.).sidebar_on_right(true);
        assert_eq!(layout.canvas.x, 16.);
        assert_eq!(layout.canvas.x + layout.canvas.width, layout.sidebar.x);
        let pos = Pos2::new(
            layout.sidebar.x + layout.block_size * 1.5,
            layout.sidebar.y + layout.block_size * 0.5,
        );
        h.state_mut().selected = 0;
        h.hover_at(pos);
        h.run();
        h.drag_at(pos);
        h.run();
        h.drop_at(pos);
        h.run();
        assert_eq!(h.state().selected, 1);
        assert!(!h.state().is_modified());
    }
}

#[test]
fn review_usage_flags_read_both_storage_models_without_modifying_them() {
    let dir = fixture();
    let mut h = editor();
    for (file, storage) in [
        ("Classic.2x1.classic.blk", Storage::TilePaletteMap),
        ("Modern.2x1.modern.ablk", Storage::BlockOccurrences),
    ] {
        open(&mut h, &dir.path().join(file), storage);
        let used = h
            .state()
            .loaded
            .as_ref()
            .unwrap()
            .referenced_tiles()
            .unwrap();
        assert!(used[0] && used[1]);
        assert!(!used[2..].iter().any(|&v| v));
        let ctx = h.ctx.clone();
        for name in [
            "View/Mark Unused Blocks",
            "View/Mark Unused Tiles",
            "View/Mark Duplicate Blocks",
            "View/Mark Duplicate Tiles",
        ] {
            h.state_mut().system_items(&ctx, Some(name), true);
        }
        h.run();
        assert_eq!(h.state().unused_blocks, storage == Storage::TilePaletteMap);
        assert_eq!(h.state().unused_tiles, storage == Storage::TilePaletteMap);
        assert_eq!(
            h.state().duplicate_blocks,
            storage == Storage::TilePaletteMap
        );
        assert_eq!(
            h.state().duplicate_tiles,
            storage == Storage::TilePaletteMap
        );
        assert!(!h.state().is_modified());
    }
}

#[test]
#[ignore = "requires pinned POLISHED_CRYSTAL_SWAPS"]
fn real_swap_preview_matches_print_and_keeps_source_data() {
    let mut h = editor();
    let root = PathBuf::from(std::env::var_os("POLISHED_CRYSTAL_SWAPS").unwrap());
    let mut scripts = fs::read_dir(root.join("maps"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "asm"))
        .filter(|path| fs::read_to_string(path).unwrap().contains("usepaletteswap"))
        .collect::<Vec<_>>();
    scripts.sort();
    assert_eq!(scripts.len(), 22);
    for script in scripts {
        let name = script.file_stem().unwrap().to_str().unwrap();
        let map = script.with_extension("ablk");
        let original = fs::read(&script).unwrap();
        h.state_mut().preferred_palette = Some(PaletteSet::Day);
        open(&mut h, &map, Storage::BlockOccurrences);
        let e = h.state_mut();
        let loaded = e.loaded.as_ref().unwrap();
        let events = loaded.events.as_ref().expect("expected the map script");
        if name == "OlivineCity" {
            let entries = events.script().events().entries();
            let objects = entries
                .iter()
                .map(|event| event.definition())
                .filter(|d| d.kind == polished_map_core::EventKind::ObjectEvent);
            let mut visible = 0;
            let mut hidden = Vec::new();
            for d in objects {
                if event_workflows::marker_cell(d, egui::Pos2::ZERO, 16.).is_some() {
                    visible += 1;
                } else {
                    hidden.push((d.x, d.y));
                }
            }
            assert!(visible > 0);
            assert_eq!(hidden, [(-7, 30)]);
        }
        let swaps = loaded
            .layers
            .swaps
            .as_ref()
            .expect("expected a swap callback");
        assert!(swaps.has_overcast());
        let colors = e.palette_document().color_snapshot();
        let neutral = loaded.graphics.render_map(loaded.document.map()).unwrap();
        let neutral = egui::ColorImage::from_rgb(
            [neutral.width as usize, neutral.height as usize],
            &neutral.pixels,
        );
        let print = |e: &mut Editor| {
            e.print_options = Default::default();
            e.queue_print(printing::Destination::Clipboard, None);
            let job = e.print_request.take().unwrap();
            let printing::PrintOutput::Copied(image) = printing::run(job).unwrap() else {
                panic!()
            };
            image
        };
        e.layers.options.swaps = false;
        assert!(print(e) == neutral);
        e.layers.options.swaps = true;
        e.layers.options.overcast = false;
        let day = print(e);
        // The bridge and radio tower tiles that use these colors are on the connected maps.
        let adjacent_only = matches!(name, "CeruleanCity" | "Route10South");
        assert_eq!(day == neutral, adjacent_only, "{name}");
        e.layers.options.overcast = true;
        let loaded = e.loaded.as_ref().unwrap();
        let mut graphics = loaded.graphics.clone();
        let MapGraphics::Attributed(ref mut g) = graphics else {
            panic!()
        };
        g.set_preview(e.layers.preview(loaded));
        let cloudy = graphics.render_map(loaded.document.map()).unwrap();
        let cloudy = egui::ColorImage::from_rgb(neutral.size, &cloudy.pixels);
        assert!(cloudy != day, "{name}: missing overcast colors");
        assert!(cloudy == print(e), "{name}: preview and Print differ");
        e.layers.options.overcast = false;
        let follow = |e: &mut Editor, pos: Option<Vec2>| {
            let map = e.loaded.as_ref().unwrap().document.map();
            e.layers.track_player(true, pos, 32., map);
            print(e)
        };
        let boundary = match name {
            "GoldenrodCity" => Some((22., 39., 7.)),
            "FuchsiaCity" => Some((9., 31., 0.)),
            _ => None,
        };
        if let Some((left, right, y)) = boundary {
            let cell = |x: f32| Some(Vec2::new(x * 16., y * 16.));
            let outside = follow(e, cell(left - 1.));
            let inside = follow(e, cell(left));
            assert!(outside != inside);
            assert!(inside == follow(e, None));
            assert!(inside != follow(e, cell(right)));
        }
        assert_eq!(e.palette_document().color_snapshot(), colors);
        assert_eq!(fs::read(script).unwrap(), original);
    }
}

#[test]
#[ignore = "requires pinned POLISHED_CRYSTAL_SWAPS"]
fn real_swap_preview_loads_goldenrod_connections_without_recursive_previews() {
    let mut h = editor();
    let root = PathBuf::from(std::env::var_os("POLISHED_CRYSTAL_SWAPS").unwrap());
    open(
        &mut h,
        &root.join("maps/GoldenrodCity.ablk"),
        Storage::BlockOccurrences,
    );
    map_loading::wait_for_project_worker(&mut h, "Goldenrod connections", |e| {
        e.layers.neighbors.ready().is_some()
    });
    assert_eq!(h.state().layers.neighbors.ready(), Some(4));
    h.set_size(Vec2::new(1110., 856.));
    h.state_mut().reset_canvas_scroll = true;
    h.run();
    map_loading::wait_for_project_worker(&mut h, "Goldenrod event previews", |e| {
        e.layers.sprites.count() > 5
    });
}
