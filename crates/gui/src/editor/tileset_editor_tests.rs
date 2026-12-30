use super::*;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use polished_map_core::TileCommand;
use std::fs;

pub(super) fn fixture(
    allow_256: bool,
    monochrome: bool,
) -> (tempfile::TempDir, Harness<'static, Editor>) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("gfx/tilesets")).unwrap();
    fs::create_dir_all(root.join("data/tilesets")).unwrap();
    fs::write(root.join("Map.2x1.blk"), [0, 1]).unwrap();
    fs::write(
        root.join("gfx/tilesets/demo.2bpp"),
        [[0, 255].repeat(8), [255, 0].repeat(8), vec![255; 16]].concat(),
    )
    .unwrap();
    fs::write(
        root.join("gfx/tilesets/demo_palette_map.asm"),
        "\ttilepal 0, GRAY, RED, PRIORITY_GREEN, TEXT\n",
    )
    .unwrap();
    fs::write(
        root.join("data/tilesets/demo_metatiles.bin"),
        [[0; 16], [1; 16]].concat(),
    )
    .unwrap();
    let document = MapDocument::open(&root.join("Map.2x1.blk"), &OpenOptions::default()).unwrap();
    let blocks = BlocksetDocument::open_in_project(root, "demo").unwrap();
    let tileset = ClassicTilesetDocument::open_in_project(
        root,
        "demo",
        &ClassicGraphicsOptions {
            allow_256,
            monochrome,
            ..Default::default()
        },
    )
    .unwrap();
    let graphics = tileset.graphics(blocks.blockset()).unwrap();
    let mut h = Harness::builder()
        .with_max_steps(16)
        .with_size(Vec2::new(800.0, 600.0))
        .with_theme(egui::Theme::Light)
        .build_eframe(|cc| Editor::new(cc));
    // Use the same menu and alert measurements on all hosts. Test each size independently.
    crate::editor::fonts::test_control_size(&h.ctx, 12.0);
    let (tx, rx) = mpsc::channel();
    tx.send(Ok(Loaded {
        roof_layout: None,
        recent_path: None,
        layers: Default::default(),
        collision_catalog: Default::default(),
        trailing_blocks: 0,
        palette_plan: None,
        attributed_assets: None,
        events: None,
        event_warning: None,
        document: document.into(),
        blockset: Some(blocks),
        tileset: Some(tileset),
        graphics: graphics.into(),
        allow_256,
    }))
    .unwrap();
    h.state_mut().loading = Some(rx);
    h.run();
    h.state_mut().status = "Synthetic tileset".into();
    h.run();
    (dir, h)
}

fn open(h: &mut Harness<'_, Editor>) {
    h.get_by_label("Tools").click();
    h.run();
    h.get_by_label("Edit Tileset…").click();
    h.run();
}
fn tile<'a>(h: &'a Harness<'_, Editor>, id: usize) -> &'a [u8; 64] {
    h.state()
        .tileset_form
        .as_ref()
        .unwrap()
        .draft
        .classic()
        .unwrap()
        .tileset()
        .tiles()[id]
        .hues()
}

