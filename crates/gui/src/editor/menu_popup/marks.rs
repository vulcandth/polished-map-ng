//! Draw the indicators with the same colors and borders as the form controls.
//! A menu removes the default outlines from its rows.
use super::*;

pub(super) fn foreground(visuals: &egui::Visuals, enabled: bool, hovered: bool) -> Color32 {
    if !enabled {
        visuals.weak_text_color()
    } else if hovered {
        visuals.widgets.hovered.fg_stroke.color
    } else {
        visuals.text_color()
    }
}

pub(super) fn paint(ui: &egui::Ui, row: Rect, radio: bool, selected: bool) {
    let visuals = &ui.visuals().widgets.inactive;
    let (inner, outer) = ui
        .spacing()
        .icon_rectangles(row.translate(Vec2::new(3.0, 0.0)));
    let painter = ui.painter();
    if radio {
        painter.circle(
            outer.center(),
            outer.width() / 2.0,
            visuals.bg_fill,
            ui.visuals().widgets.noninteractive.bg_stroke,
        );
        if selected {
            painter.circle_filled(inner.center(), inner.width() / 3.0, visuals.fg_stroke.color);
        }
    } else {
        painter.rect(
            outer,
            widgets::FIELD_RADIUS,
            visuals.bg_fill,
            ui.visuals().widgets.noninteractive.bg_stroke,
            egui::StrokeKind::Inside,
        );
        if selected {
            painter.add(egui::Shape::line(
                vec![
                    inner.left_center(),
                    inner.center_bottom(),
                    inner.right_top(),
                ],
                visuals.fg_stroke,
            ));
        }
    }
}

#[cfg(test)]
mod tests;
