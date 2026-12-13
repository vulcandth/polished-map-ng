//! Reusable editor controls; no project discovery, persistence or session mutation.
//! Keep interaction state in the control or owning form, not global editor settings.

use eframe::egui;

pub(super) mod default_value;
pub(super) mod dropdown;
pub(super) mod nice_slider;
pub(super) mod numeric_input;
pub(super) mod palette;
pub(super) mod scrollbar;

/// Standard dialog actions have an 80-point minimum and eight points per side.
pub(super) fn action_width(label_width: f32) -> f32 {
    (label_width.ceil() + 16.0).max(80.0)
}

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
