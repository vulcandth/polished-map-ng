//! The active map owns its tiles, roof and palette session as a unit.
//! A preview borrows its proposed colors until all block textures succeed.
use super::{MapGraphics, PaletteDocument, PalettePlan, PaletteRef, ProjectError};
use crate::editor::{Loaded, attributed_assets};

impl Loaded {
    pub(in crate::editor) fn tileset_location(&self) -> Option<(&std::path::Path, &str)> {
        if let Some(a) = &self.attributed_assets {
            Some((a.tiles.root(), a.tiles.name()))
        } else {
            self.tileset.as_ref().map(|t| (t.root(), t.name()))
        }
    }
    pub(in crate::editor) fn roof_name(&self) -> Option<&str> {
        if let Some(a) = &self.attributed_assets {
            a.roof.as_ref().map(|r| r.name())
        } else {
            self.tileset
                .as_ref()
                .and_then(|t| t.roof())
                .map(|r| r.name())
        }
    }
    pub(in crate::editor) fn roof_modified(&self) -> bool {
        if let Some(a) = &self.attributed_assets {
            a.roof.as_ref().is_some_and(|r| r.is_modified())
        } else {
            self.tileset
                .as_ref()
                .and_then(|t| t.roof())
                .is_some_and(|r| r.roof().tileset().is_modified())
        }
    }
    pub(in crate::editor) fn palette_view(&self) -> Option<PaletteRef<'_>> {
        if let Some(assets) = &self.attributed_assets {
            Some(PaletteRef::Attributed(&assets.palettes))
        } else {
            self.tileset
                .as_ref()
                .map(|t| PaletteRef::Classic(t.palettes()))
        }
    }
    pub(in crate::editor) fn advance_palette(&mut self, load: bool) -> Result<(), ProjectError> {
        match (
            &mut self.palette_plan,
            &mut self.attributed_assets,
            &mut self.tileset,
        ) {
            (Some(PalettePlan::Classic(plan)), None, Some(tiles)) => {
                plan.advance(tiles.palettes_mut(), load)
            }
            (Some(PalettePlan::Attributed(plan)), Some(assets), None) => {
                plan.advance(&mut assets.palettes, load)
            }
            _ => Err(ProjectError::Format {
                path: self.document.path().into(),
                message: "Palette import and asset profiles do not match".into(),
            }),
        }
    }
    pub(in crate::editor) fn refresh_graphics(&self) -> Result<MapGraphics, String> {
        self.graphics_with_palettes(self.palette_view().ok_or("No tileset")?)
    }

    pub(in crate::editor) fn graphics_with_palettes(
        &self,
        palettes: PaletteRef<'_>,
    ) -> Result<MapGraphics, String> {
        match (&self.tileset, &self.attributed_assets, palettes) {
            (Some(tiles), None, PaletteRef::Classic(session)) => tiles
                .graphics_with_palettes(
                    self.blockset
                        .as_ref()
                        .ok_or("No block definitions")?
                        .blockset(),
                    session,
                )
                .map(Into::into)
                .map_err(|e| e.to_string()),
            (None, Some(assets), PaletteRef::Attributed(palettes)) => {
                Ok(attributed_assets::RenderInputs {
                    palettes,
                    ..assets.render_inputs()
                }
                .graphics())
            }
            _ => Err("Palette session and tileset storage do not match".into()),
        }
    }

    pub(in crate::editor) fn replace_palettes(
        &mut self,
        palettes: PaletteDocument,
    ) -> Result<(), String> {
        match (&mut self.tileset, &mut self.attributed_assets, palettes) {
            (Some(tiles), None, PaletteDocument::Classic(session)) => {
                *tiles.palettes_mut() = session
            }
            (None, Some(assets), PaletteDocument::Attributed(session)) => assets.palettes = session,
            _ => return Err("Palette session and tileset storage do not match".into()),
        }
        Ok(())
    }
}
