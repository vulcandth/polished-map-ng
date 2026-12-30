//! Project and map detection for Open and New in the two formats.
use super::*;
use polished_map_project::{
    DetectedFormat, FormatDetectionError, MapInput, MapInspection, ProjectError,
};
use std::path::Path;

impl OpenForm {
    pub(in crate::editor) fn ready(&self) -> bool {
        self.recovery.is_none()
            && self.root == self.choices_root
            && self.detection_error.is_none()
            && self
                .tilesets
                .iter()
                .any(|choice| choice.name == self.tileset)
    }

    pub(in crate::editor) fn refresh_choices(&mut self) -> Result<(), ProjectError> {
        self.recovery = recovery::Review::begin(Path::new(&self.root))?;
        if self.recovery.is_some() {
            return Ok(());
        }
        self.read_choices()
    }

    pub(in crate::editor) fn read_choices(&mut self) -> Result<(), ProjectError> {
        let root = Path::new(&self.root);
        let inspection = MapInspection::read_target(
            &self.detection_path(),
            Some(root),
            self.destination.as_ref(),
        )?;
        // Only New can select the first item by default if the map has no hint.
        let selected = if self.new_map {
            inspection
                .tilesets()
                .first()
                .map(|choice| choice.name.clone())
        } else {
            inspection.metadata().tileset.clone()
        };
        let choices = inspection.tilesets().to_vec();
        let dimensions = inspection.metadata().dimensions;
        let detection = match inspection.detect(selected.as_deref()) {
            Err(FormatDetectionError::Project(error)) if !self.new_map => return Err(error),
            result => result,
        };
        self.tileset = selected.unwrap_or_default();
        self.tilesets = choices;
        self.roofs = polished_map_project::list_roofs(root)?;
        self.roof.clear();
        self.sizes = (!self.new_map)
            .then(|| polished_map_project::inspect_map_sizes(&self.path, dimensions))
            .transpose()?;
        if let Some(sizes) = &self.sizes {
            (self.width, self.height) = sizes.dimensions();
        }
        self.choices_root = self.root.clone();
        match polished_map_project::infer_roof_palette_layout(root) {
            Ok(Some(layout)) => {
                self.roof_layout = Some(layout);
                self.roof_layout_note =
                    "Roof palettes detected from the project table; override if needed.".into();
            }
            Ok(None) => {
                self.roof_layout_note =
                    "Roof palette layout is not unambiguous; check the selected setting.".into()
            }
            Err(error) => self.roof_layout_note = format!("Could not infer roof palettes: {error}"),
        }
        self.apply_detection(detection.as_ref());
        Ok(())
    }

    fn detection_path(&self) -> std::path::PathBuf {
        if self.new_map {
            self.path.with_extension("")
        } else {
            self.path.clone()
        }
    }

    pub(in crate::editor) fn resolve_storage(&mut self) {
        let detection = MapInspection::read_target(
            &self.detection_path(),
            Some(Path::new(&self.root)),
            self.destination.as_ref(),
        )
        .map_err(FormatDetectionError::from)
        .and_then(|scan| scan.detect((!self.tileset.is_empty()).then_some(self.tileset.as_str())));
        self.apply_detection(detection.as_ref());
    }

    pub(in crate::editor) fn confirm_input(&mut self) -> Option<MapInput> {
        if self.new_map {
            self.resolve_storage();
            return None;
        }
        let result = MapInput::prepare(
            &self.path,
            Some(Path::new(&self.root)),
            self.destination.as_ref(),
            (!self.tileset.is_empty()).then_some(self.tileset.as_str()),
        );
        self.apply_detection(result.as_ref().map(MapInput::detection));
        result.ok()
    }

    fn apply_detection(&mut self, detection: Result<&DetectedFormat, &FormatDetectionError>) {
        match detection {
            Ok(detected) => {
                self.storage = detected.format().attribute_storage();
                self.detected_context = match self.storage {
                    documents::Storage::BlockOccurrences => {
                        "Per-block attributes · 512-tile capacity (Polished Crystal style)"
                    }
                    documents::Storage::TilePaletteMap
                        if detected.evidence().iter().any(|e| {
                            e.kind == polished_map_project::FormatEvidenceKind::PaletteMap
                        }) =>
                    {
                        "Tile palette map · 256-tile capacity (pokecrystal style)"
                    }
                    documents::Storage::TilePaletteMap => {
                        "Monochrome tiles · 256-tile capacity (pokered style)"
                    }
                }
                .into();
                self.detection_error = if self.tileset.is_empty() {
                    Some("Choose a tileset for this shared map.".into())
                } else {
                    None
                };
            }
            Err(error) => {
                self.detected_context.clear();
                self.detection_error = Some(error.to_string());
            }
        }
    }
}
