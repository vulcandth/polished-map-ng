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

impl Loaded {
    pub(super) fn load_layers(&mut self) -> Result<(), String> {
        self.layers.connections =
            polished_map_project::map_connections(&self.document).unwrap_or_default();
        self.load_swaps()
    }

    fn load_swaps(&mut self) -> Result<(), String> {
        self.layers.swaps = None;
        if self.document.storage() == documents::Storage::BlockOccurrences {
            self.layers.swaps =
                PaletteSwaps::for_map_with_events(&self.document, self.events.as_ref())
                    .map_err(|e| format!("Palette swaps are unavailable.\n{e}"))?;
        }
        Ok(())
    }

    pub(super) fn palette_swaps(&self) -> Option<&PaletteSwaps> {
        self.attributed_assets
            .as_ref()
            .and(self.layers.swaps.as_ref())
    }

    pub(super) fn editable_swaps(
        &self,
    ) -> Option<&[polished_map_project::palette_swaps::PaletteArea]> {
        let swaps = self.palette_swaps()?;
        let events = self.events.as_ref()?;
        swaps
            .can_edit(Some(events))
            .then(|| events.script().palette_swaps())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct Options {
    pub connections: bool,
    pub sprites: bool,
    pub swaps: bool,
    pub swap_bounds: bool,
    pub overcast: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            connections: true,
            sprites: true,
            swaps: true,
            swap_bounds: false,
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
        loaded.load_layers()
    }

    pub fn script_changed(&mut self, loaded: &mut Loaded) -> Result<(), String> {
        self.cache.clear();
        loaded.load_swaps()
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
        if !self.options.swaps {
            return None;
        }
        loaded
            .palette_swaps()?
            .preview_with_events(
                loaded.palette_view()?.selected(),
                self.options.overcast,
                loaded.events.as_ref(),
            )
            .map(|p| p.at_player(self.player))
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
