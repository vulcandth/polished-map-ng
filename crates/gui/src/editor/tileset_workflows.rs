//! Pinned master/plusplus Main_Window::change_tileset_cb/force_add_sub_metatiles and
//! Tileset_Options_Dialog. LGPL-3.0-only. Failed replacements preserve the session.
use super::*;
use choice_preview::{Choices, Form};

impl Editor {
    pub(super) fn request_tileset_change(&mut self) {
        self.pending_tileset_reload = false;
        if !self.has_tileset_assets() {
            return;
        }
        if self.tileset_assets_modified() {
            self.confirm_tileset_change = true;
        } else {
            self.prepare_tileset_choice();
        }
    }

    pub(super) fn has_tileset_assets(&self) -> bool {
        self.loaded.as_ref().is_some_and(|l| {
            l.attributed_assets.is_some() || l.tileset.is_some() && l.blockset.is_some()
        })
    }

    fn tileset_assets_modified(&self) -> bool {
        let Some(loaded) = &self.loaded else {
            return false;
        };
        if let Some(assets) = &loaded.attributed_assets {
            return assets.is_modified();
        }
        let Some(tileset) = &loaded.tileset else {
            return false;
        };
        let Some(blocks) = &loaded.blockset else {
            return false;
        };
        // Map edits and palette colors survive this operation without prompting.
        blocks.blockset().is_modified()
            || tileset.tileset().is_modified()
            || tileset
                .roof()
                .is_some_and(|r| r.roof().tileset().is_modified())
    }

    /// Source monochrome_cb / allow_256_tiles_cb call change_tileset_cb(NULL):
    /// retain the changed preference even on Cancel, but skip the chooser.
    pub(super) fn request_tile_mode_reload(&mut self, ctx: &egui::Context) {
        // Plusplus changes the global visibility option before the dirty guard.
        if let Some(a) = self
            .loaded
            .as_mut()
            .and_then(|l| l.attributed_assets.as_mut())
        {
            a.allow_512 = self.allow_512;
        }
        if !self.has_tileset_assets() {
            return;
        }
        if self.tileset_assets_modified() {
            self.pending_tileset_reload = true;
            self.confirm_tileset_change = true;
        } else {
            self.reload_tile_mode(ctx);
        }
    }

    fn reload_tile_mode(&mut self, ctx: &egui::Context) {
        let name = self
            .loaded
            .as_ref()
            .and_then(|l| l.tileset_location())
            .map(|(_, name)| name.to_owned());
        if let Some(name) = name
            && let Err(error) = self.change_loaded_tileset(ctx, &name)
        {
            self.error = Some(error);
        }
    }

