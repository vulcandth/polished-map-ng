//! Event markers, labels and pointer gestures. LGPL-3.0-only.
//!
//! Drag coordinates use logical points from the map origin after scroll and scale adjustments.
//! Round down to the cell index. With a 16-point cell, −16 is in cell −1 and −17 is in cell
//! −2.
use super::*;

pub(in crate::editor) fn drag_coordinate(position: f32, cell: f32, dimension: u8) -> i16 {
    let coordinate = (position / cell).floor() as i32;
    coordinate.clamp(-6, i32::from(Events::drag_max(dimension))) as i16
}

fn enlarged_cell(cell: f32) -> bool {
    cell > MapZoom::Normal.block_size() / 2.0
}

fn marker_colors(kind: EventKind) -> (Color32, Color32) {
    // The original PNG has a one-pixel border and a solid center. The border and center use
    // alpha 128.
    // Draw the shapes to avoid a copy of the bitmap.
    let (a, b) = kind.marker_rgb();
    (
        Color32::from_rgba_unmultiplied(a[0], a[1], a[2], 128),
        Color32::from_rgba_unmultiplied(b[0], b[1], b[2], 128),
    )
}

/// See `map-buttons.cpp::draw_selection_border` and `gameboy-screen.cpp::draw` in the classic
/// reference source.
pub(in crate::editor) fn draw_event_cursor(
    painter: &egui::Painter,
    origin: Pos2,
    cell: f32,
    state: &mut EventUi,
) {
    let Some(cursor) = state.cursor else {
        return;
    };
    if state.hovered_event.is_none() {
        let area = Rect::from_min_size(
            origin + Vec2::new(f32::from(cursor.event_x), f32::from(cursor.event_y)) * cell,
            Vec2::splat(cell),
        );
        map_buttons::selection(painter, area, enlarged_cell(cell));
    }
    if state.game_boy {
        let r = cursor.game_boy_screen(cell);
        let area = Rect::from_min_size(origin + Vec2::new(r.x, r.y), Vec2::new(r.width, r.height));
        state.screen = Some(area);
        // Draw the original 320 × 288 rectangle with RGBA(224, 255, 0, 64). The fill is the
        // same throughout.
        painter.rect_filled(area, 0.0, Color32::from_rgba_unmultiplied(224, 255, 0, 64));
        painter.rect_stroke(area, 0.0, (1.0, Color32::BLACK), egui::StrokeKind::Inside);
        painter.rect_stroke(
            area.shrink(1.0),
            0.0,
            (1.0, Color32::WHITE),
            egui::StrokeKind::Inside,
        );
    }
}

pub(in crate::editor) fn draw_warp_label(
    painter: &egui::Painter,
    area: Rect,
    label: polished_map_core::WarpIdLabel,
    zoom: bool,
) {
    if !zoom {
        // The egui tessellator can skip filled rectangles of 1 × 1 pixel. Explicit quads keep
        // each opaque pixel.
        let mut mesh = egui::Mesh::default();
        for digit in label.digits() {
            let origin = area.min + Vec2::new(f32::from(digit.x()), f32::from(digit.y()));
            mesh.add_colored_rect(
                Rect::from_min_size(origin, Vec2::new(5.0, 7.0)),
                Color32::WHITE,
            );
            for (y, row) in digit.rows().iter().enumerate() {
                for x in 0..5 {
                    if row & (1 << (4 - x)) != 0 {
                        mesh.add_colored_rect(
                            Rect::from_min_size(
                                origin + Vec2::new(x as f32, y as f32),
                                Vec2::splat(1.0),
                            ),
                            Color32::BLACK,
                        );
                    }
                }
            }
        }
        painter.add(egui::Shape::mesh(mesh));
    } else {
        let text = label.zoomed_text();
        // Upstream uses 11 unless the selected native face is Consolas (12).
        let font = egui::FontId::monospace(fonts::mono_size(painter.ctx(), 11.0));
        let pos = area.right_bottom() - Vec2::new(4.0, 2.0);
        for delta in [
            Vec2::new(-1.0, -1.0),
            Vec2::new(-1.0, 1.0),
            Vec2::new(1.0, -1.0),
            Vec2::new(1.0, 1.0),
        ] {
            painter.text(
                pos + delta,
                egui::Align2::RIGHT_BOTTOM,
                &text,
                font.clone(),
                Color32::WHITE,
            );
        }
        painter.text(pos, egui::Align2::RIGHT_BOTTOM, text, font, Color32::BLACK);
    }
}

