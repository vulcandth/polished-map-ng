//! Prepare a complete document off-thread before committing any editor state.
//! Shared Open/New orchestration retains the pinned storage adapters' semantics.
use super::*;
use polished_map_core::attributed::BankOrder;
use polished_map_project::{MapMetadata, ProjectError};

pub(super) struct LoadSettings {
    pub graphics: MasterGraphicsOptions,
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
        let metadata = if self.unified {
            polished_map_project::discover_unified_map(&self.path, root)
        } else {
            self.storage.discover_map(&self.path, root)
        }
        .unwrap_or_default();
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
}

impl Loaded {
    pub(super) fn open(
        form: OpenForm,
        palettes: documents::PaletteDocument,
        settings: LoadSettings,
    ) -> LoadResult {
        let roof_layout = Some(settings.graphics.roof_layout);
        let selected_tileset = form.unified.then(|| form.tileset.clone());
        let mut loaded = match (form.storage, palettes) {
            (documents::Storage::Classic, documents::PaletteDocument::Classic(palettes)) => {
                Self::open_classic(form, palettes, settings.graphics, settings.auto_events)
                    .map_err(|e| e.to_string())
            }
            (documents::Storage::Attributed, documents::PaletteDocument::Attributed(palettes)) => {
                let options = settings.graphics;
                Self::open_attributed(
                    form,
                    palettes,
                    polished_map_project::attributed::PaletteOptions {
                        dark_theme: options.dark_theme,
                        special_palettes: options.special_palettes,
                        roof_colors: options.roof_colors,
                        roof_layout: options.roof_layout,
                        ..Default::default()
                    },
                    settings.bank_order,
                    settings.auto_events,
                )
            }
            _ => Err("Map storage and palette session do not match".into()),
        }?;
        // Open/New may explicitly correct missing or stale metadata. Commit the
        // same selected context as the assets, including unsaved new documents.
        if let Some(name) = selected_tileset.filter(|name| !name.is_empty()) {
            loaded
                .document
                .select_tileset(&name)
                .map_err(|e| e.to_string())?;
        }
        loaded.roof_layout = roof_layout;
        Ok(loaded)
    }

    fn open_classic(
        form: OpenForm,
        palettes: polished_map_project::PaletteDocument,
        mut options: MasterGraphicsOptions,
        auto_events: bool,
    ) -> Result<Self, ProjectError> {
        let root = PathBuf::from(&form.root);
        let report = if form.new_map {
            polished_map_project::MapOpenReport {
                document: if form.unified {
                    MapDocument::new_unified_map(&root, form.width, form.height)?
                } else {
                    MapDocument::new_map(&root, form.width, form.height)?
                },
                trailing_blocks: 0,
            }
        } else {
            let open = if form.unified {
                MapDocument::open_unified_in_project_with_report
            } else {
                MapDocument::open_in_project_with_report
            };
            open(&form.path, &form.dimensions(), Some(&root)).map_err(|e| form.size_error(e))?
        };
        let name = form.tileset_name(report.document.metadata())?;
        options.allow_256 = form.allow_256;
        options.roof = (!form.roof.is_empty()).then(|| form.roof.clone());
        let begin = if form.unified {
            MasterTilesetDocument::begin_unified_for_map
        } else {
            MasterTilesetDocument::begin_for_map
        };
        let (tileset, plan) = begin(&report.document, name, &options, &palettes)?;
        let blocks = BlocksetDocument::open_in_project(&root, name)?;
        let graphics = tileset.graphics(blocks.blockset())?;
        let document = report.document.into();
        let (events, event_warning) =
            event_workflows::auto_load_events(&document, auto_events, form.unified);
        Ok(Self {
            roof_layout: None,
            recent_path: (!form.new_map).then_some(form.path),
            trailing_blocks: report.trailing_blocks,
            document,
            graphics: graphics.into(),
            events,
            event_warning,
            palette_plan: Some(documents::PalettePlan::Classic(plan)),
            attributed_assets: None,
            blockset: Some(blocks),
            tileset: Some(tileset),
            allow_256: form.allow_256,
        })
    }
}
