//! Map zoom with a wheel or a precision touchpad. The pointer fixes the center of the zoom.
use super::*;
use egui::{MouseWheelSource, MouseWheelUnit, TouchPhase};

#[derive(Default)]
pub(in crate::editor) struct WheelZoom {
    remainder: f32,
    last: f64,
}

impl WheelZoom {
    /// Add fractional events until they make one step. Ignore touchpad momentum.
    fn target(&mut self, input: &mut egui::InputState, mut zoom: MapZoom) -> MapZoom {
        let now = input.time;
        input.events.retain(|event| {
            let egui::Event::MouseWheel {
                unit,
                delta,
                modifiers,
                source,
                phase,
            } = event
            else {
                return true;
            };
            if !(modifiers.command || modifiers.ctrl) || modifiers.shift || modifiers.alt {
                self.remainder = 0.;
                return true;
            }
            if *source == MouseWheelSource::Momentum || *phase == TouchPhase::Cancel {
                self.remainder = 0.;
                return false;
            }
            if delta.y == 0. || !delta.y.is_finite() {
                return true;
            }
            let steps = match unit {
                MouseWheelUnit::Line => delta.y,
                MouseWheelUnit::Point => delta.y / 48.,
                MouseWheelUnit::Page => delta.y.signum(),
            };
            if now - self.last > 0.35 || self.remainder * steps < 0. || *phase == TouchPhase::Start
            {
                self.remainder = 0.;
            }
            self.last = now;
            let total = self.remainder + steps;
            self.remainder = total.fract();
            for _ in 0..(total.abs() as usize).min(MapZoom::ALL.len() - 1) {
                let next = if total > 0. {
                    zoom.larger()
                } else {
                    zoom.smaller()
                };
                let Some(level) = next else { break };
                zoom = level;
            }
            false
        });
        zoom
    }
}

impl Editor {
    pub(in crate::editor) fn zoom_at_pointer(
        &mut self,
        ui: &egui::Ui,
        bounds: Rect,
        layout: &mut geometry::Layout,
    ) -> Option<Vec2> {
        if !ui.is_enabled()
            || self.loaded.is_none()
            || self.canvas_zoom != self.zoom
            || self.initial_canvas_scroll
            || self.reset_canvas_scroll
            || self.scale_changed
            || egui::Popup::is_any_open(ui.ctx())
            || self.interaction_blocked()
            || ui.input(|input| input.pointer.any_down() || !input.focused)
        {
            self.wheel_zoom = Default::default();
            return None;
        }
        let pos = ui.input(|i| i.pointer.hover_pos())?;
        let old = Self::workspace_rect(bounds, layout.canvas);
        let content = self.canvas_content(layout.block_size);
        let bar = ui.spacing().scroll.bar_width;
        let visible = viewport(content, old.size(), self.canvas_scroll, bar, false);
        if !ui.rect_contains_pointer(Rect::from_min_size(old.min, visible)) {
            self.wheel_zoom = Default::default();
            return None;
        }
        let next = ui.input_mut(|i| self.wheel_zoom.target(i, self.zoom));
        if next == self.zoom {
            return None;
        }
        let anchor = (self.canvas_scroll + (pos - old.min)) / layout.block_size;
        self.zoom = next;
        *layout = self.workspace_layout(bounds);
        // The sidebar can change width at the same time as the map cells.
        let new = Self::workspace_rect(bounds, layout.canvas);
        let top_left = anchor * layout.block_size - (pos - new.min);
        let limit = maximum(
            self.canvas_content(layout.block_size),
            new.size(),
            Vec2::ZERO,
            bar,
            false,
        );
        Some(top_left.round().clamp(Vec2::ZERO, limit))
    }
}
