//! Reusable editor controls; no project discovery, persistence or session mutation.
//! Keep interaction state in the control or owning form, not global editor settings.

use eframe::egui;

pub(super) mod actions;
pub(super) mod default_value;
pub(super) mod dropdown;
mod field_input;
pub(super) mod grid;
pub(super) mod nice_slider;
pub(super) mod numeric_input;
pub(super) mod palette;
pub(super) mod scrollbar;

pub(super) use field_input::select_on_tab;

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

/// Reserve a stable column as the tile under the pointer changes. Bank and
/// hex digits can have different advances in the installed proportional font.
pub(super) fn tile_label_width(ui: &egui::Ui, banked: bool) -> f32 {
    let font = egui::TextStyle::Body.resolve(ui.style());
    // Retain the classic Roof_Window three-digit reservation.
    if !banked {
        return ui
            .painter()
            .layout_no_wrap("Tile: $FFF".into(), font, ui.visuals().text_color())
            .size()
            .x;
    }
    let width = |s| super::fonts::width(ui, &font, s);
    let prefix = width("Tile: $0:").max(width("Tile: $1:"));
    let digit = ui.fonts_mut(|fonts| {
        "0123456789ABCDEF"
            .chars()
            .map(|c| fonts.glyph_width(&font, c))
            .fold(0., f32::max)
    });
    prefix + (2. * digit).ceil()
}

/// The asset name may be long. Keep the adjacent ID readable and make the
/// complete name available on hover when the heading is clipped.
pub(super) fn asset_name(ui: &mut egui::Ui, bounds: egui::Rect, name: String) {
    let drawn = ui.painter().with_clip_rect(bounds).text(
        bounds.min,
        egui::Align2::LEFT_TOP,
        &name,
        egui::TextStyle::Body.resolve(ui.style()),
        ui.visuals().text_color(),
    );
    if drawn.right() > bounds.right() {
        ui.interact(
            bounds,
            ui.scope_id().with("asset-name"),
            egui::Sense::hover(),
        )
        .on_hover_text(name);
    }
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
    ctx.add_plugin(field_input::TabEdits::default());
    ctx.add_widget_theme::<CheckboxStyle>(Controls);
    ctx.add_widget_theme::<TextEditStyle>(Controls);
    ctx.all_styles_mut(|style| {
        scrollbar::configure(style);
        style.visuals.widgets.inactive.bg_stroke = outline(style.visuals.dark_mode);
    });
}

/// Send a complete Tab keystroke in the same native frame as adjacent text.
#[cfg(test)]
pub(super) fn tab_events(modifiers: egui::Modifiers) -> [egui::Event; 2] {
    [true, false].map(|pressed| egui::Event::Key {
        key: egui::Key::Tab,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    })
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

#[test]
fn clipped_asset_names_keep_their_tooltip_inside_the_label_hit_area() {
    use egui_kittest::{Harness, kittest::Queryable};
    let bounds = egui::Rect::from_min_size(egui::pos2(10., 10.), egui::vec2(110., 22.));
    for name in [
        "Tileset: johto_traditional.johto_common",
        "Roof: extended_roof_name",
    ] {
        let mut h = Harness::builder().build_ui(|ui| asset_name(ui, bounds, name.into()));
        h.ctx.all_styles_mut(|s| s.interaction.tooltip_delay = 0.);
        h.run();
        assert!(h.output().shapes.iter().any(|shape| {
            matches!(&shape.shape, egui::Shape::Text(t)
                if t.galley.text() == name && t.visual_bounding_rect().right() > bounds.right()
                && shape.clip_rect == bounds)
        }));
        h.hover_at(bounds.center());
        h.run_steps(3);
        h.get_by_label(name);
        h.hover_at(bounds.right_center() + egui::vec2(6., 0.));
        h.run_steps(3);
        assert!(h.query_by_label(name).is_none());
    }
}
