use super::*;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

fn wheel(h: &mut Harness<'_, Editor>, position: Pos2, delta: Vec2) {
    h.hover_at(position);
    h.run();
    scroll(
        h,
        egui::MouseWheelUnit::Point,
        delta,
        egui::Modifiers::NONE,
        egui::MouseWheelSource::Unknown,
    );
    h.run();
}

fn scroll(
    h: &mut Harness<'_, Editor>,
    unit: egui::MouseWheelUnit,
    delta: Vec2,
    modifiers: egui::Modifiers,
    source: egui::MouseWheelSource,
) {
    h.event(egui::Event::MouseWheel {
        unit,
        phase: egui::TouchPhase::Move,
        source,
        delta,
        modifiers,
    });
    h.step();
}

fn notch(h: &mut Harness<'_, Editor>, delta: f32, modifiers: egui::Modifiers) {
    scroll(
        h,
        egui::MouseWheelUnit::Line,
        Vec2::Y * delta,
        modifiers,
        egui::MouseWheelSource::Wheel,
    );
    h.run();
}

#[test]
fn control_wheel_anchors_map_under_pointer_and_respects_zoom_limits() {
    use egui::Modifiers;
    for (right, modifiers) in [
        (false, Modifiers::CTRL | Modifiers::COMMAND),
        (true, Modifiers::MAC_CMD | Modifiers::COMMAND),
    ] {
        let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
        h.state_mut().apply(Command::Resize {
            width: 60,
            height: 60,
            anchor: ResizeAnchor::TopLeft,
        });
        h.state_mut().rulers = true;
        h.state_mut().sidebar_right = right;
        h.state_mut().event_ui.mode = right;
        let position = Pos2::new(390., 264.);
        h.hover_at(position);
        h.run();
        let cell = |h: &Harness<'_, Editor>| {
            let bounds = h.ctx.content_rect();
            let layout = h.state().workspace_layout(bounds);
            (h.state().canvas_scroll
                + (position - Editor::workspace_rect(bounds, layout.canvas).min))
                / layout.block_size
        };
        let original = cell(&h);
        let scale = h.ctx.zoom_factor();
        for (delta, expected) in [
            (1., MapZoom::Double),
            (1., MapZoom::Triple),
            (1., MapZoom::Quadruple),
            (1., MapZoom::Quadruple),
            (-2., MapZoom::Double),
            (-1., MapZoom::Normal),
            (-1., MapZoom::Normal),
        ] {
            notch(&mut h, delta, modifiers);
            assert_eq!(h.state().zoom, expected);
            assert_eq!(h.state().canvas_zoom, expected);
            assert_eq!(h.ctx.zoom_factor(), scale);
            assert!(
                (cell(&h) - original).length() < 0.03,
                "expected {original:?}, got {:?} at {expected:?}",
                cell(&h)
            );
            assert_eq!(h.state().canvas_scroll, h.state().ruler_scroll);
        }
        // An ordinary wheel still scrolls the map.
        wheel(&mut h, position, -Vec2::Y * 4.);
        assert!(cell(&h).y > original.y);
        assert_eq!(h.state().zoom, MapZoom::Normal);
    }
}

#[test]
fn wheel_zoom_ignores_non_map_input_and_accumulates_precision_deltas() {
    use egui::{Modifiers, MouseWheelSource, MouseWheelUnit};
    let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
    let original = h.state().is_modified();
    let layout = h.state().workspace_layout(h.ctx.content_rect());
    for point in [
        Pos2::new(30., 30.),
        Pos2::new(32., 150.),
        Pos2::new(layout.canvas.x - 1., 200.),
    ] {
        h.hover_at(point);
        h.run();
        notch(&mut h, 1., Modifiers::COMMAND);
        assert_eq!(h.state().zoom, MapZoom::Normal);
    }
    let position = Pos2::new(layout.canvas.x + 140., layout.canvas.y + 120.);
    h.hover_at(position);
    h.run();
    notch(&mut h, 1., Modifiers::CTRL | Modifiers::SHIFT);
    assert_eq!(h.state().zoom, MapZoom::Normal);
    scroll(
        &mut h,
        MouseWheelUnit::Point,
        Vec2::Y * 96.,
        Modifiers::CTRL,
        MouseWheelSource::Momentum,
    );
    assert_eq!(h.state().zoom, MapZoom::Normal);
    for expected in [MapZoom::Normal, MapZoom::Double] {
        scroll(
            &mut h,
            MouseWheelUnit::Point,
            Vec2::Y * 24.,
            Modifiers::CTRL,
            MouseWheelSource::Trackpad,
        );
        assert_eq!(h.state().zoom, expected);
    }
    h.state_mut().prepare_resize();
    h.run();
    h.hover_at(position);
    h.run();
    notch(&mut h, 1., Modifiers::COMMAND);
    assert_eq!(h.state().zoom, MapZoom::Double);
    h.get_by_label("Cancel").click();
    h.run();
    assert_eq!(h.state().is_modified(), original);
}

