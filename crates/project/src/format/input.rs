//! Use the same project search for format selection and decoding.
use super::*;
use crate::{
    MapDestination, MapDocument, MapOpenReport, OpenOptions, attributed,
    file_io::read_resolved,
    map_document::{MAX_MAP_BYTES, resolve_source},
};

/// One confirmed input. Prepare it after the user selects the map and tileset.
/// Pass it directly to the loader. Do not keep this metadata between commands.
pub struct MapInput {
    selected: PathBuf,
    source: PathBuf,
    project: Option<ProjectRoot>,
    detection: DetectedFormat,
}

/// A map and its count of trailing blocks. The variant identifies the file rules.
#[must_use]
#[derive(Debug)]
pub enum OpenedMap {
    /// The project uses a palette per tile or monochrome graphics.
    Classic(MapOpenReport),
    /// The project uses separate attributes for each occurrence of a tile.
    Attributed(attributed::MapOpenReport),
}

impl MapInput {
    /// Read the current project metadata and validate a warp or connection, if specified.
    /// Use the project tileset when `tileset` is absent.
    ///
    /// # Errors
    /// Return an error for invalid input, a changed association, or inconsistent format evidence.
    pub fn prepare(
        map: &Path,
        root: Option<&Path>,
        target: Option<&MapDestination>,
        tileset: Option<&str>,
    ) -> Result<Self, FormatDetectionError> {
        let source = resolve_source(map)?;
        let inspection = MapInspection::read_target(&source, root, target)?;
        let project = inspection.discovered.project.clone();
        let detection = inspection.detect(tileset)?;
        MapDocument::validate_source(map, &source, detection.format())?;
        Ok(Self {
            selected: map.to_owned(),
            source,
            project,
            detection,
        })
    }

    /// File format, metadata and evidence from this search.
    pub fn detection(&self) -> &DetectedFormat {
        &self.detection
    }

    /// Read the map bytes once. Report trailing block IDs before the caller accepts the map.
    ///
    /// # Errors
    /// Return an error for a different physical path, invalid map bytes or incorrect dimensions.
    pub fn open(self, options: &OpenOptions) -> Result<OpenedMap, ProjectError> {
        if resolve_source(&self.selected)? != self.source {
            return Err(ProjectError::Conflict(self.selected));
        }
        if let Some(project) = &self.project {
            project.verify()?;
        }
        let bytes = read_resolved(&self.source, MAX_MAP_BYTES)?;
        let rules = self.detection.format();
        let report = MapDocument::decode_input(
            self.source,
            bytes,
            options,
            true,
            rules,
            self.project,
            self.detection.metadata,
        )?;
        Ok(match rules {
            ProjectFormat::Master => OpenedMap::Classic(report),
            ProjectFormat::PlusPlus => OpenedMap::Attributed(attributed::MapOpenReport {
                document: attributed::MapDocument::from_inner(report.document),
                trailing_blocks: report.trailing_blocks,
            }),
        })
    }
}
