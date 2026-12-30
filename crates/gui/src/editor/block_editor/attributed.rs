//! Attribute controls for each tile in a block. See
//! `Block_Window::{initialize,refresh,select,change_chip_cb}`.
//! The two formats use the same editor, collision fields, dialog host and brush algorithm.
//! LGPL-3.0-only.
use super::*;
use polished_map_core::attributed::{
    AttributeBlockset, AttributeCommand, BankOrder, TileReference,
};

#[cfg(test)]
mod tests;

pub(super) struct Draft {
    pub attributes: [u8; 16],
    order: BankOrder,
    palette: u8,
    x_flip: bool,
    y_flip: bool,
    priority: bool,
    bit4: Option<bool>,
    custom: bool,
    count: u16,
    reveal: bool,
    scroll: workspace_pan::SheetScroll,
}

impl Draft {
    pub(super) fn new(
        assets: &attributed_assets::AttributedAssets,
        tiles: [u8; 16],
        attributes: [u8; 16],
        brush: [bool; 3],
    ) -> Self {
        let count = if assets.allow_512
            || tiles.iter().zip(attributes).any(|(&offset, attribute)| {
                TileReference::from_bytes(offset, attribute).index(assets.order) >= 256
            }) {
            512
        } else {
            256
        };
        Self {
            attributes,
            order: assets.order,
            palette: 0,
            x_flip: brush[0],
            y_flip: brush[1],
            priority: brush[2],
            bit4: None,
            custom: assets.blocks.blockset().supports_bit4(),
            count,
            reveal: false,
            scroll: Default::default(),
        }
    }

    pub(super) fn extra_height(&self) -> f32 {
        if self.custom { 26. } else { 0. }
    }
    pub fn brush_attributes(&self) -> [bool; 3] {
        [self.x_flip, self.y_flip, self.priority]
    }
    fn reference(&self, index: u16, attributes: bool) -> TileReference {
        let base = TileReference::from_index(index, self.order)
            .expect("selected tile is in the visible sheet");
        TileReference::from_bytes(
            base.offset(),
            base.attribute()
                | self.palette
                | if attributes && self.x_flip { 0x20 } else { 0 }
                | if attributes && self.y_flip { 0x40 } else { 0 }
                | if attributes && self.priority { 0x80 } else { 0 },
        )
    }
    pub(super) fn paint(
        &self,
        atlas: &TileAtlas,
        ui: &egui::Ui,
        cell: Rect,
        offset: u8,
        attribute: u8,
    ) {
        let tile = TileReference::from_bytes(offset, attribute);
        let index = usize::from(tile.palette()) * 512 + usize::from(tile.index(self.order));
        atlas.paint(ui, cell, index, tile.x_flip(), tile.y_flip());
    }

    pub(super) fn tile_label(&self, tile: u16) -> String {
        Self::label(self.reference(tile, false))
    }
    pub(super) fn hover_label(&self, offset: u8, slot: usize) -> String {
        Self::label(TileReference::from_bytes(offset, self.attributes[slot]))
    }
    fn label(tile: TileReference) -> String {
        format!("Tile: ${}:{:02X}", u8::from(tile.bank1()), tile.offset())
    }

    pub(super) fn pick(&mut self, offset: u8, slot: usize) -> u16 {
        let t = TileReference::from_bytes(offset, self.attributes[slot]);
        self.palette = t.palette();
        self.x_flip = t.x_flip();
        self.y_flip = t.y_flip();
        self.priority = t.priority();
        self.bit4 = self.custom.then_some(self.attributes[slot] & 0x10 != 0);
        self.reveal = true;
        t.index(self.order)
    }

    pub(super) fn place(
        &mut self,
        tiles: &mut [u8; 16],
        tile: u16,
        at: Point,
        brush: BlockBrush,
    ) -> Result<(), String> {
        let mut model = AttributeBlockset::from_project_bytes(tiles, &self.attributes, self.custom)
            .map_err(|e| e.to_string())?;
        model
            .apply_with_brush_bit(
                &AttributeCommand::Paint {
                    block: 0,
                    at,
                    tile,
                    palette: self.palette,
                    x_flip: self.x_flip,
                    y_flip: self.y_flip,
                    priority: self.priority,
                    brush,
                    order: self.order,
                },
                self.bit4,
            )
            .map_err(|e| e.to_string())?;
        *tiles = model.offsets().blocks()[0];
        self.attributes = model.attributes()[0];
        Ok(())
    }
}