pub(in crate::editor) fn canvas_events(
    ui: &mut egui::Ui,
    doc: &EventDocument,
    origin: Pos2,
    cell: f32,
    map: &documents::MapDocument,
    state: &mut EventUi,
    interact: bool,
) -> Option<EventAction> {
    if !state.mode && !state.show {
        return None;
    }
    let model = doc.script().events();
    let rect = |d: &EventDefinition| {
        Rect::from_min_size(
            origin + Vec2::new(f32::from(d.x) * cell, f32::from(d.y) * cell),
            Vec2::splat(cell),
        )
    };
    let pointer = ui
        .input(|i| i.pointer.hover_pos())
        .filter(|p| ui.clip_rect().contains(*p));
    let hovered =
        if interact && state.mode && ui.is_enabled() && ui.rect_contains_pointer(ui.clip_rect()) {
            pointer.and_then(|p| {
                model
                    .entries()
                    .iter()
                    .rposition(|e| rect(e.definition()).contains(p))
            })
        } else {
            None
        };
    let destination = hovered.and_then(|i| model.local_warp_target(i, &map.metadata().name));
    state.hovered_event = hovered;
    let mut action = None;
    // In event.cpp, FL_PUSH selects the marker before FL_DRAG moves it.
    // A single frame can contain a press and a drag past the marker. Use the press position to
    // identify the marker.
    if state.mode && interact && ui.is_enabled() {
        let pressed = ui.input(|i| {
            i.events.iter().find_map(|event| match event {
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers,
                } if !modifiers.shift => Some(*pos),
                _ => None,
            })
        });
        if let Some(pos) = pressed
            && ui.clip_rect().contains(pos)
            && ui.ctx().layer_id_at(pos) == Some(ui.layer_id())
        {
            state.drag = model
                .entries()
                .iter()
                .rposition(|event| rect(event.definition()).contains(pos));
        }
    }
    // Move only the marker during the drag. On release, apply one edit for the complete
    // movement.
    let preview = state.drag.and_then(|index| {
        if !state.mode || !interact || !ui.is_enabled() {
            return None;
        }
        ui.input(|i| {
            if i.modifiers.shift && i.pointer.primary_down() {
                return None;
            }
            let pos = i.pointer.interact_pos()?;
            Some((
                index,
                drag_coordinate(pos.x - origin.x, cell, map.map().width()),
                drag_coordinate(pos.y - origin.y, cell, map.map().height()),
            ))
        })
    });
    for (index, event) in model.entries().iter().enumerate() {
        let d = event.definition();
        let area = match preview {
            Some((moving, x, y)) if moving == index => Rect::from_min_size(
                origin + Vec2::new(f32::from(x), f32::from(y)) * cell,
                Vec2::splat(cell),
            ),
            _ => rect(d),
        };
        if !ui.is_rect_visible(area) {
            continue;
        }
        let (inside, border) = marker_colors(d.kind);
        let painter = ui.painter();
        painter.rect_filled(area.shrink(1.0), 0.0, inside);
        for edge in [
            Rect::from_min_size(area.min, Vec2::new(cell, 1.0)),
            Rect::from_min_size(
                Pos2::new(area.left(), area.bottom() - 1.0),
                Vec2::new(cell, 1.0),
            ),
            Rect::from_min_size(area.min + Vec2::new(0.0, 1.0), Vec2::new(1.0, cell - 2.0)),
            Rect::from_min_size(
                area.min + Vec2::new(cell - 1.0, 1.0),
                Vec2::new(1.0, cell - 2.0),
            ),
        ] {
            painter.rect_filled(edge, 0.0, border);
        }
        painter.text(
            area.center(),
            egui::Align2::CENTER_CENTER,
            d.kind.symbol(),
            fonts::sans_bold(painter.ctx(), (cell * 0.75).max(14.0)),
            Color32::WHITE,
        );
        if state.warp_ids
            && let Some(id) = event.warp_id()
            && let Some(label) = polished_map_core::WarpIdLabel::new(id, d.hex_coordinates)
        {
            draw_warp_label(painter, area, label, enlarged_cell(cell));
        }
        if hovered == Some(index) || destination == Some(index) {
            let accent = if destination == Some(index) {
                Color32::YELLOW
            } else {
                Color32::WHITE
            };
            for (inset, color) in map_buttons::selection_colors(enlarged_cell(cell), accent) {
                painter.rect_stroke(
                    area.shrink(inset as f32),
                    0.0,
                    (1.0, color),
                    egui::StrokeKind::Inside,
                );
            }
        }
        if state.mode && interact {
            let response = ui.interact(
                area,
                ui.scope_id().with(("map-event", index)),
                Sense::click_and_drag(),
            );
            response.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::Button,
                    ui.is_enabled(),
                    format!("Event {index}: {}", d.kind.macro_name()),
                )
            });
            if response.secondary_clicked() {
                action = Some(EventAction::Options(index));
            }
            // Use the modifiers from the release event. The user can release Shift before this
            // frame.
            let shift_click = ui.input(|i| i.events.iter().any(|event| matches!(event,
                egui::Event::PointerButton {button:egui::PointerButton::Primary,pressed:false,modifiers,..} if modifiers.shift)));
            if response.clicked() && shift_click {
                action = Some(EventAction::Warp(index));
            } else if response.double_clicked() {
                action = Some(EventAction::ViewScript(index));
            }
            response.on_hover_text(event.text());
        }
    }
    if !ui.input(|i| i.pointer.primary_down()) {
        state.drag = None;
        if action.is_none()
            && ui.input(|i| i.pointer.primary_released())
            && let Some((index, x, y)) = preview
            && let Some(event) = model.entries().get(index)
            && (x, y) != (event.definition().x, event.definition().y)
        {
            action = Some(EventAction::Move(index, x, y));
        }
    }
    action
}
