//! Test collision search and text input through project file operations.
use super::*;
use crate::editor::block_workflow_tests::open_block;
use egui::{Key, Modifiers};

const QUADRANTS: [&str; 4] = [
    "Collision top left",
    "Collision top right",
    "Collision bottom left",
    "Collision bottom right",
];
const SOURCE: &str = "\ttilecoll WALL, WALL, OLD + 2, WALL ; preserve\r\n\ttilecoll FLOOR, WALL, WALL, WALL ; second\r\n";
const CASES: [(Storage, &str, &str); 2] = [
    (
        Storage::TilePaletteMap,
        "Classic.2x1.classic.blk",
        "classic",
    ),
    (
        Storage::BlockOccurrences,
        "Modern.2x1.modern.ablk",
        "modern",
    ),
];

fn load(
    storage: Storage,
    map: &str,
    tiles: &str,
    scale: f32,
) -> (tempfile::TempDir, Harness<'static, Editor>, PathBuf) {
    let dir = fixture();
    let root = dir.path();
    fs::create_dir(root.join("constants")).unwrap();
    let mut catalog="DEF COLL_FLOOR EQU $00\nDEF COLL_WALL EQU $07\nDEF COLL_WATER EQU $08\nDEF COLL_SALT_WATER EQU $09\n".to_owned();
    for i in 0..300 {
        catalog.push_str(&format!("DEF COLL_JUMP_{i} EQU {i}\n"));
    }
    fs::write(root.join("constants/collision_constants.asm"), catalog).unwrap();
    let path = root.join(format!("data/tilesets/{tiles}_collision.asm"));
    fs::write(&path, SOURCE).unwrap();
    let mut h = editor_at_scale(scale);
    open(&mut h, &root.join(map), storage);
    (dir, h, path)
}

fn input(h: &mut Harness<'_, Editor>, label: &str, text: &str) {
    if !h.get_by_label(label).is_focused() {
        h.get_by_label(label).focus();
    }
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.run();
    h.get_by_label(label).type_text(text);
    h.run();
}

#[test]
fn tab_replaces_each_collision_value_without_an_extra_select_all() {
    for (storage, map, tiles) in CASES {
        for suggestions in [false, true] {
            let (_dir, mut h, path) = load(storage, map, tiles, 1.0);
            if !suggestions {
                h.state_mut().loaded.as_mut().unwrap().collision_catalog = Default::default();
            }
            open_block(&mut h, 0);
            h.get_by_label(QUADRANTS[0]).click();
            h.run();
            for (index, shift) in [
                (1, false),
                (2, false),
                (3, false),
                (2, true),
                (1, true),
                (0, true),
            ] {
                h.key_press_modifiers(
                    if shift {
                        Modifiers::SHIFT
                    } else {
                        Modifiers::NONE
                    },
                    Key::Tab,
                );
                h.run();
                let label = QUADRANTS[index];
                assert!(
                    h.get_by_label(label).is_focused(),
                    "{map}, {label}, reverse={shift}"
                );
                let new = if shift { "CUSTOM" } else { "WATER" };
                h.get_by_label(label).type_text(new);
                h.run();
                assert_eq!(
                    h.get_by_label(label).value().as_deref(),
                    Some(new),
                    "{map}, {label}"
                );
            }
            if egui::Popup::is_any_open(&h.ctx) {
                h.key_press(Key::Escape);
                h.run();
            }
            h.get_by_label("Cancel").click();
            h.run();
            assert!(h.state().block_form.is_none() && !h.state().is_modified());
            assert_eq!(fs::read_to_string(&path).unwrap(), SOURCE);
        }
    }
}

