//! Shared presentation of the palette values used in tiles, blocks and colors.
use super::{dropdown, egui};

/// The first eight palettes permit edits. Classic tiles can also show monochrome or undefined
/// values.
/// The list excludes these two values.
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
    dropdown::combo(ui, id, NAMES[usize::from(*selected)], width, None, |ui| {
        for (index, name) in NAMES[..8].iter().enumerate() {
            dropdown::value(ui, selected, index as u8, *name);
        }
    })
}

/// Shared size and border for the palette preview and numbered paint colors.
pub(in crate::editor) const SWATCH_SIZE: f32 = 22.0;

pub(in crate::editor) fn swatch(
    ui: &mut egui::Ui,
    origin: egui::Pos2,
    rgb: [u8; 3],
    label: &str,
) -> egui::Response {
    let cell = egui::Rect::from_min_size(origin, egui::Vec2::splat(SWATCH_SIZE));
    let response = ui.put(cell, egui::Button::new("").frame(false));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    paint_swatch(ui, cell, rgb);
    if response.has_focus() || response.hovered() {
        ui.painter().rect_stroke(
            cell.expand(1.),
            1.,
            ui.visuals().selection.stroke,
            egui::StrokeKind::Outside,
        );
    }
    response
}

pub(in crate::editor) fn paint_swatch(ui: &egui::Ui, cell: egui::Rect, rgb: [u8; 3]) {
    use egui::Color32;
    // Keep a contrasting edge even for pure white or black samples.
    for (inset, color) in [
        (0.0, Color32::BLACK),
        (1.0, Color32::WHITE),
        (2.0, Color32::from_rgb(rgb[0], rgb[1], rgb[2])),
    ] {
        ui.painter().rect_filled(cell.shrink(inset), 0.0, color);
    }
}
