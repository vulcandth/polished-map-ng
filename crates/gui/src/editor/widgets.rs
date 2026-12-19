//! Reusable editor controls; no project discovery, persistence or session mutation.
//! Keep interaction state in the control or owning form, not global editor settings.

use eframe::egui;

pub(super) mod actions;
pub(super) mod default_value;
pub(super) mod dropdown;
pub(super) mod grid;
pub(super) mod nice_slider;
pub(super) mod numeric_input;
pub(super) mod palette;
pub(super) mod scrollbar;

use egui::{
    theme::{DefaultStyle, StyleProvider},
    widget_style::{CheckboxStyle, StyleArgs, TextEditStyle},
};

pub(super) const FIELD_RADIUS: u8 = 1;

/// Keep the caret, selection and glyphs together when the host allocates
/// more than a line of text. Multiline editors retain their top alignment.
pub(super) fn singleline(text: &mut dyn egui::TextBuffer) -> egui::TextEdit<'_> {
    egui::TextEdit::singleline(text).align(egui::Align2::LEFT_CENTER)
}

/// Single-line form label, left aligned and vertically centered in its slot.
pub(super) fn label(ui: &mut egui::Ui, rect: egui::Rect, text: &str) -> egui::Response {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    child.add(egui::Label::new(text).truncate())
}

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

// egui's menu_style clears every button stroke. Popup marks and the thumb
// need the form outline even when they inherit a frameless button style.
pub(super) fn outline(dark: bool) -> egui::Stroke {
    egui::Stroke::new(
        1.0,
        egui::Color32::from_gray(if dark { 0x66 } else { 0xaa }),
    )
}

/// Share the resting outline across both themes. Keep egui's focus and hover states.
pub(super) fn configure(ctx: &egui::Context) {
    ctx.add_widget_theme::<CheckboxStyle>(Controls);
    ctx.add_widget_theme::<TextEditStyle>(Controls);
    ctx.all_styles_mut(|style| {
        scrollbar::configure(style);
        style.visuals.widgets.inactive.bg_stroke = outline(style.visuals.dark_mode);
    });
}

/// Check the actual line box as well as the accessible field rectangle.
#[cfg(test)]
pub(super) fn assert_centered_line(output: &egui::FullOutput, field: egui::Rect, value: &str) {
    let line = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(t)
                if t.galley.text() == value && field.contains(t.pos + t.galley.size() * 0.5) =>
            {
                Some(egui::Rect::from_min_size(t.pos, t.galley.size()))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing {value:?} inside {field:?}"));
    assert!(
        (line.center().y - field.center().y).abs() <= 1.0,
        "{value:?} at {line:?} is off center inside {field:?}"
    );
}
