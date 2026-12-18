//! Shared block controls; pinned Block_Window::initialize clients are
//! master 466×304 and plusplus 477×432. LGPL-3.0-only.
use super::*;
use polished_map_core::{BlockBrush, BlockCommand, CollisionRow};
mod attributed;

pub(super) struct BlockForm {
    id: u8,
    tiles: [u8; 16],
    collision: Option<CollisionRow>,
    defaults: [default_value::DefaultValue<u8>; 4],
    selected: u16,
    occurrence: Option<attributed::Draft>,
    textures: Vec<egui::TextureHandle>,
    allow_256: bool,
    priority: [bool; 256],
    show_priority: bool,
    pub(super) windows_buttons: bool,
    #[cfg(test)]
    client_bounds: Rect,
}

impl Editor {
    pub(super) fn prepare_block(&mut self, ctx: &egui::Context) {
        let Some(loaded) = &self.loaded else {
            return;
        };
        if loaded.attributed_assets.is_some() {
            match attributed::prepare(loaded, self.selected, self.occurrence_brush_attributes, ctx)
            {
                Ok(form) => self.block_form = Some(form),
                Err(e) => self.error = Some(e),
            }
            return;
        }
        let Some(doc) = &loaded.blockset else {
            return;
        };
        let MapGraphics::Classic(graphics) = &loaded.graphics else {
            return;
        };
        let Ok(tiles) = doc.blockset().block(self.selected) else {
            return;
        };
        let textures = (0..=255)
            .map(|id| {
                graphics.render_tile(id).map(|rgb| {
                    ctx.load_texture(
                        format!("edit-tile-{id}"),
                        egui::ColorImage::from_rgb([8, 8], &rgb.pixels),
                        egui::TextureOptions::NEAREST,
                    )
                })
            })
            .collect::<Result<Vec<_>, _>>();
        match textures {
            Ok(textures) => {
                self.block_form = Some(BlockForm {
                    id: self.selected,
                    tiles: *tiles,
                    defaults: match doc
                        .blockset()
                        .collisions()
                        .map(|rows| &rows[usize::from(self.selected)])
                    {
                        Some(CollisionRow::Binary(values)) => *values,
                        _ => [0; 4],
                    }
                    .map(default_value::DefaultValue::new),
                    collision: doc
                        .blockset()
                        .collisions()
                        .map(|rows| rows[usize::from(self.selected)].clone()),
                    selected: 0,
                    occurrence: None,
                    textures,
                    allow_256: loaded.allow_256,
                    priority: std::array::from_fn(|id| graphics.tile_priority(id as u8)),
                    show_priority: self.priority_visible(),
                    windows_buttons: cfg!(target_os = "windows"),
                    #[cfg(test)]
                    client_bounds: Rect::NOTHING,
                })
            }
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    pub(super) fn block_dialog(&mut self, ctx: &egui::Context) {
        let references = if self.unused_tiles && self.block_form.is_some() {
            self.loaded.as_ref().and_then(Loaded::referenced_tiles)
        } else {
            None
        };
        let Some(mut form) = self.block_form.take() else {
            return;
        };
        let priority = priority::Textures::get(ctx);
        form.attribute_shortcuts(ctx);
        let decision = dialog_host::confirm(ctx, egui::Id::unique("edit-block"), |ui| {
            let brush = ui.input(|i| BlockBrush {
                shift: i.modifiers.shift,
                ctrl: i.modifiers.ctrl,
                alt: i.modifiers.alt,
            });
            let hint = brush.label();
            if hint.is_empty() {
                dialog_host::heading(ui, "Edit Block");
            } else {
                dialog_host::heading(ui, &format!("Edit Block - {hint}"));
            }
            let expanded = form.occurrence.is_some();
            let size = if expanded {
                Vec2::new(477.0, 432.0)
            } else {
                Vec2::new(466.0, 304.0)
            };
            let (area, _) = ui.allocate_exact_size(size, Sense::hover());
            #[cfg(test)]
            {
                form.client_bounds = area;
            }
            let rect =
                |x, y, w, h| Rect::from_min_size(area.min + Vec2::new(x, y), Vec2::new(w, h));
            let font = egui::TextStyle::Body.resolve(ui.style());
            let text = ui.visuals().text_color();
            let tile_bounds = ui.painter().text(
                area.min + Vec2::new(if expanded { 328.0 } else { 268.0 }, 10.0),
                egui::Align2::RIGHT_TOP,
                form.tile_label(),
                font.clone(),
                text,
            );
            if let Some((_, name)) = self.loaded.as_ref().and_then(Loaded::tileset_location) {
                let heading = format!("Tileset: {name}");
                let origin = area.min + Vec2::splat(10.0);
                let bounds = Rect::from_min_max(
                    origin,
                    Pos2::new(tile_bounds.left() - 4.0, tile_bounds.bottom()),
                );
                let painted = ui
                    .painter()
                    .with_clip_rect(bounds.intersect(ui.clip_rect()))
                    .text(origin, egui::Align2::LEFT_TOP, &heading, font.clone(), text);
                if painted.right() > bounds.right() {
                    ui.interact(
                        bounds,
                        ui.scope_id().with("tileset-heading"),
                        Sense::hover(),
                    )
                    .on_hover_text(heading);
                }
            }
            ui.painter().text(
                area.min + Vec2::new(if expanded { 337.0 } else { 278.0 }, 10.0),
                egui::Align2::LEFT_TOP,
                format!("Block: ${:02X}", form.id),
                font,
                text,
            );
            if expanded {
                form.occurrence_controls(ui, area, &priority, references.as_deref());
            } else {
                let grid =
                    grid::Grid::sheet(area.min + Vec2::new(11.0, 37.0), form.textures.len(), false);
                let cursor = grid.keyboard(ui, "Tile sheet", usize::from(form.selected), |_| true);
                if let Some(index) = cursor.activate {
                    form.selected = index as u16;
                }
                for (id, texture) in form.textures.iter().enumerate() {
                    let cell = grid.cell(id);
                    let response =
                        ui.interact(cell, ui.scope_id().with(("tile", id)), grid::CELL_CLICK);
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::Button,
                            true,
                            format!("Tile ${id:02X}"),
                        )
                    });
                    ui.painter().image(
                        texture.id(),
                        cell,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                    if form.show_priority && form.priority[id] {
                        priority.tile(
                            ui.painter(),
                            cell,
                            polished_map_core::PriorityPattern::Large,
                        );
                    }
                    if references.as_ref().is_some_and(|r| !r[id]) {
                        usage::flag(ui, cell);
                    }
                    if usize::from(form.selected) == id {
                        selection_border(ui, cell);
                    }
                    if response.clicked() {
                        form.selected = id as u16;
                    }
                }
                cursor.paint(ui);
            }
            let chips = grid::Grid::new(
                area.min + Vec2::new(if expanded { 338.0 } else { 279.0 }, 37.0),
                4,
                16,
                if expanded { 32.0 } else { 24.0 },
            );
            let cursor = chips.keyboard(ui, "Block layout", 0, |_| true);
            for i in 0..16 {
                let cell = chips.cell(i);
                let response = ui.interact(cell, ui.scope_id().with(("chip", i)), grid::CELL_DRAG);
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::Role::Button,
                        true,
                        format!("Block tile {}, {}", i % 4, i / 4),
                    )
                });
                if let Some(occurrence) = &form.occurrence {
                    occurrence.paint(ui, cell, form.tiles[i], occurrence.attributes[i]);
                } else {
                    ui.painter().image(
                        form.textures[usize::from(form.tiles[i])].id(),
                        cell,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }
                if form.show_priority
                    && form
                        .occurrence
                        .as_ref()
                        .map_or(form.priority[usize::from(form.tiles[i])], |p| {
                            p.attributes[i] & 0x80 != 0
                        })
                {
                    priority.tile(ui.painter(), cell, polished_map_core::PriorityPattern::Chip);
                }
                if response.contains_pointer() {
                    selection_border(ui, cell);
                    if let Some(occurrence) = &form.occurrence {
                        let t = polished_map_core::attributed::TileReference::from_bytes(
                            form.tiles[i],
                            occurrence.attributes[i],
                        );
                        ui.painter().text(
                            area.min + Vec2::new(467.0, 10.0),
                            egui::Align2::RIGHT_TOP,
                            format!("Tile: ${}:{:02X}", u8::from(t.bank1()), t.offset()),
                            egui::TextStyle::Body.resolve(ui.style()),
                            text,
                        );
                    }
                }
                // Chip::handle invokes the picker on FL_PUSH. Waiting for a
                // release would lose a held right click when egui starts a drag.
                if response.secondary_clicked()
                    || (response.contains_pointer()
                        && ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Secondary)))
                {
                    form.pick(i);
                }
                if cursor.activate == Some(i)
                    || response.clicked()
                    || (response.contains_pointer() && ui.input(|i| i.pointer.primary_down()))
                {
                    // Coordinates are generated from this fixed 4×4 grid.
                    if let Err(e) = form.paint(
                        brush,
                        Point {
                            x: (i % 4) as u16,
                            y: (i / 4) as u16,
                        },
                    ) {
                        self.error = Some(e.to_string());
                    }
                }
            }
            cursor.paint(ui);
            let labels = [
                "Collision top left",
                "Collision top right",
                "Collision bottom left",
                "Collision bottom right",
            ];
            match &mut form.collision {
                Some(CollisionRow::Binary(values)) => {
                    let font = egui::TextStyle::Body.resolve(ui.style());
                    let width = ["AA", "FF"]
                        .into_iter()
                        .map(|s| {
                            ui.painter()
                                .layout_no_wrap(s.into(), font.clone(), text)
                                .size()
                                .x
                        })
                        .fold(0.0, f32::max)
                        // utils.cpp::text_width(s, 2) adds two points per side.
                        + 4.0 + 22.0;
                    for (i, value) in values.iter_mut().enumerate() {
                        let x = if expanded { 313.0 } else { 300.0 }
                            + (i % 2) as f32 * (if expanded { 34.0 } else { 32.0 } + width);
                        let y = if expanded { 279.0 } else { 144.0 } + (i / 2) as f32 * 26.0;
                        quadrant_icon(ui, rect(x, y, width, 22.0), i, true);
                        let response = ui.put(
                            rect(x, y, width, 22.0),
                            numeric_input::IntegerInput::new(&mut *value, 0..=255).hex(),
                        );
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::SpinButton, true, labels[i])
                        });
                        form.defaults[i].restore(ui, &response, value);
                    }
                }
                values => {
                    let mut empty = std::array::from_fn::<_, 4, _>(|_| String::new());
                    let enabled = values.is_some();
                    let fields = if let Some(CollisionRow::Asm(values)) = values {
                        values
                    } else {
                        &mut empty
                    };
                    for (i, value) in fields.iter_mut().enumerate() {
                        let y = if expanded { 279.0 } else { 144.0 } + i as f32 * 26.0;
                        let x = if expanded { 313.0 } else { 300.0 };
                        let width = if expanded { 154.0 } else { 156.0 };
                        quadrant_icon(ui, rect(x, y, width, 22.0), i, enabled);
                        ui.put(
                            rect(x, y, width, 22.0),
                            widgets::singleline(value).interactive(enabled),
                        )
                        .widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::TextInput, enabled, labels[i])
                        });
                    }
                }
            }
            actions::confirm(ui, area, form.windows_buttons)
        });
        if let Some(occurrence) = &form.occurrence {
            self.occurrence_brush_attributes = occurrence.brush_attributes();
        }
        if decision == actions::Decision::Accept {
            if let Some(occurrence) = &form.occurrence {
                use polished_map_core::attributed::AttributeCommand;
                let mut commands = vec![AttributeCommand::Set {
                    block: form.id,
                    offsets: form.tiles,
                    attributes: occurrence.attributes,
                }];
                if let Some(collision) = &form.collision {
                    commands.push(AttributeCommand::SetCollisions {
                        block: form.id,
                        collision: collision.clone(),
                    });
                }
                if !self.apply_attribute_commands(ctx, &commands) {
                    self.block_form = Some(form);
                }
                return;
            }
            let mut commands = vec![BlockCommand::Set {
                block: form.id,
                tiles: form.tiles,
            }];
            if let Some(collision) = &form.collision {
                commands.push(BlockCommand::SetCollisions {
                    block: form.id,
                    collision: collision.clone(),
                });
            }
            if !self.apply_block_commands(ctx, &commands) {
                self.block_form = Some(form);
            }
        } else if decision == actions::Decision::Pending {
            self.block_form = Some(form);
        }
    }
}

