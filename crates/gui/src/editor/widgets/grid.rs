//! One Tab stop per editing grid. Cells retain their pointer and accessibility
//! actions. Arrow navigation moves a cursor without painting or changing tools.
use eframe::egui::{self, Key, Pos2, Rect, Sense, Ui, Vec2};

pub(in crate::editor) const TILE: f32 = 16.0;
pub(in crate::editor) const COLUMNS: usize = 16;
pub(in crate::editor) const SHEET_WIDTH: f32 = COLUMNS as f32 * TILE;
// Preserve all sixteen tile columns beside the shared scrollbar and both frame edges.
pub(in crate::editor) const VIEW_WIDTH: f32 = SHEET_WIDTH + super::scrollbar::WIDTH;
pub(in crate::editor) const FRAME_WIDTH: f32 = VIEW_WIDTH + 2.0;
pub(in crate::editor) const CELL_CLICK: Sense = Sense::CLICK;
pub(in crate::editor) const CELL_DRAG: Sense = Sense::CLICK.union(Sense::DRAG);

#[derive(Clone, Copy)]
pub(in crate::editor) struct Grid {
    origin: Pos2,
    columns: usize,
    count: usize,
    side: f32,
    bottom_up: bool,
}

impl Grid {
    pub fn new(origin: Pos2, columns: usize, count: usize, side: f32) -> Self {
        Self {
            origin,
            columns,
            count,
            side,
            bottom_up: false,
        }
    }

    pub fn sheet(origin: Pos2, count: usize, roof: bool) -> Self {
        Self {
            bottom_up: roof,
            ..Self::new(origin, if roof { 3 } else { COLUMNS }, count, TILE)
        }
    }

    fn rows(self) -> usize {
        self.count.div_ceil(self.columns)
    }

    pub fn cell(self, index: usize) -> Rect {
        let row = index / self.columns;
        let y = if self.bottom_up {
            self.rows() - 1 - row
        } else {
            row
        };
        Rect::from_min_size(
            self.origin + Vec2::new((index % self.columns) as f32, y as f32) * self.side,
            Vec2::splat(self.side),
        )
    }

    /// Half-open cell bounds give each shared edge a single owner.
    pub fn index_at(self, pos: Pos2) -> Option<usize> {
        let delta = (pos - self.origin) / self.side;
        if !delta.is_finite()
            || delta.x < 0.0
            || delta.y < 0.0
            || delta.x >= self.columns as f32
            || delta.y >= self.rows() as f32
        {
            return None;
        }
        let row = delta.y as usize;
        let y = if self.bottom_up {
            self.rows() - 1 - row
        } else {
            row
        };
        let index = y * self.columns + delta.x as usize;
        (index < self.count).then_some(index)
    }

    pub fn cells(self) -> Vec<(u16, Rect)> {
        (0..self.count).map(|i| (i as u16, self.cell(i))).collect()
    }

    fn step(self, mut at: usize, key: Key, enabled: impl Fn(usize) -> bool) -> usize {
        let initial = at;
        loop {
            let next = match key {
                Key::ArrowLeft if !at.is_multiple_of(self.columns) => at.checked_sub(1),
                Key::ArrowRight if !(at + 1).is_multiple_of(self.columns) => Some(at + 1),
                Key::ArrowUp | Key::ArrowDown if (key == Key::ArrowUp) != self.bottom_up => {
                    at.checked_sub(self.columns)
                }
                Key::ArrowUp | Key::ArrowDown => Some(at + self.columns),
                _ => None,
            };
            let Some(next) = next.filter(|n| *n < self.count) else {
                return initial;
            };
            if enabled(next) {
                return next;
            }
            at = next;
        }
    }

