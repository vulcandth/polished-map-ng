//! Event markers, labels and pointer gestures. LGPL-3.0-only.
//!
//! Drag coordinates use logical points from the map origin after scroll and scale adjustments.
//! Round down to the cell index. With a 16-point cell, −16 is in cell −1 and −17 is in cell
//! −2.
use super::*;
use map_layers::EventLayer;

pub(in crate::editor) fn drag_coordinate(position: f32, cell: f32, dimension: u8) -> i16 {
    let coordinate = (position / cell).floor() as i32;
    coordinate.clamp(
        *Events::EDIT_COORDINATES.start(),
        i32::from(Events::drag_max(dimension)),
    ) as i16
}

/// Skip objects outside the editable range in the active map and in connected maps.
pub(in crate::editor) fn marker_cell(
    d: &EventDefinition,
    origin: egui::Pos2,
    cell: f32,
) -> Option<Rect> {
    d.has_editable_position().then(|| {
        Rect::from_min_size(
            origin + Vec2::new(f32::from(d.x), f32::from(d.y)) * cell,
            Vec2::splat(cell),
        )
    })
}

fn enlarged_cell(cell: f32) -> bool {
    cell > MapZoom::Normal.block_size() / 2.0
}

fn marker_colors(kind: EventKind, contrast: bool, layer: EventLayer) -> (Color32, Color32) {
    if layer == EventLayer::Connected {
        // Use an opaque center so the map colors do not change the gray marker.
        return if contrast {
            (Color32::from_gray(36), Color32::WHITE)
        } else {
            (Color32::from_gray(76), Color32::from_gray(208))
        };
    }
    if contrast {
        // Keep the event class color. A dark opaque center keeps the white letter legible on any map.
        let [r, g, b] = kind.marker_rgb().0;
        return (Color32::from_rgb(r / 3, g / 3, b / 3), Color32::WHITE);
    }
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
        let scale = (area.width() / 16.).min(1.);
        for digit in label.digits() {
            let origin = area.min + Vec2::new(f32::from(digit.x()), f32::from(digit.y())) * scale;
            mesh.add_colored_rect(
                Rect::from_min_size(origin, Vec2::new(5.0, 7.0) * scale),
                Color32::WHITE,
            );
            for (y, row) in digit.rows().iter().enumerate() {
                for x in 0..5 {
                    if row & (1 << (4 - x)) != 0 {
                        mesh.add_colored_rect(
                            Rect::from_min_size(
                                origin + Vec2::new(x as f32, y as f32) * scale,
                                Vec2::splat(scale),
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

impl EventUi {
    fn drag_preview(
        &self,
        ui: &egui::Ui,
        origin: Pos2,
        cell: f32,
        map: &polished_map_core::Map,
        interact: bool,
    ) -> Option<(usize, i16, i16)> {
        self.drag.and_then(|index| {
            if !self.mode || !interact || !ui.is_enabled() {
                return None;
            }
            ui.input(|i| {
                if i.modifiers.shift && i.pointer.primary_down() {
                    return None;
                }
                let pos = i.pointer.interact_pos()? - self.drag_offset;
                Some((
                    index,
                    drag_coordinate(pos.x - origin.x, cell, map.width()),
                    drag_coordinate(pos.y - origin.y, cell, map.height()),
                ))
            })
        })
    }

    /// Use the active event in a shared cell. A drag can uncover a connected event.
    pub(in crate::editor) fn occupied_margin(
        &self,
        ui: &egui::Ui,
        origin: Pos2,
        cell: f32,
        loaded: &Loaded,
        interact: bool,
    ) -> std::collections::HashSet<[i32; 2]> {
        let mut occupied = std::collections::HashSet::new();
        if !(self.show || self.mode) || loaded.layers.connections.is_empty() {
            return occupied;
        }
        let Some(doc) = &loaded.events else {
            return occupied;
        };
        let map = loaded.document.map();
        let preview = self.drag_preview(ui, origin, cell, map, interact);
        for (i, event) in doc.script().events().entries().iter().enumerate() {
            let d = event.definition();
            if !d.has_editable_position() {
                continue;
            }
            let (x, y) = match preview {
                Some((moving, x, y)) if moving == i => (x, y),
                _ => (d.x, d.y),
            };
            if !(0..2 * i16::from(map.width())).contains(&x)
                || !(0..2 * i16::from(map.height())).contains(&y)
            {
                occupied.insert([x.into(), y.into()]);
            }
        }
        occupied
    }
}

pub(in crate::editor) struct Marker {
    area: Rect,
    image: Option<map_layers::SpriteImage>,
    layer: EventLayer,
}
impl Marker {
    pub(in crate::editor) fn new(
        painter: &egui::Painter,
        sprites: &mut map_layers::Sprites,
        d: &EventDefinition,
        origin: Pos2,
        cell: f32,
        layer: EventLayer,
    ) -> Self {
        let area = marker_cell(d, origin, cell).unwrap_or(Rect::NOTHING);
        let image = if area.is_positive()
            && painter
                .clip_rect()
                .intersects(Rect::from_min_size(area.min, area.size() * 2.))
        {
            sprites.image(painter.ctx(), d, layer)
        } else {
            None
        };
        Self {
            area: image.map_or(area, |image| image.rect(area)),
            image,
            layer,
        }
    }
}

pub(in crate::editor) fn canvas_events(
    ui: &mut egui::Ui,
    loaded: &Loaded,
    (origin, cell): (Pos2, f32),
    layers: &mut map_layers::View,
    state: &mut EventUi,
    interact: bool,
) -> Option<EventAction> {
    let overlay = if layers.options.swap_bounds {
        swap_bounds::Overlay::new(loaded, origin, cell)
    } else {
        None
    };
    let model = loaded
        .events
        .as_ref()
        .filter(|_| state.mode || state.show)
        .map(|doc| doc.script().events());
    if model.is_none() && overlay.is_none() {
        state.cancel_drag();
        return None;
    }
    let entries = model.map_or(&[][..], Events::entries);
    let markers: Vec<_> = entries
        .iter()
        .map(|event| {
            Marker::new(
                ui.painter(),
                &mut layers.sprites,
                event.definition(),
                origin,
                cell,
                EventLayer::Active,
            )
        })
        .collect();
    let bounds = |i: usize| markers[i].area;
    let hit = |pos| (0..markers.len()).rev().find(|&i| bounds(i).contains(pos));
    let pointer = ui
        .input(|i| i.pointer.hover_pos())
        .filter(|p| ui.clip_rect().contains(*p));
    let interactive = interact && state.mode && ui.is_enabled();
    let hover = pointer.filter(|_| interactive && ui.rect_contains_pointer(ui.clip_rect()));
    let hovered = hover.and_then(hit);
    let map = &loaded.document;
    let destination = hovered.and_then(|i| model?.local_warp_target(i, &map.metadata().name));
    state.hovered_event = hovered;
    let mut pressed = None;
    // In event.cpp, FL_PUSH selects the marker before FL_DRAG moves it.
    // A single frame can contain a press and a drag past the marker. Use the press position to
    // identify the marker.
    if interactive {
        pressed = ui
            .input(|i| {
                i.events.iter().find_map(|event| match event {
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers,
                    } if !modifiers.shift => Some(*pos),
                    _ => None,
                })
            })
            .filter(|pos| pointer::on_layer(ui, *pos));
        if let Some(pos) = pressed {
            state.drag = hit(pos);
            // Keep the grabbed cell under the pointer when the sprite covers multiple cells.
            state.drag_offset = state.drag.map_or(Vec2::ZERO, |index| {
                let delta = (pos - bounds(index).min) / cell;
                Vec2::new(delta.x.floor(), delta.y.floor()) * cell
            });
        }
    }
    // Register the rectangles first so that event markers have pointer priority.
    let mut action = if let Some(overlay) = overlay {
        overlay.show(
            ui,
            state,
            pressed,
            hover.filter(|_| hovered.is_none()),
            interact,
        )
    } else {
        state.swap_drag = None;
        None
    };
    // Move only the marker during the drag. On release, apply one edit for the complete
    // movement.
    let preview = state.drag_preview(ui, origin, cell, map.map(), interact);
    for (index, event) in entries.iter().enumerate() {
        let area = match preview {
            Some((moving, x, y)) if moving == index => Rect::from_min_size(
                origin + Vec2::new(f32::from(x), f32::from(y)) * cell,
                bounds(index).size(),
            ),
            _ => bounds(index),
        };
        if !ui.is_rect_visible(area) {
            continue;
        }
        let painter = ui.painter();
        markers[index].paint(painter, area, event, state.warp_ids);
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
        if state.mode && interact && state.swap_drag.is_none() {
            let response = ui.interact(
                area,
                ui.scope_id().with(("map-event", index)),
                Sense::click_and_drag(),
            );
            response.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::Button,
                    ui.is_enabled(),
                    format!("Event {index}: {}", event.definition().kind.macro_name()),
                )
            });
            if response.secondary_clicked() {
                action = Some(EventAction::Options(index));
            }
            if pointer::shift_click(ui, &response) {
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
            && let Some(event) = entries.get(index)
            && (x, y) != (event.definition().x, event.definition().y)
        {
            action = Some(EventAction::Move(index, x, y));
        }
    }
    action
}

impl Marker {
    pub(in crate::editor) fn show(
        &self,
        painter: &egui::Painter,
        event: &polished_map_core::Event,
        warp_ids: bool,
    ) {
        if painter.clip_rect().intersects(self.area) {
            self.paint(painter, self.area, event, warp_ids);
        }
    }

    fn paint(
        &self,
        painter: &egui::Painter,
        area: Rect,
        event: &polished_map_core::Event,
        warp_ids: bool,
    ) {
        if let Some(image) = self.image {
            image.paint(painter, area);
            return;
        }
        let cell = area.width();
        let d = event.definition();
        let (inside, border) =
            marker_colors(d.kind, interface::high_contrast(painter.ctx()), self.layer);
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
            fonts::sans_bold(
                painter.ctx(),
                (cell * 0.75).max(14.0 * (cell / 16.).min(1.)),
            ),
            Color32::WHITE,
        );
        if warp_ids
            && let Some(id) = event.warp_id()
            && let Some(label) = polished_map_core::WarpIdLabel::new(id, d.hex_coordinates)
        {
            draw_warp_label(painter, area, label, enlarged_cell(cell));
        }
    }
}
