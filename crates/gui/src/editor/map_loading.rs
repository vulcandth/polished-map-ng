//! Prepare a complete document on a worker thread. Open and New use the same steps with the
//! adapter for each format.
use super::*;
use polished_map_core::attributed::BankOrder;
use polished_map_project::{MapMetadata, ProjectError};

/// File access to real projects can take several seconds through a WSL share.
/// Step the editor while its worker runs. Wait for an idle frame only after the
/// worker stops. The caller checks errors and any pending confirmation.
#[cfg(test)]
#[track_caller]
pub(super) fn wait_for_load(h: &mut egui_kittest::Harness<'_, Editor>) {
    wait_for_project_worker(h, "map load", |editor| editor.loading.is_none());
}

/// Map loads and graphics previews can read the same files on a network share.
#[cfg(test)]
#[track_caller]
pub(super) fn wait_for_project_worker(
    h: &mut egui_kittest::Harness<'_, Editor>,
    worker: &str,
    ready: impl Fn(&Editor) -> bool,
) {
    use std::time::{Duration, Instant};

    let start = Instant::now();
    while !ready(h.state()) {
        assert!(
            start.elapsed() < Duration::from_secs(60),
            "{worker} timed out"
        );
        std::thread::sleep(Duration::from_millis(5));
        h.step();
    }
    h.run();
}

pub(super) struct LoadSettings {
    pub graphics: ClassicGraphicsOptions,
    pub bank_order: BankOrder,
    pub auto_events: bool,
}

pub(super) fn size_message(
    path: &std::path::Path,
    metadata: &MapMetadata,
    (w, h): (u16, u16),
    count: usize,
) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let unit = if count == 1 { "block" } else { "blocks" };
    let mut message = format!(
        "{name} contains {count} decoded {unit}. The selected {w} × {h} dimensions require {}.",
        usize::from(w) * usize::from(h)
    );
    if let (Some(source), Some((width, height))) =
        (&metadata.dimensions_source, metadata.dimensions)
    {
        let relative = metadata
            .root
            .as_deref()
            .and_then(|root| source.strip_prefix(root).ok())
            .unwrap_or(source);
        if source == path {
            message.push_str(&format!(" The filename specifies {width} × {height}."));
        } else {
            message.push_str(&format!(
                " {} declares {width} × {height}. Update that declaration if the map was resized.",
                relative.display()
            ));
        }
    }
    message.push_str(" Choose the intended dimensions in Map Options.");
    message
}

impl OpenForm {
    pub(super) fn size_error(&self, error: ProjectError) -> ProjectError {
        let ProjectError::Map(polished_map_core::MapError::Length { actual, .. }) = error else {
            return error;
        };
        let root = Some(std::path::Path::new(&self.root));
        let metadata = polished_map_project::discover_map(&self.path, root).unwrap_or_default();
        let discovered = metadata.dimensions.unwrap_or_default();
        let opts = self.dimensions();
        ProjectError::Format {
            path: self.path.clone(),
            message: size_message(
                &self.path,
                &metadata,
                (
                    opts.width.unwrap_or(discovered.0),
                    opts.height.unwrap_or(discovered.1),
                ),
                actual,
            ),
        }
    }
    pub(super) fn dimensions(&self) -> OpenOptions {
        OpenOptions {
            width: (self.width != 0).then_some(self.width),
            height: (self.height != 0).then_some(self.height),
        }
    }

    pub(super) fn tileset_name<'a>(
        &'a self,
        metadata: &'a MapMetadata,
    ) -> Result<&'a str, ProjectError> {
        if self.tileset.is_empty() {
            metadata
                .tileset
                .as_deref()
                .ok_or_else(|| ProjectError::Format {
                    path: self.path.clone(),
                    message: "Choose a tileset".into(),
                })
        } else {
            Ok(&self.tileset)
        }
    }

    fn read_document(
        &self,
        root: &std::path::Path,
    ) -> Result<(documents::MapDocument, usize), ProjectError> {
        use documents::Storage;
        use polished_map_project::attributed;
        let document = match (self.storage, self.new_map) {
            (Storage::TilePaletteMap, true) => (
                MapDocument::new_map(root, self.width, self.height)?.into(),
                0,
            ),
            (Storage::BlockOccurrences, true) => (
                attributed::MapDocument::new_map(root, self.width, self.height)?.into(),
                0,
            ),
            (Storage::TilePaletteMap, false) => {
                let report = MapDocument::open_in_project_with_report(
                    &self.path,
                    &self.dimensions(),
                    Some(root),
                )
                .map_err(|e| self.size_error(e))?;
                (report.document.into(), report.trailing_blocks)
            }
            (Storage::BlockOccurrences, false) => {
                let report = attributed::MapDocument::open_in_project_with_report(
                    &self.path,
                    &self.dimensions(),
                    Some(root),
                )
                .map_err(|e| self.size_error(e))?;
                (report.document.into(), report.trailing_blocks)
            }
        };
        Ok(document)
    }
}

