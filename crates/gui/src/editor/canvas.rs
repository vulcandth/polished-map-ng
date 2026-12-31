//! Map display and paint input. See `main-window.cpp` and `map-buttons.cpp` at the revisions
//! in `upstream.lock.toml`. LGPL-3.0-only.
use super::*;
use block_hotkeys::BlockInput;
use pointer::{Input, PaintAction};

impl Editor {
    pub(super) fn canvas_content(&self, size: f32) -> Vec2 {
        self.loaded.as_ref().map_or(Vec2::ZERO, |loaded| {
            let map = loaded.document.map();
            (Vec2::new(f32::from(map.width()), f32::from(map.height()))
                + Vec2::splat(2.0 * geometry::MAP_MARGIN))
                * size
        })
    }

    pub(super) fn canvas(
        &mut self,
        ui: &mut egui::Ui,
        layout: &geometry::Layout,
        wheel_offset: Option<Vec2>,
        blocks: &map_buttons::BlockStyle,
        mut input: Vec<BlockInput>,
    ) {
        let transitioning = std::mem::take(&mut self.scale_changed)
            || self.reset_canvas_scroll
            || self.initial_canvas_scroll
            || self.canvas_zoom != self.zoom;
        if transitioning {
            self.canvas_pan.reset();
            self.stroke.clear();
            self.event_ui.drag = None;
        }
        let content = self.canvas_content(layout.block_size);
        let pan = self.canvas_pan.update(
            ui,
            self.canvas_scroll,
            content,
            workspace_pan::Surface::Map(layout.block_size),
        );
        if pan.handled {
            self.stroke.clear();
            self.event_ui.drag = None;
        }
        self.ruler_cursor = None;
        self.signed_marker = None;
        self.ruler_scroll = Vec2::ZERO;
        self.event_ui.cursor = None;
        self.event_ui.screen = None;
        self.event_ui.hovered_event = None;
        if self.event_ui.mode {
            self.stroke.clear();
        } else {
            self.event_ui.drag = None;
        }
        let Some(loaded) = &self.loaded else {
            self.canvas_zoom = self.zoom;
            self.canvas_scroll = Vec2::ZERO;
            return;
        };
        let map = loaded.document.map();
        let size = layout.block_size;
        let mut event_action = None;
        let mut destination = None;
        let settings = map_loading::LoadSettings {
            graphics: self.graphics_options(),
            bank_order: self.bank_order,
            auto_events: self.event_ui.auto_load,
        };
        self.layers
            .neighbors
            .prepare(ui.ctx(), loaded, settings, self.layers.options.connections);
        let palette_set = loaded
            .palette_view()
            .map_or_else(Default::default, |p| p.selected());
        self.layers.sprites.prepare(
            ui.ctx(),
            loaded.document.metadata().root.as_deref(),
            self.layers.options.sprites && (self.event_ui.mode || self.event_ui.show),
            palette_set,
        );
        let mut retained_scroll = pan.offset.unwrap_or(self.canvas_scroll);
        if transitioning {
            // egui uses the previous frame bounds for scroll physics. Apply a zoom or reset
            // immediately, even beyond those bounds.
            ui.spacing_mut().scroll.kinetic.rubber_band = false;
            ui.spacing_mut().scroll.kinetic.decay_time = 0.0;
        }
        if self.reset_canvas_scroll {
            retained_scroll = Vec2::ZERO;
            self.reset_canvas_scroll = false;
            self.initial_canvas_scroll = false;
        } else if self.initial_canvas_scroll {
            retained_scroll = Vec2::new(
                geometry::open_scroll(
                    content.x,
                    layout.canvas.width,
                    size,
                    ui.spacing().scroll.bar_width,
                ),
                geometry::open_scroll(
                    content.y,
                    layout.canvas.height,
                    size,
                    ui.spacing().scroll.bar_width,
                ),
            );
            self.initial_canvas_scroll = false;
        } else if let Some(offset) = wheel_offset {
            retained_scroll = offset;
        } else if self.canvas_zoom != self.zoom {
            retained_scroll = workspace_pan::zoom_offset(
                self.canvas_zoom,
                self.zoom,
                self.canvas_scroll,
                content,
                ui.max_rect().size(),
                ui.spacing().scroll.bar_width,
            );
        }
        let source = if pan.offset.is_some() {
            egui::scroll_area::ScrollSource {
                mouse_wheel: true,
                ..egui::scroll_area::ScrollSource::NONE
            }
        } else {
            egui::scroll_area::ScrollSource {
                drag: egui::scroll_area::DragScroll::Never,
                ..Default::default()
            }
        };
        let mut scroll = widgets::scrollbar::fixed(ui, content, retained_scroll)
            // Zoom/rulers can leave less than egui's default 64-point viewport.
            .min_scrolled_width(0.0)
            .min_scrolled_height(0.0)
            .scroll_source(source);
        if transitioning || pan.offset.is_some() {
            scroll = scroll.scroll_offset(retained_scroll);
        }
        let viewport_origin = ui.max_rect().min;
        let output = widgets::scrollbar::show(ui, scroll, "map", size, |ui, viewport| {
            // FLTK 1.4.5 Fl_Slider::scrollvalue includes the position plus the page size.
            // A lower zoom can leave space at the far edge. Keep the last fixed offset and
            // discard temporary overscroll.
            // Reduce the range as the user scrolls back.
            let extent = content.max(retained_scroll + viewport.size());
            let (rect, _) = ui.allocate_exact_size(extent, Sense::click_and_drag());
            self.ruler_scroll = viewport_origin - rect.min;
            let clip = ui.clip_rect();
            // Visit only rows and columns in the viewport, including the map margin.
            let origin = rect.min + Vec2::splat(geometry::MAP_MARGIN * size);
            destination = self.layers.neighbors.show(
                ui,
                map_layers::Scene {
                    map,
                    origin,
                    size,
                    options: self.layers.options,
                    set: palette_set,
                    sprites: &mut self.layers.sprites,
                    order: self.bank_order,
                    events: self.event_ui.mode || self.event_ui.show,
                    occupied: if self.layers.options.connections {
                        self.event_ui
                            .occupied_margin(ui, origin, size / 2., loaded, !pan.handled)
                    } else {
                        Default::default()
                    },
                    warp_ids: self.event_ui.warp_ids,
                    interact: !pan.handled && ui.is_enabled() && self.event_ui.drag.is_none(),
                },
            );
            let min_x = ((clip.left() - origin.x) / size).floor().max(0.0) as usize;
            let min_y = ((clip.top() - origin.y) / size).floor().max(0.0) as usize;
            let max_x = (((clip.right() - origin.x) / size).ceil().max(0.0) as usize)
                .min(usize::from(map.width()));
            let max_y = (((clip.bottom() - origin.y) / size).ceil().max(0.0) as usize)
                .min(usize::from(map.height()));
            let pointer = ui
                .input(|i| i.pointer.hover_pos())
                .filter(|p| ui.is_enabled() && clip.contains(*p) && ui.rect_contains_pointer(clip));
            self.layers.track_player(
                self.event_ui.mode && self.event_ui.game_boy,
                pointer.map(|p| p - origin),
                size,
                map,
            );
            let palette_preview = self.layers.preview(loaded);
            for y in min_y..max_y {
                for x in min_x..max_x {
                    let point = Point {
                        x: x as u16,
                        y: y as u16,
                    };
                    let id = if self.stroke.contains(&point) {
                        self.selected
                    } else {
                        map.blocks()[y * usize::from(map.width()) + x]
                    };
                    let cell = Rect::from_min_size(
                        origin + Vec2::new(x as f32 * size, y as f32 * size),
                        Vec2::splat(size),
                    );
                    let hovered = !self.event_ui.mode
                        && !pan.handled
                        && ui.is_enabled()
                        && ui.rect_contains_pointer(cell.intersect(clip));
                    blocks.paint(
                        ui,
                        cell,
                        id,
                        &self.textures,
                        &loaded.graphics,
                        map_buttons::Highlight::Map {
                            hovered,
                            preview: self.layers.texture(
                                ui.ctx(),
                                loaded,
                                palette_preview.as_ref(),
                                self.textures.get(usize::from(id)),
                                id,
                                [x, y],
                            ),
                        },
                    );
                }
            }
            if let Some(events) = &loaded.events {
                event_action = event_workflows::canvas_events(
                    ui,
                    events,
                    (origin, size / 2.0),
                    &loaded.document,
                    &mut self.layers.sprites,
                    &mut self.event_ui,
                    !pan.handled,
                );
            }
            if ui.is_enabled()
                && !pan.handled
                && ui.rect_contains_pointer(clip)
                && let Some(pos) = ui.input(|i| i.pointer.hover_pos())
            {
                let event = self.event_ui.hovered_event.and_then(|index| {
                    loaded
                        .events
                        .as_ref()?
                        .script()
                        .events()
                        .entries()
                        .get(index)
                        .map(|event| (event.definition().x, event.definition().y))
                });
                self.ruler_cursor = geometry::EventCursor::at(
                    pos.x - origin.x,
                    pos.y - origin.y,
                    size,
                    map.width(),
                    map.height(),
                    event,
                );
                if self.ruler_cursor.is_none() {
                    self.signed_marker = event;
                }
                if self.event_ui.mode {
                    self.event_ui.cursor = self.ruler_cursor;
                    event_workflows::draw_event_cursor(
                        ui.painter(),
                        origin,
                        size / 2.0,
                        &mut self.event_ui,
                    );
                }
            }
            if self.event_ui.mode || pan.handled || !pointer::enabled(ui) {
                self.stroke.clear();
                return;
            }
            let hit = |pos: Pos2| {
                let relative = pos - rect.min;
                let (x, y) = layout.hit(relative.x, relative.y, map.width(), map.height())?;
                Some(Point { x, y })
            };
            for item in &mut input {
                if let BlockInput::Pointer(event) = item
                    && let Some(gesture) = pointer::gesture(ui, event, hit)
                {
                    *item = BlockInput::Map(gesture);
                }
            }
        });
        self.canvas_zoom = self.zoom;
        self.canvas_scroll = output.state.clamped_offset();
        self.apply_block_input(ui.ctx(), input);
        if let Some(action) = event_action {
            self.event_action(action, ui.ctx());
        } else if let Some(target) = destination
            && !self.interaction_blocked()
        {
            self.request_document(ui.ctx(), file_workflows::DocumentAction::Warp(target));
        }
    }
    /// Look up each source block after any earlier edits in this same frame.
    fn apply_block_input(&mut self, ctx: &egui::Context, gestures: Vec<BlockInput>) {
        if self.interaction_blocked() || self.exit_approved {
            return;
        }
        for item in gestures {
            let event = match item {
                BlockInput::Pointer(_) => continue,
                BlockInput::Digit(digit, modifiers) => {
                    if let Some(action) = self.deferred_digit(digit, modifiers) {
                        self.request_document(ctx, action);
                        return;
                    }
                    ctx.request_repaint();
                    continue;
                }
                BlockInput::Sidebar(id, button) => {
                    self.selected = id;
                    ctx.request_repaint();
                    if button == egui::PointerButton::Secondary {
                        self.prepare_block(ctx);
                        return;
                    }
                    continue;
                }
                BlockInput::Transfer(asset_drag::Transfer { from, to, copy }) => {
                    let command = if copy {
                        polished_map_core::BlockCommand::Copy { from, to }
                    } else {
                        polished_map_core::BlockCommand::Swap { a: from, b: to }
                    };
                    if self.apply_block_commands(ctx, &[command]) {
                        self.selected = to;
                        ctx.request_repaint();
                    } else if self.interaction_blocked() {
                        return;
                    }
                    continue;
                }
                BlockInput::Map(event) => event,
            };
            let Some(loaded) = &self.loaded else { return };
            let map = loaded.document.map();
            match event {
                Input::Pick(point, modifiers) if self.stroke.is_empty() => {
                    if let Ok(id) = map.block(point)
                        && usize::from(id) < self.textures.len()
                    {
                        self.selected = id;
                        self.sidebar_reveal = Some(id);
                        ctx.request_repaint();
                        if modifiers.shift {
                            self.prepare_block(ctx);
                            return;
                        }
                    }
                }
                Input::Press(point, modifiers) => {
                    let Ok(old) = map.block(point) else { continue };
                    match PaintAction::new(ctx, modifiers) {
                        PaintAction::Paint => self.stroke.push(point),
                        PaintAction::Fill => self.apply(Command::Fill {
                            at: point,
                            block: self.selected,
                        }),
                        PaintAction::Replace => self.apply(Command::Replace {
                            from: old,
                            to: self.selected,
                        }),
                        PaintAction::Swap => self.apply(Command::Swap {
                            a: old,
                            b: self.selected,
                        }),
                    }
                }
                Input::Move(Some(point)) => {
                    if let Some(&last) = self.stroke.last() {
                        append_line(&mut self.stroke, last, point);
                    }
                }
                Input::Release if !self.stroke.is_empty() => {
                    let points = std::mem::take(&mut self.stroke);
                    self.apply(Command::Paint {
                        points,
                        block: self.selected,
                    });
                }
                Input::Cancel => self.stroke.clear(),
                _ => {}
            }
        }
    }
}

pub(super) fn append_line(points: &mut Vec<Point>, from: Point, to: Point) {
    let dx = i32::from(to.x) - i32::from(from.x);
    let dy = i32::from(to.y) - i32::from(from.y);
    let steps = dx.abs().max(dy.abs());
    for step in 1..=steps {
        let p = Point {
            x: (i32::from(from.x) + dx * step / steps) as u16,
            y: (i32::from(from.y) + dy * step / steps) as u16,
        };
        if !points.contains(&p) {
            points.push(p);
        }
    }
}
