//! Test editor input with platform modifiers that are independent of the host.
use super::*;
use egui::{Event, Key, Modifiers, PointerButton, os::OperatingSystem};
use pointer::MAC_COMMAND;

fn gesture_map(storage: Storage, right: bool) -> (tempfile::TempDir, Harness<'static, Editor>) {
    let dir = fixture();
    let root = dir.path();
    let (file, sheet) = match storage {
        Storage::TilePaletteMap => ("Classic.4x1.classic.blk", "classic"),
        Storage::BlockOccurrences => ("Modern.4x1.modern.ablk", "modern"),
    };
    fs::write(root.join(file), [0, 1, 0, 255]).unwrap();
    let blocks = (0u8..=255).flat_map(|id| [id % 16; 16]).collect::<Vec<_>>();
    fs::write(
        root.join(format!("data/tilesets/{sheet}_metatiles.bin")),
        blocks,
    )
    .unwrap();
    if storage == Storage::BlockOccurrences {
        fs::write(root.join("data/tilesets/modern_attributes.bin"), [0; 4096]).unwrap();
    }
    let mut h = editor();
    h.state_mut().sidebar_right = right;
    open(&mut h, &root.join(file), storage);
    (dir, h)
}

fn center(h: &Harness<'_, Editor>, x: usize) -> Pos2 {
    let layout = h.state().workspace_layout(h.ctx.content_rect());
    let origin = Pos2::new(layout.canvas.x, layout.canvas.y) - h.state().canvas_scroll;
    origin + (Vec2::splat(geometry::MAP_MARGIN + 0.5) + Vec2::X * x as f32) * layout.block_size
}

fn send(
    h: &mut Harness<'_, Editor>,
    pos: Pos2,
    button: PointerButton,
    pressed: bool,
    modifiers: Modifiers,
) {
    h.input_mut().events.push(Event::PointerMoved(pos));
    h.input_mut().events.push(Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers,
    });
}

pub(super) fn click_at(h: &mut Harness<'_, Editor>, pos: Pos2) {
    for pressed in [true, false] {
        send(h, pos, PointerButton::Primary, pressed, Modifiers::NONE);
        h.run();
    }
}

fn assert_map(h: &Harness<'_, Editor>, cells: [u8; 4], undo: bool) {
    let map = h.state().loaded.as_ref().unwrap().document.map();
    assert_eq!(map.blocks(), cells);
    assert_eq!(map.can_undo(), undo);
    assert!(h.state().error.is_none(), "{:?}", h.state().error);
}

fn batch_click(h: &mut Harness<'_, Editor>, pos: Pos2, button: PointerButton) {
    for pressed in [true, false] {
        send(h, pos, button, pressed, Modifiers::NONE);
    }
}

fn digit(h: &mut Harness<'_, Editor>, key: Key, modifiers: Modifiers) {
    h.input_mut()
        .events
        .extend([true, false].map(|pressed| Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers,
        }));
}

#[test]
fn sidebar_release_and_digit_assignment_follow_event_order() {
    for (storage, right) in [
        (Storage::TilePaletteMap, false),
        (Storage::BlockOccurrences, true),
    ] {
        let (_dir, mut h) = gesture_map(storage, right);
        h.ctx.set_os(OperatingSystem::Mac);
        let sidebar = h.state().workspace_layout(h.ctx.content_rect()).sidebar;
        let pos = Pos2::new(sidebar.x + 48.0, sidebar.y + 16.0);
        send(&mut h, pos, PointerButton::Primary, true, Modifiers::NONE);
        h.run();
        assert_eq!(h.state().selected, 0);
        // A digit before release selects the old block for the shortcut. A digit after release
        // selects the new block.
        digit(&mut h, Key::Num4, Modifiers::CTRL);
        send(&mut h, pos, PointerButton::Primary, false, Modifiers::NONE);
        digit(&mut h, Key::Num3, Modifiers::CTRL);
        h.run();
        assert_eq!(h.state().selected, 1);
        assert_eq!(h.state().block_hotkeys.digit(1), Some(3));
        assert_eq!(h.state().block_hotkeys.digit(0), Some(4));
        h.key_press(Key::Num4);
        h.run();
        assert_eq!(h.state().selected, 0);
        h.key_press(Key::Num3);
        h.run();
        assert_eq!(h.state().selected, 1);
        assert_map(&h, [0, 1, 0, 255], false);

        // The secondary release opens Edit Block. Send later keys to that dialog.
        batch_click(&mut h, pos, PointerButton::Secondary);
        digit(&mut h, Key::Num4, Modifiers::CTRL);
        h.run();
        assert!(h.state().block_form.is_some());
        assert_eq!(h.state().block_hotkeys.digit(0), Some(4));
        assert_eq!(h.state().block_hotkeys.digit(1), Some(3));
    }
}