    /// Call before cell painting. Paint the cursor last, above opaque textures.
    pub fn keyboard(
        self,
        ui: &Ui,
        name: &'static str,
        initial: usize,
        enabled: impl Fn(usize) -> bool,
    ) -> Cursor {
        let id = ui.scope_id().with(name);
        let bounds = Rect::from_min_size(
            self.origin,
            Vec2::new(self.columns as f32, self.rows() as f32) * self.side,
        );
        let response = ui.interact(bounds, id, Sense::focusable_noninteractive());
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, ui.is_enabled(), name));
        let mut cursor = Cursor::default();
        if !response.has_focus() || !ui.is_enabled() {
            return cursor;
        }
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                id,
                egui::EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    ..Default::default()
                },
            )
        });
        let mut at = ui
            .data(|d| d.get_temp::<usize>(id))
            .filter(|&i| !response.gained_focus() && i < self.count && enabled(i))
            .unwrap_or(initial);
        if at >= self.count || !enabled(at) {
            return cursor;
        }
        let old = at;
        ui.input_mut(|i| {
            let mut take = |k| crate::editor::shortcuts::consume_exact(i, egui::Modifiers::NONE, k);
            for key in [
                Key::ArrowLeft,
                Key::ArrowRight,
                Key::ArrowUp,
                Key::ArrowDown,
            ] {
                if take(key) {
                    at = self.step(at, key, &enabled);
                }
            }
            if take(Key::Space) || take(Key::Enter) {
                cursor.activate = Some(at);
            }
        });
        if old != at || response.gained_focus() {
            ui.scroll_to_rect(self.cell(at), None);
        }
        ui.data_mut(|d| d.insert_temp(id, at));
        cursor.focus = Some(self.cell(at));
        cursor
    }
}

#[derive(Default)]
pub(in crate::editor) struct Cursor {
    pub activate: Option<usize>,
    focus: Option<Rect>,
}

impl Cursor {
    /// When raw pointer events already dispatched the stroke, keep keyboard
    /// navigation and accessibility clicks without repeating the release.
    pub fn activated(&self, index: usize, response: &egui::Response) -> bool {
        self.activate == Some(index)
            || (response.clicked() && !response.clicked_by(egui::PointerButton::Primary))
    }

    pub fn paint(self, ui: &Ui) {
        if let Some(cell) = self.focus {
            ui.painter().rect_stroke(
                cell,
                0.0,
                (2.0, ui.visuals().selection.stroke.color),
                egui::StrokeKind::Inside,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_and_pointer_hits_agree_at_shared_edges_and_partial_rows() {
        for grid in [
            Grid::new(Pos2::new(0.5, 1.5), 4, 14, 24.0),
            Grid::sheet(Pos2::ZERO, 9, true),
        ] {
            for i in 0..grid.count {
                let cell = grid.cell(i);
                assert_eq!(grid.index_at(cell.center()), Some(i));
                assert_eq!(grid.index_at(cell.min), Some(i));
            }
            assert_eq!(grid.index_at(grid.origin - Vec2::X), None);
            assert_eq!(
                grid.index_at(grid.origin + Vec2::X * grid.side * grid.columns as f32),
                None
            );
            assert_eq!(grid.index_at(Pos2::new(f32::NAN, 0.0)), None);
        }
        let partial = Grid::new(Pos2::ZERO, 4, 14, 16.0);
        assert_eq!(partial.index_at(Pos2::new(32.0, 48.0)), None);
    }

    #[test]
    fn navigation_respects_bank_gaps_row_edges_and_inverted_roofs() {
        let tiles = Grid::sheet(Pos2::ZERO, 256, false);
        assert_eq!(
            tiles.step(80, Key::ArrowDown, |i| !(96..128).contains(&i)),
            128
        );
        assert_eq!(tiles.step(15, Key::ArrowRight, |_| true), 15);
        let roof = Grid::sheet(Pos2::ZERO, 9, true);
        assert_eq!(roof.cell(0).top(), 32.0);
        assert_eq!(roof.step(0, Key::ArrowUp, |_| true), 3);
        assert_eq!(roof.step(0, Key::ArrowDown, |_| true), 0);
        assert_eq!(VIEW_WIDTH - SHEET_WIDTH, 16.0);
    }
}