#[test]
fn tileset_draft_cancel_accept_preview_save_and_conflict_preserve_map_history() {
    let (dir, mut h) = fixture(false, false);
    let source = fs::read(dir.path().join("gfx/tilesets/demo.2bpp")).unwrap();
    for accept in [false, true] {
        open(&mut h);
        h.get_by_label("Swatch 4").click();
        h.run();
        h.get_by_label("Pixel 0, 0").click();
        h.run();
        assert_eq!(tile(&h, 0)[0], 3);
        h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::Num4);
        h.run();
        assert_eq!(
            h.state()
                .tileset_form
                .as_ref()
                .unwrap()
                .draft
                .classic()
                .unwrap()
                .tileset()
                .attributes()[0],
            3
        );
        assert!(!h.state().is_modified()); // Keep the draft isolated until OK.
        h.get_by_label(if accept { "OK" } else { "Cancel" }).click();
        h.run();
        let loaded = h.state().loaded.as_ref().unwrap();
        assert_eq!(
            loaded.tileset.as_ref().unwrap().tileset().tiles()[0].hues()[0],
            if accept { 3 } else { 1 }
        );
        assert!(!loaded.document.map().is_modified());
        assert!(!loaded.document.map().can_undo());
        assert!(!loaded.blockset.as_ref().unwrap().blockset().is_modified());
        assert_eq!(h.state().is_modified(), accept);
        if accept {
            assert_eq!(
                &loaded.graphics.render_block(0).unwrap().pixels[..3],
                &polished_map_core::day_palettes()[3][3]
            );
        }
    }
    h.get_by_label("File").click();
    h.run();
    h.get_by_label("Save Tileset").click();
    crate::editor::save_feedback::tests::dismiss(&mut h);
    assert!(h.state().error.is_none(), "{:?}", h.state().error);
    assert!(!h.state().is_modified());
    let reopened = ClassicTilesetDocument::open_in_project(
        dir.path(),
        "demo",
        &ClassicGraphicsOptions::default(),
    )
    .unwrap();
    assert_eq!(reopened.tileset().tiles()[0].hues()[0], 3);
    assert_eq!(reopened.tileset().attributes()[0], 3);
    assert_eq!(
        fs::read(dir.path().join("gfx/tilesets/demo.2bpp")).unwrap(),
        source
    );
    open(&mut h);
    h.get_by_label("OK").click();
    h.run();
    assert!(
        !h.state().is_modified(),
        "accepting an unchanged draft stays clean"
    );
    open(&mut h);
    h.get_by_label("Swatch 1").click();
    h.run();
    h.get_by_label("Pixel 0, 0").click();
    h.run();
    h.get_by_label("OK").click();
    h.run();
    assert!(h.state().is_modified());
    fs::write(dir.path().join("gfx/tilesets/demo.png"), "external").unwrap();
    h.state_mut().save_tileset();
    assert!(h.state().error.as_ref().unwrap().contains("changed"));
    assert!(h.state().is_modified());
    assert_eq!(
        fs::read(dir.path().join("gfx/tilesets/demo.png")).unwrap(),
        b"external"
    );
    h.state_mut().error = None;
    let ctx = h.ctx.clone();
    h.state_mut().request_document(&ctx, DocumentAction::New);
    assert!(h.state().pending_document.is_some());
}

#[test]
fn pixel_gestures_palette_priority_and_delete_match_shared_commands() {
    let (_dir, mut h) = fixture(false, false);
    open(&mut h);
    h.get_by_role_and_label(egui::Role::ComboBox, "Palette:")
        .click();
    h.run();
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(
        h.state().tileset_form.is_some(),
        "Escape first dismisses the palette popup"
    );
    h.get_by_label("Swatch 4").click();
    h.run();
    h.get_by_label("Pixel 0, 0").click();
    h.run();
    let expected = h
        .state()
        .tileset_form
        .as_ref()
        .unwrap()
        .draft
        .classic()
        .unwrap()
        .tileset()
        .clone();
    for (modifiers, op) in [
        (
            egui::Modifiers::SHIFT,
            TileCommand::Fill {
                tile: 0,
                at: Point { x: 1, y: 0 },
                hue: 2,
            },
        ),
        (
            crate::editor::pointer::MAC_COMMAND,
            TileCommand::Replace {
                tile: 0,
                from: 1,
                to: 2,
            },
        ),
        (
            egui::Modifiers::ALT,
            TileCommand::SwapHues {
                tile: 0,
                a: 1,
                b: 2,
            },
        ),
    ] {
        // Restore through public commands. Compare the result with the model from the C++
        // reference tests.
        h.state_mut()
            .tileset_form
            .as_mut()
            .unwrap()
            .draft
            .classic_mut()
            .unwrap()
            .apply_batch(&[TileCommand::Set {
                tile: 0,
                value: expected.snapshot(0).unwrap(),
            }])
            .unwrap();
        h.get_by_label("Swatch 2").click();
        h.run(); // light=2, not dark=1
        let mut wanted = expected.clone();
        wanted.apply(&op).unwrap();
        h.get_by_label("Pixel 1, 0").click_modifiers(modifiers);
        h.run();
        assert_eq!(tile(&h, 0), wanted.tiles()[0].hues());
    }
    h.get_by_label("Pixel 0, 0").click_secondary();
    h.run(); // pick black
    h.get_by_label("Pixel 7, 7").click();
    h.run();
    assert_eq!(tile(&h, 0)[63], 3);
    h.get_by_label("Priority (above sprites)").click();
    h.run();
    assert_eq!(
        h.state()
            .tileset_form
            .as_ref()
            .unwrap()
            .draft
            .classic()
            .unwrap()
            .tileset()
            .attributes()[0],
        0x80
    );
    h.key_press(egui::Key::Delete);
    h.run();
    assert_eq!(tile(&h, 0), &[0; 64]);
    assert_eq!(
        h.state()
            .tileset_form
            .as_ref()
            .unwrap()
            .draft
            .classic()
            .unwrap()
            .tileset()
            .attributes()[0],
        9
    );
    assert!(
        h.get_by_label("Priority (above sprites)")
            .accesskit_node()
            .is_disabled()
    );
    h.get_by_label("Cancel").click();
    h.run();
    assert!(!h.state().is_modified());
}