#[test]
fn digit_assignments_on_either_side_of_a_block_drop_keep_their_selections() {
    for (storage, right) in [
        (Storage::TilePaletteMap, false),
        (Storage::BlockOccurrences, true),
    ] {
        let (_dir, mut h) = gesture_map(storage, right);
        h.ctx.set_os(OperatingSystem::Mac);
        let sidebar = h.state().workspace_layout(h.ctx.content_rect()).sidebar;
        let from = Pos2::new(sidebar.x + 48.0, sidebar.y + 16.0);
        let to = from + Vec2::X * 32.0;
        let block_bytes = |editor: &Editor| {
            let loaded = editor.loaded.as_ref().unwrap();
            if let Some(assets) = &loaded.attributed_assets {
                assets.blocks.blockset().offsets().bytes()
            } else {
                loaded.blockset.as_ref().unwrap().blockset().bytes()
            }
        };
        let before = block_bytes(h.state());
        batch_click(&mut h, from, PointerButton::Primary);
        digit(&mut h, Key::Num3, Modifiers::CTRL);
        send(&mut h, from, PointerButton::Primary, true, MAC_COMMAND);
        send(&mut h, to, PointerButton::Primary, false, MAC_COMMAND);
        digit(&mut h, Key::Num4, Modifiers::CTRL);
        h.run();
        assert_eq!(h.state().block_hotkeys.digit(1), Some(3));
        assert_eq!(h.state().block_hotkeys.digit(2), Some(4));
        assert_eq!(h.state().selected, 2);
        let mut copied = before.clone();
        copied.copy_within(16..32, 32);
        assert_eq!(block_bytes(h.state()), copied);
        assert!(h.state().is_modified());
        assert_map(&h, [0, 1, 0, 255], false);
        h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
        h.run();
        assert_eq!(block_bytes(h.state()), before);
        assert!(!h.state().can_history(false));
        assert!(!h.state().is_modified());
        assert_eq!(h.state().block_hotkeys.digit(1), Some(3));
        assert_eq!(h.state().block_hotkeys.digit(2), Some(4));
    }
}

#[test]
fn map_pick_and_block_digits_in_one_frame_use_the_latest_selection() {
    let (_dir, mut h) = gesture_map(Storage::BlockOccurrences, false);
    h.ctx.set_os(OperatingSystem::Mac);
    let pos = center(&h, 1);
    digit(&mut h, Key::Num4, Modifiers::CTRL);
    send(&mut h, pos, PointerButton::Secondary, true, Modifiers::NONE);
    digit(&mut h, Key::Num3, Modifiers::CTRL);
    send(
        &mut h,
        pos,
        PointerButton::Secondary,
        false,
        Modifiers::NONE,
    );
    digit(&mut h, Key::Num4, Modifiers::NONE);
    h.run();
    assert_eq!(h.state().block_hotkeys.digit(1), Some(3));
    assert_eq!(h.state().selected, 0);
    assert_map(&h, [0, 1, 0, 255], false);
}

#[test]
fn picker_click_survives_a_move_to_the_canvas_in_the_same_frame() {
    let (_dir, mut h) = gesture_map(Storage::TilePaletteMap, true);
    let sidebar = h.state().workspace_layout(h.ctx.content_rect()).sidebar;
    let picker = Pos2::new(sidebar.x + 80.0, sidebar.y + 16.0);
    let map = center(&h, 1);
    batch_click(&mut h, picker, PointerButton::Primary);
    digit(&mut h, Key::Num3, Modifiers::CTRL);
    batch_click(&mut h, map, PointerButton::Secondary);
    digit(&mut h, Key::Num4, Modifiers::CTRL);
    h.run();
    assert_eq!(h.state().block_hotkeys.digit(2), Some(3));
    assert_eq!(h.state().block_hotkeys.digit(1), Some(4));
    assert_map(&h, [0, 1, 0, 255], false);
}

#[test]
fn assignment_after_a_pick_takes_precedence_over_open_recent() {
    let (dir, mut h) = gesture_map(Storage::TilePaletteMap, false);
    let path = dir.path().join("Classic.2x1.classic.blk");
    h.state_mut().recent_maps.remember(path.clone());
    let map = center(&h, 1);
    batch_click(&mut h, map, PointerButton::Secondary);
    digit(&mut h, Key::Num1, Modifiers::CTRL);
    digit(&mut h, Key::Num1, Modifiers::ALT);
    h.run();
    assert!(h.state().open_form.is_none());
    assert_eq!(h.state().block_hotkeys.digit(1), Some(1));
    batch_click(&mut h, map, PointerButton::Secondary);
    digit(&mut h, Key::Num1, Modifiers::CTRL | Modifiers::SHIFT);
    digit(&mut h, Key::Num1, Modifiers::ALT);
    h.run();
    assert_eq!(h.state().open_form.as_ref().unwrap().path, path);
    assert_eq!(h.state().block_hotkeys.digit(1), None);
    assert_map(&h, [0, 1, 0, 255], false);
}

