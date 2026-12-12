//! Shared presentation of the palette values used in tiles, blocks and colors.
use super::{dropdown, egui};

/// The first eight palettes are editable. Classic tiles can also display
/// monochrome or undefined values, which are never choices in the dropdown.
pub(in crate::editor) const NAMES: [&str; 10] = [
    "GRAY",
    "RED",
    "GREEN",
    "WATER",
    "YELLOW",
    "BROWN",
    "ROOF",
    "TEXT",
    "MONOCHROME",
    "UNDEFINED",
];
pub(in crate::editor) const HUES: [u8; 4] = [0, 2, 1, 3];

pub(in crate::editor) fn selector(
    ui: &mut egui::Ui,
    id: &'static str,
    selected: &mut u8,
    width: f32,
) -> egui::Response {
    dropdown::combo(id)
        .selected_text(NAMES[usize::from(*selected)])
        .width(width)
        .show_ui(ui, |ui| {
            for (index, name) in NAMES[..8].iter().enumerate() {
                dropdown::value(ui, selected, index as u8, *name);
            }
        })
        .response
}

/// Shared size and border for the palette preview and numbered paint colors.
pub(in crate::editor) const SWATCH_SIZE: f32 = 22.0;

pub(in crate::editor) fn swatch(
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
