//! Tileset changes from `Main_Window::change_tileset_cb`, `force_add_sub_metatiles` and
//! `Tileset_Options_Dialog`.
//! LGPL-3.0-only. Keep the session unchanged if the replacement fails.
use super::*;
use choice_preview::{Choices, Form};

mod switch_storage;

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
        // Keep map edits and palette colors without a prompt.
        blocks.blockset().is_modified()
            || tileset.tileset().is_modified()
            || tileset
                .roof()
                .is_some_and(|r| r.roof().tileset().is_modified())
    }

    /// The original `monochrome_cb` and `allow_256_tiles_cb` call `change_tileset_cb(NULL)`.
    /// Skip the file dialog. Keep the preference change even if the user cancels.
    pub(super) fn request_tile_mode_reload(&mut self, ctx: &egui::Context) {
        // The attributed editor changes the display option before it checks for unsaved work.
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
        let Some(loaded) = self.loaded.as_ref() else {
            return;
        };
        let Some((root, name)) = loaded.tileset_location() else {
            return;
        };
        let choices = polished_map_project::tileset_choices(root);
        match choices {
            Ok(choices) if !choices.is_empty() => {
                let selected = choices.iter().position(|c| c.name == name).unwrap_or(0);
                self.tileset_choice_form =
                    Some(Form::new(Choices::Tileset(choices), selected, loaded));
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
        let (root, _) = self
            .loaded
            .as_ref()
            .and_then(|l| l.tileset_location())
            .ok_or("No tileset is loaded")?;
        let storage = polished_map_project::detect_tileset_format(root, name)
            .map_err(|e| e.to_string())?
            .attribute_storage();
        let storage_changed = storage != self.storage();
        if storage_changed {
            self.change_storage_tileset(ctx, name)?;
        } else {
            self.replace_tileset(ctx, name)?;
        }
        self.history.blocks_saved();
        self.history.graphics_changed();
        self.reconcile_block_selection();
        self.status = format!("Tileset: {name} ({} blocks)", self.textures.len());
        if storage_changed {
            self.status
                .push_str(" — Save As required for the new map context");
        }
        Ok(())
    }

    // Prepare the full replacement first. Within one format, keep clipboard data and shortcuts
    // for IDs that remain valid.
    fn replace_tileset(&mut self, ctx: &egui::Context, name: &str) -> Result<(), String> {
        let loaded = self.loaded.as_mut().ok_or("No map is loaded")?;
        let (graphics, tileset, blockset, attributed) =
            if let Some(previous) = &loaded.attributed_assets {
                let assets = previous
                    .replacement(name, self.allow_512, self.bank_order)
                    .map_err(|e| e.to_string())?;
                (assets.render_inputs().graphics(), None, None, Some(assets))
            } else {
                let previous = loaded.tileset.as_ref().ok_or("No tileset is loaded")?;
                let (tiles, blocks) = previous
                    .prepare_replacement_in_mode(
                        name,
                        polished_map_project::ClassicTileMode {
                            monochrome: false,
                            allow_256: self.allow_256,
                        },
                    )
                    .map_err(|e| e.to_string())?;
                let graphics = tiles
                    .graphics(blocks.blockset())
                    .map_err(|e| e.to_string())?;
                (graphics.into(), Some(tiles), Some(blocks), None)
            };
        let textures = documents::block_textures(ctx, &graphics)?;
        let (root, _) = loaded.tileset_location().ok_or("No tileset is loaded")?;
        let suggestions = Loaded::collision_suggestions(root);
        loaded
            .document
            .select_tileset(name)
            .map_err(|e| e.to_string())?;
        if let Some(tiles) = &tileset {
            self.allow_priority = tiles.allow_priority();
            self.monochrome = tiles.monochrome();
            loaded.allow_256 = tiles.allow_256();
        }
        if let Some(assets) = &attributed {
            self.allow_512 = assets.allow_512;
        }
        loaded.collision_catalog = suggestions;
        loaded.tileset = tileset;
        loaded.blockset = blockset;
        loaded.attributed_assets = attributed;
        loaded.graphics = graphics;
        self.replace_block_textures(textures);
        self.cancel_sidebar_gesture();
        self.stroke.clear();
        Ok(())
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

    #[cfg(feature = "visual-tests")]
    #[test]
    fn change_tileset_scrollbar_beside_project_choices() {
        use egui_kittest::kittest::Queryable;
        let (dir, mut h) = crate::editor::roof_editor_tests::fixture();
        let graphics = dir.path().join("gfx/tilesets");
        for index in 0..40 {
            std::fs::write(
                graphics.join(format!("district_{index:02}_outdoors.2bpp")),
                [0; 16],
            )
            .unwrap();
        }
        h.state_mut().request_tileset_change();
        h.state_mut()
            .tileset_choice_form
            .as_mut()
            .unwrap()
            .windows_buttons = true;
        choice_preview::wait_for_preview(&mut h);
        h.get_by_label("demo").click();
        h.remove_cursor();
        h.run();
        let arrow = h.get_by_label("Scroll down").rect();
        assert!(h.get_by_label("district_00_outdoors").rect().right() <= arrow.left());
        h.snapshot("change-tileset-dropdown");
    }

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
