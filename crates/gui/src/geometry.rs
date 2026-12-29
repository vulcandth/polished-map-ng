//! Layout calculations from `Main_Window::update_layout` in `main-window.cpp` and `event.h`.

mod zoom;
pub(crate) use zoom::MapZoom;

/// Menu strip height in logical points.
pub const MENU_HEIGHT: f32 = 21.0;
/// Toolbar strip height in logical points.
pub const TOOLBAR_HEIGHT: f32 = 26.0;
// The status bar uses the toolbar height and inset.
/// Status strip height in logical points.
pub const STATUS_HEIGHT: f32 = TOOLBAR_HEIGHT;
/// Blank workspace border measured in map blocks.
pub const MAP_MARGIN: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq)]
/// Rectangle in logical points, relative to the main client origin.
pub struct Rect {
    /// Left edge in logical points.
    pub x: f32,
    /// Top edge in logical points.
    pub y: f32,
    /// Horizontal extent in logical points.
    pub width: f32,
    /// Vertical extent in logical points.
    pub height: f32,
}

#[derive(Debug)]
/// Workspace regions independent of the native window position.
pub struct Layout {
    /// Block-picker viewport, including its scrollbar allocation.
    pub sidebar: Rect,
    /// Map area after the sidebar, rulers and status bar take their space.
    pub canvas: Rect,
    /// Bottom status strip.
    pub status: Rect,
    /// Map block extent in logical points, independent of the picker size.
    pub block_size: f32,
    /// Ruler regions, if the view shows rulers.
    pub rulers: Option<RulerRects>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
/// Horizontal and vertical rulers with their common corner.
pub struct RulerRects {
    /// Ruler above the map viewport.
    pub horizontal: Rect,
    /// Ruler to the left of the map viewport.
    pub vertical: Rect,
    /// Intersection of the two rulers.
    pub corner: Rect,
}

impl Layout {
    /// Return the menu bar space to the workspace when AppKit supplies the menu.
    pub(crate) fn system_menu(mut self, native: bool) -> Self {
        if native {
            for rect in [&mut self.sidebar, &mut self.canvas] {
                rect.y -= MENU_HEIGHT;
                rect.height += MENU_HEIGHT;
            }
            if let Some(rulers) = &mut self.rulers {
                rulers.vertical.y -= MENU_HEIGHT;
                rulers.vertical.height += MENU_HEIGHT;
                rulers.horizontal.y -= MENU_HEIGHT;
                rulers.corner.y -= MENU_HEIGHT;
            }
        }
        self
    }

    /// Put the block picker on the right. Keep the canvas size.
    pub(crate) fn sidebar_on_right(mut self, right: bool) -> Self {
        if right {
            let width = self.sidebar.width;
            self.canvas.x -= width;
            self.sidebar.x = self.canvas.x + self.canvas.width;
            if let Some(rulers) = &mut self.rulers {
                rulers.horizontal.x -= width;
                rulers.vertical.x -= width;
                rulers.corner.x -= width;
            }
        }
        self
    }

    /// Calculate the layout from the client width, client height and scrollbar width in
    /// logical points.
    /// Use zero for negative dimensions in the remaining area.
    pub fn new(width: f32, height: f32, zoom: bool, rulers: bool, scrollbar: f32) -> Self {
        Self::for_zoom(width, height, zoom.into(), rulers, scrollbar)
    }

    pub(crate) fn for_zoom(
        width: f32,
        height: f32,
        zoom: MapZoom,
        rulers: bool,
        scrollbar: f32,
    ) -> Self {
        let block_size = zoom.block_size();
        let top = MENU_HEIGHT + TOOLBAR_HEIGHT;
        let body = (height - top - STATUS_HEIGHT).max(0.0);
        let sidebar_width = zoom.sidebar_width() + scrollbar;
        let ruler = if rulers { scrollbar } else { 0.0 };
        Self {
            sidebar: Rect {
                x: 0.0,
                y: top,
                width: sidebar_width,
                height: body,
            },
            canvas: Rect {
                x: sidebar_width + ruler,
                y: top + ruler,
                width: (width - sidebar_width - ruler).max(0.0),
                height: (body - ruler).max(0.0),
            },
            status: Rect {
                x: 0.0,
                y: height - STATUS_HEIGHT,
                width,
                height: STATUS_HEIGHT,
            },
            block_size,
            rulers: rulers.then_some(RulerRects {
                horizontal: Rect {
                    x: sidebar_width + ruler,
                    y: top,
                    width: (width - sidebar_width - ruler).max(0.0),
                    height: ruler,
                },
                vertical: Rect {
                    x: sidebar_width,
                    y: top + ruler,
                    width: ruler,
                    height: (body - ruler).max(0.0),
                },
                corner: Rect {
                    x: sidebar_width,
                    y: top,
                    width: ruler,
                    height: ruler,
                },
            }),
        }
    }

