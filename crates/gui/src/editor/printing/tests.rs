use super::*;
use crate::editor::event_workflows::EventChange;
use egui_kittest::{Harness, kittest::Queryable};
use std::fs;

#[test]
#[ignore = "reads host-installed fonts; run in the native OS CI matrix"]
fn installed_native_fonts_are_captured_for_the_print_worker() {
    let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
    let selected = fonts::install_native(&h.ctx);
    h.state_mut().native_fonts = Some(selected.clone());
    h.state_mut().print_options.ids = true;
    open(&mut h);
    let font = egui::FontId::proportional(crate::editor::fonts::ui_size(cfg!(windows)));
    let measure = |text: &str| {
        h.ctx.fonts_mut(|fonts| {
            fonts
                .layout_no_wrap(text.into(), font.clone(), Color32::BLACK)
                .size()
                .x
                .ceil()
        })
    };
    let expected_width = 10.0
        + measure("Show:")
        + 8.0
        + 4.0
        + ["Grid", "IDs", "Priority", "Events", "Warp IDs"]
            .map(|label| measure(label) + 26.0 + 4.0)
            .iter()
            .sum::<f32>()
        - 4.0
        + 10.0;
    assert_eq!(
        h.state().print_form.as_ref().unwrap().bounds.width(),
        expected_width.max(288.0)
    );
    h.state_mut().print_form = None;
    h.state_mut().queue_print(Destination::Clipboard, None);
    let job = h.state_mut().print_request.take().unwrap();
    assert!(std::sync::Arc::ptr_eq(
        job.fonts.as_ref().unwrap(),
        &selected
    ));
    h.state_mut().native_fonts = None;
    let expected_fonts = PrintFonts::from_native(&selected).unwrap();
    let expected = job
        .graphics
        .render_print(
            &job.map,
            job.events.as_ref(),
            job.options,
            job.style,
            |role, text| expected_fonts.rasterize(role, text),
        )
        .unwrap();
    let PrintOutput::Copied(image) = std::thread::spawn(move || run(job))
        .join()
        .unwrap()
        .unwrap()
    else {
        panic!("clipboard output expected")
    };
    assert_eq!(
        image.size,
        [expected.width as usize, expected.height as usize]
    );
    assert_eq!(
        image
            .pixels
            .iter()
            .flat_map(|pixel| [pixel.r(), pixel.g(), pixel.b()])
            .collect::<Vec<_>>(),
        expected.pixels
    );
}

fn open(h: &mut Harness<'_, Editor>) {
    h.get_by_label("File").click();
    h.run();
    h.get_by_role_and_label(egui::Role::MenuItem, "Print…")
        .click();
    h.run();
}

