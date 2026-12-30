//! Keep a dialog accessible when its natural size exceeds the available screen.
//! Size the content independently of the previous scrollbar positions.
use super::*;

pub(super) fn limit(ctx: &egui::Context) -> Vec2 {
    let room = if ctx.embed_viewports() {
        // The modal frame has a border and an inner margin on all four sides.
        ctx.content_rect().size() - Vec2::splat(24.)
    } else {
        // The window manager reserves space for the title, borders and taskbar.
        ctx.input(|i| i.viewport().monitor_size)
            .unwrap_or(Vec2::INFINITY)
            - Vec2::new(32., 80.) / ctx.zoom_factor()
    };
    room.floor().max(Vec2::splat(64.))
}

fn bounds(size: Vec2, limit: Vec2) -> (Vec2, [bool; 2]) {
    use widgets::scrollbar::{WIDTH, axes};
    let [horizontal, vertical] = axes(size, limit, Vec2::ZERO, WIDTH);
    let extra = Vec2::new(
        if vertical { WIDTH } else { 0. },
        if horizontal { WIDTH } else { 0. },
    );
    ((size + extra).min(limit), [horizontal, vertical])
}

pub(super) fn show(ui: &mut egui::Ui, id: egui::Id, draw: impl FnOnce(&mut egui::Ui)) {
    let limit = limit(ui.ctx());
    let key = id.with("natural-client-size");
    let previous = ui.data(|d| d.get_temp::<Vec2>(key)).unwrap_or_default();
    let (outer, axes) = bounds(previous, limit);
    let measured = if axes == [false, false] {
        draw(ui);
        ui.min_rect().size()
    } else {
        ui.set_max_size(outer);
        let area = egui::ScrollArea::new(axes)
            .id_salt(key)
            .max_width(outer.x)
            .max_height(outer.y)
            .min_scrolled_width(0.)
            .min_scrolled_height(0.)
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible);
        // Keep the form IDs when a section opens and adds a scrollbar.
        let scope = ui.scope_id();
        widgets::scrollbar::show(ui, area, "dialog", 24., |child, _| {
            child.set_max_size(previous);
            child.scope_builder(egui::UiBuilder::new().scope_id(scope), draw);
            child.min_rect().size()
        })
        .inner
    }
    .ceil();
    if previous != measured {
        ui.data_mut(|d| d.insert_temp(key, measured));
        if axes != bounds(measured, limit).1 {
            ui.ctx().request_discard("measure dialog with scrollbars");
        }
    }
}

#[test]
fn one_bar_can_require_the_second_without_changing_the_client_size() {
    let limit = Vec2::new(350., 300.);
    for (full, outer, axes) in [
        ((350., 300.), (350., 300.), [false, false]),
        ((334., 310.), (350., 300.), [false, true]),
        ((360., 270.), (350., 286.), [true, false]),
        ((348., 310.), (350., 300.), [true, true]),
    ] {
        assert_eq!(bounds(Vec2::from(full), limit), (Vec2::from(outer), axes));
    }
}
