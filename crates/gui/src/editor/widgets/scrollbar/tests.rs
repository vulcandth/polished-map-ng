use super::*;
use egui_kittest::{Harness, kittest::Queryable};

#[test]
fn held_arrows_track_pages_shift_jumps_and_horizontal_wheel() {
    for dpi in [1.0, 2.0] {
        let mut h = Harness::builder()
            .with_size(egui::vec2(320.0, 240.0))
            .with_pixels_per_point(dpi)
            .build_ui_state(
                |ui, state: &mut (Vec2, Vec2)| {
                    ui.spacing_mut().scroll.floating = false;
                    ui.spacing_mut().scroll.bar_width = WIDTH;
                    let out = show(ui, ScrollArea::both(), "long sheet", 16.0, |ui, _| {
                        ui.allocate_space(Vec2::splat(4096.0));
                    });
                    *state = (out.state.clamped_offset(), out.inner_rect.size());
                },
                (Vec2::ZERO, Vec2::ZERO),
            );
        h.run();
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
        let bar = h
            .get_all_by_role(egui::Role::ScrollBar)
            .map(|b| b.rect())
            .find(|r| r.height() > r.width())
            .unwrap();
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
            .build_ui_state(
                |ui, offsets: &mut (Vec2, Vec2)| {
                    ui.spacing_mut().scroll.floating = false;
                    ui.spacing_mut().scroll.bar_width = WIDTH;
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