#[test]
fn startup_recovers_legacy_ui_zoom_without_overriding_native_dpi() {
    let mut h = Harness::builder()
        .with_size(Vec2::new(800.0, 600.0))
        .with_pixels_per_point(2.0)
        .build_eframe(|cc| {
            cc.egui_ctx.options_mut(|options| options.zoom_factor = 0.5);
            Editor::new(cc)
        });
    h.run();
    assert_eq!(h.ctx.zoom_factor(), 1.0);
    assert_eq!(h.ctx.pixels_per_point(), 2.0);
}

#[test]
fn default_egui_zoom_cannot_conflict_with_map_zoom_or_block_assignment() {
    let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
    let scale = h.ctx.zoom_factor();
    for key in [egui::Key::Minus, egui::Key::Num0] {
        h.key_press_modifiers(egui::Modifiers::COMMAND, key);
        h.run();
        assert_eq!(h.ctx.zoom_factor(), scale);
    }
    let old = h.state().zoom;
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Plus);
    h.run();
    assert_ne!(h.state().zoom, old);
    assert_eq!(h.ctx.zoom_factor(), scale);
}

#[test]
fn zoom_controls_scale_map_scroll_and_reset_sidebar_without_edits() {
    let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
    h.state_mut().apply(Command::Resize {
        width: 40,
        height: 40,
        anchor: ResizeAnchor::TopLeft,
    });
    let ctx = h.ctx.clone();
    assert!(h.state_mut().apply_block_commands(
        &ctx,
        &[polished_map_core::BlockCommand::Resize { count: 128 }]
    ));
    h.state_mut().rulers = true;
    h.state_mut().status = "Zoom scroll fixture".into();
    h.run();
    let map_before = h
        .state()
        .loaded
        .as_ref()
        .unwrap()
        .document
        .map()
        .blocks()
        .to_vec();
    wheel(&mut h, Pos2::new(400.0, 300.0), Vec2::new(-701.0, -603.0));
    assert_eq!(h.state().canvas_scroll, Vec2::new(701.0, 603.0));
    wheel(&mut h, Pos2::new(80.0, 100.0), Vec2::new(0.0, -67.0));
    assert_eq!(h.state().sidebar_scroll, 67.0);
    h.remove_cursor();
    h.run();
    #[cfg(feature = "visual-tests")]
    h.snapshot("zoom-scrolled-normal");
    h.get_by_label("Zoom In").click();
    h.run();
    assert!(h.state().zoom.enlarged() && h.state().canvas_zoom.enlarged());
    // The two targets exceed the previous scroll limits. A calculation with the previous
    // layout limits the new offset too early.
    assert_eq!(h.state().canvas_scroll, Vec2::new(1402.0, 1206.0));
    assert_eq!(h.state().ruler_scroll, h.state().canvas_scroll);
    assert_eq!(h.state().sidebar_scroll, 0.0);
    h.remove_cursor();
    h.run();
    #[cfg(feature = "visual-tests")]
    h.snapshot("zoom-scrolled-enlarged");
    wheel(&mut h, Pos2::new(400.0, 300.0), Vec2::new(-1.0, -1.0));
    assert_eq!(h.state().canvas_scroll, Vec2::new(1403.0, 1207.0));
    h.get_by_label("View").click();
    h.run();
    h.get_by_role_and_label(egui::Role::CheckBox, "Zoom")
        .click();
    h.run();
    assert!(!h.state().zoom.enlarged());
    assert_eq!(h.state().canvas_scroll, Vec2::new(701.0, 603.0));
    for (modifiers, key) in [
        (egui::Modifiers::COMMAND, egui::Key::Equals),
        (
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            egui::Key::Minus,
        ),
        (
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            egui::Key::Equals,
        ),
        (egui::Modifiers::COMMAND, egui::Key::Minus),
    ] {
        let old = h.state().zoom;
        h.key_press_modifiers(modifiers, key);
        h.run();
        assert_eq!(h.state().zoom, old.toggled());
        assert_eq!(
            h.state().canvas_scroll,
            if old.enlarged() {
                Vec2::new(701.0, 603.0)
            } else {
                Vec2::new(1402.0, 1206.0)
            }
        );
    }
    h.state_mut().prepare_resize();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Equals);
    h.run();
    assert!(!h.state().zoom.enlarged());
    h.get_by_label("Cancel").click();
    h.run();
    assert_eq!(
        h.state().loaded.as_ref().unwrap().document.map().blocks(),
        map_before
    );
    // The pre-existing explicit Resize commands remain the only edits.
    assert!(!h.state().loaded.as_ref().unwrap().document.map().can_undo());
    assert!(h.state().is_modified());
}

