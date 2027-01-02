//! Visible bounds, marker priority, numeric input and the shared event script.
use super::*;
use egui::{Key, Modifiers, PointerButton};
use event_workflows::EventChange;

const SCRIPT: &str = concat!(
    "\tcallback MAPCALLBACK_CMDQUEUE, Setup\nSetup:\n\tusepaletteswap .List\n\tendcallback\n.List:\n",
    "\tpaletteswap 1, 7, 1, 5, PAL_BG_GRAY, NULL, PAL_BG_WATER ; preserve\n",
    "\tpaletteswap 5, 255, 3, 255, PAL_BG_RED, NULL, PAL_BG_GREEN\n",
    "\tdb -1\n\tobject_event 2, 2, SPRITE_OTHER, CUSTOM\n",
);
const FIRST: &str = "Palette swap 1 GRAY";
const SECOND: &str = "Palette swap 2 RED";

fn setup(scale: f32) -> (tempfile::TempDir, Harness<'static, Editor>) {
    let dir = fixture();
    let root = dir.path();
    fs::write(
        root.join("gfx/tilesets/bg_tiles.pal"),
        "\tRGB 31,31,31\n\tRGB 16,16,16\n\tRGB 8,8,8\n\tRGB 0,0,0\n".repeat(32),
    )
    .unwrap();
    fs::write(root.join("maps/Modern.asm"), SCRIPT).unwrap();
    let path = root.join("Modern.8x5.modern.ablk");
    fs::write(&path, [0; 40]).unwrap();
    let mut h = editor_at_scale(scale);
    h.state_mut().preferred_palette = Some(PaletteSet::Day);
    open(&mut h, &path, Storage::BlockOccurrences);
    h.state_mut().set_event_mode(true);
    h.run();
    assert!(
        h.state()
            .loaded
            .as_ref()
            .unwrap()
            .editable_swaps()
            .is_some()
    );
    assert!(h.query_by_label(FIRST).is_none());
    (dir, h)
}

fn choose(h: &mut Harness<'_, Editor>, menu: &str, item: &str) {
    h.get_by_label(menu).click();
    h.run();
    h.get_by_label(item).click();
    h.run();
}

fn right_click(h: &mut Harness<'_, Editor>, pos: Pos2) {
    h.hover_at(pos);
    h.run();
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos,
            button: PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        h.run();
    }
}

fn enter(h: &mut Harness<'_, Editor>, field: &str, value: &str) {
    h.get_by_label(field).click();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.run();
    h.get_by_label(field).type_text(value);
    h.run();
}

fn undo(h: &mut Harness<'_, Editor>) {
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run();
}

fn current(h: &Harness<'_, Editor>, index: usize) -> [u8; 4] {
    h.state().loaded.as_ref().unwrap().editable_swaps().unwrap()[index]
        .bounds()
        .values()
}

fn drag(h: &mut Harness<'_, Editor>, start: Pos2, delta: Vec2) {
    h.drag_at(start);
    h.step();
    h.hover_at(start + delta);
    h.step();
    h.drop_at(start + delta);
    h.run();
}

#[test]
fn swap_bounds_follow_zoom_clip_at_the_map_and_give_events_priority() {
    for scale in [1.0, 1.5, 2.0] {
        let (_dir, mut h) = setup(scale);
        choose(&mut h, "View", "Palette Swap Bounds");
        for zoom in [MapZoom::Normal, MapZoom::Double] {
            h.state_mut().zoom = zoom;
            h.run();
            let cell = zoom.block_size() / 2.;
            let first = h.get_by_label(FIRST).rect();
            let second = h.get_by_label(SECOND).rect();
            let object = h.get_by_label("Event 0: object_event").rect();
            assert_eq!(first.size(), Vec2::new(6., 4.) * cell);
            assert_eq!(second.min, first.min + Vec2::new(4., 2.) * cell);
            assert_eq!(second.size(), Vec2::new(11., 7.) * cell);
            assert!(first.contains(object.center()));
            right_click(&mut h, object.center());
            assert!(
                h.query_by_label("Event X").is_some(),
                "scale={scale:?} first={first:?} obj={object:?} pointer={:?} dialog={} hovered={:?}",
                h.ctx.pointer_hover_pos(),
                h.state().event_ui.has_dialog(),
                h.state().event_ui.hovered_event
            );
            h.key_press(Key::Escape);
            h.run();
            drag(&mut h, object.center(), Vec2::X * cell);
            assert_eq!(current(&h, 0), [1, 7, 1, 5]);
            assert_eq!(
                h.get_by_label("Event 0: object_event").rect().min,
                object.min + Vec2::X * cell
            );
            undo(&mut h);
            // The first rectangle ends inside the second one. An edge has priority over an interior.
            drag(
                &mut h,
                first.max - Vec2::splat(2.),
                Vec2::new(2., 1.) * cell,
            );
            assert_eq!(current(&h, 0), [1, 9, 1, 6]);
            assert_eq!(current(&h, 1), [5, 255, 3, 255]);
            undo(&mut h);
            let grab = first.min + Vec2::new(3.5, 1.5) * cell;
            drag(&mut h, grab, Vec2::new(2., -1.) * cell);
            assert_eq!(current(&h, 0), [3, 9, 0, 4]);
            undo(&mut h);
            assert!(!h.state().is_modified());
        }
    }
}