    /// Convert content coordinates, including the three-block border, to map coordinates.
    pub fn hit(&self, x: f32, y: f32, width: u8, height: u8) -> Option<(u16, u16)> {
        let x = (x / self.block_size - MAP_MARGIN).floor();
        let y = (y / self.block_size - MAP_MARGIN).floor();
        if x.is_finite()
            && y.is_finite()
            && x >= 0.0
            && y >= 0.0
            && x < f32::from(width)
            && y < f32::from(height)
        {
            Some((x as u16, y as u16))
        } else {
            None
        }
    }
}

/// Round a logical coordinate to the closest physical pixel boundary.
/// `pixels_per_point` must be a positive finite display scale.
pub fn snap_to_pixel(point: f32, pixels_per_point: f32) -> f32 {
    (point * pixels_per_point).round() / pixels_per_point
}

/// Scale the integer scroll position as in `Main_Window::update_zoom`.
/// Round down before the scale change and after division by two. Use zero for a negative or
/// nonfinite offset.
pub fn zoom_scroll(offset: f32, zoom: bool) -> f32 {
    let offset = if offset.is_finite() {
        offset.max(0.0).floor()
    } else {
        0.0
    };
    if zoom {
        offset * 2.0
    } else {
        (offset / 2.0).floor()
    }
}

/// Initial offset for Open and New from `Main_Window::open_map`.
/// Include the scrollbar allowance even before the layout determines visibility.
/// If the surplus exceeds the margin, use the full margin. Otherwise use half the nonnegative
/// surplus and round down.
pub fn open_scroll(content: f32, viewport: f32, block_size: f32, scrollbar: f32) -> f32 {
    let surplus = content.trunc() - viewport.trunc() + scrollbar.trunc();
    let margin = MAP_MARGIN * block_size;
    if surplus > margin {
        margin
    } else {
        (surplus.max(0.0) / 2.0).floor()
    }
}

/// Cursor position relative to the map origin. See `Map::block_under`, `Block::right_half`,
/// `Block::bottom_half` and `Main_Window::update_event_cursor`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventCursor {
    /// Map-block column containing the cursor.
    pub block_x: u8,
    /// Map-block row containing the cursor.
    pub block_y: u8,
    /// Event column. Two cells span one map block.
    pub event_x: u16,
    /// Event row. Two cells span one map block.
    pub event_y: u16,
}
impl EventCursor {
    /// Find the block and event cell at a pointer position in logical points.
    /// Optional event coordinates select the block. The pointer selects the half of that block
    /// on each axis.
    /// Returns `None` for a nonpositive or nonfinite scale, nonfinite pointer coordinates or a
    /// block outside the map.
    pub fn at(
        x: f32,
        y: f32,
        block_size: f32,
        width: u8,
        height: u8,
        event: Option<(i16, i16)>,
    ) -> Option<Self> {
        if !x.is_finite() || !y.is_finite() || !block_size.is_finite() || block_size <= 0.0 {
            return None;
        }
        let (bx, by) = event.map_or_else(
            || ((x / block_size).floor(), (y / block_size).floor()),
            |(x, y)| (f32::from(x.div_euclid(2)), f32::from(y.div_euclid(2))),
        );
        if bx < 0.0 || by < 0.0 || bx >= f32::from(width) || by >= f32::from(height) {
            return None;
        }
        let (block_x, block_y) = (bx as u8, by as u8);
        Some(Self {
            block_x,
            block_y,
            event_x: u16::from(block_x) * 2 + u16::from(x >= (bx + 0.5) * block_size),
            event_y: u16::from(block_y) * 2 + u16::from(y >= (by + 0.5) * block_size),
        })
    }