#[test]
fn zoom_out_retains_far_edge_space_until_scrolling_back() {
    let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
    h.state_mut().apply(Command::Resize {
        width: 40,
        height: 40,
        anchor: ResizeAnchor::TopLeft,
    });
    h.state_mut().zoom = true.into();
    h.state_mut().status = "Zoom far-edge fixture".into();
    h.run();
    for _ in 0..4 {
        wheel(&mut h, Pos2::new(400.0, 300.0), Vec2::new(-575.0, -575.25));
    }
    assert_eq!(h.state().canvas_scroll, Vec2::new(2300.0, 2301.0));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Minus);
    h.run();
    assert_eq!(h.state().canvas_scroll, Vec2::splat(1150.0));
    assert_eq!(h.state().ruler_scroll, Vec2::splat(1150.0));
    h.remove_cursor();
    h.run();
    #[cfg(feature = "visual-tests")]
    h.snapshot("zoom-far-edge-space");
    // Extend the range only to the current position. Reduce it on the return to the map, as in
    // FLTK scrollvalue.
    wheel(&mut h, Pos2::new(400.0, 300.0), Vec2::splat(600.0));
    assert_eq!(h.state().canvas_scroll, Vec2::splat(550.0));
    wheel(&mut h, Pos2::new(400.0, 300.0), Vec2::splat(-600.0));
    assert_eq!(h.state().canvas_scroll, Vec2::new(832.0, 961.0));
}

#[test]
fn explicit_scroll_reset_wins_over_zoom_and_empty_view_can_toggle() {
    let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
    h.state_mut().apply(Command::Resize {
        width: 40,
        height: 40,
        anchor: ResizeAnchor::TopLeft,
    });
    wheel(&mut h, Pos2::new(400.0, 300.0), Vec2::new(-57.0, -115.0));
    assert_eq!(h.state().canvas_scroll, Vec2::new(57.0, 115.0));
    h.state_mut().reset_canvas_scroll = true;
    h.state_mut().zoom = true.into();
    h.run();
    assert_eq!(h.state().canvas_scroll, Vec2::ZERO);
    assert!(h.state().canvas_zoom.enlarged());
    let mut empty = Harness::builder()
        .with_size(Vec2::new(800.0, 600.0))
        .build_eframe(|cc| Editor::new(cc));
    empty.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Equals);
    empty.run();
    assert!(empty.state().zoom.enlarged() && empty.state().canvas_zoom.enlarged());
    assert_eq!(empty.state().canvas_scroll, Vec2::ZERO);
    assert!(!empty.state().is_modified());
}

