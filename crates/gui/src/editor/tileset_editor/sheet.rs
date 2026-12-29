//! Tile selection and drag operations from `Deep_Tile_Button`.
//! See `Tileset_Window::initialize` and `Tileset_Window::refresh` for the vertical attributed
//! sheet. LGPL-3.0-only.
use super::*;

impl TilesetForm {
    fn sheet_cell(
        &mut self,
        ui: &mut egui::Ui,
        id: u16,
        cell: Rect,
        priority: &priority::Textures,
        panning: bool,
    ) {
        let enabled = self.enabled(id);
        let mut tile_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(cell)
                .id_salt(("tileset-tile", id)),
        );
        if !enabled {
            tile_ui.disable();
        }
        let response = tile_ui.interact(cell, tile_ui.scope_id(), grid::CELL_DRAG);
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::Role::Button,
                enabled,
                format!(
                    "{} tile {}",
                    if self.roof { "Roof" } else { "Tileset" },
                    self.draft.label(id, self.roof)
                ),
            )
        });
        if let Some(sheet) = &self.sheet {
            let rows = if self.draft.is_attributed() && !self.roof {
                32.0
            } else {
                16.0
            };
            let uv = Rect::from_min_size(
                Pos2::new(f32::from(id % 16) / 16.0, f32::from(id / 16) / rows),
                Vec2::new(1.0 / 16.0, 1.0 / rows),
            );
            ui.painter().image(sheet.id(), cell, uv, Color32::WHITE);
        }
        if self.show_priority && self.draft.attribute(id).is_some_and(|a| a & 0x80 != 0) {
            priority.tile(
                ui.painter(),
                cell,
                polished_map_core::PriorityPattern::Large,
            );
        }
        if enabled
            && self
                .referenced
                .as_ref()
                .is_some_and(|r| !r[usize::from(id)])
        {
            usage::flag(ui, cell);
        }
        if self.selected == id
            || self
                .drag
                .is_some_and(|from| from == id || enabled && response.contains_pointer())
        {
            super::super::block_editor::selection_border(ui, cell);
        }
        if !panning && response.clicked() {
            self.selected = id;
        }
    }

    fn sheet_transfers(
        &mut self,
        ui: &egui::Ui,
        cells: &[(u16, Rect)],
        enabled: bool,
    ) -> Vec<TileCommand> {
        let enabled_cells: Vec<_> = cells
            .iter()
            .copied()
            .filter(|(id, _)| self.enabled(*id))
            .collect();
        asset_drag::transfers(ui, enabled, &mut self.drag_press, &mut self.drag, |pos| {
            enabled_cells
                .iter()
                .find(|(_, rect)| {
                    rect.contains(pos) && pos.x < rect.right() && pos.y < rect.bottom()
                })
                .map(|(id, _)| *id)
        })
        .into_iter()
        .filter_map(|transfer| {
            self.selected = transfer.to;
            if transfer.from == transfer.to {
                return None;
            }
            Some(if transfer.copy {
                TileCommand::Copy {
                    from: transfer.from,
                    to: transfer.to,
                }
            } else {
                TileCommand::Swap {
                    a: transfer.from,
                    b: transfer.to,
                }
            })
        })
        .collect()
    }
    fn sheet_keyboard(&mut self, ui: &egui::Ui, grid: grid::Grid) -> grid::Cursor {
        let cursor = grid.keyboard(ui, "Tile sheet", usize::from(self.selected), |i| {
            self.enabled(i as u16)
        });
        if let Some(index) = cursor.activate {
            self.selected = index as u16;
        }
        cursor
    }

    pub(super) fn tile_sheet(
        &mut self,
        ui: &mut egui::Ui,
        origin: Pos2,
        viewport_height: f32,
        drag: bool,
        priority: &priority::Textures,
    ) -> Result<(), String> {
        let mut commands = Vec::new();
        if self.draft.is_attributed() && !self.roof {
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(Rect::from_min_size(
                    origin,
                    Vec2::new(grid::VIEW_WIDTH, viewport_height),
                )),
                |ui| {
                    let mut scroll = std::mem::take(&mut self.sheet_scroll);
                    scroll.show(
                        ui,
                        "raw-tileset-sheet",
                        self.draft.visible_count() as f32,
                        |ui, panning| {
                            if panning {
                                self.drag = None;
                            }
                            let count = self.draft.visible_count();
                            let (sheet, _) = ui.allocate_exact_size(
                                Vec2::new(grid::SHEET_WIDTH, count as f32),
                                Sense::hover(),
                            );
                            let grid = grid::Grid::sheet(sheet.min, count, false);
                            let cursor = self.sheet_keyboard(ui, grid);
                            let cells = grid.cells();
                            commands.extend(self.sheet_transfers(ui, &cells, drag && !panning));
                            for (id, cell) in cells {
                                if ui.is_rect_visible(cell) {
                                    self.sheet_cell(ui, id, cell, priority, panning);
                                }
                            }
                            cursor.paint(ui);
                        },
                    );
                    self.sheet_scroll = scroll;
                },
            );
        } else {
            let grid = grid::Grid::sheet(origin, self.draft.count(), self.roof);
            let cursor = self.sheet_keyboard(ui, grid);
            let cells = grid.cells();
            commands.extend(self.sheet_transfers(ui, &cells, drag));
            for (id, cell) in cells {
                self.sheet_cell(ui, id, cell, priority, false);
            }
            cursor.paint(ui);
        }
        for command in commands {
            self.apply(command)?;
        }
        Ok(())
    }
}