#[test]
fn swap_bounds_dialog_validates_both_axes_and_groups_all_edits() {
    let (dir, mut h) = setup(1.);
    let path = dir.path().join("maps/Modern.asm");
    choose(&mut h, "View", "Palette Swap Bounds");
    let first = h.get_by_label(FIRST).rect();
    right_click(&mut h, first.min + Vec2::new(2., 10.));
    assert!(h.state().event_ui.has_dialog());
    for windows in [true, false] {
        h.state_mut().windows_dialogs = windows;
        h.run();
        let ok = h.get_by_label("OK").rect();
        let cancel = h.get_by_label("Cancel").rect();
        assert_eq!(ok.left() < cancel.left(), windows);
        assert_eq!(ok.top(), cancel.top());
        assert!(!ok.intersects(cancel));
    }
    enter(&mut h, "Swap 1 Left", "7");
    h.key_press(Key::Enter);
    h.run();
    assert!(h.get_by_label("OK").accesskit_node().is_disabled());
    assert_eq!(current(&h, 0), [1, 7, 1, 5]);
    enter(&mut h, "Swap 1 Left", "2");
    enter(&mut h, "Swap 2 Bottom", "3");
    h.key_press(Key::Enter);
    h.run();
    assert!(h.get_by_label("OK").accesskit_node().is_disabled());
    h.key_press(Key::Escape);
    h.run();
    assert!(!h.state().is_modified());
    choose(&mut h, "View", "Palette Swap Bounds");
    assert!(h.query_by_label(FIRST).is_none());
    choose(&mut h, "Tools", "Edit Palette Swap Bounds…");
    enter(&mut h, "Swap 1 Right", "9");
    enter(&mut h, "Swap 2 Top", "1");
    h.get_by_label("OK").click();
    h.run();
    assert_eq!(current(&h, 0), [1, 9, 1, 5]);
    assert_eq!(current(&h, 1), [5, 255, 1, 255]);
    assert!(h.state().is_modified());
    assert_eq!(fs::read_to_string(&path).unwrap(), SCRIPT);
    let preview = |h: &Harness<'_, Editor>| {
        h.state()
            .layers
            .preview(h.state().loaded.as_ref().unwrap())
            .unwrap()
            .state([8, 1])
    };
    assert_eq!(preview(&h), 3);
    undo(&mut h);
    assert_eq!(preview(&h), 0);
    assert!(!h.state().is_modified());
    h.get_by_label("Redo").click();
    h.run();
    assert_eq!(preview(&h), 3);
    h.state_mut().save_events();
    crate::editor::save_feedback::tests::dismiss(&mut h);
    assert!(!h.state().is_modified());
    let expected = SCRIPT
        .replace("1, 7, 1", "1, 9, 1")
        .replace("255, 3,", "255, 1,");
    assert_eq!(fs::read_to_string(&path).unwrap(), expected);
    fs::write(&path, SCRIPT).unwrap();
    h.state_mut().request_event_change(EventChange::Reload);
    h.run();
    assert_eq!(preview(&h), 0);
    assert_eq!(current(&h, 1), [5, 255, 3, 255]);
}

#[test]
fn boundaries_are_independent_of_colors_and_do_not_edit_another_script() {
    let (dir, mut h) = setup(1.);
    choose(&mut h, "View", "Palette Swap Bounds");
    choose(&mut h, "View", "Palette Swaps");
    let l = h.state().loaded.as_ref().unwrap();
    assert!(h.state().layers.preview(l).is_none());
    assert!(h.query_by_label(FIRST).is_some());
    let other = dir.path().join("maps/Other.asm");
    let text = SCRIPT.replace("1, 7, 1", "5, 9, 1");
    fs::write(&other, &text).unwrap();
    let initial = h.get_by_label(FIRST).rect();
    for change in [EventChange::Unload, EventChange::Load(other.clone())] {
        h.state_mut().request_event_change(change);
        h.run();
        assert!(
            h.state()
                .loaded
                .as_ref()
                .unwrap()
                .editable_swaps()
                .is_none()
        );
        let rect = h.get_by_label(FIRST).rect();
        assert_eq!(rect, initial);
        right_click(&mut h, rect.min + Vec2::splat(2.));
        assert!(!h.state().event_ui.has_dialog());
        drag(&mut h, rect.center(), Vec2::X * 16.);
        assert!(!h.state().is_modified());
    }
    assert_eq!(fs::read_to_string(&other).unwrap(), text);
}