#[test]
fn geometry_independent_flags_cancel_and_reopen_match_source() {
    #[cfg(feature = "visual-tests")]
    let mut snapshots = egui_kittest::SnapshotResults::new();
    for windows in [false, true] {
        let (dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
        h.state_mut().allow_priority = false;
        open(&mut h);
        assert_eq!(
            h.state().print_form.as_ref().unwrap().options,
            PrintOptions::default()
        );
        assert!(h.state().grid && !h.state().allow_priority);
        h.state_mut().print_form.as_mut().unwrap().windows_buttons = windows;
        h.remove_cursor();
        h.run();
        assert!(h.get_by_label("Export…").is_focused());
        let area = h.state().print_form.as_ref().unwrap().bounds;
        assert_eq!(area.height(), 80.0);
        for (label, offset) in [
            ("Export…", if windows { 278.0 } else { 90.0 }),
            ("Copy", 184.0),
            ("Cancel", if windows { 90.0 } else { 278.0 }),
        ] {
            let rect = h.get_by_label(label).rect();
            assert_eq!(rect.size(), Vec2::new(80.0, 22.0));
            assert_eq!(area.right() - rect.left(), offset);
            assert_eq!(rect.top() - area.top(), 48.0);
            assert_eq!(area.bottom() - rect.bottom(), 10.0);
        }
        let font = egui::FontId::proportional(13.0);
        let measure = |label: &str| {
            h.ctx.fonts_mut(|fonts| {
                fonts
                    .layout_no_wrap(label.into(), font.clone(), Color32::BLACK)
                    .size()
                    .x
                    .ceil()
            })
        };
        let mut x = 10.0 + measure("Show:") + 8.0 + 4.0;
        for label in ["Grid", "IDs", "Priority", "Events", "Warp IDs"] {
            let rect = h.get_by_role_and_label(egui::Role::CheckBox, label).rect();
            assert_eq!(rect.left() - area.left(), x);
            assert!(rect.height() <= 22.0);
            assert!(rect.width() <= measure(label) + 26.0);
            x += measure(label) + 26.0 + 4.0;
        }
        assert_eq!(area.width(), (x - 4.0 + 10.0).max(288.0));
        #[cfg(feature = "visual-tests")]
        snapshots.add(h.try_snapshot(if windows {
            "print-options-windows"
        } else {
            "print-options-unix"
        }));
        // Test Warp IDs and priority independently with Events and Allow Priority off.
        for label in ["Warp IDs", "Priority"] {
            h.get_by_role_and_label(egui::Role::CheckBox, label).click();
            h.run();
        }
        let options = h.state().print_form.as_ref().unwrap().options;
        assert!(options.warp_ids && options.priority && !options.events);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::W);
        h.run();
        assert!(h.state().loaded.is_some());
        assert!(h.state().pending_document.is_none());
        h.key_press(egui::Key::Escape);
        h.run();
        assert!(h.state().print_form.is_none() && h.state().print_request.is_none());
        assert_eq!(h.state().print_options, options);
        open(&mut h);
        assert_eq!(h.state().print_form.as_ref().unwrap().options, options);
        h.get_by_role_and_label(egui::Role::CheckBox, "Grid")
            .click();
        h.run();
        h.get_by_label("Cancel").click();
        h.run();
        assert!(h.state().print_options.grid);
        assert!(!h.state().is_modified());
        assert!(!h.state().loaded.as_ref().unwrap().document.map().can_undo());
        assert_eq!(fs::read(dir.path().join("Map.2x1.blk")).unwrap(), [0, 1]);
    }
    #[cfg(feature = "visual-tests")]
    snapshots.unwrap();
}

#[test]
fn print_cancel_key_never_exports_or_copies() {
    use egui::{Key, Modifiers, os::OperatingSystem};
    for (os, mods, key) in crate::editor::dialog_host::CANCEL_KEYS {
        let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
        open(&mut h);
        h.ctx.set_os(os);
        h.get_by_label("Copy").focus();
        h.run();
        if os != OperatingSystem::Mac {
            h.key_press_modifiers(Modifiers::CTRL | Modifiers::COMMAND, Key::Period);
            h.run();
            assert!(h.state().print_form.is_some());
        }
        h.key_press_modifiers(mods, key);
        h.run();
        assert!(h.state().print_form.is_none() && h.state().print_request.is_none());
        assert!(h.state().error.is_none() && !h.state().is_modified());
    }
}

#[test]
fn focused_print_actions_take_priority_over_default_export() {
    for action in ["Copy", "Cancel"] {
        let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
        open(&mut h);
        h.get_by_label(action).focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        if action == "Copy" {
            assert!(matches!(
                h.state().print_request.as_ref().unwrap().destination,
                Destination::Clipboard
            ));
        } else {
            assert!(h.state().print_form.is_none() && h.state().print_request.is_none());
        }
    }
}

#[test]
fn command_shortcut_toolbar_and_default_button_share_print_workflow() {
    let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::P);
    h.run();
    assert!(h.state().print_form.is_some());
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run();
    assert!(h.state().print_form.is_some());
    assert!(matches!(
        h.state().print_request.as_ref().unwrap().destination,
        Destination::Clipboard
    ));
    h.state_mut().print_request = None;
    h.state_mut().print_form = None;
    h.get_by_role_and_label(egui::Role::Button, "Print…")
        .click();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(matches!(
        h.state().print_request.as_ref().unwrap().destination,
        Destination::ChooseFile
    ));
    let ctx = h.ctx.clone();
    h.state_mut().dispatch_print(&ctx, |_| Ok(None), run);
    assert!(h.state().print_request.is_none() && h.state().print_worker.is_none());
    assert!(h.state().print_success.is_none() && h.state().error.is_none());
    // Command+Shift+P remains the separate priority shortcut.
    h.state_mut().allow_priority = true;
    h.key_press_modifiers(
        egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        egui::Key::P,
    );
    h.run();
    assert!(h.state().print_form.is_none());
    assert!(!h.state().show_priority);
    h.state_mut().close_map();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::P);
    h.run();
    assert!(h.state().print_form.is_none());
}

