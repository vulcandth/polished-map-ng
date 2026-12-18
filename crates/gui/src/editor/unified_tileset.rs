//! Asset-model changes preserve the byte map and event histories. Prepare and
//! render everything before changing active storage or palette caches.
use super::*;

impl Editor {
    pub(super) fn change_storage_tileset(
        &mut self,
        ctx: &egui::Context,
        name: &str,
        storage: documents::Storage,
    ) -> Result<(), String> {
        let loaded = self.loaded.as_ref().ok_or("No map is loaded")?;
        loaded.tileset_location().ok_or("No tileset is loaded")?;
        let roof = loaded.roof_name().map(str::to_owned);
        let document = loaded
            .document
            .with_storage(storage, name)
            .map_err(|e| e.to_string())?;
        let palettes = self.palettes_for_open(storage);
        // First use of this model imports project colors. Returning to a cached
        // model retains its full session, including edits, as Change Tileset does.
        let initialize_palettes = self.inactive_palettes.is_none();
        let mut warnings = Vec::new();
        let mut candidate = Loaded::prepare_assets(
            document,
            name,
            palettes,
            &MasterGraphicsOptions {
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
        let textures = self.finish_assets(&mut candidate, ctx)?;
        // The map, script and their histories stay active during a tileset change.
        let loaded = self.loaded.as_mut().expect("validated active document");
        loaded.allow_256 = candidate.allow_256;
        loaded.document = candidate.document;
        loaded.graphics = candidate.graphics;
        self.history.palettes_saved();
        loaded.tileset = candidate.tileset;
        loaded.blockset = candidate.blockset;
        loaded.attributed_assets = candidate.attributed_assets;
        loaded.palette_plan = None;
        self.textures = textures;
        self.block_form = None;
        self.tileset_form = None;
        self.palette_form = None;
        if !warnings.is_empty() {
            self.open_palette_warning = Some(warnings.join("\n\n"));
        }
        Ok(())
    }
}