#[test]
fn unbound_recent_shortcut_respects_earlier_edits_and_modals() {
    for (storage, right) in [
        (Storage::TilePaletteMap, false),
        (Storage::BlockOccurrences, true),
    ] {
        let (dir, mut h) = gesture_map(storage, right);
        let path = dir.path().join("Classic.2x1.classic.blk");
        h.state_mut().recent_maps.remember(path.clone());
        let pos = center(&h, 1);
        batch_click(&mut h, pos, PointerButton::Primary);
        digit(&mut h, Key::Num1, Modifiers::ALT);
        h.run();
        assert_map(&h, [0, 0, 0, 255], true);
        assert!(
            matches!(&h.state().pending_document, Some(DocumentAction::OpenPath(p)) if p == &path)
        );
        assert!(h.state().open_form.is_none());

        let (dir, mut h) = gesture_map(storage, right);
        h.state_mut()
            .recent_maps
            .remember(dir.path().join("Classic.2x1.classic.blk"));
        let sidebar = h.state().workspace_layout(h.ctx.content_rect()).sidebar;
        let pos = Pos2::new(sidebar.x + 48.0, sidebar.y + 16.0);
        batch_click(&mut h, pos, PointerButton::Secondary);
        digit(&mut h, Key::Num1, Modifiers::ALT);
        h.run();
        assert!(h.state().block_form.is_some());
        assert!(h.state().open_form.is_none());
    }
}

#[test]
fn modified_map_presses_are_one_edit_even_after_modifier_release_and_motion() {
    for storage in [Storage::TilePaletteMap, Storage::BlockOccurrences] {
        let (_dir, mut h) = gesture_map(storage, false);
        let first = center(&h, 0);
        let last = center(&h, 3);
        h.state_mut().selected = 1;
        for (os, modifiers, expected) in [
            (OperatingSystem::Windows, Modifiers::CTRL, [1, 1, 1, 255]),
            (OperatingSystem::Nix, Modifiers::COMMAND, [1, 1, 1, 255]),
            (OperatingSystem::Mac, MAC_COMMAND, [1, 1, 1, 255]),
            (
                OperatingSystem::Mac,
                Modifiers::SHIFT | MAC_COMMAND,
                [1, 1, 0, 255],
            ),
            (OperatingSystem::Mac, Modifiers::ALT, [1, 0, 1, 255]),
            (OperatingSystem::Mac, Modifiers::NONE, [1, 1, 1, 1]),
        ] {
            h.ctx.set_os(os);
            for batch in [false, true] {
                send(&mut h, first, PointerButton::Primary, true, modifiers);
                if !batch {
                    h.run();
                    if modifiers != Modifiers::NONE {
                        assert_map(&h, expected, true);
                    }
                }
                send(&mut h, last, PointerButton::Primary, false, Modifiers::NONE);
                h.run();
                assert!(h.state().stroke.is_empty());
                assert_map(&h, expected, true);
                h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
                h.run();
                assert_map(&h, [0, 1, 0, 255], false);
            }
        }
        // A selection after a replacement in the same frame uses the new ID.
        send(&mut h, first, PointerButton::Primary, true, MAC_COMMAND);
        send(
            &mut h,
            first,
            PointerButton::Primary,
            false,
            Modifiers::NONE,
        );
        send(
            &mut h,
            first,
            PointerButton::Secondary,
            true,
            Modifiers::NONE,
        );
        send(
            &mut h,
            first,
            PointerButton::Secondary,
            false,
            Modifiers::NONE,
        );
        h.run();
        assert_eq!(h.state().selected, 1);
        assert_map(&h, [1, 1, 1, 255], true);
        h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
        h.run();

        // A stroke that starts in the margin or a different tool cannot edit a block.
        let margin = first - Vec2::X * 32.0;
        send(
            &mut h,
            margin,
            PointerButton::Primary,
            true,
            Modifiers::NONE,
        );
        send(
            &mut h,
            first,
            PointerButton::Primary,
            false,
            Modifiers::NONE,
        );
        h.run();
        h.state_mut().event_ui.mode = true;
        send(&mut h, last, PointerButton::Primary, true, MAC_COMMAND);
        send(&mut h, last, PointerButton::Primary, false, Modifiers::NONE);
        h.run();
        assert_map(&h, [0, 1, 0, 255], false);
    }
}