#[test]
fn collision_tab_and_typing_in_one_frame_replace_only_the_new_field() {
    for (storage, map, tiles) in CASES {
        let (_dir, mut h, _) = load(storage, map, tiles, 1.0);
        open_block(&mut h, 0);
        let first = h.get_by_label(QUADRANTS[0]).rect();
        super::gestures::click_at(&mut h, egui::pos2(first.left() + 2.0, first.center().y));
        h.event(egui::Event::Text("X".into()));
        h.run();
        assert_eq!(
            h.get_by_label(QUADRANTS[0]).value().as_deref(),
            Some("XWALL")
        );

        // A frame can contain Tab and the first characters for the next field.
        let [down, up] = crate::editor::widgets::tab_events(Modifiers::NONE);
        h.input_mut().events.extend([
            egui::Event::Text("Y".into()),
            down,
            up,
            egui::Event::Text("FLOOR".into()),
        ]);
        h.run();
        assert!(h.get_by_label(QUADRANTS[1]).is_focused());
        assert_eq!(
            h.get_by_label(QUADRANTS[0]).value().as_deref(),
            Some("XYWALL")
        );
        let [down, up] = crate::editor::widgets::tab_events(Modifiers::SHIFT);
        h.input_mut()
            .events
            .extend([down, up, egui::Event::Paste("WATER".into())]);
        h.run();
        assert!(h.get_by_label(QUADRANTS[0]).is_focused());
        for (label, value) in QUADRANTS
            .into_iter()
            .zip(["WATER", "FLOOR", "OLD + 2", "WALL"])
        {
            assert_eq!(
                h.get_by_label(label).value().as_deref(),
                Some(value),
                "{map} {label}"
            );
        }
    }
}

#[test]
fn collision_search_keyboard_pointer_and_custom_text_save_only_the_intended_values() {
    for (storage, map, tiles) in CASES {
        let (_dir, mut h, path) = load(storage, map, tiles, 1.0);
        open_block(&mut h, 0);
        input(&mut h, QUADRANTS[0], "coll_wAt");
        assert!(h.query_by_label("WALL").is_none());
        let water = h.get_by_label("WATER").rect();
        assert!(water.top() < h.get_by_label("SALT_WATER").rect().top());
        h.key_press(Key::ArrowDown);
        h.run();
        h.key_press(Key::Enter);
        h.run();
        assert!(h.get_by_label(QUADRANTS[0]).is_focused());
        assert!(!egui::Popup::is_any_open(&h.ctx));

        h.get_by_label(QUADRANTS[1]).click();
        h.run();
        let next = h.get_by_label("JUMP_0").rect().top();
        h.get_by_label("Scroll down").click();
        h.run();
        assert!(h.get_by_label("JUMP_0").rect().top() < next);
        assert!(h.get_by_label(QUADRANTS[1]).is_focused());
        input(&mut h, QUADRANTS[1], "coll_");
        h.key_press(Key::ArrowUp);
        h.run();
        h.get_by_label("JUMP_299").click();
        h.run();
        assert!(h.get_by_label(QUADRANTS[1]).is_focused());
        assert!(!egui::Popup::is_any_open(&h.ctx));

        input(&mut h, QUADRANTS[3], "NEW + 1");
        assert!(h.query_by_label("No matches").is_some());
        h.key_press(Key::Enter);
        h.run();
        assert!(!egui::Popup::is_any_open(&h.ctx));
        assert_eq!(fs::read_to_string(&path).unwrap(), SOURCE);
        h.get_by_label("OK").click();
        h.run();
        assert!(h.state().block_form.is_none(), "{:?}", h.state().error);
        h.state_mut().save_blockset();
        assert!(h.state().error.is_none(), "{:?}", h.state().error);
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            SOURCE.replacen(
                "WALL, WALL, OLD + 2, WALL",
                "WATER, JUMP_299, OLD + 2, NEW + 1",
                1
            )
        );
    }
}

#[test]
fn collision_list_fits_each_quadrant_and_tab_or_escape_dismisses_only_the_list() {
    for (storage, map, tiles) in CASES {
        for scale in [1.0, 1.5, 2.0] {
            let (_dir, mut h, path) = load(storage, map, tiles, scale);
            assert_eq!(h.ctx.pixels_per_point(), scale);
            assert_eq!(h.ctx.content_rect().size(), Vec2::new(800.0, 600.0));
            open_block(&mut h, 0);
            for (index, label) in QUADRANTS.into_iter().enumerate() {
                h.get_by_label(label).click();
                h.run();
                let field = h.get_by_label(label).rect();
                let first = h.get_by_label("FLOOR").rect();
                assert!(
                    first.bottom() <= field.top() + 1.0,
                    "{scale}: {first:?} vs {field:?}"
                );
                assert!(
                    (field.left() - first.left()).abs() <= 2.0,
                    "{scale}: {first:?} vs {field:?}"
                );
                let y = if storage == Storage::TilePaletteMap {
                    144.0
                } else {
                    279.0
                };
                assert!(
                    first.top() >= field.top() - y - 26.0 * index as f32,
                    "{first:?} overflows dialog"
                );
                assert!(h.query_by_label("JUMP_299").is_none());
                if index == 0 {
                    h.key_press(Key::Tab);
                    h.run();
                    assert!(h.get_by_label(QUADRANTS[1]).is_focused());
                } else {
                    h.key_press(Key::Escape);
                    h.run();
                    assert!(h.get_by_label(label).is_focused());
                }
                assert!(!egui::Popup::is_any_open(&h.ctx));
            }
            h.key_press(Key::Escape);
            h.run();
            assert!(h.state().block_form.is_none());
            assert!(!h.state().is_modified());
            assert_eq!(fs::read_to_string(path).unwrap(), SOURCE);
        }
    }
}

