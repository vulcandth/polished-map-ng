//! Shared block controls; pinned Block_Window::initialize clients are
//! master 466×304 and plusplus 477×432. LGPL-3.0-only.
use super::*;
use block_workflows::BlockSnapshot;
use polished_map_core::{BlockBrush, CollisionRow};
mod atlas;
use atlas::TileAtlas;
mod attributed;

pub(super) struct BlockForm {
    id: u8,
    tiles: [u8; 16],
    collision: Option<CollisionRow>,
    suggestions: [widgets::dropdown::Suggestions; 4],
    defaults: [default_value::DefaultValue<u8>; 4],
    selected: u16,
    stroke: pointer::GridStroke,
    occurrence: Option<attributed::Draft>,
    atlas: TileAtlas,
    allow_256: bool,
    priority: [bool; 256],
    show_priority: bool,
    pub(super) windows_buttons: bool,
    #[cfg(test)]
    client_bounds: Rect,
}

fn block_brush(ctx: &egui::Context, modifiers: egui::Modifiers) -> BlockBrush {
    BlockBrush {
        shift: modifiers.shift,
        ctrl: pointer::command(ctx, modifiers),
        alt: modifiers.alt,
    }
}

impl BlockForm {
    fn tile_label(&self) -> String {
        match &self.occurrence {
            Some(attributes) => attributes.tile_label(self.selected),
            None => format!("Tile: ${:02X}", self.selected),
        }
    }

    // Block_Window::initialize reserves room for the hover ID even at rest.
    // The nominal 130-point attributed column can be narrower than both IDs.
    fn headings(&self, ui: &mut egui::Ui, area: Rect, name: Option<&str>) {
        const GAP: f32 = 4.;
        let font = egui::TextStyle::Body.resolve(ui.style());
        let color = ui.visuals().text_color();
        let expanded = self.occurrence.is_some();
        let block = format!("Block: ${:02X}", self.id);
        let hover_left = area.right() - 10. - widgets::tile_label_width(ui, expanded);
        let block_left = (area.left() + if expanded { 337. } else { 278. })
            .min(hover_left - GAP - fonts::width(ui, &font, &block));
        let tile_right = (area.left() + if expanded { 328. } else { 268. }).min(block_left - GAP);
        let top = area.top() + 10.;
        let tile = ui.painter().text(
            Pos2::new(tile_right, top),
            egui::Align2::RIGHT_TOP,
            self.tile_label(),
            font.clone(),
            color,
        );
        ui.painter().text(
            Pos2::new(block_left, top),
            egui::Align2::LEFT_TOP,
            block,
            font,
            color,
        );
        if let Some(name) = name {
            let bounds = Rect::from_min_max(
                Pos2::new(area.left() + 10., top),
                Pos2::new(tile.left() - GAP, top + 22.),
            );
            widgets::asset_name(ui, bounds, format!("Tileset: {name}"));
        }
    }

    fn pick(&mut self, slot: usize) {
        let offset = self.tiles[slot];
        self.selected = match &mut self.occurrence {
            Some(attributes) => attributes.pick(offset, slot),
            None => u16::from(offset),
        };
    }

    fn paint(&mut self, brush: BlockBrush, slot: usize) -> Result<(), String> {
        let at = Point {
            x: (slot % 4) as u16,
            y: (slot / 4) as u16,
        };
        if let Some(attributes) = &mut self.occurrence {
            attributes.place(&mut self.tiles, self.selected, at, brush)
        } else {
            let tile =
                u8::try_from(self.selected).map_err(|_| "Classic tile selection exceeds 255")?;
            brush
                .paint(&mut self.tiles, at, tile, self.allow_256)
                .map_err(|e| e.to_string())
        }
    }
}

