//! Pinned master/plusplus Main_Window::open_map/load_palettes/load_roof_colors.
//! LGPL-3.0-only; path/import rules follow the explicit document entry point.
//! Explicit session transitions let GUI and headless callers make the same import decisions.
use crate::{
    ClassicGraphicsOptions, MapDocument, PaletteDocument, ProjectError, RoofPaletteLayout,
    asset_paths::ProjectRoot,
};
use polished_map_core::PaletteSet;
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
};

/// Keep the user's spelling for prompts (especially Windows UNC paths).
/// All lookup and loading uses the directory selected when the map opened.
#[derive(Clone, Debug)]
struct ImportPath {
    source: PathBuf,
    display: PathBuf,
}

impl ImportPath {
    fn new(doc: &MapDocument, project: &ProjectRoot, source: PathBuf) -> Self {
        let display = doc
            .metadata()
            .root
            .as_ref()
            .and_then(|root| {
                source
                    .strip_prefix(project.path())
                    .ok()
                    .map(|tail| root.join(tail))
            })
            .unwrap_or_else(|| source.clone());
        Self { source, display }
    }
}

/// Project table and map group selected for a roof-color overlay. A prompt
/// may delay loading, so the path is checked when the colors are applied.
#[derive(Clone, Debug)]
pub struct RoofColorImport {
    project: ProjectRoot,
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
            path: ImportPath::new(doc, project, crate::roof_palette_path(project.path())),
            group: doc.metadata().group,
            layout,
        }
    }

    /// Table name for the import prompt. Loading checks the destination again.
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
        missing_ok: bool,
    },
    Select {
        automatic: Option<PaletteSet>,
        explicit: Option<PaletteSet>,
    },
    Roof(RoofColorImport),
}

/// Ordered default/special imports, contextual selection, then roof colors.
/// Inspect `next_import_path` before each step to request consent for edited colors.
/// Skipping an import preserves its edited flag; accepting a palette file clears
/// it even if the default file is absent. Roof overlays never clear that flag.
#[derive(Clone, Debug)]
pub struct MapPalettePlan {
    project: ProjectRoot,
    steps: VecDeque<Step>,
    rules: crate::discovery::Rules,
    prefer_custom: bool,
}

impl MapPalettePlan {
    /// Prepare contextual imports using the map’s discovery rules.
    ///
    /// # Errors
    /// Rejects invalid tileset names, missing project roots, or path-resolution errors.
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
        let path = default_paths
            .iter()
            .find(|p| p.is_file())
            .unwrap_or(&default_paths[1])
            .clone();
        let mut steps = VecDeque::from([Step::File {
            path: ImportPath::new(doc, &project, path),
            missing_ok: true,
        }]);
        if options.special_palettes {
            let gfx = crate::graphics::graphics_directory(root, tileset, doc.rules())?;
            let base = tileset.split('.').next().unwrap_or(tileset);
            let mut paths = Vec::new();
            if doc.has_backing_file() {
                paths.push(doc.path().with_extension("pal"));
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
                    path: ImportPath::new(doc, &project, path),
                    missing_ok: false,
                });
            }
        }
        let indoor = matches!(metadata.environment.as_str(), "INDOOR" | "GATE" | "3" | "6");
        // A specific time wins even in an indoor environment.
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
    /// Whether all import and automatic-selection steps have been processed.
    pub fn is_finished(&self) -> bool {
        self.steps.is_empty()
    }
    /// GUI opens warn and continue when optional roof colors cannot be read.
    /// Other callers can keep the error or explicitly skip this step.
    pub fn next_is_roof_colors(&self) -> bool {
        matches!(self.steps.front(), Some(Step::Roof(_)))
    }
    pub(crate) fn missing_roof_colors(&self) -> bool {
        matches!(self.steps.front(), Some(Step::Roof(source)) if !source.path.source.is_file())
    }

    /// Selected path for a prompt, or `None` for contextual selection or a finished plan.
    pub fn next_import_path(&self) -> Option<&Path> {
        match self.steps.front() {
            Some(Step::File { path, .. }) => Some(&path.display),
            Some(Step::Roof(source)) => Some(source.path()),
            _ => None,
        }
    }
    /// Advance one step. `load=false` skips only file/roof imports; automatic
    /// selection always runs. Failure changes neither the document nor the plan.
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
            Step::File { path, missing_ok } if load => {
                let path = &path.source;
                if *missing_ok && !path.try_exists().map_err(|e| ProjectError::io(path, e))? {
                    draft.accept_missing_import();
                } else {
                    self.prefer_custom |= self
                        .project
                        .resolve(path)
                        .and_then(|resolved| draft.load_resolved(resolved, self.rules))
                        .map_err(|error| {
                            if *missing_ok {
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
