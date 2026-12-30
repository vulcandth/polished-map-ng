use super::*;
use egui::{RawInput, ViewportCommand, ViewportId, ViewportInfo};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

#[derive(Default)]
struct Renderer {
    inputs: HashMap<ViewportId, RawInput>,
    outputs: HashMap<ViewportId, egui::FullOutput>,
    sizes: HashMap<ViewportId, Vec2>,
    builders: HashMap<ViewportId, egui::ViewportBuilder>,
    monitor_size: Option<Vec2>,
    scale: f32,
}
fn renderer(ctx: &egui::Context, scale: f32) -> Rc<RefCell<Renderer>> {
    let state = Rc::new(RefCell::new(Renderer {
        scale,
        ..Default::default()
    }));
    let copy = state.clone();
    ctx.set_embed_viewports(false);
    egui::Context::set_immediate_viewport_renderer(move |ctx, mut viewport| {
        let id = viewport.ids.this;
        let (mut input, scale, size) = {
            let mut state = copy.borrow_mut();
            state.builders.insert(id, viewport.builder.clone());
            // An omitted size leaves a live native viewport at its current size.
            if let Some(size) = viewport.builder.inner_size {
                state.sizes.insert(id, size);
            }
            (
                state.inputs.remove(&id).unwrap_or_default(),
                state.scale,
                state.sizes[&id],
            )
        };
        input.viewport_id = id;
        input.screen_rect = Some(Rect::from_min_size(Pos2::ZERO, size));
        let close = input
            .viewports
            .get(&id)
            .is_some_and(|v| v.close_requested());
        input.viewports = ctx.input(|i| i.raw.viewports.clone());
        input.viewports.insert(
            id,
            ViewportInfo {
                parent: Some(viewport.ids.parent),
                inner_rect: Some(Rect::from_min_size(Pos2::new(110.0, 130.0), size)),
                outer_rect: Some(Rect::from_min_size(
                    Pos2::new(100.0, 100.0),
                    size + Vec2::new(20.0, 40.0),
                )),
                native_pixels_per_point: Some(scale),
                monitor_size: copy.borrow().monitor_size,
                events: if close {
                    vec![egui::ViewportEvent::Close]
                } else {
                    vec![]
                },
                ..Default::default()
            },
        );
        egui_winit::modal_windows::filter_input(ctx, &mut input);
        let mut output = ctx.run_ui(input, |ui| (viewport.viewport_ui_cb)(ui));
        output.textures_delta.clear();
        copy.borrow_mut()
            .outputs
            .entry(id)
            .or_default()
            .append(output);
    });
    state
}
fn root_input() -> RawInput {
    let mut input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0))),
        ..Default::default()
    };
    input
        .viewports
        .get_mut(&ViewportId::ROOT)
        .unwrap()
        .inner_rect = Some(Rect::from_min_size(
        Pos2::new(-800.0, 100.0),
        Vec2::new(800.0, 600.0),
    ));
    input
}
fn frame(ctx: &egui::Context, editor: &mut Editor) -> egui::FullOutput {
    let mut output = ctx.run_ui(root_input(), |ui| editor.show(ui));
    output.textures_delta.clear();
    output
}
fn key(key: egui::Key) -> RawInput {
    modified_key(key, egui::Modifiers::NONE)
}
fn modified_key(key: egui::Key, modifiers: egui::Modifiers) -> RawInput {
    RawInput {
        events: vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }],
        ..Default::default()
    }
}
fn close(id: ViewportId) -> RawInput {
    let mut input = RawInput::default();
    input.viewports.insert(
        id,
        ViewportInfo {
            events: vec![egui::ViewportEvent::Close],
            ..Default::default()
        },
    );
    input
}

