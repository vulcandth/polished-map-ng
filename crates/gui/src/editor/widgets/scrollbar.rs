//! Shared controls and spacing for every visible editor scrollbar.
//! egui owns wheel scrolling, clipping and thumb dragging. The ends of each
//! track move by a line, and the space on either side of the thumb by a page.
use eframe::egui::{self, Rect, ScrollArea, Ui, Vec2};

pub(in crate::editor) const WIDTH: f32 = 16.0;

/// Set the gutter before callers measure the content available beside it.
pub(super) fn configure(style: &mut egui::Style) {
    let scroll = &mut style.spacing.scroll;
    scroll.bar_width = WIDTH;
    scroll.bar_inner_margin = 0.0;
    scroll.bar_outer_margin = 0.0;
    scroll.floating = false;
    scroll.foreground_color = false;
}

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
    with_controls(ui, area, name, step, |area, ui, body| {
        area.show_viewport(ui, |ui, viewport| {
            body.draw(ui, |ui| contents(ui, viewport))
        })
    })
}

/// Render only visible rows while keeping the same paging and arrow behavior
/// as the full editor. A line includes the gap between adjacent rows.
pub(in crate::editor) fn show_rows<R>(
    ui: &mut Ui,
    area: ScrollArea,
    name: &str,
    height: f32,
    count: usize,
    contents: impl FnOnce(&mut Ui, std::ops::Range<usize>) -> R,
) -> egui::scroll_area::ScrollAreaOutput<R> {
    with_controls(
        ui,
        area,
        name,
        height + ui.spacing().item_spacing.y,
        |area, ui, body| {
            area.show_rows(ui, height, count, |ui, range| {
                body.draw(ui, |ui| contents(ui, range))
            })
        },
    )
}

struct ScrollBody {
    style: std::sync::Arc<egui::Style>,
    delta: Vec2,
}

impl ScrollBody {
    fn draw<R>(self, ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> R {
        ui.set_style(self.style);
        let result = contents(ui);
        if self.delta != Vec2::ZERO {
            ui.scroll_with_delta_animation(-self.delta, egui::style::ScrollAnimation::none());
        }
        result
    }
}

fn with_controls<R>(
    ui: &mut Ui,
    area: ScrollArea,
    name: &str,
    step: f32,
    draw: impl FnOnce(ScrollArea, &mut Ui, ScrollBody) -> egui::scroll_area::ScrollAreaOutput<R>,
) -> egui::scroll_area::ScrollAreaOutput<R> {
    // Menus remove button fills and outlines. Draw the entire scrollbar with
    // the editor's normal controls, then restore the host style for its rows.
    let content_style = ui.style().clone();
    configure(ui.style_mut());
    let theme = if ui.visuals().dark_mode {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    let controls = ui.ctx().style_of(theme);
    let widgets = &mut ui.visuals_mut().widgets;
    widgets.clone_from(&controls.visuals.widgets);
    widgets.inactive.corner_radius = super::FIELD_RADIUS.into();
    widgets.hovered.corner_radius = super::FIELD_RADIUS.into();
    widgets.active.corner_radius = super::FIELD_RADIUS.into();

    let key = ui.make_persistent_id(("scrollbar-ends", name));
    let available = ui.available_rect_before_wrap();
    let previous = ui.data(|data| data.get_temp::<Layout>(key));
    let mut area = area.id_salt(name);
    let page_key = key.with("page-delta");
    let mut delta = ui
        .data_mut(|d| d.remove_temp::<Vec2>(page_key))
        .unwrap_or_default();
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
    if delta != Vec2::ZERO {
        area = area.animated(false);
    }
    let background = ui.painter().add(egui::Shape::Noop);
    let output = draw(
        area,
        ui,
        ScrollBody {
            style: content_style.clone(),
            delta,
        },
    );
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
    // Register the troughs after egui's scrollbar so they receive presses
    // outside the thumb while a drag that starts on the thumb stays with egui.
    let mut tracks = Vec::new();
    let mut paging = Vec2::ZERO;
    for (axis, bar) in layout.bars.into_iter().enumerate() {
        if let Some(bar) = bar {
            let track = bar.translate(available.min.to_vec2());
            tracks.push(egui::Shape::rect_filled(
                track,
                0.0,
                ui.visuals().extreme_bg_color,
            ));
            if layout.limit[axis] > 0.0 {
                let thumb = thumb_rect(
                    track,
                    axis,
                    output.state.unclamped_offset()[axis],
                    output.inner_rect.size()[axis],
                    output.content_size[axis],
                    ui.spacing().scroll.handle_min_length,
                );
                paging[axis] =
                    page_track(ui, key.with(("page", axis)), axis, track, thumb, &layout);
            }
        }
    }
    ui.painter().set(background, egui::Shape::Vec(tracks));
    ui.set_style(content_style);
    if paging != Vec2::ZERO {
        ui.data_mut(|d| d.insert_temp(page_key, paging));
        ui.ctx().request_repaint();
    }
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
    // Click-only capture expires at egui's long-press threshold. Keep
    // the original arrow as the drag owner until physical release.
    let response = child.interact(rect, id, egui::Sense::click_and_drag());
    let label = [
        ["Scroll left", "Scroll right"],
        ["Scroll up", "Scroll down"],
    ][axis][usize::from(end)];
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, child.is_enabled(), label));
    let visuals = child.style().interact(&response);
    child.painter().rect(
        rect,
        super::FIELD_RADIUS,
        visuals.weak_bg_fill,
        visuals.bg_stroke,
        egui::StrokeKind::Inside,
    );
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
    repeat_press(&child, &response)
}

