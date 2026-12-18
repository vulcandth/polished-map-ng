//! Pinned plusplus Main_Window asset/palette ownership and open/save sequencing.
//! LGPL-3.0-only. Keeps raw tiles, attribute blocks, roofs and palettes separate;
//! shared editor controls call the existing project documents for persistence.
use super::*;
use polished_map_core::attributed::BankOrder;
use polished_map_project::{ProjectError, attributed};

#[cfg(test)]
mod switching_tests;
#[cfg(test)]
pub(crate) mod tests;

pub(super) struct AttributedAssets {
    pub blocks: attributed::BlocksetDocument,
    pub tiles: attributed::TilesetDocument,
    pub roof: Option<attributed::RoofDocument>,
    pub palettes: attributed::PaletteDocument,
    pub order: BankOrder,
    pub allow_512: bool,
}
/// A borrowed composition for the active map or one proposed replacement.
/// Callers can override one draft without mutating the live assets or losing
/// the selected palette, roof, or VRAM order during preview.
pub(super) struct RenderInputs<'a> {
    pub blocks: &'a polished_map_core::attributed::AttributeBlockset,
    pub tiles: &'a attributed::TilesetDocument,
    pub roof: Option<&'a attributed::RoofDocument>,
    pub palettes: &'a attributed::PaletteDocument,
    pub order: BankOrder,
}

impl RenderInputs<'_> {
    pub fn graphics(self) -> MapGraphics {
        let colors = self.palettes.colors(self.palettes.selected());
        let graphics = self.tiles.graphics(self.blocks, colors, self.order);
        match self.roof {
            Some(roof) => graphics.with_roof(roof.tiles()).into(),
            None => graphics.into(),
        }
    }
}

impl AttributedAssets {
    pub fn open(
        root: &std::path::Path,
        name: &str,
        roof: Option<&str>,
        palettes: attributed::PaletteDocument,
        order: BankOrder,
        allow_512: bool,
    ) -> Result<Self, ProjectError> {
        let tiles = attributed::TilesetDocument::open_in_project(root, name, Default::default())?;
        Self::with_tiles(tiles, roof, palettes, order, allow_512)
    }

    fn with_tiles(
        tiles: attributed::TilesetDocument,
        roof: Option<&str>,
        palettes: attributed::PaletteDocument,
        order: BankOrder,
        allow_512: bool,
    ) -> Result<Self, ProjectError> {
        let blocks = attributed::BlocksetDocument::open_in_project(tiles.root(), tiles.name())?;
        let mut assets = Self {
            allow_512: allow_512
                || tiles.enables_512_tiles()
                || blocks.blockset().enables_512_tiles(order),
            blocks,
            tiles,
            roof: None,
            palettes,
            order,
        };
        assets.roof = roof.map(|name| assets.open_roof(name)).transpose()?;
        Ok(assets)
    }

    pub fn replacement(
        &self,
        name: &str,
        allow_512: bool,
        order: BankOrder,
    ) -> Result<Self, ProjectError> {
        Self::with_tiles(
            self.tiles.replacement(name)?,
            self.roof.as_ref().map(|roof| roof.name()),
            self.palettes.clone(),
            order,
            allow_512,
        )
    }

    pub fn open_roof(&self, name: &str) -> Result<attributed::RoofDocument, ProjectError> {
        attributed::RoofDocument::open_in_project(
            self.tiles.root(),
            name,
            self.tiles.png_platform(),
        )
    }
    pub fn render_inputs(&self) -> RenderInputs<'_> {
        RenderInputs {
            tiles: &self.tiles,
            blocks: self.blocks.blockset(),
            roof: self.roof.as_ref(),
            palettes: &self.palettes,
            order: self.order,
        }
    }
    pub fn is_modified(&self) -> bool {
        self.blocks.blockset().is_modified()
            || self.tiles.model().is_modified()
            || self.roof.as_ref().is_some_and(|r| r.is_modified())
    }
}

impl Editor {
    pub(super) fn change_bank_order(
        &mut self,
        ctx: &egui::Context,
        order: BankOrder,
    ) -> Result<(), String> {
        if self.storage() != documents::Storage::BlockOccurrences {
            return Err("Bank ordering requires attributed tiles".into());
        }
        if let Some(loaded) = &mut self.loaded {
            let assets = loaded
                .attributed_assets
                .as_mut()
                .ok_or("No attributed assets")?;
            let graphics = RenderInputs {
                order,
                ..assets.render_inputs()
            }
            .graphics();
            let textures = documents::block_textures(ctx, &graphics)?;
            assets.order = order;
            loaded.graphics = graphics;
            self.textures = textures;
        }
        self.bank_order = order;
        Ok(())
    }
    pub(super) fn save_attributed_tiles(&mut self) -> bool {
        let Some(assets) = self
            .loaded
            .as_mut()
            .and_then(|l| l.attributed_assets.as_mut())
        else {
            return false;
        };
        let modified = assets.tiles.model().is_modified();
        if !modified {
            assets
                .tiles
                .trim_unused(assets.blocks.blockset(), assets.order);
        }
        let name = if modified {
            format!("{}.png", assets.tiles.name())
        } else {
            assets.tiles.name().to_owned()
        };
        let result = if modified {
            assets
                .blocks
                .verify_unchanged()
                .and_then(|()| assets.tiles.save(assets.blocks.blockset(), assets.order))
        } else {
            Ok(())
        };
        match result {
            Ok(()) => {
                self.status = "Tileset saved".into();
                self.history.graphics_changed();
                self.saved_message(name);
            }
            Err(e) => self.error = Some(e.to_string()),
        }
        true
    }
    pub(super) fn save_attributed_roof(&mut self) -> bool {
        let Some(assets) = self
            .loaded
            .as_mut()
            .and_then(|l| l.attributed_assets.as_mut())
        else {
            return false;
        };
        let Some(roof) = assets.roof.as_mut() else {
            return true;
        };
        let modified = roof.is_modified();
        let name = if modified {
            save_feedback::basename(roof.output().path())
        } else {
            roof.name().to_owned()
        };
        let result = if modified { roof.save() } else { Ok(()) };
        match result {
            Ok(()) => {
                self.status = "Roof saved".into();
                self.history.graphics_changed();
                self.saved_message(name);
            }
            Err(e) => self.error = Some(e.to_string()),
        }
        true
    }
    pub(super) fn save_attributed_blocks(&mut self) -> bool {
        let Some(assets) = self
            .loaded
            .as_mut()
            .and_then(|l| l.attributed_assets.as_mut())
        else {
            return false;
        };
        let doc = &mut assets.blocks;
        let name = save_feedback::basename(doc.path());
        let attributes = save_feedback::basename(doc.attribute_path());
        let message = if let Some(collision) = doc.collision_path() {
            format!(
                "{name}, {attributes},\nand {}",
                save_feedback::basename(collision)
            )
        } else {
            format!("{name}\nand {attributes}")
        };
        let result = if doc.blockset().is_modified() {
            doc.save()
        } else {
            Ok(())
        };
        match result {
            Ok(()) => {
                self.status = "Blockset saved".into();
                self.history.blocks_saved();
                self.saved_message(message);
            }
            Err(e) => self.error = Some(e.to_string()),
        }
        true
    }
}
