//! Palette import steps from `Main_Window::{open_map,load_palettes,load_roof_colors}`.
//! LGPL-3.0-only.
//! The document format determines the search and import rules. GUI and headless clients can
//! make the same decisions.
use crate::{
    ClassicGraphicsOptions, MapDocument, PaletteDocument, ProjectError, RoofPaletteLayout,
    asset_paths::ProjectRoot,
};
use polished_map_core::PaletteSet;
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
};

/// Use the path that the user selected for prompts, including Windows UNC paths.
/// Use the directory from the map open operation for file access.
#[derive(Clone, Debug)]
struct ImportPath {
    source: PathBuf,
    display: PathBuf,
}

impl ImportPath {
    fn new(doc: &MapDocument, project: &ProjectRoot, source: PathBuf) -> Self {
        let display = project.display_path(&source, doc.metadata().root.as_deref());
        Self { source, display }
    }
}

/// Project table and map group for roof colors. Validate the path when the import runs because
/// a prompt can delay it.
#[derive(Clone, Debug)]
pub struct RoofColorImport {
    pub(crate) project: ProjectRoot,
    path: ImportPath,
    pub(crate) group: usize,
    pub(crate) layout: RoofPaletteLayout,
}

impl RoofColorImport {
    /// Prepare a manual import, including for indoor or monochrome maps.
    ///
    /// # Errors
    /// The map must belong to a project and have a known map group.
    pub fn for_map(
        map: &impl AsRef<MapDocument>,
        layout: RoofPaletteLayout,
    ) -> Result<Self, ProjectError> {
        let doc = map.as_ref();
        let group = doc.metadata().group;
        if group == 0 {
            return Err(ProjectError::Format {
                path: doc.path().into(),
                message: "The map's group is unknown!".into(),
            });
        }
        Ok(Self::new(doc, doc.project()?, layout))
    }

    fn new(doc: &MapDocument, project: &ProjectRoot, layout: RoofPaletteLayout) -> Self {
        Self {
            project: project.clone(),
            path: ImportPath::new(
                doc,
                project,
                project.config().paths.roofs.as_ref().map_or_else(
                    || crate::roof_palette_path(project.path()),
                    |p| project.path().join(p),
                ),
            ),
            group: doc.metadata().group,
            layout,
        }
    }

    /// Table name for the prompt. The importer checks the source path again.
    pub fn path(&self) -> &Path {
        &self.path.display
    }

    pub(crate) fn resolve(&self) -> Result<PathBuf, ProjectError> {
        self.project.resolve(&self.path.source)
    }
}

#[derive(Clone, Debug)]
enum Step {
    File {
        path: ImportPath,
        background: bool,
        missing_ok: bool,
    },
    Select {
        automatic: Option<PaletteSet>,
        explicit: Option<PaletteSet>,
    },
    Roof(RoofColorImport),
}

/// Import default and special palettes, select the set and apply roof colors in that order.
/// Examine [`Self::next_import_path`] before each step to decide when to ask about edited
/// colors.
///
/// If you skip an import, the modified state stays unchanged. An accepted palette step clears
/// it even if the optional default file is absent.
/// Roof colors leave that state unchanged.
#[derive(Clone, Debug)]
pub struct MapPalettePlan {
    project: ProjectRoot,
    steps: VecDeque<Step>,
    rules: crate::discovery::Rules,
    prefer_custom: bool,
}

