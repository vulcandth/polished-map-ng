//! Draw the bounds on the active map. Drag in event cells and commit one change on release.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Edge {
    Start,
    End,
}

#[derive(Clone, Copy)]
pub(in crate::editor::event_workflows) struct Drag {
    index: usize,
    start: Pos2,
    bounds: SwapBounds,
    edges: [Option<Edge>; 2],
}

impl Drag {
    fn cursor(self) -> egui::CursorIcon {
        use egui::CursorIcon::{Move, ResizeHorizontal, ResizeNeSw, ResizeNwSe, ResizeVertical};
        match self.edges {
            [None, None] => Move,
            [Some(_), None] => ResizeHorizontal,
            [None, Some(_)] => ResizeVertical,
            [Some(x), Some(y)] if x == y => ResizeNwSe,
            _ => ResizeNeSw,
        }
    }

    fn at(self, pos: Pos2, cell: f32, limits: [u16; 2]) -> SwapBounds {
        let mut values = self.bounds.values();
        let delta = (pos - self.start) / cell;
        for (i, pair) in values.as_chunks_mut::<2>().0.iter_mut().enumerate() {
            let shift = (delta[i].round() as i16).clamp(-255, 255);
            if shift == 0 {
                continue;
            }
            let lo = i16::from(pair[0]);
            let hi = i16::from(pair[1]);
            let extent = limits[i].min(255) as i16;
            // A resize during a drag can remove the visible part of the rectangle.
            if lo >= extent {
                return self.bounds;
            }
            match self.edges[i] {
                Some(Edge::Start) => pair[0] = (lo + shift).clamp(0, hi.min(extent) - 1) as u8,
                Some(Edge::End) => {
                    // An edge at 255 can be far outside the map. Start an inward drag at its visible position.
                    if hi <= extent || shift < 0 {
                        pair[1] = (hi.min(extent) + shift).clamp(lo + 1, extent) as u8;
                    }
                }
                None if self.edges == [None, None] => {
                    // Keep the size and at least one visible cell. Leave an open end at 255.
                    let pinned = hi == 255 && hi > extent;
                    let max = if pinned {
                        extent - 1 - lo
                    } else {
                        (extent - 1 - lo).min(255 - hi)
                    };
                    let by = shift.clamp(-lo, max);
                    pair[0] = (lo + by) as u8;
                    if !pinned {
                        pair[1] = (hi + by) as u8;
                    }
                }
                None => (),
            }
        }
        SwapBounds::new(values).unwrap_or(self.bounds)
    }
}

pub(in crate::editor::event_workflows) struct Overlay<'a> {
    areas: &'a [PaletteArea],
    origin: Pos2,
    cell: f32,
    limits: [u16; 2],
    editable: bool,
}

impl<'a> Overlay<'a> {
    pub(in crate::editor::event_workflows) fn new(
        loaded: &'a Loaded,
        origin: Pos2,
        cell: f32,
    ) -> Option<Self> {
        let swaps = loaded.palette_swaps()?;
        let map = loaded.document.map();
        Some(Self {
            areas: swaps.areas(loaded.events.as_ref()),
            origin,
            cell,
            limits: [map.width(), map.height()].map(|n| u16::from(n) * 2),
            editable: swaps.can_edit(loaded.events.as_ref()),
        })
    }

    fn rect(&self, bounds: SwapBounds) -> Rect {
        let [x0, x1, y0, y1] = bounds.values().map(u16::from);
        let point = |x, y| self.origin + Vec2::new(f32::from(x), f32::from(y)) * self.cell;
        Rect::from_min_max(
            point(x0, y0),
            point(x1.min(self.limits[0]), y1.min(self.limits[1])),
        )
    }

    // At overlaps, prefer a border to an interior. Use declaration order to resolve ties.
    fn hit(&self, pos: Pos2) -> Option<Drag> {
        let edge = |v: f32, start: f32, end: f32| {
            let tolerance = 5.0f32.min((end - start) * 0.3);
            if v - start <= tolerance {
                Some(Edge::Start)
            } else if end - v <= tolerance {
                Some(Edge::End)
            } else {
                None
            }
        };
        self.areas
            .iter()
            .enumerate()
            .filter_map(|(index, area)| {
                let bounds = area.bounds();
                let rect = self.rect(bounds);
                (rect.is_positive() && rect.contains(pos)).then(|| Drag {
                    index,
                    start: pos,
                    bounds,
                    edges: [
                        edge(pos.x, rect.left(), rect.right()),
                        edge(pos.y, rect.top(), rect.bottom()),
                    ],
                })
            })
            .max_by_key(|d| d.edges.iter().flatten().count())
    }