#[test]
fn native_companion_centers_its_decorated_frame_only_on_open() {
    for scale in [1.0, 1.5, 2.0] {
        let ctx = egui::Context::default();
        let renderer = renderer(&ctx, scale);
        let id = ViewportId::from_hash_of("companion");
        let size = Vec2::new(356.0, 152.0);
        let owner = Rect::from_min_size(Pos2::new(-810.0, 70.0), Vec2::new(820.0, 640.0));
        for (opening, centered, fullscreen) in [
            (true, true, false),
            (false, true, false),
            (true, false, false),
            (true, true, true),
        ] {
            let mut input = root_input();
            let info = input.viewports.get_mut(&ViewportId::ROOT).unwrap();
            info.outer_rect = Some(owner);
            if fullscreen {
                info.inner_rect = Some(owner);
            }
            let output = ctx.run_ui(input, |ui| {
                Companion {
                    title: "Companion",
                    viewport: id,
                    embedded_id: egui::Id::unique("companion"),
                    size,
                    minimum: size,
                    opening,
                    placement: if centered {
                        Placement::Center
                    } else {
                        Placement::Offset
                    },
                }
                .show(ui.ctx(), true, |_| {});
            });
            let builder = &renderer.borrow().builders[&id];
            let positions = output.viewport_output[&id]
                .commands
                .iter()
                .filter_map(|cmd| match cmd {
                    ViewportCommand::OuterPosition(pos) => Some(*pos),
                    _ => None,
                })
                .collect::<Vec<_>>();
            if !opening {
                assert!(builder.position.is_none() && positions.is_empty());
            } else if centered {
                assert_eq!(positions.len(), usize::from(fullscreen));
                // The renderer adds a title bar and side borders to the requested client.
                let frame = Rect::from_min_size(
                    positions.last().copied().or(builder.position).unwrap(),
                    size + Vec2::new(20.0, 40.0),
                );
                assert_eq!(frame.center(), owner.center());
            } else {
                assert_eq!(builder.position, Some(owner.min + Vec2::splat(48.0)));
                assert!(positions.is_empty());
            }
        }
    }
}

#[test]
fn native_startup_dialog_waits_for_the_parent_first_frame() {
    let ctx = egui::Context::default();
    let renderer = renderer(&ctx, 1.0);
    let id = main_id("startup");
    let mut calls = 0;
    let mut first = ctx.run_ui(root_input(), |ui| {
        show(ui.ctx(), id, |_| calls += 1);
    });
    assert_eq!(calls, 0);
    assert!(!first.viewport_output.contains_key(&id));
    assert!(renderer.borrow().builders.is_empty());
    first.textures_delta.clear();
    let mut second = ctx.run_ui(root_input(), |ui| {
        show(ui.ctx(), id, |_| calls += 1);
    });
    second.textures_delta.clear();
    assert_eq!(calls, 1);
    assert!(renderer.borrow().builders.contains_key(&id));
}

#[test]
fn native_tileset_preview_uses_the_monitor_before_the_window_becomes_visible() {
    for (height, expected) in [
        (900.0, Vec2::new(280.0, 602.0)),
        (600.0, Vec2::new(292.0, 504.0)),
    ] {
        let (_dir, mut h) = crate::editor::attributed_assets::tests::fixture();
        let ctx = h.ctx.clone();
        let mut editor = std::mem::take(h.state_mut());
        let renderer = renderer(&ctx, 2.0);
        renderer.borrow_mut().monitor_size = Some(Vec2::new(1440.0, height));
        editor.request_tileset_change();
        let id = main_id(editor.dialog_kind().unwrap());
        let initial = frame(&ctx, &mut editor);
        assert_eq!(renderer.borrow().builders[&id].visible, Some(false));
        assert!(
            initial.viewport_output[&id]
                .commands
                .contains(&ViewportCommand::InnerSize(expected))
        );
        for _ in 0..4 {
            let output = frame(&ctx, &mut editor);
            let state = renderer.borrow();
            assert_eq!(state.builders[&id].visible, Some(true));
            assert_eq!(state.builders[&id].inner_size, Some(expected));
            assert!(
                !output.viewport_output[&id]
                    .commands
                    .iter()
                    .any(|cmd| matches!(cmd, ViewportCommand::InnerSize(_)))
            );
        }
        renderer.borrow_mut().inputs.insert(id, close(id));
        frame(&ctx, &mut editor);
        assert!(editor.tileset_choice_form.is_none());
    }
}