impl Editor {
    pub(super) fn prepare_block(&mut self, ctx: &egui::Context) {
        let Some(loaded) = &self.loaded else {
            return;
        };
        let Some(BlockSnapshot {
            id,
            tiles,
            collision,
            attributes,
        }) = loaded.block_snapshot(self.selected)
        else {
            return;
        };
        let occurrence = match (&loaded.attributed_assets, attributes) {
            (Some(assets), Some(attributes)) => Some(attributed::Draft::new(
                assets,
                tiles,
                attributes,
                self.occurrence_brush_attributes,
            )),
            _ => None,
        };
        let atlas = match TileAtlas::new(ctx, loaded) {
            Ok(atlas) => atlas,
            Err(error) => {
                self.error = Some(error);
                return;
            }
        };
        self.block_form = Some(BlockForm {
            id,
            tiles,
            defaults: match &collision {
                Some(CollisionRow::Binary(values)) => *values,
                _ => [0; 4],
            }
            .map(default_value::DefaultValue::new),
            collision,
            suggestions: std::array::from_fn(|_| {
                widgets::dropdown::Suggestions::with_prefix("COLL_")
            }),
            selected: 0,
            stroke: Default::default(),
            atlas,
            allow_256: loaded.allow_256,
            priority: match &loaded.graphics {
                MapGraphics::Classic(graphics) => {
                    std::array::from_fn(|id| graphics.tile_priority(id as u8))
                }
                MapGraphics::Attributed(_) => [false; 256],
            },
            // Occurrence priority is always displayed in this editor.
            show_priority: occurrence.is_some() || self.priority_visible(),
            occurrence,
            windows_buttons: cfg!(target_os = "windows"),
            #[cfg(test)]
            client_bounds: Rect::NOTHING,
        });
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
            let brush = block_brush(ui.ctx(), form.stroke.modifiers(ui));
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
            let text = ui.visuals().text_color();
            let name = self
                .loaded
                .as_ref()
                .and_then(Loaded::tileset_location)
                .map(|(_, name)| name);
            form.headings(ui, area, name);
            if expanded {
                form.occurrence_controls(ui, area, &priority, references.as_deref());
            } else {
                let grid = grid::Grid::sheet(area.min + Vec2::new(11.0, 37.0), 256, false);
                let cursor = grid.keyboard(ui, "Tile sheet", usize::from(form.selected), |_| true);
                if let Some(index) = cursor.activate {
                    form.selected = index as u16;
                }
                for id in 0..256 {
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
                    form.atlas.paint(ui, cell, id, false, false);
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
            for action in form.stroke.actions(ui, chips, |_| true) {
                match action {
                    pointer::CellAction::Paint(index, modifiers) => {
                        if let Err(error) = form.paint(block_brush(ui.ctx(), modifiers), index) {
                            self.error = Some(error);
                        }
                    }
                    pointer::CellAction::Pick(index) => form.pick(index),
                }
            }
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
                    occurrence.paint(
                        &form.atlas,
                        ui,
                        cell,
                        form.tiles[i],
                        occurrence.attributes[i],
                    );
                } else {
                    form.atlas
                        .paint(ui, cell, usize::from(form.tiles[i]), false, false);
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
                    let label = match &form.occurrence {
                        Some(draft) => draft.hover_label(form.tiles[i], i),
                        None => format!("Tile: ${:02X}", form.tiles[i]),
                    };
                    ui.painter().text(
                        area.right_top() + Vec2::new(-10., 10.),
                        egui::Align2::RIGHT_TOP,
                        label,
                        egui::TextStyle::Body.resolve(ui.style()),
                        text,
                    );
                }
                if response.long_touched() {
                    form.pick(i);
                }
                if cursor.activated(i, &response)
                    && let Err(error) = form.paint(brush, i)
                {
                    self.error = Some(error);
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
                    let choices = self
                        .loaded
                        .as_ref()
                        .map_or(&[][..], |loaded| loaded.collision_catalog.names());
                    for (i, value) in fields.iter_mut().enumerate() {
                        let y = if expanded { 279.0 } else { 144.0 } + i as f32 * 26.0;
                        let x = if expanded { 313.0 } else { 300.0 };
                        let width = if expanded { 154.0 } else { 156.0 };
                        let field = rect(x, y, width, 22.0);
                        quadrant_icon(ui, field, i, enabled);
                        if enabled && !choices.is_empty() {
                            form.suggestions[i].field(ui, field, area, labels[i], value, choices);
                        } else {
                            ui.put(field, widgets::singleline(value).interactive(enabled))
                                .widget_info(|| {
                                    egui::WidgetInfo::labeled(
                                        egui::Role::TextInput,
                                        enabled,
                                        labels[i],
                                    )
                                });
                        }
                    }
                }
            }
            actions::confirm(ui, area, form.windows_buttons)
        });
        if let Some(occurrence) = &form.occurrence {
            self.occurrence_brush_attributes = occurrence.brush_attributes();
        }
        if decision == actions::Decision::Accept {
            let block = BlockSnapshot {
                id: form.id,
                tiles: form.tiles,
                attributes: form.occurrence.as_ref().map(|draft| draft.attributes),
                collision: form.collision.clone(),
            };
            if !self.apply_block_snapshot(ctx, block) {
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
    fn tile_and_block_ids_stay_separate_through_hover() {
        check_headings(fonts::install_bundled);
    }

    #[test]
    #[ignore = "reads host-installed fonts; run in the native OS CI matrix"]
    fn installed_native_fonts_keep_block_and_hover_ids_separate() {
        check_headings(|ctx| {
            fonts::install_native(ctx);
        });
    }

    fn heading_ids(output: &egui::FullOutput) -> Vec<(String, Rect)> {
        let mut labels = Vec::new();
        for shape in &output.shapes {
            let egui::Shape::Text(text) = &shape.shape else {
                continue;
            };
            let label = text.galley.text();
            if label.starts_with("Tile: $") || label.starts_with("Block: $") {
                let rect = text.visual_bounding_rect();
                assert!(shape.clip_rect.contains_rect(rect), "{label} clipped");
                labels.push((label.to_owned(), rect));
            }
        }
        labels.sort_by(|a, b| a.1.left().total_cmp(&b.1.left()));
        for pair in labels.windows(2) {
            assert!(pair[0].1.right() + 3. <= pair[1].1.left(), "{labels:?}");
        }
        labels
    }

    fn check_headings(install: fn(&egui::Context)) {
        for attributed in [true, false] {
            let (_dir, mut h) = if attributed {
                crate::editor::attributed_assets::tests::fixture()
            } else {
                crate::editor::tileset_editor_tests::fixture(false, false)
            };
            install(&h.ctx);
            crate::editor::block_workflow_tests::open_block(&mut h, 0);
            let form = h.state_mut().block_form.as_mut().unwrap();
            // Wide digits expose the collision even when small IDs fit.
            form.id = 0xdd;
            form.selected = 0x28;
            form.tiles[0] = 0xaa;
            let prefix = if attributed { "Tile: $0:" } else { "Tile: $" };
            for size in [13., 12.] {
                fonts::configure_text(&h.ctx, size == 12.);
                fonts::test_control_size(&h.ctx, size);
                for dpi in [1., 1.5, 2.] {
                    h.input_mut()
                        .viewports
                        .get_mut(&egui::ViewportId::ROOT)
                        .unwrap()
                        .native_pixels_per_point = Some(dpi);
                    h.remove_cursor();
                    h.run();
                    assert_eq!(h.ctx.pixels_per_point(), dpi);
                    let resting = heading_ids(h.output());
                    assert_eq!(resting.len(), 2);
                    assert_eq!(resting[0].0, format!("{prefix}28"));
                    assert_eq!(resting[1].0, "Block: $DD");
                    h.hover_at(h.get_by_label("Block tile 0, 0").rect().center());
                    h.run();
                    let hover = heading_ids(h.output());
                    assert_eq!(hover.len(), 3);
                    assert_eq!(hover[..2], resting);
                    assert_eq!(hover[2].0, format!("{prefix}AA"));
                    h.remove_cursor();
                    h.run();
                    assert_eq!(heading_ids(h.output()), resting);
                }
            }
        }
    }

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
    fn command_brush_preserves_pattern_when_releasing_keys_before_the_button() {
        use egui::{Event, Modifiers, PointerButton};
        for attributed in [false, true] {
            let (_dir, mut h) = if attributed {
                crate::editor::attributed_assets::tests::fixture()
            } else {
                crate::editor::tileset_editor_tests::fixture(false, false)
            };
            h.ctx.set_os(egui::os::OperatingSystem::Mac);
            crate::editor::block_workflow_tests::open_block(&mut h, 0);
            let form = h.state_mut().block_form.as_mut().unwrap();
            form.selected = 32;
            let start = h.get_by_label("Block tile 0, 0").rect().center();
            let end = h.get_by_label("Block tile 3, 3").rect().center();
            for (extra, side, stride) in [
                (Modifiers::NONE, 2, 16),
                (Modifiers::SHIFT, 4, 16),
                (Modifiers::ALT, 2, -2),
                (Modifiers::ALT | Modifiers::SHIFT, 4, -4),
            ] {
                let modifiers = pointer::MAC_COMMAND | extra;
                h.state_mut().block_form.as_mut().unwrap().tiles = [0; 16];
                h.hover_at(start);
                h.event_modifiers(
                    Event::PointerButton {
                        pos: start,
                        button: PointerButton::Primary,
                        pressed: true,
                        modifiers,
                    },
                    modifiers,
                );
                h.run();
                h.input_mut()
                    .events
                    .push(Event::ModifiersChanged(Modifiers::NONE));
                h.run();
                let mut expected = [0; 16];
                for y in 0..side {
                    for x in 0..side {
                        expected[y * 4 + x] = (32 + x as i32 + y as i32 * stride) as u8;
                    }
                }
                assert_eq!(h.state().block_form.as_ref().unwrap().tiles, expected);
                h.hover_at(end);
                h.run();
                h.drop_at(end);
                h.run();
                expected[15] = 32;
                assert_eq!(h.state().block_form.as_ref().unwrap().tiles, expected);
            }
            assert!(!block_brush(&h.ctx, Modifiers::CTRL).ctrl);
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