fn last_tiles(h: &Harness<'_, Editor>) -> [u8; 16] {
    let loaded = h.state().loaded.as_ref().unwrap();
    if let Some(assets) = &loaded.attributed_assets {
        assets.blocks.blockset().offsets().blocks()[255]
    } else {
        *loaded
            .blockset
            .as_ref()
            .unwrap()
            .blockset()
            .block(255)
            .unwrap()
    }
}

#[test]
fn shift_pick_opens_the_revealed_block_with_normal_cancel_accept_and_undo() {
    for storage in [Storage::TilePaletteMap, Storage::BlockOccurrences] {
        for right in [false, true] {
            let (_dir, mut h) = gesture_map(storage, right);
            h.ctx.set_os(OperatingSystem::Mac);
            let pos = center(&h, 3);
            assert_eq!(h.state().sidebar_scroll, 0.0);
            for (button, modifiers, accept) in [
                (PointerButton::Secondary, Modifiers::SHIFT, false),
                // Some macOS window systems report Control-click as primary.
                (
                    PointerButton::Primary,
                    Modifiers::SHIFT | Modifiers::CTRL,
                    true,
                ),
            ] {
                send(&mut h, pos, button, true, modifiers);
                h.run();
                assert_eq!(h.state().selected, 255);
                assert!(h.state().block_form.is_some());
                send(&mut h, pos, button, false, Modifiers::NONE);
                h.run();
                assert!(h.state().sidebar_scroll > 0.0);
                assert!(!h.ctx.input(|i| i.pointer.any_down()));
                h.get_by_label("Block tile 0, 0").click();
                h.run();
                h.get_by_label(if accept { "OK" } else { "Cancel" }).click();
                h.run();
                assert!(h.state().block_form.is_none());
                let mut expected = [15; 16];
                if accept {
                    expected[0] = 0;
                }
                assert_eq!(last_tiles(&h), expected);
                assert_map(&h, [0, 1, 0, 255], false);
                assert_eq!(h.state().is_modified(), accept);
            }
            h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
            h.run();
            assert_eq!(last_tiles(&h), [15; 16]);
            assert!(!h.state().is_modified());
        }
    }
}

#[test]
fn scaled_map_brush_and_picker_hit_the_painted_cells_in_both_formats() {
    for storage in [Storage::TilePaletteMap, Storage::BlockOccurrences] {
        for right in [false, true] {
            let (_dir, mut h) = gesture_map(storage, right);
            h.state_mut().rulers = true;
            h.state_mut().ids = true;
            h.state_mut().event_ui.show = false;
            for (level, size) in MapZoom::ALL.into_iter().zip([32.0_f32, 64.0, 96.0, 128.0]) {
                h.state_mut().zoom = level;
                h.run();
                let layout = h.state().workspace_layout(h.ctx.content_rect());
                let pick = Pos2::new(layout.sidebar.x, layout.sidebar.y)
                    + Vec2::new(2.5, 0.5) * size.min(64.0);
                click_at(&mut h, pick);
                assert_eq!(h.state().selected, 2);
                let p = center(&h, 1) + Vec2::splat(size * 0.25);
                h.hover_at(p);
                h.run();
                let cursor = h.state().ruler_cursor.unwrap();
                assert_eq!((cursor.block_x, cursor.event_x, cursor.event_y), (1, 3, 1));
                let expected = Rect::from_center_size(center(&h, 1), Vec2::splat(size));
                let texture = h.state().textures[1].id();
                assert!(h.output().shapes.iter().any(|s| {
                    matches!(&s.shape, egui::Shape::Mesh(m) if m.texture_id == texture &&
                        m.calc_bounds().center().distance(expected.center()) < 1.0 && m.calc_bounds().size() == expected.size())
                }));
                click_at(&mut h, p);
                assert_map(&h, [0, 2, 0, 255], true);
                h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
                h.run();
                assert_map(&h, [0, 1, 0, 255], false);
                h.state_mut().selected = 0;
            }
            h.state_mut().selected = 2;
            let start = center(&h, 1);
            h.drag_at(start);
            h.run();
            assert!(!h.state().stroke.is_empty());
            h.key_press_modifiers(Modifiers::COMMAND, Key::OpenBracket);
            h.run();
            h.drop_at(start + Vec2::X * 80.0);
            h.run();
            assert_eq!(h.state().zoom, MapZoom::Triple);
            assert_map(&h, [0, 1, 0, 255], false);
        }
    }
}