#[test]
fn native_resize_has_exact_client_and_close_cancels_without_changing_document() {
    for scale in [1.0, 2.0] {
        let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
        let ctx = h.ctx.clone();
        let mut editor = std::mem::take(h.state_mut());
        let renderer = renderer(&ctx, scale);
        editor.prepare_resize();
        editor.resize_form.as_mut().unwrap().width = 17;
        let id = main_id("resize");
        let root_output = frame(&ctx, &mut editor);
        assert_eq!(
            editor.resize_form.as_ref().unwrap().bounds,
            Rect::from_min_size(Pos2::ZERO, Vec2::new(220.0, 132.0))
        );
        let state = renderer.borrow();
        let output = &root_output.viewport_output[&id];
        assert!(
            output
                .commands
                .contains(&ViewportCommand::InnerSize(Vec2::new(220.0, 132.0))),
            "commands={:?}, builder={:?}",
            output.commands,
            output.builder
        );
        assert!(
            output
                .commands
                .contains(&ViewportCommand::OuterPosition(Pos2::new(-520.0, 304.0)))
        );
        assert!(
            output
                .commands
                .contains(&ViewportCommand::Title("Resize Map".into()))
        );
        assert_eq!(state.builders[&id].resizable, Some(false));
        drop(state);
        assert!(egui_winit::modal_windows::is_blocked(
            &ctx,
            ViewportId::ROOT
        ));
        for _ in 0..4 {
            let settled = frame(&ctx, &mut editor);
            assert!(
                !settled.viewport_output[&id]
                    .commands
                    .iter()
                    .any(|cmd| matches!(cmd, ViewportCommand::Title(_)))
            );
        }
        assert_eq!(
            renderer.borrow().builders[&id].title.as_deref(),
            Some("Resize Map")
        );
        renderer.borrow_mut().inputs.insert(id, close(id));
        frame(&ctx, &mut editor);
        assert!(editor.resize_form.is_none());
        assert!(!editor.is_modified());
        assert_eq!(editor.loaded.as_ref().unwrap().document.map().width(), 2);
        assert!(!egui_winit::modal_windows::is_blocked(
            &ctx,
            ViewportId::ROOT
        ));
    }
}

#[test]
fn a_child_never_quits_and_only_mac_command_period_cancels_the_draft() {
    use egui::{Key, Modifiers, os::OperatingSystem};
    for os in [
        OperatingSystem::Mac,
        OperatingSystem::Windows,
        OperatingSystem::Nix,
    ] {
        let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
        let ctx = h.ctx.clone();
        ctx.set_os(os);
        let command = if os.is_mac() {
            pointer::MAC_COMMAND
        } else {
            Modifiers::COMMAND | Modifiers::CTRL
        };
        let mut editor = std::mem::take(h.state_mut());
        let render = renderer(&ctx, 1.0);
        editor.prepare_resize();
        editor.resize_form.as_mut().unwrap().width = 17;
        let id = main_id("resize");
        frame(&ctx, &mut editor);
        for input in [
            modified_key(Key::Q, command),
            modified_key(Key::Period, command | Modifiers::SHIFT),
            modified_key(Key::Period, Modifiers::CTRL),
        ] {
            render.borrow_mut().inputs.insert(id, input);
            let output = frame(&ctx, &mut editor);
            for output in [&output, &render.borrow().outputs[&id]] {
                assert!(
                    output
                        .viewport_output
                        .values()
                        .all(|v| !v.commands.contains(&ViewportCommand::Close))
                );
            }
            assert_eq!(editor.resize_form.as_ref().unwrap().width, 17);
            assert!(editor.pending_document.is_none() && !editor.exit_approved);
        }
        render
            .borrow_mut()
            .inputs
            .insert(id, modified_key(Key::Period, command));
        frame(&ctx, &mut editor);
        assert_eq!(editor.resize_form.is_none(), os.is_mac());
        assert!(!editor.is_modified());
    }
}

