//! Line buttons for the scrollable editor surfaces that upstream presents with Fl_Scroll.
//! egui owns scrolling, clipping and the thumb. Only the ends of a visible track
//! are reserved here, so an arrow press cannot also move the thumb.
use eframe::egui::{self, Rect, ScrollArea, Ui, Vec2};

#[derive(Clone, Copy)]
struct Layout {
    available: Vec2,
    viewport: Rect,
    bars: [Option<Rect>; 2],
    offset: Vec2,
    limit: Vec2,
}

pub(in crate::editor) fn show<R>(
    ui: &mut Ui,
    area: ScrollArea,
    name: &str,
    step: f32,
    contents: impl FnOnce(&mut Ui, Rect) -> R,
) -> egui::scroll_area::ScrollAreaOutput<R> {
    let key = ui.make_persistent_id(("scrollbar-ends", name));
    let available = ui.available_rect_before_wrap();
    let previous = ui.data(|data| data.get_temp::<Layout>(key));
    let mut area = area.id_salt(name);
    let mut delta = Vec2::ZERO;
    // ScrollArea resolves coupled bar visibility and auto-shrink during layout.
    // Reuse its measured geometry relative to the current origin on the next pass.
    if let Some(layout) = previous.filter(|p| p.available == available.size()) {
        let mut track = layout.viewport.translate(available.min.to_vec2());
        let width = ui.spacing().scroll.bar_width;
        for (axis, bar) in layout.bars.into_iter().enumerate() {
            let Some(bar) = bar else { continue };
            if layout.limit[axis] <= 0.0
                || track.size()[axis] < 2.0 * width + ui.spacing().scroll.handle_min_length
            {
                continue;
            }
            let bar = bar.translate(available.min.to_vec2());
            for end in [false, true] {
                let mut rect = bar;
                if end {
                    rect.max[axis] = track.max[axis];
                    rect.min[axis] = rect.max[axis] - width;
                } else {
                    rect.min[axis] = track.min[axis];
                    rect.max[axis] = rect.min[axis] + width;
                }
                let offset = layout.offset[axis];
                let target =
                    (offset + if end { step } else { -step }).clamp(0.0, layout.limit[axis]);
                if button(ui, key.with((axis, end)), rect, axis, end, target != offset) {
                    delta[axis] = target - offset;
                }
            }
            track.min[axis] += width;
            track.max[axis] -= width;
        }
        area = area.scroll_bar_rect(track);
    }
    let output = area.show_viewport(ui, |ui, viewport| {
        let inner = contents(ui, viewport);
        if delta != Vec2::ZERO {
            ui.scroll_with_delta_animation(-delta, egui::style::ScrollAnimation::none());
        }
        inner
    });
    let origin = -available.min.to_vec2();
    let layout = Layout {
        available: available.size(),
        viewport: output.inner_rect.translate(origin),
        bars: std::array::from_fn(|axis| {
            ui.ctx()
                .read_response(output.id.with(axis))
                .map(|r| r.rect.translate(origin))
        }),
        offset: output.state.clamped_offset(),
        limit: (output.content_size - output.inner_rect.size()).max(Vec2::ZERO),
    };
    if previous.is_none_or(|p| {
        p.viewport != layout.viewport
            || p.limit != layout.limit
            || (0..2).any(|axis| {
                (p.offset[axis] > 0.0) != (layout.offset[axis] > 0.0)
                    || (p.offset[axis] < p.limit[axis])
                        != (layout.offset[axis] < layout.limit[axis])
            })
            || p.available != layout.available
    }) {
        ui.ctx().request_repaint();
    }
    ui.data_mut(|data| data.insert_temp(key, layout));
    output
}

fn button(ui: &mut Ui, id: egui::Id, rect: Rect, axis: usize, end: bool, enabled: bool) -> bool {
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(rect));
    if !enabled {
        child.disable();
    }
    let response = child.interact(rect, id, egui::Sense::click());
    let label = [
        ["Scroll left", "Scroll right"],
        ["Scroll up", "Scroll down"],
    ][axis][usize::from(end)];
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, child.is_enabled(), label));
    let visuals = child.style().interact(&response);
    child
        .painter()
        .rect_filled(rect, visuals.corner_radius, visuals.weak_bg_fill);
    let mut direction = Vec2::ZERO;
    direction[axis] = if end { 1.0 } else { -1.0 };
    let center = rect.center();
    let radius = 0.24 * rect.width().min(rect.height());
    let tip = direction * radius;
    let side = egui::vec2(-tip.y, tip.x);
    child.painter().add(egui::Shape::convex_polygon(
        vec![center + tip, center - tip + side, center - tip - side],
        visuals.fg_stroke.color,
        egui::Stroke::NONE,
    ));
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{Harness, kittest::Queryable};

    #[test]
    fn arrows_step_on_each_axis_and_stop_at_partial_rows() {
        for dpi in [1.0, 1.5, 2.0] {
            let mut h = Harness::builder()
                .with_size(egui::vec2(320.0, 240.0))
                .with_pixels_per_point(dpi)
                .build_ui_state(
                    |ui, offsets: &mut (Vec2, Vec2)| {
                        ui.spacing_mut().scroll.floating = false;
                        ui.spacing_mut().scroll.bar_width = 16.0;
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
}