fn connected_project(ext: &str, tiles: &str) -> tempfile::TempDir {
    let dir = fixture();
    let root = dir.path();
    for folder in ["constants", "data/maps"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    let here = root.join(format!("maps/Here.{ext}"));
    let shared = root.join(format!("maps/Shared.{ext}"));
    fs::write(&here, [0; 4]).unwrap();
    fs::write(&shared, [1; 8]).unwrap();
    fs::write(root.join("maps/Here.asm"), "\twarp_event 0, 0, STOP_B, 1\n").unwrap();
    fs::write(
        root.join("maps/Second.asm"),
        "\tbg_event 0, 0, BGEVENT_READ, Sign\n",
    )
    .unwrap();
    fs::write(root.join("data/maps/attributes.asm"),
            "map_attributes Here,HERE,0\nconnection east, First, STOP_A, 0\nfake_connection east, Second, STOP_B, 0.5, -1\nconnection east, Unknown, UNKNOWN, 0\nmap_attributes First,STOP_A,0\nmap_attributes Second,STOP_B,0\n").unwrap();
    fs::write(root.join("data/maps/blocks.asm"),format!("Here_BlockData: INCBIN \"maps/Here.{ext}\"\nFirst_BlockData:\nSecond_BlockData:\n INCBIN \"maps/Shared.{ext}\"\n")).unwrap();
    let table: String = ["Here", "First", "Second"]
        .into_iter()
        .map(|label| {
            format!(
                "\tmap {label}, TILESET_{tiles}, TOWN, LANDMARK_TOWN, MUSIC, FALSE, PALETTE_AUTO\n"
            )
        })
        .collect();
    fs::write(root.join("data/maps/maps.asm"), table).unwrap();
    fs::write(
        root.join("constants/map_constants.asm"),
        "\tnewgroup\n\tmap_const HERE, 2, 2\n\tmap_const STOP_A, 2, 4\n\tmap_const STOP_B, 4, 2\n",
    )
    .unwrap();
    dir
}

#[test]
fn connected_strips_use_declared_offsets_overlap_and_the_unsaved_guard() {
    for (storage, ext, tiles) in [
        (Storage::TilePaletteMap, "blk", "CLASSIC"),
        (Storage::BlockOccurrences, "ablk", "MODERN"),
    ] {
        let dir = connected_project(ext, tiles);
        let here = dir.path().join(format!("maps/Here.{ext}"));
        let shared = dir.path().join(format!("maps/Shared.{ext}"));
        let mut h = editor();
        h.state_mut().auto_roof_colors = false;
        open(&mut h, &here, storage);
        map_loading::wait_for_project_worker(&mut h, "neighbors", |e| {
            e.layers.neighbors.ready().is_some()
        });
        assert_eq!(h.state().layers.neighbors.ready(), Some(2));
        let a = h.get_by_label("Connected map First").rect();
        let b = h.get_by_label("Connected map Second").rect();
        assert!(a.intersects(b));
        assert_eq!(
            b.width(),
            3. * h.state().workspace_layout(h.ctx.content_rect()).block_size
        );
        click_at(&mut h, b.center());
        assert!(!h.state().is_modified());
        assert!(h.state().pending_document.is_none());
        h.state_mut().rulers = true;
        h.state_mut().zoom = MapZoom::Double;
        h.run();
        h.state_mut().selected = 1;
        // A full run between press and release can exceed the click time limit.
        let shift = |h: &mut Harness<'_, Editor>, pos| {
            for pressed in [true, false] {
                send(h, pos, PointerButton::Primary, pressed, Modifiers::SHIFT);
                h.step();
            }
            h.run();
        };
        let pos = center(&h, 0);
        shift(&mut h, pos);
        assert_eq!(
            h.state().loaded.as_ref().unwrap().document.map().blocks(),
            [1; 4]
        );
        let pos = h
            .get_by_label("Connected map First")
            .rect()
            .intersect(h.get_by_label("Connected map Second").rect())
            .center();
        assert!(h.state().is_modified());
        shift(&mut h, pos);
        assert!(
            h.state().pending_document.is_some(),
            "pos {pos:?}, error {:?}, dirty {}, blocked {}",
            h.state().error,
            h.state().is_modified(),
            h.state().interaction_blocked()
        );
        h.get_by_label("Cancel").click();
        h.run();
        assert!(h.state().is_modified());
        h.state_mut().event_ui.mode = true;
        h.run();
        shift(&mut h, pos);
        h.get_by_label("OK").click();
        h.step();
        map_loading::wait_for_load(&mut h);
        assert!(h.state().error.is_none(), "{:?}", h.state().error);
        let map = &h.state().loaded.as_ref().unwrap().document;
        assert_eq!(map.metadata().name, "Second");
        assert_eq!(map.map().width(), 4);
        assert_eq!(fs::read(&shared).unwrap(), [1; 8]);
        assert_eq!(fs::read(&here).unwrap(), [0; 4]);
        open(&mut h, &here, storage);
        let ctx = h.ctx.clone();
        h.state_mut()
            .event_action(event_workflows::EventAction::Warp(0), &ctx);
        map_loading::wait_for_load(&mut h);
        assert_eq!(
            h.state().loaded.as_ref().unwrap().document.metadata().name,
            "Second"
        );
    }
}