    pub(in crate::editor::event_workflows) fn show(
        &self,
        ui: &mut egui::Ui,
        state: &mut EventUi,
        pressed: Option<Pos2>,
        hover: Option<Pos2>,
        interact: bool,
    ) -> Option<EventAction> {
        let allowed =
            self.editable && state.mode && interact && ui.is_enabled() && state.drag.is_none();
        let cancel =
            ui.input(|i| !i.focused || i.modifiers.shift || i.key_pressed(egui::Key::Escape));
        let changed = state.swap_drag.is_some_and(|d| {
            self.areas
                .get(d.index)
                .is_none_or(|a| a.bounds() != d.bounds)
        });
        if !allowed || cancel || changed {
            state.swap_drag = None;
        } else if let Some(pos) = pressed {
            state.swap_drag = self.hit(pos);
        }
        let hovered = hover.and_then(|p| self.hit(p));
        let active = state.swap_drag.or(hovered);
        if allowed && let Some(drag) = active {
            ui.ctx().set_cursor_icon(drag.cursor());
        }
        let preview = state.swap_drag.and_then(|drag| {
            let pos = ui.input(|i| i.pointer.interact_pos())?;
            Some((drag.index, drag.at(pos, self.cell, self.limits)))
        });
        let mut action = None;
        for (index, area) in self.areas.iter().enumerate() {
            let bounds = preview
                .filter(|(i, _)| *i == index)
                .map_or(area.bounds(), |(_, bounds)| bounds);
            let rect = self.rect(bounds);
            if !rect.is_positive() || !ui.is_rect_visible(rect) {
                continue;
            }
            let selected = active.is_some_and(|drag| drag.index == index);
            draw(ui.painter(), rect, index, selected);
            if !state.mode || !interact || !ui.is_enabled() {
                continue;
            }
            let response = ui.interact(
                rect,
                ui.scope_id().with(("palette-swap", index)),
                if self.editable {
                    Sense::click_and_drag()
                } else {
                    Sense::hover()
                },
            );
            response.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::Button,
                    self.editable,
                    format!("Palette swap {} {}", index + 1, area.slot_name()),
                )
            });
            if !selected || state.drag.is_some() {
                continue;
            }
            let [left, right, top, bottom] = bounds.values();
            let help = if self.editable {
                "Drag to move. Drag a border to resize. Right-click to edit."
            } else {
                "Load the map event script to edit these bounds."
            };
            response.on_hover_text(format!(
                "{}. {}    X: {left}..{right}    Y: {top}..{bottom}\n{}\n{help}",
                index + 1,
                area.slot_name(),
                description(area)
            ));
            // Use the same hit order as a primary drag, also when another rectangle covers the border.
            if allowed && state.swap_drag.is_none() && ui.input(|i| i.pointer.secondary_clicked()) {
                action = Some(EventAction::SwapOptions(index));
            }
        }
        if !ui.input(|i| i.pointer.primary_down()) {
            state.swap_drag = None;
            if ui.input(|i| i.pointer.primary_released())
                && let Some((index, bounds)) = preview
                && self
                    .areas
                    .get(index)
                    .is_some_and(|area| area.bounds() != bounds)
            {
                action = Some(EventAction::SetBounds(index, bounds));
            }
        }
        action
    }
}

fn draw(painter: &egui::Painter, rect: Rect, index: usize, selected: bool) {
    const COLORS: [Color32; 8] = [
        Color32::CYAN,
        Color32::YELLOW,
        Color32::LIGHT_GREEN,
        Color32::LIGHT_RED,
        Color32::LIGHT_BLUE,
        Color32::GOLD,
        Color32::LIGHT_YELLOW,
        Color32::LIGHT_GRAY,
    ];
    let accent = if selected {
        Color32::WHITE
    } else if interface::high_contrast(painter.ctx()) {
        Color32::YELLOW
    } else {
        COLORS[index]
    };
    painter.rect_stroke(rect, 0.0, (3.0, Color32::BLACK), egui::StrokeKind::Inside);
    painter.rect_stroke(
        rect.shrink(1.0),
        0.0,
        (if selected { 2.0 } else { 1.0 }, accent),
        egui::StrokeKind::Inside,
    );
    let size = rect.width().min(rect.height()).min(16.0);
    if size >= 10.0 {
        let tag = Rect::from_min_size(rect.min, Vec2::splat(size));
        painter.rect_filled(tag, 0.0, Color32::BLACK);
        painter.text(
            tag.center(),
            egui::Align2::CENTER_CENTER,
            (index + 1).to_string(),
            egui::FontId::proportional(size - 2.0),
            accent,
        );
    }
}