impl BlockForm {
    pub(super) fn attribute_shortcuts(&mut self, ctx: &egui::Context) {
        let Some(occurrence) = &mut self.occurrence else {
            return;
        };
        let mut handled = false;
        ctx.input_mut(|i| {
            i.events.retain(|event| {
                let egui::Event::Key {
                    key,
                    pressed: true,
                    repeat,
                    modifiers,
                    ..
                } = event
                else {
                    return true;
                };
                if !modifiers.alt {
                    return true;
                }
                let palette = shortcuts::palette_index(*key);
                let known =
                    palette.is_some() || matches!(key, egui::Key::X | egui::Key::Y | egui::Key::P);
                if known && !repeat {
                    if let Some(palette) = palette {
                        occurrence.palette = palette as u8;
                    }
                    match key {
                        egui::Key::X => occurrence.x_flip = !occurrence.x_flip,
                        egui::Key::Y => occurrence.y_flip = !occurrence.y_flip,
                        egui::Key::P => occurrence.priority = !occurrence.priority,
                        _ => {}
                    }
                }
                handled |= known;
                !known
            });
            // On macOS, Option can produce text and a key event together.
            // An attribute shortcut must keep this text out of the collision field.
            if handled {
                i.events.retain(|e| !matches!(e, egui::Event::Text(_)));
            }
        });
    }
    pub(super) fn occurrence_sheet(
        &mut self,
        ui: &mut egui::Ui,
        area: Rect,
        referenced: Option<&[bool; 512]>,
    ) {
        let Some(occurrence) = &mut self.occurrence else {
            return;
        };
        let rect = |x, y, w, h| Rect::from_min_size(area.min + Vec2::new(x, y), Vec2::new(w, h));
        let height = if occurrence.count == 512 {
            386.0
        } else {
            258.0
        };
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(rect(11.0, 37.0, grid::VIEW_WIDTH, height - 2.0)),
            |ui| {
                let mut scroll = std::mem::take(&mut occurrence.scroll);
                scroll.show(
                    ui,
                    "attributed-block-tiles",
                    f32::from(occurrence.count),
                    |ui, panning| {
                        let (sheet, _) = ui.allocate_exact_size(
                            Vec2::new(grid::SHEET_WIDTH, f32::from(occurrence.count / 16) * 16.0),
                            Sense::hover(),
                        );
                        let grid =
                            grid::Grid::sheet(sheet.min, usize::from(occurrence.count), false);
                        let cursor =
                            grid.keyboard(ui, "Tile sheet", usize::from(self.selected), |_| true);
                        if let Some(index) = cursor.activate {
                            self.selected = index as u16;
                        }
                        for index in 0..occurrence.count {
                            let cell = grid.cell(usize::from(index));
                            if occurrence.reveal && index == self.selected {
                                ui.scroll_to_rect(cell, None);
                            }
                            if !ui.is_rect_visible(cell) {
                                continue;
                            }
                            let t = occurrence.reference(index, false);
                            occurrence.paint(&self.atlas, ui, cell, t.offset(), t.attribute());
                            if referenced.is_some_and(|r| !r[usize::from(index)]) {
                                usage::flag(ui, cell);
                            }
                            let response = ui.interact(
                                cell,
                                ui.scope_id().with(("raw-tile", index)),
                                grid::CELL_CLICK,
                            );
                            response.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::Role::Button,
                                    true,
                                    format!("Tile ${}:{:02X}", u8::from(t.bank1()), t.offset()),
                                )
                            });
                            if self.selected == index {
                                selection_border(ui, cell);
                            }
                            if response.clicked() && !panning {
                                self.selected = index;
                            }
                        }
                        cursor.paint(ui);
                        occurrence.reveal = false;
                    },
                );
                occurrence.scroll = scroll;
            },
        );
    }

    pub(super) fn occurrence_controls(
        &mut self,
        ui: &mut egui::Ui,
        area: Rect,
        overlays: &priority::Textures,
    ) {
        let Some(occurrence) = &mut self.occurrence else {
            return;
        };
        let rect = |x, y, w, h| Rect::from_min_size(area.min + Vec2::new(x, y), Vec2::new(w, h));
        let font = egui::TextStyle::Body.resolve(ui.style());
        ui.style_mut().override_font_id = Some(font.clone());
        ui.spacing_mut().interact_size.y = 22.0;
        let width = |s: &str| fonts::width(ui, &font, s) + 6.0;
        let offset = width("Palette:");
        let flip_width = width("X flip").max(width("Y flip"));
        widgets::label(ui, rect(293.0, 176.0, offset, 22.0), "Palette:");
        let response = ui
            .scope_builder(
                egui::UiBuilder::new().max_rect(rect(293.0 + offset, 176.0, 174.0 - offset, 22.0)),
                |ui| {
                    widgets::palette::selector(
                        ui,
                        "occurrence-palette",
                        &mut occurrence.palette,
                        174.0 - offset,
                    )
                },
            )
            .inner;
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Tile palette"));
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(rect(293.0, 202.0, 22.0 + flip_width, 22.0))
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
            |ui| ui.checkbox(&mut occurrence.x_flip, "X flip"),
        );
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(rect(319.0 + flip_width, 202.0, 22.0 + flip_width, 22.0))
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
            |ui| ui.checkbox(&mut occurrence.y_flip, "Y flip"),
        );
        // Ui::put centers a short checkbox. Align the priority label with the left edge of X
        // flip.
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(rect(293.0, 228.0, 174.0, 22.0))
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
            |ui| ui.checkbox(&mut occurrence.priority, "Priority (above sprites)"),
        );
        if occurrence.custom {
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(rect(293.0, 253., 174., 22.))
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
                |ui| {
                    let mut enabled = occurrence.bit4.unwrap_or(false);
                    let response = ui
                        .add(
                            egui::Checkbox::new(&mut enabled, "Custom bit 4")
                                .indeterminate(occurrence.bit4.is_none()),
                        )
                        .on_hover_text(
                            "A dash keeps the bit on each tile. Right-click to keep existing bits.",
                        );
                    if response.changed() {
                        occurrence.bit4 = Some(enabled);
                    }
                    if response.secondary_clicked() {
                        occurrence.bit4 = None;
                    }
                },
            );
        }
        widgets::label(
            ui,
            rect(293.0, 253.0 + occurrence.extra_height(), 174.0, 22.0),
            "Collision:",
        );
        let t = occurrence.reference(self.selected, true);
        let preview = rect(294.0, 37.0, 32.0, 32.0);
        occurrence.paint(&self.atlas, ui, preview, t.offset(), t.attribute());
        if self.show_priority && t.priority() {
            overlays.tile(
                ui.painter(),
                preview,
                polished_map_core::PriorityPattern::Chip,
            );
        }
    }
}
