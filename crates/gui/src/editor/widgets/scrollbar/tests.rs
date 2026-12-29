use super::*;
use egui::{Event, Modifiers, PointerButton, Pos2};
use egui_kittest::{Harness, kittest::Queryable};

/// Compare our outline directly to the rectangle egui filled on this frame.
/// The clamped position alone cannot tell us how much of the thumb is visible.
fn check_thumbs(h: &Harness<'_, (Vec2, Vec2)>) -> Vec2 {
    let mut sizes = Vec2::ZERO;
    for bar in h.get_all_by_role(egui::Role::ScrollBar) {
        let track = bar.rect();
        let axis = usize::from(track.height() > track.width());
        let mut fill = None;
        let mut outline = None;
        for shape in &h.output().shapes {
            if let egui::Shape::Rect(r) = &shape.shape
                && track.expand(0.01).contains_rect(r.rect)
                && r.rect.size()[1 - axis] == track.size()[1 - axis]
                && r.rect.size()[axis] < track.size()[axis]
            {
                if r.stroke.width > 0.0 {
                    outline = Some(r.rect);
                } else {
                    fill = Some(r.rect);
                }
            }
        }
        let fill = fill.expect("visible thumb");
        let outline = outline.expect("thumb outline");
        assert!(
            outline.min.distance(fill.min) < 0.01 && outline.max.distance(fill.max) < 0.01,
            "fill {fill:?} and outline {outline:?} at {:?}",
            h.state()
        );
        sizes[axis] = fill.size()[axis];
    }
    assert!(sizes.x > 0.0 && sizes.y > 0.0);
    sizes
}

#[test]
fn trackpad_overscroll_keeps_the_thumb_fill_and_border_together() {
    for (extent, at_minimum) in [(480.0, false), (8192.0, true)] {
        for end in [false, true] {
            let mut h = Harness::builder()
                .with_size(egui::vec2(320.0, 240.0))
                .with_context_setup(|ctx| {
                    crate::editor::widgets::configure(ctx);
                    ctx.all_styles_mut(|s| s.spacing.scroll.kinetic.rubber_band = true);
                })
                .build_ui_state(
                    |ui, state: &mut (Vec2, Vec2)| {
                        let out = show(ui, ScrollArea::both(), "sheet", 16.0, |ui, _| {
                            ui.allocate_space(Vec2::splat(extent));
                        });
                        *state = (out.state.clamped_offset(), out.state.overscroll());
                    },
                    (Vec2::ZERO, Vec2::ZERO),
                );
            h.run();
            h.hover_at(egui::pos2(80.0, 80.0));
            let wheel = |source, phase, delta| egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                source,
                phase,
                delta: Vec2::splat(delta),
                modifiers: egui::Modifiers::NONE,
            };
            h.event(wheel(
                egui::MouseWheelSource::Trackpad,
                egui::TouchPhase::Start,
                0.0,
            ));
            if end {
                h.event(wheel(
                    egui::MouseWheelSource::Wheel,
                    egui::TouchPhase::Move,
                    -extent,
                ));
            }
            h.run();
            let resting = check_thumbs(&h);
            let position = h.state().0;
            let delta = if end { -80.0 } else { 80.0 };
            h.event(wheel(
                egui::MouseWheelSource::Trackpad,
                egui::TouchPhase::Move,
                delta,
            ));
            h.step();
            assert_eq!(h.state().0, position);
            assert!(
                h.state().1.x * delta < 0.0 && h.state().1.y * delta < 0.0,
                "{extent} {end}: {:?}",
                h.state()
            );
            let stretched = check_thumbs(&h);
            if at_minimum {
                assert_eq!(stretched, resting, "minimum thumb length");
            } else {
                assert!(stretched.x < resting.x && stretched.y < resting.y);
            }
            h.event(wheel(
                egui::MouseWheelSource::Trackpad,
                egui::TouchPhase::End,
                0.0,
            ));
            for _ in 0..90 {
                h.step();
                check_thumbs(&h);
                if h.state().1 == Vec2::ZERO {
                    break;
                }
            }
            assert_eq!(*h.state(), (position, Vec2::ZERO));
        }
    }
}