    /// Game Boy screen rectangle from `Main_Window::update_gameboy_screen` in logical points
    /// relative to the map.
    pub fn game_boy_screen(self, cell: f32) -> Rect {
        Rect {
            x: (f32::from(self.event_x) - 4.0) * cell,
            y: (f32::from(self.event_y) - 4.0) * cell,
            width: 10.0 * cell,
            height: 9.0 * cell,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zoom_scroll_matches_integer_source_vectors() {
        for (offset, enlarged, reduced) in [
            (0.0, 0.0, 0.0),
            (1.0, 2.0, 0.0),
            (31.0, 62.0, 15.0),
            (32.0, 64.0, 16.0),
            (37.5, 74.0, 18.0),
            (115.0, 230.0, 57.0),
            (-0.25, 0.0, 0.0),
            (f32::NAN, 0.0, 0.0),
        ] {
            assert_eq!(zoom_scroll(offset, true), enlarged);
            assert_eq!(zoom_scroll(offset, false), reduced);
        }
    }
    #[test]
    fn event_cursor_halves_margin_quirks_and_screen_geometry() {
        for size in MapZoom::ALL.map(MapZoom::block_size) {
            for (x, y, event, expected) in [
                (0.0, 0.0, None, Some((0, 0, 0, 0))),
                (0.5, 0.5, None, Some((0, 0, 1, 1))),
                (1.999, 0.999, None, Some((1, 0, 3, 1))),
                (2.0, 0.0, None, None),
                (-0.1, 0.0, None, None),
                (-0.1, 0.0, Some((-1, 0)), None),
                (0.0, 0.0, Some((0, -1)), None),
                (0.0, 0.0, Some((-6, -2)), None),
                (-1.0, 0.0, Some((-2, 0)), None),
                (0.0, 0.0, Some((4, 0)), None),
                (f32::NAN, 0.0, None, None),
            ] {
                let cursor = EventCursor::at(x * size, y * size, size, 2, 1, event);
                assert_eq!(
                    cursor.map(|c| (c.block_x, c.block_y, c.event_x, c.event_y)),
                    expected
                );
            }
        }
        let cursor = EventCursor::at(48.0, 16.0, 32.0, 2, 1, None).unwrap();
        for factor in 1..=4 {
            let scale = factor as f32;
            assert_eq!(
                cursor.game_boy_screen(16.0 * scale),
                Rect {
                    x: -16.0 * scale,
                    y: -48.0 * scale,
                    width: 160.0 * scale,
                    height: 144.0 * scale,
                }
            );
        }
    }
    #[test]
    fn independent_baseline_rectangles() {
        let l = Layout::new(800.0, 600.0, false, false, 16.0);
        assert_eq!(
            l.sidebar,
            Rect {
                x: 0.0,
                y: 47.0,
                width: 144.0,
                height: 527.0
            }
        );
        assert_eq!(
            l.canvas,
            Rect {
                x: 144.0,
                y: 47.0,
                width: 656.0,
                height: 527.0
            }
        );
        let l = Layout::new(800.0, 600.0, true, true, 16.0);
        assert_eq!(
            l.rulers,
            Some(RulerRects {
                horizontal: Rect {
                    x: 288.0,
                    y: 47.0,
                    width: 512.0,
                    height: 16.0
                },
                vertical: Rect {
                    x: 272.0,
                    y: 63.0,
                    width: 16.0,
                    height: 511.0
                },
                corner: Rect {
                    x: 272.0,
                    y: 47.0,
                    width: 16.0,
                    height: 16.0
                },
            })
        );
        assert_eq!(
            l.canvas,
            Rect {
                x: 288.0,
                y: 63.0,
                width: 512.0,
                height: 511.0
            }
        );
    }
    #[test]
    fn hits_respect_margins_and_exclusive_edges() {
        let l = Layout::new(800.0, 600.0, false, false, 16.0);
        assert_eq!(l.hit(96.0, 96.0, 2, 1), Some((0, 0)));
        assert_eq!(l.hit(159.9, 127.9, 2, 1), Some((1, 0)));
        assert_eq!(l.hit(160.0, 127.9, 2, 1), None);
        assert_eq!(l.hit(95.9, 96.0, 2, 1), None);
        assert_eq!(l.hit(f32::NAN, 96.0, 2, 1), None);
    }
    #[test]
    fn dpi_snapping_never_moves_more_than_half_a_physical_pixel() {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            for i in 0..100 {
                let p = i as f32 / 3.0;
                let snapped = snap_to_pixel(p, scale);
                assert!(((snapped - p) * scale).abs() <= 0.5001);
                assert!((snapped * scale - (snapped * scale).round()).abs() < 0.0001);
            }
        }
    }
}
