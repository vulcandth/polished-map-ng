//! Keep the map bytes and history of map and event edits across a format change.
//! Prepare all assets and render the result before a change to the format or palette cache.
use super::*;

impl Editor {
    pub(super) fn change_storage_tileset(
        &mut self,
        ctx: &egui::Context,
        name: &str,
    ) -> Result<(), String> {
        let loaded = self.loaded.as_ref().ok_or("No map is loaded")?;
        let roof = loaded.roof_name().map(str::to_owned);
        let document = loaded
            .document
            .with_other_storage(name)
            .map_err(|e| e.to_string())?;
        let palettes = self.palettes_for_open(document.storage());
        // On first use, import colors from the project. When the format has a previous
        // session, restore it with its edits.
        let initialize_palettes = self.inactive_palettes.is_none();
        let mut warnings = Vec::new();
        let mut candidate = Loaded::prepare_assets(
            document,
            name,
            palettes,
            &ClassicGraphicsOptions {
                roof,
                ..self.graphics_options()
            },
            self.bank_order,
            self.allow_512,
        )
        .map_err(|e| e.to_string())?;
        if !initialize_palettes {
            candidate.palette_plan = None;
        } else if !candidate.resolve_imports(&mut warnings)? {
            return Err("Resolve the pending palette edits before changing tilesets".into());
        }
        if let Err(message) = candidate.load_editor_data() {
            warnings.push(message);
        }
        let textures = self.finish_assets(&mut candidate, ctx)?;
        // The map, script and their histories stay active during a tileset change.
        let loaded = self.loaded.as_mut().expect("validated active document");
        *loaded = Loaded {
            events: loaded.events.take(),
            event_warning: loaded.event_warning.take(),
            recent_path: loaded.recent_path.take(),
            trailing_blocks: loaded.trailing_blocks,
            roof_layout: loaded.roof_layout,
            ..candidate
        };
        self.history.palettes_saved();
        self.layers.reset();
        self.replace_block_textures(textures);
        self.block_form = None;
        self.tileset_form = None;
        self.palette_form = None;
        if !warnings.is_empty() {
            self.open_palette_warning = Some(warnings.join("\n\n"));
        }
        Ok(())
    }
}
