//! Pinned master/plusplus main-window.cpp::change_roof_cb and Roof_Options_Dialog.
//! LGPL-3.0-only. The reviewed client adds a bounded graphics preview.
use super::*;
use choice_preview::{Choices, Form};

impl Editor {
    pub(super) fn can_change_roof(&self) -> bool {
        self.roof_choices_available && self.has_tileset_assets()
    }

    pub(super) fn request_roof_change(&mut self) {
        if !self.can_change_roof() {
            return;
        }
        let Some(loaded) = &self.loaded else {
            return;
        };
        if loaded.roof_modified() {
            self.confirm_roof_change = true;
        } else {
            self.prepare_roof_choice();
        }
    }

    fn prepare_roof_choice(&mut self) {
        let Some(loaded) = &self.loaded else { return };
        let Some((root, _)) = loaded.tileset_location() else {
            return;
        };
        match self.application.list_roofs(self.storage(), root) {
            Ok(names) => {
                let selected = loaded
                    .roof_name()
                    .and_then(|r| names.iter().position(|n| n == r))
                    .map_or(0, |i| i + 1);
                self.roof_choice_form = Some(Form::new(Choices::Roof(names), selected));
            }
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    pub(super) fn change_loaded_roof(
        &mut self,
        ctx: &egui::Context,
        name: Option<&str>,
    ) -> Result<(), String> {
        let loaded = self.loaded.as_mut().ok_or("No map is loaded")?;
        if let Some(assets) = &mut loaded.attributed_assets {
            let modified = assets.roof.as_ref().is_some_and(|r| r.is_modified());
            let roof = name
                .filter(|n| !n.is_empty())
                .map(|name| {
                    let mut roof = assets.open_roof(name)?;
                    if modified {
                        let value = roof.snapshot(0)?;
                        roof.apply_batch(&[polished_map_core::attributed::RawTileCommand::Set {
                            tile: 0,
                            value,
                        }])?;
                    }
                    Ok::<_, polished_map_project::ProjectError>(roof)
                })
                .transpose()
                .map_err(|e| e.to_string())?;
            let graphics = assets.tiles.graphics(
                assets.blocks.blockset(),
                assets.palettes.colors(assets.palettes.selected()),
                assets.order,
            );
            let graphics: MapGraphics = match &roof {
                Some(r) => graphics.with_roof(r.tiles()).into(),
                None => graphics.into(),
            };
            let textures = documents::block_textures(ctx, &graphics)?;
            self.history.graphics_changed();
            assets.roof = roof;
            loaded.graphics = graphics;
            self.textures = textures;
            self.status = format!("Roof: {}", name.unwrap_or("(none)"));
            return Ok(());
        }
        let mut draft = loaded
            .tileset
            .as_ref()
            .ok_or("No tileset is loaded")?
            .clone();
        let blocks = loaded
            .blockset
            .as_ref()
            .ok_or("Block definitions are unavailable")?;
        draft.change_roof(name).map_err(|e| e.to_string())?;
        let graphics = draft
            .graphics(blocks.blockset())
            .map_err(|e| e.to_string())?;
        let graphics = graphics.into();
        let textures = documents::block_textures(ctx, &graphics)?;
        self.history.graphics_changed();
        loaded.tileset = Some(draft);
        loaded.graphics = graphics;
        self.textures = textures;
        self.status = format!("Roof: {}", name.unwrap_or("(none)"));
        Ok(())
    }

    pub(super) fn roof_choice_dialog(&mut self, ctx: &egui::Context) {
        if self.confirm_roof_change {
            let name = self
                .loaded
                .as_ref()
                .and_then(|l| l.roof_name())
                .unwrap_or("Roof");
            let message = format!("{name}.png has unsaved changes!\n\nChange the roof anyway?");
            let (proceed, cancel) = message_dialog::confirm(
                ctx,
                "replace-roof",
                &message,
                self.discard_windows_buttons,
                ["Change Roof", "Cancel"],
            );
            if cancel || proceed {
                self.confirm_roof_change = false;
            }
            if proceed && !cancel {
                self.prepare_roof_choice();
            }
            return;
        }
        if let Some(form) = self.roof_choice_form.take() {
            self.roof_choice_form = form.run(ctx, self);
        }
    }
}

#[cfg(test)]
mod review_tests {
    use super::*;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn long_roof_list_scrolls_without_growing_the_dialog() {
        let (_dir, mut h) = crate::editor::roof_editor_tests::fixture();
        h.state_mut().request_roof_change();
        let form = h.state_mut().roof_choice_form.as_mut().unwrap();
        form.choices = Choices::Roof((0..200).map(|i| format!("roof{i:03}")).collect());
        form.selected = 0;
        h.run();
        let bounds = h.state().roof_choice_form.as_ref().unwrap().bounds;
        choice_preview::scroll_to_last_choice(&mut h, "(none)", "roof199", bounds);
        assert_eq!(h.state().roof_choice_form.as_ref().unwrap().selected, 200);
        assert_eq!(h.state().roof_choice_form.as_ref().unwrap().bounds, bounds);
        h.get_by_label("Cancel").click();
        h.run();
        assert_eq!(h.state().loaded.as_ref().unwrap().roof_name(), Some("demo"));
    }
}