fn mask(_: PrintFont, _: &str) -> Result<PrintTextMask, PrintError> {
    PrintTextMask::new(2, 2, vec![255, 64, 128, 0])
}

#[test]
fn copy_and_png_capture_unsaved_map_palettes_events_and_print_flags() {
    let (dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
    let script = dir.path().join("Map.asm");
    fs::write(
        &script,
        "\twarp_event 0, 0, DESTINATION, 1\n\tbg_event 1, 0, SIGN\n",
    )
    .unwrap();
    h.state_mut()
        .request_event_change(EventChange::Load(script.clone()));
    h.state_mut()
        .loaded
        .as_mut()
        .unwrap()
        .events
        .as_mut()
        .unwrap()
        .apply(&[polished_map_core::EventCommand::Move {
            index: 0,
            x: 2,
            y: 0,
        }])
        .unwrap();
    h.state_mut().apply(Command::Paint {
        points: vec![Point { x: 0, y: 0 }],
        block: 1,
    });
    h.state_mut().prepare_palettes();
    h.run();
    h.get_by_label("RED color 2").click();
    h.run();
    h.get_by_label("Hex color").focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    h.get_by_label("Hex color").type_text("123456");
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    h.get_by_label("OK").click();
    h.run();
    h.state_mut().print_options = PrintOptions {
        grid: true,
        ids: true,
        priority: true,
        events: true,
        warp_ids: true,
    };
    h.state_mut().hex = true;
    h.state_mut().dark = true;
    h.state_mut().queue_print(Destination::Clipboard, None);
    let job = h.state_mut().print_request.take().unwrap();
    assert_eq!(job.map.blocks(), [1, 1]);
    assert_eq!(
        &job.graphics.render_block(1).unwrap().pixels[..3],
        &[0x12, 0x34, 0x56]
    );
    assert_eq!(job.events.as_ref().unwrap().entries().len(), 2);
    assert_eq!(job.events.as_ref().unwrap().entries()[0].definition().x, 2);
    assert_eq!(
        job.style,
        PrintStyle {
            hexadecimal_ids: true,
            grid_rgb: [38; 3]
        }
    );
    let expected = job
        .graphics
        .render_print(&job.map, job.events.as_ref(), job.options, job.style, mask)
        .unwrap();
    let target = prepare_png_export(&dir.path().join("shot")).unwrap();
    h.state_mut()
        .queue_print(Destination::File(target.clone()), None);
    let png_job = h.state_mut().print_request.take().unwrap();
    // Changes after capture cannot change the queued output.
    h.state_mut()
        .loaded
        .as_mut()
        .unwrap()
        .document
        .map_mut()
        .undo();
    h.state_mut().print_options = PrintOptions::default();
    let PrintOutput::Copied(copied) = job.run_with(mask).unwrap() else {
        panic!("expected clipboard output")
    };
    assert_eq!(copied.size, [64, 32]);
    assert_eq!(
        copied
            .pixels
            .iter()
            .flat_map(|p| p.to_array()[..3].to_vec())
            .collect::<Vec<_>>(),
        expected.pixels
    );
    assert!(matches!(
        png_job.run_with(mask).unwrap(),
        PrintOutput::Exported(_)
    ));
    let expected_path = dir.path().join("expected.png");
    polished_map_project::write_new_png(&expected_path, &expected).unwrap();
    assert_eq!(
        fs::read(target.path()).unwrap(),
        fs::read(expected_path).unwrap()
    );
    assert_eq!(fs::read(dir.path().join("Map.2x1.blk")).unwrap(), [0, 1]);
    assert_eq!(
        fs::read_to_string(script).unwrap(),
        "\twarp_event 0, 0, DESTINATION, 1\n\tbg_event 1, 0, SIGN\n"
    );
    assert!(h.state().loaded.as_ref().unwrap().document.map().can_redo());
}

#[test]
fn worker_output_handoff_success_errors_and_modal_close_guard() {
    let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
    h.state_mut().prepare_print();
    h.run();
    h.input_mut()
        .viewports
        .get_mut(&egui::ViewportId::ROOT)
        .unwrap()
        .events
        .push(egui::ViewportEvent::Close);
    h.step();
    assert!(h.output().viewport_output.values().any(|v| {
        v.commands
            .iter()
            .any(|c| matches!(c, egui::ViewportCommand::CancelClose))
    }));
    h.get_by_label("Copy").click();
    h.run();
    let ctx = h.ctx.clone();
    h.state_mut()
        .dispatch_print(&ctx, |_| panic!("Copy must not open a picker"), run);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        h.step();
        if h.state().print_clipboard.is_some() {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "worker failed: {:?}",
            h.state().error
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(h.state().print_success.is_none());
    assert!(h.state().interaction_blocked());
    h.state_mut().prepare_print();
    assert!(h.state().print_form.is_some());
    // Repeated shortcuts cannot replace a pending copy or open a file picker.
    h.key_press(egui::Key::Enter);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.input_mut().events.push(egui::Event::Copy);
    h.run();
    assert!(h.state().print_request.is_none());
    egui_winit::image_clipboard::dispatch_with(&ctx, egui::ViewportId::ROOT, |image| {
        assert_eq!(image.size, [64, 32]);
        Ok(())
    });
    h.step();
    assert_eq!(
        h.state().print_success.as_deref(),
        Some("Copied to clipboard!")
    );
    assert!(h.state().print_worker.is_none());
    assert!(h.state().print_clipboard.is_none());
    assert!(h.state().print_form.is_none());
    h.remove_cursor();
    h.run();
    #[cfg(feature = "visual-tests")]
    h.snapshot("print-copy-success");
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.state().print_success.is_none());
    for result in [Some(Err("synthetic encode failure".into())), None] {
        let (tx, rx) = mpsc::channel();
        if let Some(result) = result {
            tx.send(result).unwrap();
        }
        drop(tx);
        h.state_mut().print_worker = Some(rx);
        h.step();
        assert!(h.state().error.is_some());
        assert_eq!(h.state().status, "Print failed");
        assert!(h.state().print_worker.is_none() && h.state().print_success.is_none());
        h.state_mut().error = None;
    }
    assert!(!h.state().is_modified());
}

#[test]
fn failed_native_image_copy_reports_error_and_can_retry_without_false_success() {
    let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
    let ctx = h.ctx.clone();
    for native_result in [
        Err("The native image clipboard is unavailable".to_owned()),
        Ok(()),
    ] {
        let (tx, rx) = mpsc::channel();
        tx.send(Ok(PrintOutput::Copied(egui::ColorImage::filled(
            [2, 1],
            egui::Color32::RED,
        ))))
        .unwrap();
        h.state_mut().print_worker = Some(rx);
        h.step();
        assert!(h.state().print_success.is_none());
        assert!(h.state().print_clipboard.is_some());
        let failed = native_result.is_err();
        egui_winit::image_clipboard::dispatch_with(&ctx, egui::ViewportId::ROOT, |_| native_result);
        egui_winit::image_clipboard::dispatch_with(&ctx, egui::ViewportId::ROOT, |_| {
            panic!("copy dispatched twice")
        });
        h.step();
        assert!(h.state().print_clipboard.is_none());
        if failed {
            assert_eq!(
                h.state().error.as_deref(),
                Some("The native image clipboard is unavailable")
            );
            assert!(h.state().print_success.is_none());
            assert_eq!(h.state().status, "Print failed");
            h.state_mut().error = None;
        } else {
            assert_eq!(
                h.state().print_success.as_deref(),
                Some("Copied to clipboard!")
            );
        }
        assert!(!h.state().is_modified());
    }
}

#[test]
fn native_image_copy_replies_are_scoped_and_cannot_be_overwritten() {
    use egui_winit::image_clipboard::{dispatch_with, request, take_reply};
    let ctx = egui::Context::default();
    let root = egui::ViewportId::ROOT;
    let child = egui::ViewportId::from_hash_of("copy-child");
    let image = egui::ColorImage::filled([1, 1], egui::Color32::BLUE);
    let first = request(&ctx, root, image.clone()).unwrap();
    assert!(request(&ctx, root, image.clone()).is_err());
    assert!(take_reply(&ctx, root, first).is_none());
    dispatch_with(&ctx, child, |_| panic!("wrong viewport"));
    dispatch_with(&ctx, root, |copied| {
        assert_eq!(copied.pixels, image.pixels);
        Err("permission denied".into())
    });
    assert!(request(&ctx, root, image.clone()).is_err());
    assert!(take_reply(&ctx, root, first + 1).is_none());
    assert!(take_reply(&ctx, child, first).is_none());
    assert_eq!(
        take_reply(&ctx, root, first),
        Some(Err("permission denied".into()))
    );
    assert!(take_reply(&ctx, root, first).is_none());
    let second = request(&ctx, root, image).unwrap();
    assert_ne!(first, second);
    dispatch_with(&ctx, root, |_| Ok(()));
    assert_eq!(take_reply(&ctx, root, second), Some(Ok(())));
}

#[test]
fn picker_cancel_error_and_selected_destination_dispatch() {
    let (dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
    let ctx = h.ctx.clone();
    for cancel in [true, false] {
        h.state_mut().queue_print(Destination::ChooseFile, None);
        h.state_mut().dispatch_print(
            &ctx,
            |filename| {
                assert_eq!(filename, std::ffi::OsStr::new("Map.2x1.png"));
                if cancel {
                    Ok(None)
                } else {
                    Err("picker failure".into())
                }
            },
            run,
        );
        assert!(h.state().print_worker.is_none() && h.state().print_request.is_none());
        assert_eq!(h.state().error.is_some(), !cancel);
    }
    h.state_mut().error = None;
    let path = dir.path().join("existing.png");
    fs::write(&path, b"old screenshot").unwrap();
    let target = prepare_png_export(&path).unwrap();
    h.state_mut().queue_print(Destination::ChooseFile, None);
    h.state_mut()
        .dispatch_print(&ctx, |_| Ok(Some(target)), run);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while h.state().print_worker.is_some() {
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(5));
        h.step();
    }
    assert!(h.state().error.is_none(), "{:?}", h.state().error);
    assert_eq!(
        h.state().print_success.as_deref(),
        Some("Printed existing.png!")
    );
    assert!(fs::read(path).unwrap().starts_with(b"\x89PNG"));
    assert!(!h.state().is_modified());
}

#[test]
fn queued_print_retains_the_filename_of_the_document_it_captured() {
    let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
    let ctx = h.ctx.clone();
    h.state_mut().queue_print(Destination::ChooseFile, None);
    h.state_mut().close_map();
    let mut picker_called = false;
    h.state_mut().dispatch_print(
        &ctx,
        |filename| {
            picker_called = true;
            assert_eq!(filename, std::ffi::OsStr::new("Map.2x1.png"));
            Ok(None)
        },
        run,
    );
    assert!(picker_called);
    assert!(h.state().print_worker.is_none());
}

#[test]
fn escape_retains_pending_copy_until_native_result() {
    let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
    h.state_mut().prepare_print();
    h.run();
    h.get_by_label("Copy").click();
    h.run();
    let ctx = h.ctx.clone();
    h.state_mut().print_request = None;
    let id = egui_winit::image_clipboard::request(
        &ctx,
        egui::ViewportId::ROOT,
        egui::ColorImage::filled([1, 1], egui::Color32::WHITE),
    )
    .unwrap();
    h.state_mut().print_clipboard = Some(id);
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.state().print_form.is_some());
    assert_eq!(h.state().print_clipboard, Some(id));
    egui_winit::image_clipboard::dispatch_with(&ctx, egui::ViewportId::ROOT, |_| Ok(()));
    h.run();
    assert!(h.state().print_form.is_none());
    assert!(h.state().print_clipboard.is_none());
    assert!(h.state().print_success.is_some());
    assert!(!h.state().is_modified());
}

