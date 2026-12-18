//! Pinned master/plusplus map-buttons.cpp::Pixel_Button::handle and
//! Tileset_Window/Roof_Window::change_pixel_cb. Process delivered pointer events
//! in order, including a complete gesture in one frame; do not invent pixels
//! between native motion events. LGPL-3.0-only.
use super::*;
use crate::editor::pointer::{self, PaintAction};

impl TilesetForm {
    pub(super) fn paint_pixel(&mut self, index: usize, action: PaintAction) -> Result<(), String> {
        let from = self.draft.pixels(self.selected)[index];
        let at = Point {
            x: (index % 8) as u16,
            y: (index / 8) as u16,
        };
        self.apply(match action {
            PaintAction::Fill => TileCommand::Fill {
                tile: self.selected,
                at,
                hue: self.hue,
            },
            PaintAction::Replace => TileCommand::Replace {
                tile: self.selected,
                from,
                to: self.hue,
            },
            PaintAction::Swap => TileCommand::SwapHues {
                tile: self.selected,
                a: from,
                b: self.hue,
            },
            PaintAction::Paint => TileCommand::Paint {
                tile: self.selected,
                points: vec![at],
                hue: self.hue,
            },
        })
    }

    pub(super) fn pixel_input(&mut self, ui: &egui::Ui, grid: grid::Grid) -> Result<(), String> {
        if self.pending_image.is_some() {
            self.pixel_stroke = Default::default();
            return Ok(());
        }
        for action in self.pixel_stroke.actions(ui, grid, |m| {
            PaintAction::new(ui.ctx(), m) == PaintAction::Paint
        }) {
            match action {
                pointer::CellAction::Paint(index, modifiers) => {
                    self.paint_pixel(index, PaintAction::new(ui.ctx(), modifiers))?
                }
                pointer::CellAction::Pick(index) => {
                    self.hue = self.draft.pixels(self.selected)[index]
                }
            }
        }
        Ok(())
    }
}