const EXTENT: f32 = 4096.0;

fn long_sheet(dpi: f32) -> Harness<'static, (Vec2, Vec2)> {
    let mut h = Harness::builder()
        .with_size(egui::vec2(320.0, 240.0))
        .with_pixels_per_point(dpi)
        .with_context_setup(crate::editor::widgets::configure)
        .build_ui_state(
            |ui, state: &mut (Vec2, Vec2)| {
                let out = show(ui, ScrollArea::both(), "long sheet", 16.0, |ui, _| {
                    ui.allocate_space(Vec2::splat(EXTENT));
                });
                *state = (out.state.clamped_offset(), out.inner_rect.size());
            },
            (Vec2::ZERO, Vec2::ZERO),
        );
    h.run();
    h
}

fn track<T>(h: &Harness<'_, T>, axis: usize) -> Rect {
    h.get_all_by_role(egui::Role::ScrollBar)
        .map(|bar| bar.rect())
        .find(|r| usize::from(r.height() > r.width()) == axis)
        .unwrap()
}

fn primary(pos: Pos2, pressed: bool, modifiers: Modifiers) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers,
    }
}

#[test]
fn track_click_uses_shift_at_press_even_when_it_changes_in_the_same_frame() {
    for axis in 0..2 {
        for (press, release) in [
            (Modifiers::SHIFT, Modifiers::NONE),
            (Modifiers::NONE, Modifiers::SHIFT),
        ] {
            let mut h = long_sheet(1.0);
            let pos = track(&h, axis).center();
            h.hover_at(pos);
            h.run();
            h.input_mut().events.extend([
                Event::ModifiersChanged(press),
                primary(pos, true, press),
                Event::ModifiersChanged(release),
                primary(pos, false, release),
            ]);
            h.run();
            let page = h.state().1[axis];
            let target = if press.shift {
                (EXTENT - page) / 2.0
            } else {
                page
            };
            assert_eq!(h.state().0[axis], target, "axis {axis}, press {press:?}");
        }
    }
}

#[test]
fn thumb_keeps_its_grab_point_when_motion_arrives_with_press_or_release() {
    for dpi in [1.0, 1.5, 2.0] {
        for axis in 0..2 {
            // Place the frame boundary before the move, after it, or after release.
            for split in 1..=3 {
                let mut h = long_sheet(dpi);
                let bar = track(&h, axis);
                let mut start = bar.center();
                start[axis] = bar.min[axis] + 4.0;
                let mut end = bar.center();
                end[axis] += 4.0 - check_thumbs(&h)[axis] / 2.0;
                h.hover_at(start);
                h.run();
                let events = [
                    primary(start, true, Modifiers::NONE),
                    Event::PointerMoved(end),
                    primary(end, false, Modifiers::NONE),
                ];
                h.input_mut().events.extend_from_slice(&events[..split]);
                h.step();
                h.input_mut().events.extend_from_slice(&events[split..]);
                h.run();
                let (offset, page) = *h.state();
                assert!(
                    (offset[axis] - (EXTENT - page[axis]) / 2.0).abs() < 0.01,
                    "{dpi}× axis {axis}, split after event {split}, offset {offset:?}"
                );
                assert_eq!(offset[1 - axis], 0.0);
                check_thumbs(&h);
            }
        }
    }
}

