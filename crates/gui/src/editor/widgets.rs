//! Reusable editor controls; no project discovery, persistence or session mutation.
//! Keep interaction state in the control or owning form, not global editor settings.

use eframe::egui;

pub(super) mod default_value;
pub(super) mod dropdown;
pub(super) mod nice_slider;
pub(super) mod numeric_input;
pub(super) mod scrollbar;

/// Draw standard text actions with a visible resting edge in either theme.
pub(super) fn action_button<'a>(label: impl egui::IntoAtoms<'a> + 'a) -> impl egui::Widget + 'a {
    let button = egui::Button::new(label);
    move |ui: &mut egui::Ui| {
        let response = egui::Widget::ui(button, ui);
        if ui.is_rect_visible(response.rect) && !response.hovered() && !response.has_focus() {
            let visuals = ui.visuals();
            ui.painter().rect_stroke(
                response.rect,
                visuals.widgets.inactive.corner_radius,
                egui::Stroke::new(1.0, visuals.widgets.noninteractive.bg_stroke.color),
                egui::StrokeKind::Inside,
            );
        }
        response
    }
}

/// Shared size and border for the palette preview and numbered paint colors.
pub(super) const SWATCH_SIZE: f32 = 22.0;

pub(super) fn color_swatch(
    ui: &mut egui::Ui,
    origin: egui::Pos2,
    rgb: [u8; 3],
    label: &str,
) -> egui::Response {
    use egui::Color32;
    let cell = egui::Rect::from_min_size(origin, egui::Vec2::splat(SWATCH_SIZE));
    let response = ui.put(cell, egui::Button::new("").frame(false));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    // Keep a contrasting edge even for pure white or black samples.
    for (inset, color) in [
        (0.0, Color32::BLACK),
        (1.0, Color32::WHITE),
        (2.0, Color32::from_rgb(rgb[0], rgb[1], rgb[2])),
    ] {
        ui.painter().rect_filled(cell.shrink(inset), 0.0, color);
    }
    response
}
