//! Display hints for data in the map. Map bytes alone cannot identify references from scripts.
use super::*;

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
                let tile = polished_map_core::attributed::TileReference::from_bytes(*offset, *attr);
                used[usize::from(tile.index(assets.order))] = true;
            }
        } else {
            for id in self.blockset.as_ref()?.blockset().blocks().iter().flatten() {
                used[usize::from(*id)] = true;
            }
        }
        Some(used)
    }
}

/// A small contrasting corner flag leaves the image and selection border visible.
pub(super) fn flag(ui: &egui::Ui, cell: Rect) {
    let p = cell.left_top() + Vec2::splat(2.0);
    let size = (cell.width() * 0.36).clamp(6.0, 12.0);
    ui.painter().add(egui::Shape::convex_polygon(
        vec![p, p + Vec2::new(size, 0.0), p + Vec2::new(0.0, size)],
        Color32::from_rgb(255, 155, 32),
        egui::Stroke::new(1.0, Color32::BLACK),
    ));
}