#[test]
fn a_quick_drag_can_continue_without_repeating_a_page_or_arrow() {
    for axis in 0..2 {
        for motion in [8.0, 40.0, 400.0] {
            let mut h = long_sheet(1.0);
            let bar = track(&h, axis);
            let mut start = bar.center();
            start[axis] = bar.min[axis] + 2.0;
            let mut held = start;
            held[axis] = (held[axis] + motion).min(bar.max[axis] + 8.0);
            h.input_mut().events.extend([
                primary(start, true, Modifiers::NONE),
                Event::PointerMoved(held),
            ]);
            h.step();
            let travel = bar.size()[axis] - check_thumbs(&h)[axis];
            let target = (motion / travel).min(1.0) * (EXTENT - h.state().1[axis]);
            for _ in 0..10 {
                h.step();
                let offset = h.state().0[axis];
                assert!(
                    (offset - target).abs() < 0.01,
                    "axis {axis}, held {motion}, expected {target}, offset {offset}"
                );
                check_thumbs(&h);
            }
            let mut end = bar.center();
            end[axis] += 2.0 - check_thumbs(&h)[axis] / 2.0;
            h.input_mut().events.extend([
                Event::PointerMoved(end),
                primary(end, false, Modifiers::NONE),
            ]);
            h.run();
            let (offset, page) = *h.state();
            assert!(
                (offset[axis] - (EXTENT - page[axis]) / 2.0).abs() < 0.01,
                "axis {axis}, motion {motion}, offset {offset:?}"
            );
            assert_eq!(offset[1 - axis], 0.0);
        }
    }
}

#[test]
fn disabling_the_scrollbar_gates_arrows_pages_and_quick_drags_together() {
    let mut h = Harness::builder()
        .with_size(egui::vec2(320.0, 240.0))
        .with_context_setup(crate::editor::widgets::configure)
        .build_ui_state(
            |ui, (enabled, offset): &mut (bool, f32)| {
                let source = egui::scroll_area::ScrollSource {
                    scroll_bar: *enabled,
                    ..Default::default()
                };
                let area = ScrollArea::vertical().scroll_source(source);
                let out = show(ui, area, "sheet", 16.0, |ui, _| ui.add_space(EXTENT));
                *offset = out.state.clamped_offset().y;
            },
            (false, 0.0),
        );
    h.run();
    let bar = track(&h, 1);
    let start = bar.center_top() + egui::vec2(0.0, 4.0);
    let end = bar.center();
    for pos in [start, end] {
        h.input_mut().events.extend([
            primary(pos, true, Modifiers::SHIFT),
            Event::PointerMoved(end),
            primary(end, false, Modifiers::NONE),
        ]);
        h.run();
        assert_eq!(h.state().1, 0.0);
    }
    h.get_by_label("Scroll down").click();
    h.run();
    assert_eq!(h.state().1, 0.0);
    h.state_mut().0 = true;
    h.run();
    h.get_by_label("Scroll down").click();
    h.run();
    assert_eq!(h.state().1, 16.0);

    // Disable and click in the same frame, before the measured layout refreshes.
    h.state_mut().0 = false;
    h.get_by_label("Scroll down").click();
    h.run();
    assert_eq!(h.state().1, 16.0);
}

#[test]
fn canceled_thumb_presses_cannot_move_the_next_release() {
    for cancel in [Event::PointerGone, Event::WindowFocused(false)] {
        let mut h = long_sheet(1.0);
        let bar = track(&h, 1);
        let start = bar.center_top() + egui::vec2(0.0, 4.0);
        h.hover_at(start);
        h.run();
        h.input_mut()
            .events
            .push(primary(start, true, Modifiers::NONE));
        h.step();
        h.input_mut().events.extend([
            cancel,
            Event::PointerMoved(bar.center()),
            primary(bar.center(), false, Modifiers::NONE),
        ]);
        h.run();
        assert_eq!(h.state().0, Vec2::ZERO);
    }
}