impl Loaded {
    // A missing or unreadable list of constants affects only suggestions.
    // The user can open maps, change tilesets and edit expressions.
    pub(super) fn collision_suggestions(
        root: &std::path::Path,
    ) -> polished_map_project::CollisionCatalog {
        polished_map_project::CollisionCatalog::discover(root).unwrap_or_default()
    }

    pub(super) fn open(
        form: OpenForm,
        palettes: documents::PaletteDocument,
        settings: LoadSettings,
    ) -> LoadResult {
        let root = std::path::Path::new(&form.root);
        let roof_layout = Some(settings.graphics.roof_layout);
        let auto_events = settings.auto_events;
        let (document, trailing) = form.read_document(root).map_err(|e| e.to_string())?;
        let name = form
            .tileset_name(document.metadata())
            .map_err(|e| e.to_string())?
            .to_owned();
        let mut options = settings.graphics;
        options.allow_256 = form.allow_256;
        options.roof = (!form.roof.is_empty()).then(|| form.roof.clone());
        let mut loaded = Self::prepare_assets(
            document,
            &name,
            palettes,
            &options,
            settings.bank_order,
            form.allow_512,
        )
        .map_err(|e| e.to_string())?;
        loaded.trailing_blocks = trailing;
        loaded.recent_path = (!form.new_map).then_some(form.path);
        (loaded.events, loaded.event_warning) =
            event_workflows::auto_load_events(&loaded.document, auto_events);
        match map_layers::Data::load(&loaded.document) {
            Ok(layers) => loaded.layers = layers,
            Err(e) => {
                let mut msg = loaded
                    .event_warning
                    .take()
                    .map_or_else(String::new, |m| format!("{m}\n\n"));
                msg.push_str(&format!("Palette swaps are unavailable.\n{e}"));
                loaded.event_warning = Some(msg);
            }
        }
        // Use the options that the user confirmed for the document and its assets. Include new
        // maps without a file.
        if !form.tileset.is_empty() {
            loaded
                .document
                .select_tileset(&form.tileset)
                .map_err(|e| e.to_string())?;
        }
        loaded.roof_layout = roof_layout;
        Ok(loaded)
    }

    /// Prepare the assets for Open, New or a change of format.
    /// Replace the active document only after the imports and rendering succeed.
    pub(super) fn prepare_assets(
        document: documents::MapDocument,
        name: &str,
        palettes: documents::PaletteDocument,
        options: &ClassicGraphicsOptions,
        order: BankOrder,
        allow_512: bool,
    ) -> Result<Self, ProjectError> {
        use documents::{MapDocument, PaletteDocument, PalettePlan};
        use polished_map_project::attributed;
        let root = document.as_ref().project_root()?;
        let (graphics, tileset, blockset, attributed_assets, plan) = match (&document, palettes) {
            (MapDocument::Classic(doc), PaletteDocument::Classic(palettes)) => {
                let (tiles, plan) =
                    ClassicTilesetDocument::begin_for_map(doc, name, options, &palettes)?;
                let blocks = BlocksetDocument::open_in_project(root, name)?;
                let graphics = tiles.graphics(blocks.blockset())?.into();
                (
                    graphics,
                    Some(tiles),
                    Some(blocks),
                    None,
                    PalettePlan::Classic(plan),
                )
            }
            (MapDocument::Attributed(doc), PaletteDocument::Attributed(palettes)) => {
                let plan = attributed::MapPalettePlan::for_map(
                    doc,
                    name,
                    &attributed::PaletteOptions {
                        palette: options.palette,
                        special_palettes: options.special_palettes,
                        roof_colors: options.roof_colors,
                        roof_layout: options.roof_layout,
                        ..Default::default()
                    },
                )?;
                let assets = attributed_assets::AttributedAssets::open(
                    root,
                    name,
                    options.roof.as_deref(),
                    palettes,
                    order,
                    allow_512,
                )?;
                (
                    assets.render_inputs().graphics(),
                    None,
                    None,
                    Some(assets),
                    PalettePlan::Attributed(plan),
                )
            }
            _ => {
                return Err(ProjectError::Format {
                    path: document.path().into(),
                    message: "Map storage and palette session do not match".into(),
                });
            }
        };
        Ok(Self {
            layers: Default::default(),
            collision_catalog: Self::collision_suggestions(root),
            roof_layout: None,
            recent_path: None,
            trailing_blocks: 0,
            document,
            graphics,
            events: None,
            event_warning: None,
            palette_plan: Some(plan),
            attributed_assets,
            blockset,
            allow_256: tileset.as_ref().is_some_and(|t| t.allow_256()),
            tileset,
        })
    }
}