/// Step on press, then repeat while the primary pointer remains over the target.
/// A keyboard activation or batched press/release produces exactly one step.
fn repeat_press(ui: &Ui, response: &egui::Response) -> bool {
    let key = response.id.with("repeat");
    let previous = ui.data(|d| d.get_temp::<f64>(key));
    let held = response.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down());
    if !held || !response.enabled() {
        ui.data_mut(|d| d.remove::<f64>(key));
        return previous.is_none() && response.clicked();
    }
    let now = ui.input(|i| i.time);
    if !ui.input(|i| {
        i.pointer
            .interact_pos()
            .is_some_and(|p| response.rect.contains(p))
    }) {
        ui.data_mut(|d| d.insert_temp(key, now + 0.5));
        return false;
    }
    let step = previous.is_none_or(|deadline| now >= deadline);
    let deadline = match previous {
        None => now + 0.5,
        Some(_) if step => now + 0.1,
        Some(deadline) => deadline,
    };
    ui.data_mut(|d| d.insert_temp(key, deadline));
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_secs_f64(
            (deadline - now).max(0.0),
        ));
    step
}

/// Match egui 0.37 ScrollArea's painted handle. While rubber-banding, only
/// the part of the viewport over the content contributes to its length.
/// Keep arrow and page destinations based on the clamped document position.
fn thumb_rect(
    track: Rect,
    axis: usize,
    offset: f32,
    page: f32,
    content: f32,
    minimum: f32,
) -> Rect {
    let start = track.min[axis];
    let end = track.max[axis];
    let project = |p| egui::remap_clamp(p, 0.0..=content, start..=end);
    let size = (project(offset + page) - project(offset)).max(minimum);
    let mut thumb = track;
    thumb.min[axis] = egui::remap_clamp(offset, 0.0..=content - page, start..=end - size);
    thumb.max[axis] = thumb.min[axis] + size;
    thumb
}

fn page_track(
    ui: &mut Ui,
    id: egui::Id,
    axis: usize,
    track: Rect,
    handle: Rect,
    layout: &Layout,
) -> f32 {
    let page = layout.viewport.size()[axis];
    let limit = layout.limit[axis];
    let offset = layout.offset[axis];
    let length = track.size()[axis];
    let thumb = handle.size()[axis];
    let travel = length - thumb;
    if travel <= 0.0 {
        return 0.0;
    }
    ui.painter().rect_stroke(
        handle,
        super::FIELD_RADIUS,
        super::outline(ui.visuals().dark_mode),
        egui::StrokeKind::Inside,
    );
    for forward in [false, true] {
        let mut region = track;
        if forward {
            region.min[axis] = handle.max[axis];
        } else {
            region.max[axis] = handle.min[axis];
        }
        let response = ui.interact(
            region,
            id.with(forward),
            egui::Sense::CLICK | egui::Sense::DRAG,
        );
        if repeat_press(ui, &response)
            && let Some(pos) = response.interact_pointer_pos()
            && region.contains(pos)
        {
            let target = if ui.input(|i| i.modifiers.shift) {
                (pos[axis] - track.min[axis] - thumb / 2.0) / travel * limit
            } else if forward {
                offset + page
            } else {
                offset - page
            };
            return target.clamp(0.0, limit) - offset;
        }
    }
    0.0
}

#[cfg(test)]
mod tests;