#[test]
fn held_arrows_track_pages_shift_jumps_and_horizontal_wheel() {
    for dpi in [1.0, 2.0] {
        let mut h = long_sheet(dpi);
        let arrow = h.get_by_label("Scroll right").rect().center();
        h.hover_at(arrow);
        h.run();
        h.drag_at(arrow);
        h.step();
        assert_eq!(h.state().0.x, 16.0);
        let at = h.ctx.input(|i| i.time);
        for (time, x) in [(0.49, 16.0), (0.51, 32.0), (0.62, 48.0)] {
            h.input_mut().time = Some(at + time);
            h.step();
            assert_eq!(h.state().0.x, x);
        }
        // Cross egui's long-press threshold without generating new pointer events.
        for step in 1..=15 {
            h.input_mut().time = Some(at + 0.62 + f64::from(step) * 0.11);
            h.step();
            assert_eq!(h.state().0.x, 48.0 + step as f32 * 16.0);
        }
        h.drop_at(arrow);
        h.run();
        assert_eq!(h.state().0.x, 288.0);
        let bar = track(&h, 1);
        let target = egui::pos2(bar.center().x, bar.top() + bar.height() * 0.75);
        h.hover_at(target);
        h.run();
        h.drag_at(target);
        h.run_steps(2);
        let page = h.state().1.y;
        assert_eq!(h.state().0.y, page);
        let now = h.ctx.input(|i| i.time);
        h.input_mut().time = Some(now + 0.55);
        h.run_steps(2);
        assert_eq!(h.state().0.y, page * 2.0);
        h.drop_at(target);
        h.run();
        assert_eq!(h.state().0.y, page * 2.0);
        h.hover_at(target);
        h.run();
        for pressed in [true, false] {
            h.event_modifiers(
                egui::Event::PointerButton {
                    pos: target,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::SHIFT,
                },
                egui::Modifiers::SHIFT,
            );
            h.step();
        }
        h.run();
        assert!(
            h.state().0.y > 2700.0 && h.state().0.y < 3300.0,
            "{:?}",
            h.state().0
        );
        let y = h.state().0.y;
        h.input_mut().time = None;
        h.hover_at(egui::pos2(50.0, 50.0));
        h.event_modifiers(
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                delta: egui::vec2(-6.0, 0.0),
                modifiers: egui::Modifiers::NONE,
            },
            egui::Modifiers::NONE,
        );
        h.run();
        assert_eq!(h.state().0, egui::vec2(294.0, y));
    }
}

#[test]
fn arrows_step_on_each_axis_and_stop_at_partial_rows() {
    for dpi in [1.0, 1.5, 2.0] {
        let mut h = Harness::builder()
            .with_size(egui::vec2(320.0, 240.0))
            .with_pixels_per_point(dpi)
            .with_context_setup(crate::editor::widgets::configure)
            .build_ui_state(
                |ui, offsets: &mut (Vec2, Vec2)| {
                    let output = show(ui, ScrollArea::both(), "sheet", 16.0, |ui, _| {
                        ui.allocate_space(egui::vec2(391.0, 387.0));
                    });
                    *offsets = (
                        output.state.clamped_offset(),
                        output.content_size - output.inner_rect.size(),
                    );
                },
                (Vec2::ZERO, Vec2::ZERO),
            );
        h.run();
        h.get_by_label("Scroll down").click();
        h.run();
        assert_eq!(h.state().0, egui::vec2(0.0, 16.0), "dpi={dpi}");
        h.get_by_label("Scroll right").click();
        h.run();
        assert_eq!(h.state().0, Vec2::splat(16.0));
        h.get_by_label("Scroll left").focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        assert_eq!(h.state().0.x, 0.0);
        let limit = h.state().1.y;
        for _ in 0..(limit / 16.0).ceil() as usize + 1 {
            h.get_by_label("Scroll down").click();
            h.run();
        }
        assert_eq!(h.state().0.y, limit);
        h.get_by_label("Scroll up").click();
        h.run();
        assert_eq!(h.state().0.y, limit - 16.0);
        h.hover_at(egui::pos2(60.0, 60.0));
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            delta: egui::vec2(0.0, 6.0),
            modifiers: egui::Modifiers::NONE,
        });
        h.run();
        assert!(h.state().0.y < limit - 16.0);
        let track = h
            .get_all_by_role(egui::Role::ScrollBar)
            .map(|bar| bar.rect())
            .find(|rect| rect.height() > rect.width())
            .unwrap();
        let bottom = h.get_by_label("Scroll down").rect();
        assert_eq!(track.bottom(), bottom.top());
        let start = egui::pos2(track.center().x, track.bottom() - 30.0);
        h.hover_at(start);
        h.run();
        h.drag_at(start);
        h.run_steps(2);
        h.hover_at(track.center_top());
        h.run_steps(2);
        h.drop_at(track.center_top());
        h.run();
        assert_eq!(h.state().0.y, 0.0, "thumb drag to the top at {dpi}×");
    }
}