#[test]
fn tile_clipboard_snapshot_live_swap_empty_clipboard_and_drag_are_isolated() {
    let (_dir, mut h) = fixture(false, false);
    open(&mut h);
    h.input_mut().events.push(egui::Event::Copy);
    h.run();
    h.get_by_label("Tileset tile $01").click();
    h.run();
    h.input_mut().events.push(egui::Event::Cut);
    h.run();
    assert_eq!(tile(&h, 0), &[2; 64]);
    assert_eq!(tile(&h, 1), &[1; 64]);
    h.input_mut().events.push(egui::Event::Cut);
    h.run();
    assert_eq!(tile(&h, 0), &[2; 64]); // native auto-repeat must not swap back
    h.input_mut().events.push(egui::Event::Key {
        key: egui::Key::X,
        physical_key: None,
        pressed: false,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    });
    h.run();
    h.get_by_label("Tileset tile $02").click();
    h.run();
    h.input_mut()
        .events
        .push(egui::Event::Paste("external text is ignored".into()));
    h.run();
    assert_eq!(tile(&h, 2), &[1; 64]);
    h.input_mut().events.push(egui::Event::Key {
        key: egui::Key::V,
        physical_key: None,
        pressed: false,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    });
    h.run();
    h.get_by_label("Tileset tile $00").click();
    h.run();
    h.input_mut().events.push(egui::Event::Key {
        key: egui::Key::V,
        physical_key: None,
        pressed: false,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    });
    h.run();
    assert_eq!(tile(&h, 0), &[1; 64]);
    for (from, to, ctrl) in [
        ("Tileset tile $00", "Tileset tile $03", false),
        ("Tileset tile $03", "Tileset tile $01", true),
    ] {
        let start = h.get_by_label(from).rect().center();
        let end = h.get_by_label(to).rect().center();
        h.hover_at(start);
        h.drag_at(start);
        h.run();
        h.hover_at(end);
        h.run();
        let modifiers = if ctrl {
            crate::editor::pointer::MAC_COMMAND
        } else {
            egui::Modifiers::NONE
        };
        h.event_modifiers(
            egui::Event::PointerButton {
                pos: end,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers,
            },
            modifiers,
        );
        h.run();
    }
    assert_eq!(tile(&h, 0), &[0; 64]);
    assert_eq!(tile(&h, 3), &[1; 64]);
    assert_eq!(tile(&h, 1), &[1; 64]);
    assert!(!h.state().is_modified());
}