#[test]
fn zoom_keys_and_toolbar_step_once_and_stop_at_both_ends() {
    use MapZoom::*;
    use egui::{Key, Modifiers, os::OperatingSystem};
    for os in [
        OperatingSystem::Windows,
        OperatingSystem::Nix,
        OperatingSystem::Mac,
    ] {
        let (_dir, mut h) = super::tileset_editor_tests::fixture(false, false);
        h.ctx.set_os(os);
        let command = if os.is_mac() {
            pointer::MAC_COMMAND
        } else {
            Modifiers::CTRL | Modifiers::COMMAND
        };
        let dpi = h.ctx.pixels_per_point();
        for (key, extra, expected) in [
            (Key::Minus, Modifiers::NONE, Normal),
            (Key::Equals, Modifiers::NONE, Double),
            (Key::Equals, Modifiers::SHIFT, Triple),
            (Key::Plus, Modifiers::SHIFT, Quadruple),
            (Key::Plus, Modifiers::NONE, Quadruple),
            (Key::Minus, Modifiers::NONE, Triple),
            (Key::Minus, Modifiers::SHIFT, Double),
            (Key::Plus, Modifiers::NONE, Triple),
            (Key::Minus, Modifiers::ALT, Triple),
        ] {
            h.key_press_modifiers(command | extra, key);
            h.run();
            assert_eq!(h.state().zoom, expected, "{os:?} {key:?} {extra:?}");
            assert_eq!(
                h.get_by_label("Zoom Out").accesskit_node().is_disabled(),
                expected == Normal
            );
            assert_eq!(
                h.get_by_label("Zoom In").accesskit_node().is_disabled(),
                expected == Quadruple
            );
            assert_eq!(h.ctx.pixels_per_point(), dpi);
        }
        for (name, expected) in [
            ("Zoom In", Quadruple),
            ("Zoom In", Quadruple),
            ("Zoom Out", Triple),
            ("Zoom Out", Double),
            ("Zoom Out", Normal),
            ("Zoom Out", Normal),
        ] {
            h.get_by_label(name).click();
            h.run();
            assert_eq!(h.state().zoom, expected);
        }
        assert!(!h.state().is_modified());
    }
}

#[test]
fn map_scale_routes_shared_bindings_and_keeps_the_interface_at_native_dpi() {
    use MapZoom::*;
    use egui::{Key, Modifiers, Role};

    for os in [
        egui::os::OperatingSystem::Windows,
        egui::os::OperatingSystem::Mac,
    ] {
        let (_dir, mut h) = super::tileset_editor_tests::fixture(false, false);
        h.ctx.set_os(os);
        let ctx = h.ctx.clone();
        let dpi = ctx.pixels_per_point();
        let (up, down, command) = if os.is_mac() {
            (Key::Plus, Key::Minus, pointer::MAC_COMMAND)
        } else {
            (
                Key::CloseBracket,
                Key::OpenBracket,
                Modifiers::COMMAND | Modifiers::CTRL,
            )
        };
        for (key, zoom) in [
            (down, Normal),
            (up, Double),
            (up, Triple),
            (up, Quadruple),
            (up, Quadruple),
            (down, Triple),
        ] {
            h.key_press_modifiers(command, key);
            h.run();
            assert_eq!(h.state().zoom, zoom);
            assert_eq!(h.state().canvas_zoom, zoom);
            assert_eq!(ctx.pixels_per_point(), dpi);
            let items = h.state_mut().system_items(&ctx, None, true);
            let view = items.iter().find(|item| item.title == "View").unwrap();
            let levels = &view
                .children
                .iter()
                .find(|item| item.title == "Map Scale")
                .unwrap()
                .children;
            assert_eq!(levels.len(), 6);
            assert_eq!(levels[0].shortcut, "⌘+");
            assert_eq!(levels[0].enabled, zoom != Quadruple);
            assert_eq!(levels[1].shortcut, "⌘-");
            assert_eq!(levels[1].enabled, zoom != Normal);
            let selected: Vec<_> = levels.iter().filter(|item| item.checked).collect();
            assert_eq!(selected.len(), 1);
            assert_eq!(selected[0].title, zoom.label());
        }
        h.get_by_label("View").click();
        h.run();
        h.get_by_label("Map Scale").focus();
        h.run();
        h.key_press(Key::ArrowRight);
        h.run();
        assert_eq!(
            h.get_by_role_and_label(Role::RadioButton, "300%")
                .accesskit_node()
                .toggled(),
            Some(egui::accesskit::Toggled::True)
        );
        h.get_by_label("400%").focus();
        h.run();
        #[cfg(feature = "visual-tests")]
        if !os.is_mac() {
            snapshot::check(&mut h, "map-scale-menu").unwrap();
        }
        h.key_press(Key::Enter);
        h.run();
        assert_eq!(h.state().zoom, Quadruple);
        assert!(h.query_by_label("Map Scale").is_none());
        h.get_by_label("Zoom Out").click();
        h.run();
        assert_eq!(h.state().zoom, Triple);
        h.state_mut()
            .system_items(&ctx, Some("Map Scale/300%"), true);
        h.run();
        assert_eq!(h.state().zoom, Triple);
        h.state_mut()
            .system_items(&ctx, Some("Map Scale/Zoom Out"), true);
        h.run();
        assert_eq!(h.state().zoom, Double);
        h.state_mut().prepare_resize();
        h.run();
        h.key_press_modifiers(command, up);
        h.run();
        assert_eq!(h.state().zoom, Double);
        assert!(!h.state().is_modified());
    }
}

