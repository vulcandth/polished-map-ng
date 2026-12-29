//! Shared controls and spacing for every visible editor scrollbar.
//! egui owns wheel scrolling, clipping and continuous thumb drags. The ends of each
//! track move by a line, and the space on either side of the thumb by a page.
use eframe::egui::{self, Event, PointerButton, Pos2, Rect, ScrollArea, Ui, Vec2};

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

#[derive(Clone, Copy, PartialEq)]
struct Track {
    rect: Rect,
    enabled: bool,
}

#[derive(Clone, Copy)]
struct Layout {
    available: Vec2,
    viewport: Rect,
    bars: [Option<Track>; 2],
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
            for end in [false, true] {
                let mut rect = bar.rect.translate(available.min.to_vec2());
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
                let enabled = bar.enabled && target != offset;
                if button(ui, key.with((axis, end)), rect, axis, end, enabled) {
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
    let bars: [_; 2] = std::array::from_fn(|axis| ui.ctx().read_response(output.id.with(axis)));
    let layout = Layout {
        available: available.size(),
        viewport: output.inner_rect.translate(origin),
        bars: bars.each_ref().map(|bar| {
            bar.as_ref().map(|r| Track {
                rect: r.rect.translate(origin),
                enabled: r.enabled() && r.sense.senses_drag(),
            })
        }),
        offset: output.state.clamped_offset(),
        limit: (output.content_size - output.inner_rect.size()).max(Vec2::ZERO),
    };
    // Register the troughs after egui's scrollbar so they receive presses
    // outside the thumb.
    let mut tracks = Vec::new();
    let mut paging = Vec2::ZERO;
    let input = ui.input(TrackInput::read);
    for (axis, bar) in bars.into_iter().enumerate() {
        if let Some(bar) = bar {
            let track = bar.rect;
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
                paging[axis] = page_track(
                    ui,
                    key.with(("page", axis)),
                    axis,
                    &bar,
                    thumb,
                    &layout,
                    &input,
                );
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
        p.bars != layout.bars
            || p.viewport != layout.viewport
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
    // A press on the thumb can reach an arrow before the first frame.
    if previous.is_none()
        && ui.input(|i| {
            i.pointer
                .press_origin()
                .is_some_and(|p| !response.rect.contains(p))
        })
    {
        return false;
    }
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

#[derive(Default)]
struct TrackInput {
    shift: bool,
    press: Option<Pos2>,
    release: Option<Pos2>,
    canceled: bool,
}

impl TrackInput {
    fn read(i: &egui::InputState) -> Self {
        let mut input = Self {
            shift: i.modifiers.shift,
            ..Self::default()
        };
        for event in &i.events {
            match *event {
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers,
                } => {
                    // Shift may already be up by the end of the frame.
                    input = Self {
                        press: Some(pos),
                        shift: modifiers.shift,
                        ..Self::default()
                    };
                }
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: false,
                    ..
                } => input.release = Some(pos),
                Event::PointerGone | Event::WindowFocused(false) if input.release.is_none() => {
                    input.canceled = true
                }
                _ => {}
            }
        }
        input.canceled |= !i.focused || i.key_pressed(egui::Key::Escape);
        input
    }

    /// egui hit-tests the last pointer position and starts a drag only while
    /// the button is down. Preserve the original grab point if the first motion
    /// arrives with the press or release. Leave ordinary drags to ScrollArea.
    fn thumb_start(&self, ui: &Ui, bar: &egui::Response, axis: usize, thumb: Rect) -> Option<f32> {
        let key = bar.id.with("thumb-grab");
        let frame = ui.ctx().cumulative_frame_nr();
        let previous = ui.data_mut(|d| d.remove_temp::<(u64, f32)>(key));
        if self.canceled {
            if ui.ctx().is_being_dragged(key) {
                ui.ctx().stop_dragging();
            }
            return None;
        }
        let grab = if let Some(pos) = self.press {
            if !thumb.contains(pos) || !crate::editor::pointer::on_layer(ui, pos) {
                return None;
            }
            pos[axis] - thumb.min[axis]
        } else {
            let (last, offset) = previous?;
            if frame > last.saturating_add(1) || bar.dragged() || bar.drag_stopped() {
                return None;
            }
            offset
        };
        if let Some(pos) = self.release {
            return (pos.is_finite() && bar.interact_pointer_pos().is_none())
                .then_some(pos[axis] - grab);
        }
        let pos = ui.input(|i| {
            i.pointer
                .latest_pos()
                .filter(|p| i.pointer.primary_down() && p.is_finite())
        })?;
        if self.press.is_some_and(|origin| origin != pos) {
            // The pointer may already be over the trough or an arrow. Claim
            // just this drag so that target cannot start repeating.
            ui.ctx().set_dragged_id(key);
        }
        let captured = ui.ctx().is_being_dragged(key);
        if captured || bar.is_pointer_button_down_on() {
            ui.data_mut(|d| d.insert_temp(key, (frame, grab)));
        }
        (captured && !ui.input(|i| i.pointer.could_any_button_be_click()))
            .then_some(pos[axis] - grab)
    }
}

fn page_track(
    ui: &mut Ui,
    id: egui::Id,
    axis: usize,
    bar: &egui::Response,
    handle: Rect,
    layout: &Layout,
    input: &TrackInput,
) -> f32 {
    let track = bar.rect;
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
    if !layout.bars[axis].is_some_and(|track| track.enabled) {
        return 0.0;
    }
    let delta =
        |start: f32| ((start - track.min[axis]) / travel * limit).clamp(0.0, limit) - offset;
    let mut movement = input.thumb_start(ui, bar, axis, handle).map(delta);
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
        if movement.is_none()
            && !input.canceled
            && repeat_press(ui, &response)
            && let Some(pos) = response.interact_pointer_pos()
            && region.contains(pos)
        {
            movement = Some(if input.shift {
                delta(pos[axis] - thumb / 2.0)
            } else {
                let target = if forward {
                    offset + page
                } else {
                    offset - page
                };
                target.clamp(0.0, limit) - offset
            });
        }
    }
    movement.unwrap_or_default()
}

#[cfg(test)]
mod tests;
