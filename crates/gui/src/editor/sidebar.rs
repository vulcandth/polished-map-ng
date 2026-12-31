//! Block sidebar display, selection and drag operations from `main-window.cpp` and
//! `map-buttons.cpp`.
//! LGPL-3.0-only. See `upstream.lock.toml` for the revisions.
use super::*;
use block_hotkeys::BlockInput;

impl Editor {
    pub(super) fn cancel_sidebar_gesture(&mut self) {
        self.sidebar_press = None;
        self.sidebar_drag_press = None;
        self.sidebar_drag = None;
    }

    pub(super) fn sidebar(
        &mut self,
        ui: &mut egui::Ui,
        block_size: f32,
        blocks: &map_buttons::BlockStyle,
        input: &mut [BlockInput],
    ) {
        if self.reset_sidebar_scroll || self.sidebar_reveal.is_some() {
            self.sidebar_pan.reset();
        }
        let pan = self.sidebar_pan.update(
            ui,
            Vec2::new(0.0, self.sidebar_scroll),
            Vec2::new(
                block_size * 4.0,
                block_size * self.textures.len().div_ceil(4) as f32,
            ),
            workspace_pan::Surface::Picker(block_size),
        );
        let duplicates = if self.duplicate_blocks {
            self.loaded
                .as_ref()
                .map(Loaded::duplicate_blocks)
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let mut used = [false; 256];
        if self.unused_blocks
            && let Some(loaded) = &self.loaded
        {
            for &id in loaded.document.map().blocks() {
                used[usize::from(id)] = true;
            }
        }
        let mut scroll = egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .scroll_source(egui::scroll_area::ScrollSource {
                drag: egui::scroll_area::DragScroll::Never,
                ..Default::default()
            })
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible);
        if let Some(offset) = pan.offset {
            scroll = scroll
                .scroll_offset(offset)
                .scroll_source(egui::scroll_area::ScrollSource {
                    mouse_wheel: true,
                    ..egui::scroll_area::ScrollSource::NONE
                });
        }
        if self.reset_sidebar_scroll {
            scroll = scroll.scroll_offset(Vec2::ZERO);
            self.reset_sidebar_scroll = false;
            self.sidebar_reveal = None;
        } else if let Some(id) = self.sidebar_reveal.take() {
            let offset = block_hotkeys::reveal_offset(
                id,
                block_size,
                ui.available_height(),
                self.sidebar_scroll,
            );
            scroll = scroll.scroll_offset(Vec2::new(0.0, offset));
            ui.spacing_mut().scroll.kinetic.rubber_band = false;
            ui.spacing_mut().scroll.kinetic.decay_time = 0.0;
        }
        let output = widgets::scrollbar::show(ui, scroll, "blocks", block_size, |ui, _| {
            let rows = self.textures.len().div_ceil(4);
            let (rect, _) = ui.allocate_exact_size(
                Vec2::new(block_size * 4.0, block_size * rows as f32),
                Sense::click_and_drag(),
            );
            let hit = |pos: Pos2| {
                let local = pos - rect.min;
                let col = (local.x / block_size).floor() as i32;
                let row = (local.y / block_size).floor() as i32;
                let id = row * 4 + col;
                (rect.contains(pos)
                    && ui.clip_rect().contains(pos)
                    && (0..4).contains(&col)
                    && row >= 0
                    && (id as usize) < self.textures.len())
                .then_some(id as u8)
            };
            // Metatile_Button sends the release to the original button. select_metatile_cb
            // checks that the pointer stays over it.
            // Keep the initial cell even with one egui region for the sidebar.
            let picking = pointer::enabled(ui) && !pan.handled;
            if picking {
                let pick = |pos| hit(pos).filter(|_| pointer::on_layer(ui, pos));
                for item in input {
                    let BlockInput::Pointer(event) = item else {
                        continue;
                    };
                    if self.drag_and_drop
                        && let Some(drop) = asset_drag::transfer(
                            ui,
                            event,
                            &mut self.sidebar_drag_press,
                            &mut self.sidebar_drag,
                            hit,
                        )
                        && drop.from != drop.to
                    {
                        self.sidebar_press = None;
                        *item = BlockInput::Transfer(drop);
                        continue;
                    }
                    match *event {
                        egui::Event::PointerButton {
                            pos,
                            button,
                            pressed: true,
                            ..
                        } if button != egui::PointerButton::Middle => {
                            self.sidebar_press = pick(pos).map(|id| (button, id));
                        }
                        egui::Event::PointerButton {
                            pos,
                            button,
                            pressed: false,
                            ..
                        } => {
                            if let Some((held, id)) = self.sidebar_press
                                && held == button
                            {
                                self.sidebar_press = None;
                                if pick(pos) == Some(id) {
                                    *item = BlockInput::Sidebar(id, button);
                                }
                            }
                        }
                        egui::Event::PointerGone | egui::Event::WindowFocused(false) => {
                            self.sidebar_press = None
                        }
                        _ => {}
                    }
                }
            }
            if !picking || !ui.input(|i| i.pointer.any_down()) {
                self.cancel_sidebar_gesture();
            } else if !self.drag_and_drop || !ui.input(|i| i.pointer.primary_down()) {
                self.sidebar_drag_press = None;
                self.sidebar_drag = None;
            }
            let Some(loaded) = &self.loaded else { return };
            for (id, &in_use) in used.iter().take(self.textures.len()).enumerate() {
                let cell = Rect::from_min_size(
                    rect.min
                        + Vec2::new((id % 4) as f32 * block_size, (id / 4) as f32 * block_size),
                    Vec2::splat(block_size),
                );
                if ui.is_rect_visible(cell) {
                    let outlined = id == usize::from(self.selected)
                        || ui.is_enabled()
                            && self.sidebar_drag.is_some_and(|from| {
                                id == usize::from(from) || ui.rect_contains_pointer(cell)
                            });
                    let unused = self.unused_blocks && !in_use;
                    blocks.paint(
                        ui,
                        cell,
                        id as u8,
                        &self.textures,
                        &loaded.graphics,
                        map_buttons::Highlight::Picker {
                            outlined,
                            marks: map_labels::BlockMarks {
                                unused,
                                duplicate: duplicates.get(id).copied().flatten(),
                            },
                        },
                    );
                    if let Some(digit) = self.block_hotkeys.digit(id as u8) {
                        block_hotkeys::draw(ui.painter(), cell, digit, id as u8, self);
                    }
                }
            }
        });
        self.sidebar_scroll = output.state.clamped_offset().y;
    }
}