#[test]
fn higher_scales_keep_the_map_center_and_picker_scroll_on_either_side() {
    for right in [false, true] {
        let (_dir, mut h) = super::tileset_editor_tests::fixture(false, false);
        h.state_mut().apply(Command::Resize {
            width: 40,
            height: 40,
            anchor: ResizeAnchor::TopLeft,
        });
        let ctx = h.ctx.clone();
        assert!(h.state_mut().apply_block_commands(
            &ctx,
            &[polished_map_core::BlockCommand::Resize { count: 128 }]
        ));
        h.state_mut().sidebar_right = right;
        h.state_mut().rulers = true;
        h.state_mut().zoom = MapZoom::Double;
        h.run();
        wheel(&mut h, Pos2::new(400.0, 300.0), Vec2::new(-333.0, -511.0));
        wheel(
            &mut h,
            Pos2::new(if right { 650.0 } else { 64.0 }, 180.0),
            Vec2::new(0.0, -137.0),
        );
        assert_eq!(h.state().sidebar_scroll, 137.0);
        // From 800 × 600, subtract 272 for the picker, 21/26/26 for the bars, 16 for rulers
        // and 16 for scrollbars.
        let center = Vec2::new(496.0, 495.0) * 0.5;
        let anchor = (h.state().canvas_scroll + center) / 64.0;
        for (zoom, size) in [
            (MapZoom::Triple, 96.0),
            (MapZoom::Quadruple, 128.0),
            (MapZoom::Double, 64.0),
        ] {
            h.state_mut().zoom = zoom;
            h.run();
            let layout = h.state().workspace_layout(ctx.content_rect());
            assert_eq!(layout.block_size, size);
            assert_eq!(layout.sidebar.width, 272.0);
            assert_eq!(h.state().sidebar_scroll, 137.0);
            assert!((h.state().canvas_scroll + center - anchor * size).length() < 1.0);
            assert!((h.state().canvas_scroll - h.state().ruler_scroll).length() < 1.0);
        }
        // A change from 4× to 3× must remove unreachable scroll space.
        h.state_mut().zoom = MapZoom::Quadruple;
        h.run();
        for _ in 0..10 {
            wheel(&mut h, Pos2::new(400.0, 300.0), Vec2::splat(-640.0));
        }
        assert_eq!(
            h.state().canvas_scroll,
            Vec2::splat(46.0 * 128.0) - center * 2.0
        );
        h.state_mut().zoom = MapZoom::Triple;
        h.run();
        assert_eq!(
            h.state().canvas_scroll,
            Vec2::splat(46.0 * 96.0) - center * 2.0
        );
    }
}
