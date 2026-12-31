//! ID labels from `map-buttons.cpp` and `utils.cpp` in the classic reference source.
//! LGPL-3.0-only.
//! See `status_bar.rs` for status fields. The display base has no effect on the script file
//! format.
use super::*;

fn id_text(id: u8, hex: bool) -> String {
    if hex {
        format!("{id:02X}")
    } else {
        id.to_string()
    }
}

/// The ID and hotkey share the top row. Three decimal digits move the hotkey to the bottom right.
#[derive(Default)]
pub(super) struct BlockMarks {
    pub unused: bool,
    pub duplicate: Option<u8>,
}

impl BlockMarks {
    pub(super) fn draw(&self, ui: &egui::Ui, area: Rect, id: Option<u8>, hex: bool, hovered: bool) {
        let enlarged = area.width() > MapZoom::Normal.block_size();
        // A 32-point block needs room for three digits and a hotkey on the same row.
        let compact = 0.7;
        if self.unused {
            usage::unused(ui, area, id.is_some() && !enlarged);
        }
        if let Some(first) = self.duplicate {
            number(
                ui.painter(),
                if enlarged { 1. } else { compact },
                area.left_bottom() + Vec2::new(3., -3.),
                egui::Align2::LEFT_BOTTOM,
                &id_text(first, hex),
                Color32::BLACK,
                usage::DUPLICATE,
            );
        }
        let Some(id) = id else { return };
        let (scale, inset) = if self.unused {
            if enlarged {
                (1., Vec2::new(16., 2.))
            } else {
                (compact, Vec2::new(9., 3.))
            }
        } else {
            let z = if enlarged { 2. } else { 1. };
            let scale = (area.width() / 32.).min(1.);
            (scale, Vec2::new(z + 2., z) * scale)
        };
        number(
            ui.painter(),
            scale,
            area.min + inset,
            egui::Align2::LEFT_TOP,
            &id_text(id, hex),
            Color32::BLACK,
            if hovered {
                Color32::YELLOW
            } else {
                Color32::WHITE
            },
        );
    }
}

/// Map IDs and hotkey digits use the same four diagonal outline passes.
pub(super) fn outlined_number(
    painter: &egui::Painter,
    position: Pos2,
    anchor: egui::Align2,
    text: &str,
    outline: Color32,
    color: Color32,
) {
    number(painter, 1., position, anchor, text, outline, color)
}