#[test]
fn tileset_geometry_and_mode_restrictions_follow_source() {
    for (allow_256, mono) in [(false, false), (false, true), (true, true)] {
        let (_dir, mut h) = fixture(allow_256, mono);
        open(&mut h);
        assert_review_swatches(&h);
        let first = h.get_by_label("Tileset tile $00").rect();
        assert!(
            h.state().tileset_form.as_ref().unwrap().bounds.height() < 370.0,
            "positioned cells must not expand the 304-point client area"
        );
        let last = h.get_by_label("Tileset tile $FF").rect();
        assert_eq!(first.size(), Vec2::splat(16.0));
        assert_eq!(last.min - first.min, Vec2::splat(240.0));
        let pixel = h.get_by_label("Pixel 0, 0").rect();
        assert_eq!(pixel.size(), Vec2::splat(18.0));
        assert_eq!(pixel.min - first.min, Vec2::new(268.0, 0.0));
        assert_eq!(
            h.get_by_label("Pixel 7, 7").rect().min - pixel.min,
            Vec2::splat(126.0)
        );
        assert_eq!(
            h.get_by_label("Tileset tile $60")
                .accesskit_node()
                .is_disabled(),
            !allow_256
        );
        assert_eq!(
            h.get_by_label("Tileset tile $80")
                .accesskit_node()
                .is_disabled(),
            !allow_256 && mono
        );
        if !allow_256 && !mono {
            #[cfg(feature = "visual-tests")]
            for windows in [true, false] {
                h.state_mut().tileset_form.as_mut().unwrap().windows_buttons = windows;
                h.remove_cursor();
                h.run();
                h.snapshot(if windows {
                    "tileset-dialog-windows"
                } else {
                    "tileset-dialog-unix"
                });
            }
        }
    }
}

pub(super) fn assert_review_swatches(h: &Harness<'_, Editor>) {
    for index in 1..=4 {
        let cell = h.get_by_label(&format!("Swatch {index}")).rect();
        assert_eq!(cell.size(), Vec2::splat(22.0));
        let digit = index.to_string();
        let text = h
            .output()
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == digit && cell.contains(t.pos) => Some(t),
                _ => None,
            })
            .next_back()
            .expect("painted swatch digit");
        let center = text.pos + text.galley.mesh_bounds.center().to_vec2();
        assert!(
            (center - cell.center()).length() < 0.01,
            "digit {index}: {center:?} vs {cell:?}"
        );
        for (inset, color) in [(0.0, Color32::BLACK), (1.0, Color32::WHITE)] {
            assert!(
                h.output().shapes.iter().any(|s| matches!(&s.shape,
                    egui::Shape::Rect(r) if r.rect == cell.shrink(inset)
                        && r.fill == color && r.corner_radius == egui::CornerRadius::ZERO
                )),
                "missing frame on swatch {index} at inset {inset}"
            );
        }
    }
}

#[test]
fn image_clipboard_events_use_grayscale_output_and_shared_clipped_import() {
    let (_dir, mut h) = fixture(false, false);
    open(&mut h);
    h.input_mut().events.push(egui::Event::Key {
        key: egui::Key::C,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
    });
    h.step();
    let mut copied = None;
    egui_winit::image_clipboard::dispatch_with(&h.ctx, egui::ViewportId::ROOT, |image| {
        copied = Some(image.clone());
        Ok(())
    });
    let copied = copied.expect("image-copy shortcut must queue a native request");
    assert_eq!(copied.size, [8, 8]);
    assert!(
        copied
            .pixels
            .iter()
            .all(|pixel| pixel.to_array() == [85, 85, 85, 255])
    );
    h.run();
    h.get_by_label("Tileset tile $5F").click();
    h.run();
    let source = egui::ColorImage::filled([8, 16], Color32::from_rgb(240, 30, 10));
    h.event_modifiers(
        egui::Event::PasteImage(std::sync::Arc::new(source)),
        egui::Modifiers::SHIFT,
    );
    h.run();
    // From row 5, skip reserved rows 6 and 7. For gray, round (31R+61G+8B)/100.
    assert_eq!(tile(&h, 0x5f), &[1; 64]);
    assert_eq!(tile(&h, 0x8f), &[1; 64]);
    assert_eq!(tile(&h, 0x6f), &[0; 64]);
    h.get_by_label("OK").click();
    h.run();
    let loaded = h.state().loaded.as_ref().unwrap();
    assert_eq!(
        loaded.tileset.as_ref().unwrap().tileset().tiles()[0x8f].hues(),
        &[1; 64]
    );
    assert!(!loaded.document.map().is_modified());
}