impl MapPalettePlan {
    /// Prepare the palette imports for the map.
    ///
    /// # Errors
    /// Rejects invalid tileset names, missing project roots and path errors.
    pub fn for_map(
        doc: &MapDocument,
        tileset: &str,
        options: &ClassicGraphicsOptions,
    ) -> Result<Self, ProjectError> {
        crate::graphics::validate_tileset(doc.path(), tileset)?;
        let metadata = doc.metadata();
        let project = doc.project()?.clone();
        let root = project.path();
        let default_paths = [
            root.join("gfx/tilesets/bg_tiles.pal"),
            root.join("tilesets/bg.pal"),
        ];
        let path = project.config().paths.background.as_ref().map_or_else(
            || {
                default_paths
                    .iter()
                    .find(|p| p.is_file())
                    .unwrap_or(&default_paths[1])
                    .clone()
            },
            |p| root.join(p),
        );
        let mut steps = VecDeque::from([Step::File {
            background: true,
            path: ImportPath::new(doc, &project, path),
            missing_ok: project.config().paths.background.is_none(),
        }]);
        if options.special_palettes {
            let gfx = crate::graphics::graphics_directory(&project, tileset, doc.rules())?;
            let base = tileset.split('.').next().unwrap_or(tileset);
            let mut paths = Vec::new();
            if doc.has_backing_file() {
                paths.push(project.adjacent_asset(doc.path(), "pal"));
            }
            if !metadata.landmark.is_empty() && !metadata.landmark.contains(['/', '\\']) {
                paths.push(gfx.join(format!("{}.pal", metadata.landmark)));
            }
            paths.extend([
                gfx.join(format!("{tileset}.pal")),
                gfx.join(format!("{base}.pal")),
            ]);
            if let Some(path) = paths.into_iter().find(|p| p.is_file()) {
                steps.push_back(Step::File {
                    background: false,
                    path: ImportPath::new(doc, &project, path),
                    missing_ok: false,
                });
            }
        }
        let indoor = matches!(metadata.environment.as_str(), "INDOOR" | "GATE" | "3" | "6");
        // An explicit time takes priority even on an indoor map.
        let automatic = match metadata.palette.as_str() {
            "PALETTE_NITE" | "PALETTE_DARK" | "2" | "4" => Some(PaletteSet::Nite),
            "PALETTE_MORN" | "3" => Some(PaletteSet::Morn),
            "PALETTE_DAY" | "1" => Some(PaletteSet::Day),
            _ if indoor => Some(PaletteSet::Indoor),
            // An automatic outdoor destination retains the user's choice.
            _ => None,
        };
        steps.push_back(Step::Select {
            automatic,
            explicit: options.palette,
        });
        if options.roof_colors && !options.monochrome && metadata.has_outdoor_roof_group() {
            steps.push_back(Step::Roof(RoofColorImport::new(
                doc,
                &project,
                options.roof_layout,
            )));
        }
        Ok(Self {
            project,
            steps,
            rules: doc.rules(),
            // Only a destination that supplies its own colors forces Custom.
            prefer_custom: false,
        })
    }
    /// True if the plan has completed all import and selection steps.
    pub fn is_finished(&self) -> bool {
        self.steps.is_empty()
    }
    /// The editor warns and continues if it cannot read optional roof colors. Other callers
    /// can return the error or skip the step.
    pub fn next_is_roof_colors(&self) -> bool {
        matches!(self.steps.front(), Some(Step::Roof(_)))
    }
    pub(crate) fn missing_roof_colors(&self) -> bool {
        matches!(self.steps.front(), Some(Step::Roof(source)) if !source.path.source.is_file())
    }

    /// Path for the next import. `None` can indicate automatic selection or the end of the
    /// plan.
    pub fn next_import_path(&self) -> Option<&Path> {
        match self.steps.front() {
            Some(Step::File { path, .. }) => Some(&path.display),
            Some(Step::Roof(source)) => Some(source.path()),
            _ => None,
        }
    }
    /// Run one step. If `load` is false, skip the file or roof import. Automatic selection
    /// still runs.
    ///
    /// # Errors
    /// A read or format error leaves the document and plan unchanged.
    pub fn advance(
        &mut self,
        palettes: &mut PaletteDocument,
        load: bool,
    ) -> Result<(), ProjectError> {
        let Some(step) = self.steps.front() else {
            return Ok(());
        };
        let mut draft = palettes.clone();
        match step {
            Step::File {
                path,
                missing_ok,
                background,
            } if load => {
                let path = &path.source;
                if *missing_ok && !path.try_exists().map_err(|e| ProjectError::io(path, e))? {
                    draft.accept_missing_import();
                } else {
                    self.prefer_custom |= self
                        .project
                        .resolve(path)
                        .and_then(|resolved| {
                            draft.load_resolved(
                                resolved,
                                self.rules,
                                if *background {
                                    self.project.config().background_sets.as_deref()
                                } else {
                                    None
                                },
                            )
                        })
                        .map_err(|error| {
                            if *background {
                                error
                            } else {
                                ProjectError::AutomaticSpecialPalette(Box::new(error))
                            }
                        })?;
                }
            }
            Step::Select {
                automatic,
                explicit,
            } => {
                draft.select(explicit.unwrap_or_else(|| {
                    if self.prefer_custom && draft.selected() == PaletteSet::Custom {
                        PaletteSet::Custom
                    } else {
                        automatic.unwrap_or(draft.selected())
                    }
                }));
            }
            Step::Roof(source) if load => draft.load_project_roof_colors(source)?,
            _ => {}
        }
        *palettes = draft;
        self.steps.pop_front();
        Ok(())
    }
}