fn big_sprite(root: &Path) -> std::path::PathBuf {
    for folder in ["constants", "data/sprites", "gfx/sprites"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    fs::write(
        root.join("constants/sprite_constants.asm"),
        "\tconst_def\n\tconst SPRITE_NONE\n\tconst SPRITE_BIG\n",
    )
    .unwrap();
    fs::write(
        root.join("data/sprites/sprites.asm"),
        "\toverworld_sprite BigGFX, 12, STANDING_SPRITE, PAL_OW_BLUE\n",
    )
    .unwrap();
    fs::write(
        root.join("gfx/sprites.asm"),
        "BigGFX:: INCBIN \"gfx/sprites/big.2bpp\"",
    )
    .unwrap();
    let sheet = root.join("gfx/sprites/big.2bpp");
    fs::write(&sheet, [255; 128]).unwrap();
    sheet
}

#[test]
fn sprite_and_unknown_object_keep_their_hit_order_drag_anchor_and_script() {
    for (storage, name, ext) in [
        (Storage::TilePaletteMap, "Classic", "blk"),
        (Storage::BlockOccurrences, "Modern", "ablk"),
    ] {
        let dir = fixture();
        let root = dir.path();
        let sheet = big_sprite(root);
        let script = root.join(format!("maps/{name}.asm"));
        let source = "Header:\r\n\tdb 42 ; keep\r\n\tobject_event 0, 0, SPRITE_BIG, SPRITEMOVEDATA_BIGDOLLSYM, 0, 0, -1, -1, 0, OBJECTTYPE_SCRIPT, 0, First, -1 ; big\r\n\tobject_event 1, 0, SPRITE_BIG, SPRITEMOVEDATA_CUSTOM, 0, 0, -1, -1, 0, OBJECTTYPE_SCRIPT, 0, Second, -1 ; other\r\n";
        fs::write(&script, source).unwrap();
        let mut h = editor();
        let file = root.join(format!("{name}.2x1.{}.{ext}", name.to_lowercase()));
        open(&mut h, &file, storage);
        h.state_mut().event_ui.mode = true;
        map_loading::wait_for_project_worker(&mut h, "event graphics", |e| {
            e.layers.sprites.count() == 1
        });
        let big = "Event 0: object_event";
        let missing = "Event 1: object_event";
        for zoom in [MapZoom::Normal, MapZoom::Double] {
            h.state_mut().zoom = zoom;
            h.run();
            let cell = zoom.block_size() / 2.;
            let a = h.get_by_label(big).rect();
            let b = h.get_by_label(missing).rect();
            assert_eq!(a.size(), Vec2::splat(2. * cell));
            assert_eq!(b.size(), Vec2::splat(cell));
            assert!(a.contains(b.center()));
            h.hover_at(b.center());
            h.run();
            assert_eq!(h.state().event_ui.hovered_event, Some(1));
            // Drag the marker out of the overlap. Take the large sprite by its bottom right cell.
            for (label, pos) in [
                (missing, b.center()),
                (big, a.max - Vec2::splat(cell * 0.5)),
            ] {
                let before = h.get_by_label(label).rect();
                h.drag_at(pos);
                h.step();
                h.hover_at(pos + Vec2::X * cell);
                h.step();
                h.drop_at(pos + Vec2::X * cell);
                h.run();
                assert_eq!(
                    h.get_by_label(label).rect().min,
                    before.min + Vec2::X * cell
                );
                assert!(h.state().is_modified());
                h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
                h.run();
                assert_eq!(h.get_by_label(label).rect(), before);
            }
        }
        h.get_by_label("View").click();
        h.run();
        h.get_by_label("Object Sprites").click();
        h.run();
        assert_eq!(
            h.get_by_label(big).rect().size(),
            h.get_by_label(missing).rect().size()
        );
        assert!(!h.state().is_modified());
        let ctx = h.ctx.clone();
        for i in 0..2 {
            h.state_mut()
                .event_action(event_workflows::EventAction::Options(i), &ctx);
            h.run();
            h.get_by_label("Event X").click();
            h.run();
            h.key_press_modifiers(Modifiers::COMMAND, Key::A);
            h.run();
            h.get_by_label("Event X").type_text(&(i + 2).to_string());
            h.run();
            h.get_by_label("OK").click();
            h.run();
        }
        h.state_mut().save_events();
        crate::editor::save_feedback::tests::dismiss(&mut h);
        assert!(h.state().error.is_none(), "{:?}", h.state().error);
        let expected = source
            .replace("object_event 0, 0,", "object_event  2,  0,")
            .replace("object_event 1, 0,", "object_event  3,  0,");
        assert_eq!(fs::read_to_string(script).unwrap(), expected);
        assert_eq!(fs::read(sheet).unwrap(), [255; 128]);
    }
}

#[test]
fn interface_scale_keeps_physical_map_size_and_pointer_hits_independent() {
    for (storage, right) in [
        (Storage::TilePaletteMap, false),
        (Storage::BlockOccurrences, true),
    ] {
        let (_dir, mut h) = gesture_map(storage, right);
        h.state_mut().rulers = true;
        h.state_mut().selected = 42;
        h.run();
        let initial = h.get_by_label("View").rect().height();
        h.get_by_label("View").click();
        h.run();
        h.get_by_label("Interface Scale").hover();
        h.run();
        h.get_by_label("Large (125%)").click();
        h.run();
        assert_eq!(h.ctx.zoom_factor(), 1.25);
        for scale in [1.25, 1.5, 1.] {
            if scale != 1.25 {
                h.key_combination_modifiers(Modifiers::ALT, &[Key::V]);
                h.run();
                h.key_press(Key::F);
                h.run();
                h.key_press(if scale == 1. { Key::Num1 } else { Key::Num3 });
                h.run();
            }
            assert_eq!(h.ctx.zoom_factor(), scale);
            assert_eq!(h.state().zoom, MapZoom::Normal);
            for dpi in [1., 1.25, 2.] {
                h.input_mut()
                    .viewports
                    .get_mut(&egui::ViewportId::ROOT)
                    .unwrap()
                    .native_pixels_per_point = Some(dpi);
                h.run();
                let layout = h.state().workspace_layout(h.ctx.content_rect());
                let ppp = h.ctx.pixels_per_point();
                assert!((layout.block_size * ppp - 32. * dpi).abs() < 0.001);
                assert!(h.get_by_label("View").rect().height() * ppp >= initial * dpi * scale - 1.);
                let pos = center(&h, 2);
                click_at(&mut h, pos);
                assert_map(&h, [0, 1, 42, 255], true);
                h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
                h.run();
                assert_map(&h, [0, 1, 0, 255], false);
            }
        }
    }
}

#[cfg(feature = "visual-tests")]
#[test]
fn connected_events_use_gray_and_yield_shared_cells_to_the_active_map() {
    for (storage, ext, tiles) in [
        (Storage::TilePaletteMap, "blk", "CLASSIC"),
        (Storage::BlockOccurrences, "ablk", "MODERN"),
    ] {
        let dir = connected_project(ext, tiles);
        let root = dir.path();
        let sheet = big_sprite(root);
        fs::create_dir_all(root.join("gfx/overworld")).unwrap();
        fs::write(
            root.join("gfx/overworld/npc_sprites.pal"),
            "\tRGB 31,31,31, 15,15,31, 5,5,26, 0,0,0 ; blue\n",
        )
        .unwrap();
        fs::write(sheet, [255u8, 0].repeat(64)).unwrap();
        // The second strip starts at cell (2,1). Only its cells at x >= 2 are visible.
        let object = |x, y| {
            format!(
                "\tobject_event {x}, {y}, SPRITE_BIG, SPRITEMOVEDATA_BIGDOLLSYM, 0, 0, -1, -1, 0, OBJECTTYPE_SCRIPT, 0, Doll, -1\n"
            )
        };
        let sign = |x, y| format!("\tbg_event {x}, {y}, BGEVENT_READ, Sign\n");
        fs::write(
            root.join("maps/Here.asm"),
            sign(4, 1) + &sign(4, 2) + &object(0, 0),
        )
        .unwrap();
        fs::write(
            root.join("maps/Second.asm"),
            sign(2, 0) + &sign(3, 0) + &object(4, 0),
        )
        .unwrap();
        let mut h = editor();
        h.state_mut().auto_roof_colors = false;
        open(&mut h, &root.join(format!("maps/Here.{ext}")), storage);
        h.state_mut().event_ui.mode = true;
        h.state_mut().layers.options.sprites = true;
        map_loading::wait_for_project_worker(&mut h, "objects and strips", |e| {
            e.layers.neighbors.ready() == Some(2) && e.layers.sprites.count() == 1
        });
        h.remove_cursor();
        h.run();
        let origin = center(&h, 0) - Vec2::splat(16.);
        let at = |x: f32, y: f32| origin + Vec2::new(x, y) * 16. + Vec2::splat(3.);
        let sample = |h: &mut Harness<'_, Editor>| {
            let img = h.render().unwrap();
            [(4., 1.), (5., 1.), (0., 0.), (6., 1.), (4., 2.)].map(|(x, y)| {
                let p = at(x, y);
                let [r, g, b, _] = img.get_pixel(p.x as u32, p.y as u32).0;
                [r, g, b]
            })
        };
        let [active, neighbor, color, gray, single] = sample(&mut h);
        assert_eq!(
            active, single,
            "The connected copy must not change the active color"
        );
        let neutral = |[r, g, b]: [u8; 3]| r == g && g == b;
        assert!(
            !neutral(active) && neutral(neighbor),
            "{active:?} {neighbor:?}"
        );
        assert!(!neutral(color) && neutral(gray), "{color:?} {gray:?}");
        // Moving the active sign must expose the connected copy immediately.
        send(
            &mut h,
            at(4., 1.),
            PointerButton::Primary,
            true,
            Modifiers::NONE,
        );
        h.step();
        h.hover_at(at(3., 2.));
        h.run();
        assert_eq!(sample(&mut h)[0], neighbor);
        send(
            &mut h,
            at(3., 2.),
            PointerButton::Primary,
            false,
            Modifiers::NONE,
        );
        h.run();
        assert_eq!(sample(&mut h)[0], neighbor);
        assert_eq!(
            fs::read_to_string(root.join("maps/Second.asm")).unwrap(),
            sign(2, 0) + &sign(3, 0) + &object(4, 0)
        );
    }
}