/// Native platforms can deliver press, motion and release before one egui frame.
pub(super) fn verify_batched_pixel_capture(h: &mut Harness<'_, Editor>) {
    h.get_by_label("Swatch 4").click();
    h.run();
    let form = h.state().tileset_form.as_ref().unwrap();
    let selected = form.selected;
    let before = form.draft.pixels(selected);
    let start = h.get_by_label("Pixel 2, 2").rect().center();
    let next = h.get_by_label("Pixel 3, 2").rect().center();
    let outside = h.ctx.content_rect().max + Vec2::splat(50.0);
    let button = |pos, button, pressed| egui::Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    for event in [
        egui::Event::PointerMoved(start),
        button(start, egui::PointerButton::Primary, true),
        egui::Event::PointerMoved(next),
        egui::Event::PointerMoved(outside),
        button(outside, egui::PointerButton::Primary, false),
    ] {
        h.input_mut().events.push(event);
    }
    h.run();
    let mut expected = before;
    expected[18] = 3;
    expected[19] = 3;
    assert_eq!(
        h.state()
            .tileset_form
            .as_ref()
            .unwrap()
            .draft
            .pixels(selected),
        expected,
        "press and each delivered in-grid motion must survive release outside"
    );
    // Release outside must not leave a paint operation active on return.
    let untouched = h.get_by_label("Pixel 4, 2").rect().center();
    h.hover_at(untouched);
    h.run();
    assert_eq!(
        h.state()
            .tileset_form
            .as_ref()
            .unwrap()
            .draft
            .pixels(selected),
        expected
    );
    h.get_by_label("Swatch 2").click();
    h.run();
    // A pick and a new press in one frame must use the picked hue in order.
    for event in [
        egui::Event::PointerMoved(start),
        button(start, egui::PointerButton::Secondary, true),
        button(start, egui::PointerButton::Secondary, false),
        egui::Event::PointerMoved(untouched),
        button(untouched, egui::PointerButton::Primary, true),
        egui::Event::PointerMoved(outside),
        button(outside, egui::PointerButton::Primary, false),
    ] {
        h.input_mut().events.push(event);
    }
    h.run();
    expected[20] = 3;
    assert_eq!(
        h.state()
            .tileset_form
            .as_ref()
            .unwrap()
            .draft
            .pixels(selected),
        expected
    );
    // The press selects Replace even if the user releases the modifier in the same frame.
    // Replace all pixels of that hue, including separate areas.
    h.ctx.set_os(egui::os::OperatingSystem::Mac);
    let other = h.get_by_label("Pixel 7, 7").rect().center();
    h.get_by_label("Swatch 3").click();
    h.run();
    let target = 1; // Swatch 3
    for event in [
        egui::Event::PointerMoved(start),
        egui::Event::PointerButton {
            pos: start,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: pointer::MAC_COMMAND,
        },
        egui::Event::PointerMoved(other),
        button(other, egui::PointerButton::Primary, false),
    ] {
        h.input_mut().events.push(event);
    }
    h.run();
    let replaced = expected.map(|hue| if hue == 3 { target } else { hue });
    assert_eq!(
        h.state()
            .tileset_form
            .as_ref()
            .unwrap()
            .draft
            .pixels(selected),
        replaced
    );
    h.get_by_label("Cancel").click();
    h.run();
    assert!(!h.state().is_modified());
}

#[test]
fn classic_batched_pixel_capture_preserves_press_motion_pick_and_release() {
    let (_dir, mut h) = fixture(false, false);
    open(&mut h);
    verify_batched_pixel_capture(&mut h);
}

#[test]
fn review_paint_outline_tracks_the_current_pixel_during_capture() {
    let (_dir, mut h) = fixture(false, false);
    open(&mut h);
    let a = h.get_by_label("Pixel 1, 2").rect();
    let b = h.get_by_label("Pixel 4, 2").rect();
    h.hover_at(a.center());
    h.run();
    h.drag_at(a.center());
    h.run();
    h.hover_at(b.center());
    h.run();
    let outlined = |cell: Rect| {
        h.output().shapes.iter().any(|s|
        matches!(&s.shape,egui::Shape::Mesh(m) if m.vertices.len()==48 && m.calc_bounds()==cell))
    };
    assert!(outlined(b));
    assert!(!outlined(a));
    h.drop_at(b.center());
    h.run();
}
