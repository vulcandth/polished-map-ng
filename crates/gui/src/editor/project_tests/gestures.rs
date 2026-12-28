//! Real editor routing, with OS-specific raw modifiers independent of the host.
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
        // A pick delivered after a replacement in the same frame uses the new ID.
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

        // A stroke entering from the margin or from another tool cannot edit a block.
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