#[test]
#[ignore = "requires the pinned Red, Yellow and Polished Crystal projects"]
fn real_object_sprites_toggle_in_red_yellow_and_item_ball_maps() {
    for (key, path, storage, expected) in [
        (
            "POLISHED_MAP_POKERED",
            "PalletTown.blk",
            Storage::TilePaletteMap,
            3,
        ),
        (
            "POLISHED_MAP_POKEYELLOW",
            "PalletTown.blk",
            Storage::TilePaletteMap,
            3,
        ),
        (
            "POLISHED_CRYSTAL_SWAPS",
            "Route29.ablk",
            Storage::BlockOccurrences,
            1,
        ),
        (
            "POLISHED_CRYSTAL_SWAPS",
            "GoldenrodUnderground.ablk",
            Storage::BlockOccurrences,
            1,
        ),
        (
            "POLISHED_CRYSTAL_SWAPS",
            "IcePath1F.ablk",
            Storage::BlockOccurrences,
            1,
        ),
    ] {
        let root = PathBuf::from(std::env::var_os(key).unwrap());
        let mut h = editor();
        // The editor requests only the frames in the visible part of the map.
        h.set_size(Vec2::new(2000., 1800.));
        h.state_mut().zoom = MapZoom::Normal;
        h.state_mut().layers.options.connections = false;
        h.state_mut().layers.options.sprites = false;
        open(&mut h, &root.join("maps").join(path), storage);
        h.state_mut().set_event_mode(true);
        h.run();
        let script = |h: &Harness<'_, Editor>| {
            h.state()
                .loaded
                .as_ref()
                .unwrap()
                .events
                .as_ref()
                .unwrap()
                .script()
                .render()
        };
        let original = script(&h);
        assert_eq!(h.state().layers.sprites.count(), 0);
        let toggle = |h: &mut Harness<'_, Editor>| {
            h.get_by_label("View").click();
            h.run();
            h.get_by_label("Object Sprites").click();
            h.run();
        };
        toggle(&mut h);
        let targets = h
            .state()
            .loaded
            .as_ref()
            .unwrap()
            .events
            .as_ref()
            .unwrap()
            .script()
            .events()
            .entries()
            .iter()
            .map(|e| e.definition())
            .filter(|d| {
                if storage == Storage::TilePaletteMap {
                    d.kind == polished_map_core::EventKind::ObjectEvent
                } else {
                    d.kind.macro_name().ends_with("ball_event")
                }
            })
            .cloned()
            .collect::<Vec<_>>();
        assert!(targets.len() >= expected, "{path}");
        assert!(h.state().layers.options.sprites);
        map_loading::wait_for_project_worker(
            &mut h,
            &format!("object sprites in {key}/{path}"),
            |e| targets.iter().all(|d| e.layers.sprites.has_image(d)),
        );
        toggle(&mut h);
        assert_eq!(h.state().layers.sprites.count(), 0);
        assert!(!h.state().is_modified());
        assert_eq!(script(&h), original);
    }
}
