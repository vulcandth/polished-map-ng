//! One nearest-neighbor sheet for the picker, brush preview and block cells.
//! An attributed sheet stacks its eight palette variants in the same texture.
use super::*;
use polished_map_core::attributed::TileReference;

pub(super) struct TileAtlas(egui::TextureHandle);

impl TileAtlas {
    pub(super) fn new(ctx: &egui::Context, loaded: &Loaded) -> Result<Self, String> {
        let attributed = loaded.attributed_assets.as_ref();
        let count = if attributed.is_some() { 8 * 512 } else { 256 };
        let height = count / 16 * 8;
        let mut pixels = vec![0; 128 * height * 3];
        for id in 0..count {
            let image = match (&loaded.graphics, attributed) {
                (MapGraphics::Classic(graphics), None) => {
                    graphics.render_tile(id as u8).map_err(|e| e.to_string())?
                }
                (MapGraphics::Attributed(graphics), Some(assets)) => {
                    let tile = TileReference::from_index((id % 512) as u16, assets.order)
                        .map_err(|e| e.to_string())?;
                    graphics.render_tile(TileReference::from_bytes(
                        tile.offset(),
                        tile.attribute() | (id / 512) as u8,
                    ))
                }
                _ => return Err("Block and graphics storage do not match".into()),
            };
            for (row, bytes) in image.pixels.as_chunks::<24>().0.iter().enumerate() {
                let at = ((id / 16 * 8 + row) * 128 + id % 16 * 8) * 3;
                pixels[at..at + 24].copy_from_slice(bytes);
            }
        }
        Ok(Self(ctx.load_texture(
            "block-tiles",
            egui::ColorImage::from_rgb([128, height], &pixels),
            egui::TextureOptions::NEAREST,
        )))
    }

    pub(super) fn paint(
        &self,
        ui: &egui::Ui,
        cell: Rect,
        index: usize,
        x_flip: bool,
        y_flip: bool,
    ) {
        let tile = Vec2::splat(8.0) / self.0.size_vec2();
        let start = Pos2::new((index % 16) as f32 * tile.x, (index / 16) as f32 * tile.y);
        let mut uv = Rect::from_min_size(start, tile);
        if x_flip {
            std::mem::swap(&mut uv.min.x, &mut uv.max.x);
        }
        if y_flip {
            std::mem::swap(&mut uv.min.y, &mut uv.max.y);
        }
        ui.painter().image(self.0.id(), cell, uv, Color32::WHITE);
    }
}