#[test]
fn nested_error_keeps_draft_and_suppresses_parent_keyboard_and_close() {
    let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
    let ctx = h.ctx.clone();
    let mut editor = std::mem::take(h.state_mut());
    let renderer = renderer(&ctx, 1.0);
    editor.prepare_resize();
    editor.resize_form.as_mut().unwrap().width = 17;
    editor.error = Some("Retain this draft".into());
    let parent = main_id("resize");
    renderer
        .borrow_mut()
        .inputs
        .insert(parent, key(egui::Key::Enter));
    frame(&ctx, &mut editor);
    assert!(renderer.borrow().outputs.contains_key(&parent));
    // The nested native error also waits for its parent viewport's first frame.
    assert!(editor.error.is_some());
    frame(&ctx, &mut editor);
    assert!(renderer.borrow().outputs.contains_key(&error_id()));
    assert!(egui_winit::modal_windows::is_blocked(&ctx, parent));
    assert_eq!(editor.resize_form.as_ref().unwrap().width, 17);
    renderer.borrow_mut().inputs.insert(parent, close(parent));
    frame(&ctx, &mut editor);
    assert_eq!(editor.resize_form.as_ref().unwrap().width, 17);
    renderer
        .borrow_mut()
        .inputs
        .insert(error_id(), close(error_id()));
    frame(&ctx, &mut editor);
    assert!(editor.error.is_none());
    assert_eq!(editor.resize_form.as_ref().unwrap().width, 17);
    assert!(!egui_winit::modal_windows::is_blocked(&ctx, parent));
    renderer
        .borrow_mut()
        .inputs
        .insert(parent, key(egui::Key::Enter));
    frame(&ctx, &mut editor);
    assert!(editor.resize_form.is_none());
    assert_eq!(editor.loaded.as_ref().unwrap().document.map().width(), 17);
}

#[test]
fn root_close_cannot_discard_a_clean_document_with_an_uncommitted_modal_draft() {
    let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
    let ctx = h.ctx.clone();
    let mut editor = std::mem::take(h.state_mut());
    let _renderer = renderer(&ctx, 1.0);
    editor.prepare_resize();
    editor.resize_form.as_mut().unwrap().width = 17;
    let mut input = root_input();
    input
        .viewports
        .get_mut(&ViewportId::ROOT)
        .unwrap()
        .events
        .push(egui::ViewportEvent::Close);
    let mut output = ctx.run_ui(input, |ui| editor.show(ui));
    output.textures_delta.clear();
    assert!(
        output.viewport_output[&ViewportId::ROOT]
            .commands
            .contains(&ViewportCommand::CancelClose)
    );
    assert_eq!(editor.resize_form.as_ref().unwrap().width, 17);
    assert!(editor.pending_document.is_none());
}

#[test]
fn ownership_graph_rejects_cycles_siblings_and_reparenting_and_filters_only_parent_input() {
    let ctx = egui::Context::default();
    let a = main_id("a");
    let b = main_id("b");
    use egui_winit::modal_windows::*;
    set_parent(&ctx, a, ViewportId::ROOT).unwrap();
    set_parent(&ctx, a, ViewportId::ROOT).unwrap();
    assert!(set_parent(&ctx, b, ViewportId::ROOT).is_err());
    set_parent(&ctx, b, a).unwrap();
    assert!(set_parent(&ctx, a, b).is_err());
    assert!(set_parent(&ctx, ViewportId::ROOT, b).is_err());
    let mut input = key(egui::Key::Enter);
    input.viewport_id = a;
    filter_input(&ctx, &mut input);
    assert!(
        !input
            .events
            .iter()
            .any(|e| matches!(e, egui::Event::Key { .. }))
    );
    input = key(egui::Key::Enter);
    input.viewport_id = b;
    filter_input(&ctx, &mut input);
    assert!(matches!(input.events[0], egui::Event::Key { .. }));
    detach(&ctx, a);
    assert!(!is_blocked(&ctx, a));
    assert!(!is_blocked(&ctx, ViewportId::ROOT));
}

