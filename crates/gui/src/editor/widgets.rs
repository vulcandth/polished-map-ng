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

pub(super) fn action_button<'a>(label: impl egui::IntoAtoms<'a> + 'a) -> egui::Button<'a> {
    egui::Button::new(label)
}

use egui::{
    theme::{DefaultStyle, StyleProvider},
    widget_style::{CheckboxStyle, StyleArgs, TextEditStyle},
};

pub(super) const FIELD_RADIUS: u8 = 1;

struct Controls;

impl StyleProvider<CheckboxStyle> for Controls {
    fn style(&mut self, args: &StyleArgs<'_>) -> CheckboxStyle {
        let mut style: CheckboxStyle = DefaultStyle.style(args);
        style.checkbox_frame.corner_radius = FIELD_RADIUS.into();
        style
    }
}

impl StyleProvider<TextEditStyle> for Controls {
    fn style(&mut self, args: &StyleArgs<'_>) -> TextEditStyle {
        let mut style: TextEditStyle = DefaultStyle.style(args);
        style.atom_layout.frame.corner_radius = FIELD_RADIUS.into();
        style
    }
}

/// Share the resting outline across both themes. Keep egui's focus and hover states.
pub(super) fn configure(ctx: &egui::Context) {
    ctx.add_widget_theme::<CheckboxStyle>(Controls);
    ctx.add_widget_theme::<TextEditStyle>(Controls);
    ctx.all_styles_mut(|style| {
        let gray = if style.visuals.dark_mode { 0x66 } else { 0xaa };
        style.visuals.widgets.inactive.bg_stroke =
            egui::Stroke::new(1.0, egui::Color32::from_gray(gray));
    });
}
