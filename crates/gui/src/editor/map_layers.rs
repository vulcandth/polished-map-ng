//! Map previews stay with the open document. Only view preferences survive a project change.
use super::*;
mod connections;
mod sprites;
pub(super) use connections::Scene;
use polished_map_core::palette_swaps::PalettePreview;
use polished_map_project::palette_swaps::PaletteSwaps;
pub(super) use sprites::{EventLayer, Image as SpriteImage, Sprites};

#[derive(Default)]
pub(super) struct Data {
    pub connections: Vec<polished_map_project::Connection>,
    pub swaps: Option<PaletteSwaps>,
}

impl Data {
    pub fn load(&mut self, document: &documents::MapDocument) -> Result<(), String> {
        self.connections = polished_map_project::map_connections(document).unwrap_or_default();
        self.load_swaps(document)
            .map_err(|e| format!("Palette swaps are unavailable.\n{e}"))
    }

    fn load_swaps(&mut self, document: &documents::MapDocument) -> Result<(), String> {
        self.swaps = None;
        if document.storage() == documents::Storage::BlockOccurrences {
            self.swaps = PaletteSwaps::for_map(document)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct Options {
    pub connections: bool,
    pub sprites: bool,
    pub swaps: bool,
    pub overcast: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            connections: true,
            sprites: true,
            swaps: true,
            overcast: false,
        }
    }
}

#[derive(Default)]
pub(super) struct View {
    pub options: Options,
    pub neighbors: connections::Neighbors,
    pub sprites: Sprites,
    player: Option<[u16; 2]>,
    // Texture IDs change when the editor replaces the source graphics.
    cache: std::collections::HashMap<(egui::TextureId, [u8; 4], bool), Option<egui::TextureHandle>>,
}

impl Editor {
    // An edit replaces the original block textures and invalidates their preview images.
    pub(super) fn replace_block_textures(&mut self, textures: Vec<egui::TextureHandle>) {
        self.layers.cache.clear();
        self.textures = textures;
    }
}

impl View {
    pub fn reset(&mut self) {
        self.player = None;
        self.cache.clear();
        self.neighbors = Default::default();
        self.sprites = Default::default();
    }
    pub fn project_changed(&mut self, loaded: &mut Loaded) -> Result<(), String> {
        self.reset();
        loaded.layers = Data::default();
        loaded.layers.load(&loaded.document)
    }

    pub fn track_player(
        &mut self,
        game_boy: bool,
        point: Option<Vec2>,
        size: f32,
        map: &polished_map_core::Map,
    ) {
        if !game_boy {
            self.player = None;
            return;
        }
        if let Some(p) = point {
            let [x, y] = [p.x, p.y].map(|v| (v * 2.0 / size).floor());
            if x >= 0.
                && y >= 0.
                && x < f32::from(map.width()) * 2.
                && y < f32::from(map.height()) * 2.
            {
                self.player = Some([x as u16, y as u16]);
            }
        }
    }

    pub fn preview(&self, loaded: &Loaded) -> Option<PalettePreview> {
        if !self.options.swaps || loaded.attributed_assets.is_none() {
            return None;
        }
        let swaps = loaded.layers.swaps.as_ref()?;
        swaps
            .preview(loaded.palette_view()?.selected(), self.options.overcast)
            .map(|p| p.clone().at_player(self.player))
    }

    pub fn texture(
        &mut self,
        ctx: &egui::Context,
        loaded: &Loaded,
        preview: Option<&PalettePreview>,
        base: Option<&egui::TextureHandle>,
        id: u8,
        [x, y]: [usize; 2],
    ) -> Option<egui::TextureId> {
        let preview = preview?;
        let MapGraphics::Attributed(graphics) = &loaded.graphics else {
            return None;
        };
        let key = preview.block_states(x, y);
        let source = base?.id();
        if self.cache.len() >= 1024 {
            self.cache.clear();
        }
        match self.cache.entry((source, key, self.options.overcast)) {
            std::collections::hash_map::Entry::Occupied(v) => {
                v.get().as_ref().map(egui::TextureHandle::id)
            }
            std::collections::hash_map::Entry::Vacant(v) => {
                if !graphics.uses_preview(id, preview, key) {
                    v.insert(None);
                    return None;
                }
                let rgb = graphics.render_cells(id, Some(preview), key).ok()?;
                let img = egui::ColorImage::from_rgb([32, 32], &rgb.pixels);
                let texture = ctx.load_texture("map-preview", img, egui::TextureOptions::NEAREST);
                let id = texture.id();
                v.insert(Some(texture));
                Some(id)
            }
        }
    }
}

#[cfg(test)]
mod tests;