#[cfg(feature = "visual-tests")]
#[test]
fn swap_bounds_review() {
    let (_dir, mut h) = setup(1.);
    // The reference image uses the Windows button order on each host.
    h.state_mut().windows_dialogs = true;
    choose(&mut h, "View", "Palette Swap Bounds");
    h.remove_cursor();
    h.run();
    let mut shots = egui_kittest::SnapshotResults::new();
    shots.add(snapshot::check(&mut h, "palette-swap-boxes"));
    let first = h.get_by_label(FIRST).rect();
    right_click(&mut h, first.min + Vec2::new(2., 10.));
    h.remove_cursor();
    h.run();
    shots.add(snapshot::check(&mut h, "palette-swap-editor"));
    shots.unwrap();
}

#[test]
fn swap_drag_cancels_and_clipped_edges_keep_unedited_values() {
    let (dir, mut h) = setup(1.);
    choose(&mut h, "View", "Palette Swap Bounds");
    let second = h.get_by_label(SECOND).rect();
    let cell = second.height() / 7.;
    let edge = second.right_center() - Vec2::X * 2.;
    let inside = edge - Vec2::X * (2. * cell);
    h.drag_at(edge);
    h.step();
    h.hover_at(inside);
    h.step();
    assert!(h.state().event_ui.dragging());
    assert_eq!(current(&h, 1), [5, 255, 3, 255]);
    h.key_press(Key::Escape);
    h.step();
    h.drop_at(inside);
    h.run();
    assert!(!h.state().event_ui.dragging());
    assert!(!h.state().is_modified());
    drag(&mut h, edge, Vec2::X * cell);
    assert_eq!(current(&h, 1), [5, 255, 3, 255]);
    drag(&mut h, edge, -Vec2::X * cell * 2.);
    assert_eq!(current(&h, 1), [5, 14, 3, 255]);
    let map = dir.path().join("Modern.8x5.modern.ablk");
    let script = dir.path().join("maps/Modern.asm");
    // An external edit to the map must not prevent an event-only save or change the map.
    fs::write(&map, [1; 40]).unwrap();
    h.state_mut().save();
    crate::editor::save_feedback::tests::dismiss(&mut h);
    assert!(h.state().error.is_none(), "{:?}", h.state().error);
    assert!(!h.state().is_modified());
    assert_eq!(fs::read(&map).unwrap(), [1; 40]);
    assert_eq!(
        fs::read_to_string(&script).unwrap(),
        SCRIPT.replace("5, 255, 3", "5, 14, 3")
    );
}

#[test]
fn all_eight_declarations_remain_editable_when_some_do_not_intersect_the_map() {
    let (dir, mut h) = setup(1.);
    let more = "\tpaletteswap 22, 255, 31, 255, PAL_BG_YELLOW, NULL, PAL_BG_RED\n";
    let source = SCRIPT.replace("\tdb -1", &format!("{}\tdb -1", more.repeat(6)));
    fs::write(dir.path().join("maps/Modern.asm"), &source).unwrap();
    h.state_mut().request_event_change(EventChange::Reload);
    h.run();
    choose(&mut h, "Tools", "Edit Palette Swap Bounds…");
    let top = h.get_by_label("Swap 1 Left").rect();
    let last = h.get_by_label("Swap 8 Bottom").rect();
    let ok = h.get_by_label("OK").rect();
    assert!(top.left() < last.left() && top.bottom() < last.top());
    assert!(last.bottom() < ok.top());
    for rect in [top, last, ok] {
        assert!(h.ctx.content_rect().contains_rect(rect), "{rect:?}");
    }
    enter(&mut h, "Swap 8 Left", "4");
    enter(&mut h, "Swap 8 Top", "2");
    h.get_by_label("OK").click();
    h.run();
    assert_eq!(current(&h, 7), [4, 255, 2, 255]);
    assert_eq!(current(&h, 6), [22, 255, 31, 255]);
    undo(&mut h);
    assert!(!h.state().is_modified());
}