    fn prepare_tileset_choice(&mut self) {
        let Some((root, name)) = self.loaded.as_ref().and_then(|l| l.tileset_location()) else {
            return;
        };
        let choices = if self.application.is_ng() {
            polished_map_project::unified_tileset_choices(root)
        } else {
            self.storage()
                .tileset_options(root, None)
                .map(|options| options.choices().to_vec())
        };
        match choices {
            Ok(choices) if !choices.is_empty() => {
                let selected = choices.iter().position(|c| c.name == name).unwrap_or(0);
                self.tileset_choice_form = Some(Form::new(Choices::Tileset(choices), selected));
            }
            Ok(_) => self.error = Some("No tilesets were found in this project".into()),
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    pub(super) fn change_loaded_tileset(
        &mut self,
        ctx: &egui::Context,
        name: &str,
    ) -> Result<(), String> {
        if self.application.is_ng() {
            let (root, _) = self
                .loaded
                .as_ref()
                .and_then(|l| l.tileset_location())
                .ok_or("No tileset is loaded")?;
            let storage = polished_map_project::detect_tileset_format(root, name)
                .map_err(|e| e.to_string())?
                .into();
            if storage != self.storage() {
                self.change_storage_tileset(ctx, name, storage)?;
                self.finish_tileset_change(name);
                self.status
                    .push_str(" — Save As required for the new map context");
                return Ok(());
            }
        }
        let monochrome = self.monochrome_preference();
        let loaded = self.loaded.as_mut().ok_or("No map is loaded")?;
        if let Some(previous) = &loaded.attributed_assets {
            let assets = previous
                .replacement(name, self.allow_512, self.bank_order)
                .map_err(|e| e.to_string())?;
            let graphics = assets.graphics(&assets.palettes);
            let textures = documents::block_textures(ctx, &graphics)?;
            if self.application.is_ng() {
                loaded
                    .document
                    .select_tileset(name)
                    .map_err(|e| e.to_string())?;
            }
            self.allow_512 = assets.allow_512;
            loaded.attributed_assets = Some(assets);
            loaded.graphics = graphics;
            self.textures = textures;
            self.finish_tileset_change(name);
            return Ok(());
        }
        let previous = loaded.tileset.as_ref().ok_or("No tileset is loaded")?;
        let (tileset, blocks) = previous
            .prepare_replacement_in_mode(
                name,
                polished_map_project::MasterTileMode {
                    monochrome,
                    allow_256: self.allow_256,
                },
            )
            .map_err(|e| e.to_string())?;
        let graphics: MapGraphics = tileset
            .graphics(blocks.blockset())
            .map_err(|e| e.to_string())?
            .into();
        let textures = documents::block_textures(ctx, &graphics)?;
        if self.application.is_ng() {
            loaded
                .document
                .select_tileset(name)
                .map_err(|e| e.to_string())?;
        }
        // Preserve all map IDs/history, even when some IDs no longer have definitions.
        self.allow_priority = tileset.allow_priority();
        self.monochrome = tileset.monochrome();
        loaded.allow_256 = tileset.allow_256();
        loaded.tileset = Some(tileset);
        loaded.blockset = Some(blocks);
        loaded.graphics = graphics;
        self.textures = textures;
        self.finish_tileset_change(name);
        Ok(())
    }

    fn finish_tileset_change(&mut self, name: &str) {
        self.history.blocks_saved();
        self.history.graphics_changed();
        self.reconcile_block_selection();
        self.status = format!("Tileset: {name} ({} blocks)", self.textures.len());
    }

    pub(super) fn tileset_choice_dialog(&mut self, ctx: &egui::Context) {
        if self.confirm_tileset_change {
            let message = format!(
                "{} has unsaved changes!\n\nChange the tileset anyway?",
                self.modified_filename(),
            );
            let (proceed, cancel) = message_dialog::confirm(
                ctx,
                "replace-tileset",
                &message,
                self.discard_windows_buttons,
                ["Change Tileset", "Cancel"],
            );
            if cancel || proceed {
                self.confirm_tileset_change = false;
            }
            if proceed && !cancel {
                if self.pending_tileset_reload {
                    self.reload_tile_mode(ctx);
                } else {
                    self.prepare_tileset_choice();
                }
            }
            if cancel || proceed {
                self.pending_tileset_reload = false;
            }
            return;
        }
        if let Some(form) = self.tileset_choice_form.take() {
            self.tileset_choice_form = form.run(ctx, self);
        }
    }
}

#[cfg(test)]
mod review_tests {
    use super::*;

    #[test]
    fn long_tileset_list_scrolls_without_growing_the_dialog() {
        let (_dir, mut h) = crate::editor::roof_editor_tests::fixture();
        h.state_mut().request_tileset_change();
        let form = h.state_mut().tileset_choice_form.as_mut().unwrap();
        let Choices::Tileset(choices) = &mut form.choices else {
            unreachable!()
        };
        let original = choices[0].clone();
        *choices = (0..200)
            .map(|i| {
                let mut choice = original.clone();
                choice.name = format!("tile{i:03}");
                choice.label = choice.name.clone();
                choice
            })
            .collect();
        form.selected = 0;
        h.run();
        let bounds = h.state().tileset_choice_form.as_ref().unwrap().bounds;
        choice_preview::scroll_to_last_choice(&mut h, "tile000", "tile199", bounds);
        assert_eq!(
            h.state().tileset_choice_form.as_ref().unwrap().selected,
            199
        );
        assert_eq!(
            h.state().tileset_choice_form.as_ref().unwrap().bounds,
            bounds
        );
        assert_eq!(
            h.state()
                .loaded
                .as_ref()
                .unwrap()
                .tileset_location()
                .unwrap()
                .1,
            "demo"
        );
    }
}