/// Original draw_selection_border at unzoomed tile/chip scale.
pub(super) fn selection_border(ui: &egui::Ui, cell: Rect) {
    map_buttons::selection(ui.painter(), cell, false);
}

fn quadrant_icon(ui: &egui::Ui, field: Rect, quadrant: usize, enabled: bool) {
    use icons::Icon;
    // OS_Input/OS_Hex_Spinner use outside FL_ALIGN_LEFT. FLTK 1.4.5
    // Fl_Group::draw_outside_label right-aligns the image three points before
    // the field; fl_draw centers the 16-point image in its 22-point height.
    let bounds = Rect::from_min_size(
        Pos2::new(field.left() - 19.0, field.center().y - 8.0),
        Vec2::splat(16.0),
    );
    let icon = [
        Icon::CollisionTopLeft,
        Icon::CollisionTopRight,
        Icon::CollisionBottomLeft,
        Icon::CollisionBottomRight,
    ][quadrant];
    icons::paint(ui, bounds, icon, enabled && ui.is_enabled());
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::kittest::{NodeT, Queryable};

    #[test]
    fn grid_tab_navigation_and_enter_stay_inside_each_editor() {
        for (block, canvas) in [(false, "Tile pixels"), (true, "Block layout")] {
            for attributed in [false, true] {
                let (_dir, mut h) = if attributed {
                    crate::editor::attributed_assets::tests::fixture()
                } else {
                    crate::editor::tileset_editor_tests::fixture(true, false)
                };
                if block {
                    crate::editor::block_workflow_tests::open_block(&mut h, 0);
                } else {
                    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::T);
                    h.run();
                }
                h.get_by_label("Tile sheet").focus();
                h.run();
                assert!(h.get_by_label("Tile sheet").is_focused());
                // The attributed layouts can have scroll arrows and paint
                // attributes between the sheet and the drawing area.
                let mut steps = 0;
                while !h.get_by_label(canvas).is_focused() {
                    assert!(steps < 12, "{canvas}, attributed={attributed}");
                    h.key_press(egui::Key::Tab);
                    h.run();
                    steps += 1;
                }
                for _ in 0..steps {
                    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::Tab);
                    h.run();
                }
                assert!(h.get_by_label("Tile sheet").is_focused());
                h.key_press(egui::Key::ArrowRight);
                h.run();
                h.key_press(egui::Key::Enter);
                h.run();
                if block {
                    assert_eq!(h.state().block_form.as_ref().unwrap().selected, 1);
                } else {
                    assert_eq!(h.state().tileset_form.as_ref().unwrap().selected, 1);
                }
                assert!(!h.state().is_modified());
                h.key_press(egui::Key::Escape);
                h.run();
                assert!(h.state().tileset_form.is_none() && h.state().block_form.is_none());
            }
        }
    }

    #[test]
    fn collision_labels_follow_source_layout_and_availability() {
        let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
        crate::editor::block_workflow_tests::open_block(&mut h, 0);
        assert!(h.state().block_form.as_ref().unwrap().collision.is_none());
        // Snapshot button order is explicit, independent of the CI host.
        h.state_mut().block_form.as_mut().unwrap().windows_buttons = true;
        for collision in [
            None,
            Some(CollisionRow::Asm(std::array::from_fn(|_| "FLOOR".into()))),
            Some(CollisionRow::Binary([0x01, 0x23, 0x45, 0x67])),
        ] {
            let enabled = collision.is_some();
            let binary = matches!(collision, Some(CollisionRow::Binary(_)));
            h.state_mut().block_form.as_mut().unwrap().collision = collision;
            h.remove_cursor();
            h.run();
            let origin = h.get_by_label("Tile $00").rect().min - Vec2::new(11.0, 37.0);
            let first = h.get_by_label("Collision top left").rect();
            if enabled && !binary {
                widgets::assert_centered_line(h.output(), first, "FLOOR");
            }
            for (i, name) in [
                "Collision top left",
                "Collision top right",
                "Collision bottom left",
                "Collision bottom right",
            ]
            .into_iter()
            .enumerate()
            {
                let node = h.get_by_label(name);
                assert_eq!(node.accesskit_node().is_disabled(), !enabled, "{name}");
                let x = 300.0
                    + if binary {
                        (i % 2) as f32 * (32.0 + first.width())
                    } else {
                        0.0
                    };
                let y = 144.0 + if binary { i / 2 } else { i } as f32 * 26.0;
                assert_eq!(node.rect().min - origin, Vec2::new(x, y), "{name}");
                assert_eq!(node.rect().height(), 22.0, "{name}");
            }
            #[cfg(feature = "visual-tests")]
            {
                // Source XPM geometry: outer box at (1..=13, 1..=13),
                // central lines at x/y=7; pink fills one 5×5 quadrant.
                // Check the image in the actual dialog, independently of the
                // icon renderer or its decoded asset accessor.
                let image = h.render().unwrap();
                for i in 0..4 {
                    let x = 281.0
                        + if binary {
                            (i % 2) as f32 * (32.0 + first.width())
                        } else {
                            0.0
                        };
                    let y = 147.0 + if binary { i / 2 } else { i } as f32 * 26.0;
                    for py in 1..=13 {
                        for px in 1..=13 {
                            let rgb = if [1, 7, 13].contains(&px)
                                && [1, 7, 13].contains(&py)
                                && ((px != 7 && py != 7) || (px == 7 && py == 7))
                            {
                                Some([32_u32, 32, 72])
                            } else if [1, 7, 13].contains(&px) || [1, 7, 13].contains(&py) {
                                Some([0, 0, 24])
                            } else if (px > 7) as usize == i % 2 && (py > 7) as usize == i / 2 {
                                Some([249, 89, 89])
                            } else {
                                None
                            };
                            if let Some(rgb) = rgb {
                                let mut expected = rgb.map(|v| v as u8);
                                if !enabled {
                                    let gray = (31 * rgb[0] + 61 * rgb[1] + 8 * rgb[2]) / 100;
                                    expected = [((gray + 206) / 2) as u8; 3];
                                }
                                assert_eq!(
                                    &image
                                        .get_pixel(
                                            (origin.x + x) as u32 + px,
                                            (origin.y + y) as u32 + py
                                        )
                                        .0[..3],
                                    &expected,
                                    "quadrant {i}, pixel ({px}, {py}), enabled {enabled}, binary {binary}",
                                );
                            }
                        }
                    }
                }
                if !enabled {
                    h.snapshot("block-dialog-disabled-collisions");
                }
            }
        }
        h.get_by_label("Cancel").click();
        h.run();
        assert!(!h.state().is_modified());
        assert!(!h.state().loaded.as_ref().unwrap().document.map().can_undo());
    }
}