#[test]
fn review_metatileset_has_both_blocks_and_padding_in_both_formats() {
    for (_dir, mut h) in [
        crate::editor::tileset_editor_tests::fixture(false, false),
        crate::editor::attributed_assets::tests::fixture(),
    ] {
        h.state_mut().prepare_blockset_print();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        let job = h.state_mut().print_request.take().unwrap();
        assert_eq!(job.sheet, Some(BlocksetLayout::Wide));
        let image = job
            .graphics
            .print_blockset(job.sheet.unwrap(), job.options, job.style, |_, _| {
                panic!("plain sheets need no font")
            })
            .unwrap();
        assert_eq!((image.width, image.height), (512, 32));
        for (y, row) in image.pixels.as_chunks::<1536>().0.iter().enumerate() {
            for id in 0..2 {
                let reference = job.graphics.render_block(id as u8).unwrap();
                assert_eq!(
                    &row[id * 96..(id + 1) * 96],
                    &reference.pixels[y * 96..(y + 1) * 96]
                );
            }
            assert!(row[192..].iter().all(|&x| x == 0));
        }
        assert!(!h.state().is_modified());
    }
}

#[test]
fn file_print_blockset_dialog_keeps_map_preferences_and_renders_copy() {
    let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
    h.state_mut().print_options.events = true;
    let original = h.state().print_options;
    for cancel in [true, false] {
        h.get_by_label("File").click();
        h.run();
        let print = h
            .get_by_role_and_label(egui::Role::MenuItem, "Print…")
            .rect();
        let sheet = h.get_by_label("Print Blockset…");
        assert_eq!(print.bottom(), sheet.rect().top());
        sheet.click();
        h.run();
        assert!(
            h.query_by_role_and_label(egui::Role::CheckBox, "Events")
                .is_none()
        );
        if cancel {
            for label in ["Grid", "IDs"] {
                h.get_by_role_and_label(egui::Role::CheckBox, label).click();
                h.run();
            }
            h.get_by_label("4 per row").click();
            h.run();
            h.get_by_label("Cancel").click();
            h.run();
            assert!(h.state().print_form.is_none() && h.state().print_request.is_none());
        } else {
            h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
            h.run();
            let job = h.state_mut().print_request.take().unwrap();
            assert!(job.options.grid && job.options.ids && !job.options.events);
            assert_eq!(job.sheet, Some(BlocksetLayout::Sidebar));
            let PrintOutput::Copied(image) = job.run_with(mask).unwrap() else {
                panic!()
            };
            assert_eq!(image.size, [128, 32]);
        }
        assert_eq!(
            h.state().blockset_print,
            BlocksetPrint {
                layout: BlocksetLayout::Sidebar,
                grid: true,
                ids: true,
            }
        );
        assert_eq!(h.state().print_options, original);
        assert!(!h.state().is_modified());
    }
}

#[test]
fn blockset_choices_start_with_the_sidebar_and_align_across_scales() {
    let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
    h.state_mut().prepare_blockset_print();
    for scale in [1., 1.25, 1.5, 2.] {
        h.set_pixels_per_point(scale);
        h.run();
        let area = h.state().print_form.as_ref().unwrap().bounds;
        for (i, (label, layout)) in [
            ("4 per row", BlocksetLayout::Sidebar),
            ("16 per row", BlocksetLayout::Wide),
            ("4 per row, wrapping after 16 rows", BlocksetLayout::Wrapped),
        ]
        .into_iter()
        .enumerate()
        {
            let choice = h.get_by_label(label);
            let rect = choice.rect();
            assert!((rect.left() - area.left() - 15.).abs() <= 1.);
            assert!((rect.center().y - area.top() - 51. - i as f32 * 24.).abs() <= 1.);
            assert!(rect.height() <= 22. && rect.right() < area.right());
            choice.click();
            h.run();
            assert_eq!(h.state().print_form.as_ref().unwrap().sheet, Some(layout));
        }
    }
}