#[test]
fn project_zero_default_fills_only_new_assembly_collision_rows() {
    for (storage, map, tiles) in CASES {
        let (_dir, mut h, path) = load(storage, map, tiles, 1.0);
        h.key_press_modifiers(Modifiers::COMMAND, Key::B);
        h.run();
        h.get_by_label("Block count").set_value_accesskit(3.0);
        h.run();
        h.get_by_label("OK").click();
        h.run();
        h.state_mut().save_blockset();
        assert!(h.state().error.is_none(), "{:?}", h.state().error);
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            format!("{SOURCE}\ttilecoll FLOOR, FLOOR, FLOOR, FLOOR ; 02\r\n")
        );
    }
}

#[test]
fn collision_list_stays_on_screen_when_the_field_extends_past_the_host() {
    let (storage, map, tiles) = CASES[0];
    let (_dir, mut h, _) = load(storage, map, tiles, 2.0);
    h.set_size(Vec2::new(400.0, 300.0));
    h.run();
    open_block(&mut h, 0);
    h.get_by_label(QUADRANTS[0]).scroll_to_me();
    h.run();
    h.get_by_label(QUADRANTS[0]).click();
    h.run();
    let first = h.get_by_label("FLOOR");
    assert!(h.ctx.content_rect().contains_rect(first.rect()));
    first.click();
    h.run();
    assert!(!egui::Popup::is_any_open(&h.ctx));
    assert!(h.get_by_label(QUADRANTS[0]).is_focused());
}

#[cfg(feature = "visual-tests")]
#[test]
fn collision_popup_beside_the_bottom_quadrant_keeps_the_input_visible() {
    let mut snapshots = egui_kittest::SnapshotResults::new();
    for (storage, map, tiles) in CASES {
        let (_dir, mut h, _) = load(storage, map, tiles, 1.0);
        h.state_mut().status = "Collision choices".into();
        let dark = storage == Storage::BlockOccurrences;
        h.state_mut().dark = dark;
        h.ctx.set_theme(if dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });
        open_block(&mut h, 0);
        // Match the shared block editor's reference order on every host.
        h.state_mut().block_form.as_mut().unwrap().windows_buttons = true;
        h.get_by_label(QUADRANTS[3]).click();
        h.remove_cursor();
        h.run();
        snapshots.add(snapshot::check(
            &mut h,
            &format!("collision-dropdown-{tiles}"),
        ));
    }
    snapshots.unwrap();
}

#[test]
fn only_a_successful_tileset_change_refreshes_suggestions() {
    let dir = fixture();
    let root = dir.path();
    let mut h = editor();
    open(
        &mut h,
        &root.join("Classic.2x1.classic.blk"),
        Storage::TilePaletteMap,
    );
    fs::create_dir(root.join("constants")).unwrap();
    let ctx = egui::Context::default();
    let mut expected = Vec::new();
    for (tileset, suggestion) in [
        ("classic", "LAND"),
        ("modern", "WATER"),
        ("modern", "WALL"),
        ("classic", "FLOOR"),
    ] {
        fs::write(
            root.join("constants/collision_constants.asm"),
            format!("DEF COLL_{suggestion} EQU 0\n"),
        )
        .unwrap();
        assert!(
            h.state_mut()
                .change_loaded_tileset(&ctx, "missing")
                .is_err()
        );
        assert_eq!(
            h.state().loaded.as_ref().unwrap().collision_catalog.names(),
            expected
        );
        h.state_mut().change_loaded_tileset(&ctx, tileset).unwrap();
        expected = vec![suggestion.to_owned()];
        assert_eq!(
            h.state().loaded.as_ref().unwrap().collision_catalog.names(),
            expected
        );
    }
}