#[test]
fn native_editor_and_option_families_close_through_their_cancel_paths() {
    for family in [
        "block",
        "tileset",
        "palette",
        "block-count",
        "map-options",
        "about",
    ] {
        let (dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
        let ctx = h.ctx.clone();
        let mut editor = std::mem::take(h.state_mut());
        let renderer = renderer(&ctx, 1.0);
        match family {
            "block" => editor.prepare_block(&ctx),
            "tileset" => editor.prepare_tileset(),
            "palette" => editor.prepare_palettes(),
            "block-count" => editor.prepare_block_count(),
            "map-options" => editor.prepare_new_in(dir.path().to_path_buf()),
            "about" => editor.about = Some(Default::default()),
            _ => unreachable!(),
        }
        assert_eq!(editor.dialog_kind(), Some(family));
        let id = main_id(family);
        frame(&ctx, &mut editor);
        assert!(editor.error.is_none(), "{family}: {:?}", editor.error);
        let state = ctx.data(|d| d.get_temp::<State>(state_key(id))).unwrap();
        let size = state.size.unwrap();
        if matches!(family, "block" | "tileset") {
            assert_eq!(size, Vec2::new(466.0, 304.0));
        }
        if family == "block-count" {
            assert_eq!(size, Vec2::new(194.0, 80.0));
        }
        if family == "map-options" {
            assert!(size.y >= 300.0, "native choices need popup space");
        }
        assert!(size.x > 0.0 && size.y > 0.0);
        assert_eq!(renderer.borrow().builders[&id].visible, Some(false));
        frame(&ctx, &mut editor);
        let builder = renderer.borrow().builders[&id].clone();
        assert_eq!(builder.visible, Some(true));
        assert_eq!(builder.inner_size, Some(size));
        renderer.borrow_mut().inputs.insert(id, close(id));
        frame(&ctx, &mut editor);
        assert_eq!(editor.dialog_kind(), None, "{family}");
        assert!(!editor.is_modified(), "{family}");
        assert!(!egui_winit::modal_windows::is_blocked(
            &ctx,
            ViewportId::ROOT
        ));
    }
}

#[test]
fn approved_exit_targets_the_root_and_help_close_is_blocked_by_a_modal() {
    let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
    let ctx = h.ctx.clone();
    let mut editor = std::mem::take(h.state_mut());
    let renderer = renderer(&ctx, 1.0);
    editor.help_window.open();
    editor.apply(crate::editor::Command::Paint {
        points: vec![polished_map_core::Point { x: 0, y: 0 }],
        block: 1,
    });
    editor.request_document(&ctx, crate::editor::DocumentAction::Exit);
    let help = ViewportId::from_hash_of("help-window");
    renderer.borrow_mut().inputs.insert(help, close(help));
    let output = frame(&ctx, &mut editor);
    assert!(editor.help_window.open);
    assert!(
        output.viewport_output[&help]
            .commands
            .contains(&ViewportCommand::CancelClose)
    );
    let id = main_id("discard");
    frame(&ctx, &mut editor);
    let pos = renderer.borrow().outputs[&id]
        .shapes
        .iter()
        .find_map(|s| {
            if let egui::Shape::Text(t) = &s.shape
                && t.galley.text() == "Discard and Exit"
            {
                Some(t.pos + t.galley.size() * 0.5)
            } else {
                None
            }
        })
        .expect("discard action");
    for pressed in [true, false] {
        renderer.borrow_mut().inputs.insert(
            id,
            RawInput {
                events: vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
                ..Default::default()
            },
        );
        let output = frame(&ctx, &mut editor);
        assert_eq!(editor.exit_approved, !pressed);
        assert_eq!(
            output.viewport_output[&ViewportId::ROOT]
                .commands
                .contains(&ViewportCommand::Close),
            !pressed
        );
        assert!(
            !output.viewport_output[&id]
                .commands
                .contains(&ViewportCommand::Close)
        );
    }
}

#[test]
fn blocked_parent_cancels_held_input_once_then_sleeps_until_reactivated() {
    use egui_winit::modal_windows::{detach, filter_input, set_parent};
    let ctx = egui::Context::default();
    for child in [main_id("resize"), main_id("about")] {
        let mut input = key(egui::Key::E);
        input
            .events
            .insert(0, egui::Event::ModifiersChanged(egui::Modifiers::COMMAND));
        filter_input(&ctx, &mut input);
        ctx.run_ui(input, |_| {}).textures_delta.clear();
        assert!(ctx.input(|i| i.focused && i.key_down(egui::Key::E) && i.modifiers.command));

        set_parent(&ctx, child, ViewportId::ROOT).unwrap();
        for frame in 0..4 {
            let mut input = key(egui::Key::Enter);
            filter_input(&ctx, &mut input);
            let mut output = ctx.run_ui(input, |_| {});
            output.textures_delta.clear();
            assert!(ctx.input(|i| !i.focused && i.keys_down.is_empty() && i.modifiers.is_none()));
            if frame == 3 {
                // Any event, including a repeated focus loss, requests another frame.
                assert!(
                    !output.viewport_output[&ViewportId::ROOT]
                        .repaint_delay
                        .is_zero()
                );
            }
        }
        detach(&ctx, child);
    }
}

#[test]
fn blocked_parent_cannot_retain_a_mouse_press_released_over_its_child() {
    let ctx = egui::Context::default();
    let mut input = root_input();
    input.events.push(egui::Event::PointerButton {
        pos: Pos2::new(10.0, 10.0),
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    let mut output = ctx.run_ui(input, |_| {});
    output.textures_delta.clear();
    assert!(ctx.input(|i| i.pointer.any_down()));
    egui_winit::modal_windows::set_parent(&ctx, main_id("draft"), ViewportId::ROOT).unwrap();
    let mut input = root_input();
    egui_winit::modal_windows::filter_input(&ctx, &mut input);
    let mut output = ctx.run_ui(input, |_| {});
    output.textures_delta.clear();
    assert!(ctx.input(|i| !i.pointer.any_down() && !i.pointer.any_click()));
    egui_winit::modal_windows::detach(&ctx, main_id("draft"));
    let mut output = ctx.run_ui(root_input(), |_| {});
    output.textures_delta.clear();
    assert!(ctx.input(|i| !i.pointer.any_down() && !i.pointer.any_click()));
}

#[test]
fn native_pixel_capture_uses_the_child_layer_at_both_scales() {
    for (plus, roof) in [(false, false), (true, false), (true, true)] {
        for scale in [1.0, 2.0] {
            let (_dir, mut h) = if plus {
                crate::editor::attributed_assets::tests::fixture()
            } else {
                crate::editor::tileset_editor_tests::fixture(false, false)
            };
            let ctx = h.ctx.clone();
            let mut editor = std::mem::take(h.state_mut());
            let renderer = renderer(&ctx, scale);
            if roof {
                editor.prepare_roof();
            } else {
                editor.prepare_tileset();
            }
            let id = main_id(editor.dialog_kind().unwrap());
            frame(&ctx, &mut editor);
            frame(&ctx, &mut editor);
            renderer
                .borrow_mut()
                .inputs
                .insert(id, key(egui::Key::Num4));
            frame(&ctx, &mut editor);
            let form = editor.tileset_form.as_ref().unwrap();
            let selected = form.selected;
            let mut expected = form.draft.pixels(selected);
            let pixel_size = if plus { 17.0 } else { 18.0 };
            let tile_x = if roof {
                70.0
            } else if plus {
                293.0
            } else {
                278.0
            };
            let start = Pos2::new(tile_x + 1.0 + 2.5 * pixel_size, 37.0 + 2.5 * pixel_size);
            let outside = Pos2::new(700.0, start.y);
            renderer.borrow_mut().inputs.insert(
                id,
                RawInput {
                    events: vec![
                        egui::Event::PointerMoved(start),
                        egui::Event::PointerButton {
                            pos: start,
                            button: egui::PointerButton::Primary,
                            pressed: true,
                            modifiers: egui::Modifiers::NONE,
                        },
                        egui::Event::PointerMoved(outside),
                        egui::Event::PointerButton {
                            pos: outside,
                            button: egui::PointerButton::Primary,
                            pressed: false,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                    ..Default::default()
                },
            );
            frame(&ctx, &mut editor);
            expected[18] = 3;
            assert_eq!(
                editor.tileset_form.as_ref().unwrap().draft.pixels(selected),
                expected,
                "native child: plus={plus} roof={roof} scale={scale}"
            );
            renderer.borrow_mut().inputs.insert(id, close(id));
            frame(&ctx, &mut editor);
            assert!(editor.tileset_form.is_none());
            assert!(!editor.is_modified());
        }
    }
}

#[test]
fn native_client_slider_and_middle_release_use_registered_hit_layer() {
    let ctx = egui::Context::default();
    let renderer = renderer(&ctx, 1.0);
    let id = main_id("slider-probe");
    let mut value = 7u8;
    let mut reset = default_value::DefaultValue::slider(value);
    let mut slider = Rect::NOTHING;
    let mut run = |input: Option<RawInput>| {
        if let Some(input) = input {
            renderer.borrow_mut().inputs.insert(id, input);
        }
        let mut output = ctx.run_ui(root_input(), |ui| {
            show(ui.ctx(), id, |child| {
                client(child, egui::Id::unique("slider-probe-client"), |ui| {
                    ui.set_min_size(Vec2::new(200.0, 100.0));
                    let response = ui.add(nice_slider::NiceSlider(&mut value));
                    slider = response.rect;
                    reset.restore(ui, &response, &mut value);
                });
            });
        });
        output.textures_delta.clear();
        (value, slider)
    };
    run(None);
    run(None);
    let (_, rect) = run(None);
    let point = Pos2::new(rect.right() - 1.0, rect.center().y);
    let input = |button| RawInput {
        events: vec![
            egui::Event::PointerMoved(point),
            egui::Event::PointerButton {
                pos: point,
                button,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: point,
                button,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        ..Default::default()
    };
    assert!(run(Some(input(egui::PointerButton::Primary))).0 > 7);
    assert_eq!(run(Some(input(egui::PointerButton::Middle))).0, 7);
}

#[test]
fn native_tile_transfers_preserve_batched_gestures_at_both_scales() {
    for (plus, roof) in [(false, false), (false, true), (true, false), (true, true)] {
        for scale in [1.0, 2.0] {
            let (_dir, mut h) = if plus {
                crate::editor::attributed_assets::tests::fixture()
            } else if roof {
                crate::editor::roof_editor_tests::fixture()
            } else {
                crate::editor::tileset_editor_tests::fixture(false, false)
            };
            let ctx = h.ctx.clone();
            let mut editor = std::mem::take(h.state_mut());
            let renderer = renderer(&ctx, scale);
            if roof {
                editor.prepare_roof();
            } else {
                editor.prepare_tileset();
            }
            let id = main_id(editor.dialog_kind().unwrap());
            editor
                .tileset_form
                .as_mut()
                .unwrap()
                .draft
                .apply(polished_map_core::attributed::RawTileCommand::Paint {
                    tile: 0,
                    points: vec![Point { x: 0, y: 0 }],
                    hue: 3,
                })
                .unwrap();
            frame(&ctx, &mut editor);
            frame(&ctx, &mut editor);
            let form = editor.tileset_form.as_ref().unwrap();
            let before = [form.draft.pixels(0), form.draft.pixels(1)];
            assert_ne!(before[0], before[1]);
            let from = Pos2::new(19.0, if roof { 77.0 } else { 45.0 });
            let to = from + Vec2::new(16.0, 0.0);
            renderer.borrow_mut().inputs.insert(
                id,
                RawInput {
                    events: vec![
                        egui::Event::PointerMoved(from),
                        egui::Event::PointerButton {
                            pos: from,
                            button: egui::PointerButton::Primary,
                            pressed: true,
                            modifiers: egui::Modifiers::NONE,
                        },
                        egui::Event::PointerMoved(to),
                        egui::Event::PointerButton {
                            pos: to,
                            button: egui::PointerButton::Primary,
                            pressed: false,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                    ..Default::default()
                },
            );
            frame(&ctx, &mut editor);
            let form = editor.tileset_form.as_ref().unwrap();
            assert_eq!(
                [form.draft.pixels(0), form.draft.pixels(1)],
                [before[1], before[0]],
                "plus={plus} roof={roof} scale={scale}"
            );
            renderer.borrow_mut().inputs.insert(id, close(id));
            frame(&ctx, &mut editor);
            assert!(editor.tileset_form.is_none());
            assert!(!editor.is_modified());
        }
    }
}

#[cfg(windows)]
#[test]
fn windows_dialog_uses_editor_theme_before_first_show() {
    use egui_winit::{create_winit_window_attributes, winit::window::Theme};
    let ctx = egui::Context::default();
    let dialog = secondary_window("Edit Block").with_visible(false);
    for (editor, caption) in [
        (egui::Theme::Dark, Theme::Dark),
        (egui::Theme::Light, Theme::Light),
    ] {
        ctx.set_theme(editor);
        let attrs = create_winit_window_attributes(&ctx, dialog.clone());
        assert_eq!(attrs.preferred_theme, Some(caption));
        assert!(!attrs.visible);
    }
    let root = create_winit_window_attributes(&ctx, egui::ViewportBuilder::default());
    assert_eq!(root.preferred_theme, None);
    ctx.options_mut(|o| o.sync_window_theme = false);
    assert_eq!(
        create_winit_window_attributes(&ctx, dialog).preferred_theme,
        None
    );
}

#[test]
fn edit_block_keeps_selected_tile_while_the_native_title_tracks_the_brush() {
    for attributed in [false, true] {
        let (_dir, mut h) = if attributed {
            crate::editor::attributed_assets::tests::fixture()
        } else {
            crate::editor::tileset_editor_tests::fixture(false, false)
        };
        let ctx = h.ctx.clone();
        let mut editor = std::mem::take(h.state_mut());
        let renderer = renderer(&ctx, 1.0);
        let id = main_id("block");
        editor.prepare_block(&ctx);
        frame(&ctx, &mut editor);
        let selected = |output: &egui::FullOutput| {
            output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.text().starts_with("Tile: $") => {
                        Some(t.galley.text().to_owned())
                    }
                    _ => None,
                })
                .expect("selected tile number")
        };
        let original = selected(&renderer.borrow().outputs[&id]);
        for os in [
            egui::os::OperatingSystem::Windows,
            egui::os::OperatingSystem::Mac,
        ] {
            ctx.set_os(os);
            for mask in (1..8).chain([0]) {
                let modifiers = egui::Modifiers {
                    shift: mask & 1 != 0,
                    ctrl: mask & 2 != 0 && !os.is_mac(),
                    mac_cmd: mask & 2 != 0 && os.is_mac(),
                    command: mask & 2 != 0 && os.is_mac(),
                    alt: mask & 4 != 0,
                };
                renderer.borrow_mut().inputs.insert(
                    id,
                    RawInput {
                        events: vec![egui::Event::ModifiersChanged(modifiers)],
                        ..Default::default()
                    },
                );
                renderer.borrow_mut().outputs.clear();
                let changed = frame(&ctx, &mut editor);
                let expected = [
                    "Edit Block",
                    "Edit Block - Place 2/2",
                    "Edit Block - Place 2x2",
                    "Edit Block - Place 4x4",
                    "Edit Block - Place 2+2",
                    "Edit Block - Place 4+4+4+4",
                    "Edit Block - Place 2-2",
                    "Edit Block - Place 4-4-4-4",
                ][mask];
                let state = ctx.data(|d| d.get_temp::<State>(state_key(id))).unwrap();
                assert_eq!(state.title, expected);
                assert!(
                    changed.viewport_output[&id]
                        .commands
                        .contains(&ViewportCommand::Title(expected.into()))
                );
                let settled = frame(&ctx, &mut editor);
                assert!(
                    !settled.viewport_output[&id]
                        .commands
                        .iter()
                        .any(|cmd| matches!(cmd, ViewportCommand::Title(_)))
                );
                assert_eq!(selected(&renderer.borrow().outputs[&id]), original);
            }
        }
    }
}

#[test]
fn interface_scale_keeps_large_dialogs_on_the_monitor_and_restores_full_size() {
    for scale in [1., 1.5, 2.] {
        let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
        let ctx = h.ctx.clone();
        let mut editor = std::mem::take(h.state_mut());
        let renderer = renderer(&ctx, scale);
        editor.select_scale(&ctx, interface::Scale::Largest);
        renderer.borrow_mut().monitor_size = Some(Vec2::new(400., 310.));
        editor.prepare_tileset();
        let id = main_id(editor.dialog_kind().unwrap());
        for _ in 0..5 {
            frame(&ctx, &mut editor);
        }
        let size = renderer.borrow().sizes[&id];
        assert!(size.x <= 379. && size.y <= 257., "{size:?}");
        assert_eq!(ctx.zoom_factor(), 1.5);
        renderer.borrow_mut().monitor_size = Some(Vec2::new(1000., 700.));
        for _ in 0..5 {
            frame(&ctx, &mut editor);
        }
        assert_eq!(renderer.borrow().sizes[&id], Vec2::new(466., 304.));
        renderer.borrow_mut().inputs.insert(id, close(id));
        frame(&ctx, &mut editor);
        assert!(!editor.interaction_blocked());
    }
}
