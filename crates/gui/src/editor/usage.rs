//! Display hints for data in the map. Map bytes alone cannot identify references from scripts.
use super::*;
use polished_map_core::attributed::{BankOrder, TileReference};

const UNUSED: Color32 = Color32::from_rgb(255, 155, 32);
pub(super) const DUPLICATE: Color32 = Color32::from_rgb(0, 255, 255);

impl Loaded {
    pub(super) fn referenced_tiles(&self) -> Option<Box<[bool; 512]>> {
        let mut used = Box::new([false; 512]);
        if let Some(assets) = &self.attributed_assets {
            let blocks = assets.blocks.blockset();
            for (offset, attr) in blocks
                .offsets()
                .blocks()
                .iter()
                .flatten()
                .zip(blocks.attributes().iter().flatten())
            {
                let tile = TileReference::from_bytes(*offset, *attr);
                used[usize::from(tile.index(assets.order))] = true;
            }
        } else {
            for id in self.blockset.as_ref()?.blockset().blocks().iter().flatten() {
                used[usize::from(*id)] = true;
            }
        }
        Some(used)
    }

    pub(super) fn duplicate_blocks(&self) -> Vec<Option<u8>> {
        if let Some(assets) = &self.attributed_assets {
            assets.blocks.blockset().duplicate_blocks()
        } else if let Some(document) = &self.blockset {
            document.blockset().duplicate_blocks()
        } else {
            Vec::new()
        }
    }

    fn block_sheet_duplicates(&self) -> Vec<Option<u16>> {
        // The block editor shows the roof over these tiles. The tileset editor shows the base sheet.
        let visible = |roof: bool, id| !roof || !(0x0a..=0x12).contains(&id);
        if let Some(assets) = &self.attributed_assets {
            assets
                .tiles
                .model()
                .duplicate_tiles(|id| visible(assets.roof.is_some(), id))
        } else if let Some(document) = &self.tileset {
            document.duplicate_tiles(|id| visible(document.roof().is_some(), id))
        } else {
            Vec::new()
        }
    }
}

/// Both tile pickers use the same sheet indices and corner marks.
#[derive(Default)]
pub(super) struct TileMarks {
    referenced: Option<Box<[bool; 512]>>,
    duplicates: Option<Vec<Option<u16>>>,
    order: Option<BankOrder>,
}

impl TileMarks {
    pub(super) fn new(editor: &Editor, loaded: &Loaded) -> Self {
        Self {
            referenced: if editor.unused_tiles {
                loaded.referenced_tiles()
            } else {
                None
            },
            duplicates: editor.duplicate_tiles.then(Vec::new),
            order: loaded.attributed_assets.as_ref().map(|assets| assets.order),
        }
    }

    pub(super) fn for_block(editor: &Editor, loaded: &Loaded) -> Self {
        let mut marks = Self::new(editor, loaded);
        marks.refresh(|| loaded.block_sheet_duplicates());
        marks
    }

    pub(super) fn refresh(&mut self, find: impl FnOnce() -> Vec<Option<u16>>) {
        if let Some(ids) = &mut self.duplicates {
            *ids = find();
        }
    }

    pub(super) fn duplicate(&self, index: usize) -> Option<u16> {
        self.duplicates.as_ref()?.get(index).copied().flatten()
    }

    pub(super) fn paint(&self, ui: &egui::Ui, response: &egui::Response, index: usize) {
        if self.referenced.as_ref().is_some_and(|r| !r[index]) {
            unused(ui, response.rect, true);
        }
        if let Some(first) = self.duplicate(index) {
            let corner = response.rect.left_bottom() + Vec2::new(2., -2.);
            flag(ui, corner, -6., DUPLICATE);
            if response.hovered() {
                let label = tile_label(first, self.order);
                response
                    .clone()
                    .on_hover_text(format!("Duplicate of tile {label}"));
            }
        }
    }
}

pub(super) fn tile_label(id: u16, order: Option<BankOrder>) -> String {
    if let Some(order) = order {
        let t = TileReference::from_index(id, order).expect("visible tile ID");
        format!("${}:{:02X}", u8::from(t.bank1()), t.offset())
    } else {
        format!("${id:02X}")
    }
}

/// A small corner leaves the image and the selection border visible.
pub(super) fn unused(ui: &egui::Ui, cell: Rect, compact: bool) {
    flag(
        ui,
        cell.left_top() + Vec2::splat(2.),
        if compact {
            6.
        } else {
            (cell.width() * 0.36).clamp(6., 12.)
        },
        UNUSED,
    );
}

fn flag(ui: &egui::Ui, corner: Pos2, height: f32, color: Color32) {
    ui.painter().add(egui::Shape::convex_polygon(
        vec![
            corner,
            corner + Vec2::X * height.abs(),
            corner + Vec2::Y * height,
        ],
        color,
        egui::Stroke::new(1., Color32::BLACK),
    ));
}
