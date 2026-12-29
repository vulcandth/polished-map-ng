//! Menu colors and marks. The foreground contrast calculation uses FLTK 1.4.5
//! `fl_contrast.cxx`.
//! See also `themes.cpp`, `Fl_Menu.cxx`, `fl_draw.cxx`, `Fl_get_system_colors.cxx` and
//! `Enumerations.H`.
//! Based in part on the work of the FLTK project, Copyright 1998-2024 Bill Spitzak and others.
//! See `NOTICE.md` and `LICENSES/FLTK.txt`. Rust adaptation under LGPL-3.0-only.
use super::*;

pub(super) fn foreground(dark: bool, enabled: bool, hovered: bool) -> Color32 {
    let normal = Color32::from_gray(if dark { 255 } else { 60 });
    if !enabled {
        average(
            normal,
            Color32::from_gray(if dark { 83 } else { 206 }),
            0.33,
        )
    } else if hovered {
        contrast(normal, selection(dark))
    } else {
        normal
    }
}

fn selection(dark: bool) -> Color32 {
    if dark {
        Color32::from_gray(214)
    } else {
        Color32::from_rgb(61, 123, 187)
    }
}

fn average(a: Color32, b: Color32, weight: f32) -> Color32 {
    let channel = |a: u8, b: u8| (f32::from(a) * weight + f32::from(b) * (1.0 - weight)) as u8;
    Color32::from_rgb(
        channel(a.r(), b.r()),
        channel(a.g(), b.g()),
        channel(a.b(), b.b()),
    )
}

fn contrast(fg: Color32, bg: Color32) -> Color32 {
    // main.cpp uses CIELAB contrast level 50. The FLTK default is 39.
    let lightness = |c: Color32| {
        let y = 0.2126729 * (f64::from(c.r()) / 255.0).powf(2.4)
            + 0.7151522 * (f64::from(c.g()) / 255.0).powf(2.4)
            + 0.0721750 * (f64::from(c.b()) / 255.0).powf(2.4);
        if y <= 216.0 / 24389.0 {
            y * (24389.0 / 27.0)
        } else {
            y.powf(1.0 / 3.0) * 116.0 - 16.0
        }
    };
    let bg_lightness = lightness(bg);
    if (lightness(fg) - bg_lightness).abs() >= 50.0 {
        fg
    } else if bg_lightness > 50.0 {
        Color32::BLACK
    } else {
        Color32::WHITE
    }
}

/// Draw the egui checkbox or radio button in the menu row.
/// Keep one input target, focus stop and accessibility node for the complete row.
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
            widgets::outline(ui.visuals().dark_mode),
        );
        if selected {
            painter.circle_filled(inner.center(), inner.width() / 3.0, visuals.fg_stroke.color);
        }
    } else {
        painter.rect(
            outer,
            widgets::FIELD_RADIUS,
            visuals.bg_fill,
            widgets::outline(ui.visuals().dark_mode),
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