fn number(
    painter: &egui::Painter,
    scale: f32,
    position: Pos2,
    anchor: egui::Align2,
    text: &str,
    outline: Color32,
    color: Color32,
) {
    let font = fonts::mono_bold(painter.ctx(), 14.0 * scale);
    for delta in [
        Vec2::new(-1.0, -1.0),
        Vec2::new(-1.0, 1.0),
        Vec2::new(1.0, -1.0),
        Vec2::new(1.0, 1.0),
    ] {
        painter.text(
            position + delta * scale,
            anchor,
            text,
            font.clone(),
            outline,
        );
    }
    painter.text(position, anchor, text, font, color);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::event_workflows::{EventAction, EventChange};
    use egui_kittest::kittest::Queryable;

    #[test]
    fn display_controls_update_live_without_editing_map_or_event_bases() {
        let (dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
        let path = dir.path().join("Map.asm");
        let source = "\twarp_event $0, $0, OTHER_MAP, 1\n\twarp_event 2, 0, OTHER_MAP, 1\n";
        std::fs::write(&path, source).unwrap();
        h.state_mut()
            .request_event_change(EventChange::Load(path.clone()));
        h.state_mut().rulers = true;
        h.run();
        assert!(!h.state().ids && !h.state().hex);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::I);
        h.run();
        assert!(h.state().ids);
        h.hover_at(Pos2::new(280.0, 183.0));
        h.run();
        h.get_by_label("ID: 0");
        h.get_by_label("X/Y (0, 0)");
        #[cfg(feature = "visual-tests")]
        h.snapshot("display-decimal-blocks");
        h.key_press_modifiers(
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            egui::Key::Num4,
        );
        h.run();
        assert!(h.state().hex);
        h.get_by_label("ID: $00");
        h.get_by_label("X/Y ($0, $0)");
        #[cfg(feature = "visual-tests")]
        h.snapshot("display-hex-blocks");
        h.key_press(egui::Key::Tab);
        h.run();
        h.get_by_label("ID: $00");
        h.get_by_label("X/Y ($0, $0)");
        h.get_by_label("Event: X/Y ($1, $1)");
        h.state_mut().zoom = true.into();
        h.hover_at(Pos2::new(528.0, 303.0));
        h.run();
        #[cfg(feature = "visual-tests")]
        h.snapshot("display-hex-events-zoomed");
        let ctx = h.ctx.clone();
        for index in 0..2 {
            h.state_mut()
                .event_action(EventAction::Options(index), &ctx);
            h.run();
            h.get_by_label(if index == 0 {
                "warp_event $1:"
            } else {
                "warp_event #2:"
            });
            h.get_by_label("Event X").click();
            h.run();
            h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::I);
            h.key_press_modifiers(
                egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                egui::Key::Num4,
            );
            h.run();
            assert!(h.state().ids && h.state().hex);
            h.get_by_label("Cancel").click();
            h.run();
        }
        h.get_by_label("IDs").click();
        h.run();
        assert!(!h.state().ids && h.state().hex);
        h.get_by_label("Hex").click();
        h.run();
        assert!(!h.state().hex);
        h.get_by_label("View").click();
        h.run();
        h.get_by_label("Block IDs").click();
        h.run();
        h.get_by_label("View").click();
        h.run();
        h.get_by_label("Hexadecimal").click();
        h.run();
        assert!(h.state().ids && h.state().hex);
        assert!(!h.state().is_modified());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), source);
        let loaded = h.state().loaded.as_ref().unwrap();
        assert_eq!(loaded.document.map().blocks(), [0, 1]);
        let events = loaded.events.as_ref().unwrap().script().events().entries();
        assert!(events[0].definition().hex_coordinates);
        assert!(!events[1].definition().hex_coordinates);
        assert_eq!(loaded.events.as_ref().unwrap().script().render(), source);
    }

    #[test]
    #[cfg(feature = "visual-tests")]
    fn id_label_atlas_covers_bases_sizes_and_hover_colors() {
        let mut h = egui_kittest::Harness::builder()
            .with_size(Vec2::new(800.0, 380.0))
            .with_theme(egui::Theme::Light)
            .build_ui(|ui| {
                ui.painter().rect_filled(
                    Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 380.0)),
                    0.0,
                    Color32::WHITE,
                );
                for (group, (hex, zoom, title)) in [
                    (false, false, "Decimal · normal"),
                    (true, false, "Hex · normal"),
                    (false, true, "Decimal · zoomed"),
                    (true, true, "Hex · zoomed"),
                ]
                .into_iter()
                .enumerate()
                {
                    let origin = Pos2::new(
                        10.0 + (group % 2) as f32 * 400.0,
                        10.0 + (group / 2) as f32 * 190.0,
                    );
                    ui.painter().text(
                        origin,
                        egui::Align2::LEFT_TOP,
                        title,
                        egui::FontId::proportional(14.0),
                        Color32::BLACK,
                    );
                    for (index, id) in [0, 9, 10, 99, 100, 175, 255].into_iter().enumerate() {
                        let pos = origin
                            + Vec2::new(
                                (index % 4) as f32 * 80.0,
                                26.0 + (index / 4) as f32 * 72.0,
                            );
                        let area =
                            Rect::from_min_size(pos, Vec2::splat(if zoom { 64.0 } else { 32.0 }));
                        ui.painter().rect_filled(area, 0.0, Color32::from_gray(110));
                        BlockMarks::default().draw(ui, area, Some(id), hex, index % 2 != 0);
                    }
                }
            });
        h.run();
        h.snapshot("block-id-atlas");
    }

    #[test]
    fn display_formats_match_source_without_changing_values() {
        for (id, decimal, hex) in [
            (0, "0", "00"),
            (9, "9", "09"),
            (10, "10", "0A"),
            (100, "100", "64"),
            (255, "255", "FF"),
        ] {
            assert_eq!(id_text(id, false), decimal);
            assert_eq!(id_text(id, true), hex);
        }
    }
}
