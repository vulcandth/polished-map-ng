//! Storage-specific GUI adapters over common map, palette, event and render APIs.
//! LGPL-3.0-only; adapted from the pinned Main_Window/map-events implementations.
//! The owning document fixes its parsing and persistence rules. Application
//! identity belongs to `application`; an uncommitted picker cannot change storage.
use polished_map_core::Map;
pub(super) use polished_map_project::EventDocument;
use polished_map_project::{MapMetadata, ProjectError, ProjectFormat, attributed};
use std::path::{Path, PathBuf};

mod graphics;
pub(super) use graphics::MapGraphics;
mod palettes;
pub(super) use palettes::{PaletteDocument, PaletteRef};

pub(super) fn block_textures(
    ctx: &crate::editor::egui::Context,
    graphics: &MapGraphics,
) -> Result<Vec<crate::editor::egui::TextureHandle>, String> {
    (0..graphics.block_count())
        .map(|id| {
            let rgb = graphics.render_block(id as u8).map_err(|e| e.to_string())?;
            Ok(ctx.load_texture(
                format!("block-{id}"),
                crate::editor::egui::ColorImage::from_rgb([32, 32], &rgb.pixels),
                crate::editor::egui::TextureOptions::NEAREST,
            ))
        })
        .collect()
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
/// Storage model of the open document.
pub(super) enum Storage {
    #[default]
    Classic,
    Attributed,
}
impl From<ProjectFormat> for Storage {
    fn from(format: ProjectFormat) -> Self {
        match format {
            ProjectFormat::Master => Self::Classic,
            ProjectFormat::PlusPlus => Self::Attributed,
        }
    }
}

impl Storage {
    fn format(self) -> ProjectFormat {
        match self {
            Self::Classic => ProjectFormat::Master,
            Self::Attributed => ProjectFormat::PlusPlus,
        }
    }

    pub fn extension(self) -> &'static str {
        self.format().binary_extensions()[0]
    }
}

pub(super) enum PalettePlan {
    Classic(polished_map_project::MapPalettePlan),
    Attributed(attributed::MapPalettePlan),
}
impl PalettePlan {
    pub fn steps(&self) -> &polished_map_project::MapPalettePlan {
        match self {
            Self::Classic(plan) => plan,
            Self::Attributed(plan) => plan.steps(),
        }
    }
}

#[derive(Debug)]
pub(super) enum MapDocument {
    Classic(polished_map_project::MapDocument),
    Attributed(attributed::MapDocument),
}

impl From<polished_map_project::MapDocument> for MapDocument {
    fn from(document: polished_map_project::MapDocument) -> Self {
        Self::Classic(document)
    }
}
impl From<attributed::MapDocument> for MapDocument {
    fn from(document: attributed::MapDocument) -> Self {
        Self::Attributed(document)
    }
}

impl MapDocument {
    // Cross-format changes
    // need current hints: changing only .blk to .ablk would retain stale assets.
    pub fn save_path_suggestion(&self) -> PathBuf {
        let source = self.path();
        let suggested = if matches!(self, Self::Attributed(_))
            && !self.needs_save_as()
            && self.save_extensions().iter().any(|extension| {
                source
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case(extension))
            }) {
            source.to_owned()
        } else {
            source.with_extension(self.default_extension())
        };
        if self.needs_save_as() {
            polished_map_project::map_path_with_context(
                &suggested,
                (self.map().width(), self.map().height()),
                // A failed inventory read cannot justify a tileset hint.
                // Omitting the hint keeps Save As usable and Open explicit.
                self.metadata().filename_tileset_hint().ok().flatten(),
            )
            .unwrap_or(suggested)
        } else {
            suggested
        }
    }

    pub fn needs_save_as(&self) -> bool {
        match self {
            Self::Classic(d) => d.needs_save_as(),
            Self::Attributed(d) => d.needs_save_as(),
        }
    }
    pub fn select_tileset(&mut self, name: &str) -> Result<(), ProjectError> {
        match self {
            Self::Classic(d) => d.select_tileset(name),
            Self::Attributed(d) => d.select_tileset(name),
        }
    }
    pub fn with_storage(&self, storage: Storage, name: &str) -> Result<Self, ProjectError> {
        match (self, storage) {
            (Self::Classic(d), Storage::Attributed) => {
                d.with_plusplus_tileset(name).map(Self::Attributed)
            }
            (Self::Attributed(d), Storage::Classic) => {
                d.with_classic_tileset(name).map(Self::Classic)
            }
            (Self::Classic(d), Storage::Classic) => {
                let mut d = d.clone();
                d.select_tileset(name)?;
                Ok(Self::Classic(d))
            }
            (Self::Attributed(d), Storage::Attributed) => {
                let mut d = d.clone();
                d.select_tileset(name)?;
                Ok(Self::Attributed(d))
            }
        }
    }

    pub fn storage(&self) -> Storage {
        match self {
            Self::Classic(_) => Storage::Classic,
            Self::Attributed(_) => Storage::Attributed,
        }
    }
    pub fn path(&self) -> &Path {
        match self {
            Self::Classic(d) => d.path(),
            Self::Attributed(d) => d.path(),
        }
    }
    pub fn has_backing_file(&self) -> bool {
        match self {
            Self::Classic(d) => d.has_backing_file(),
            Self::Attributed(d) => d.has_backing_file(),
        }
    }
    pub fn metadata(&self) -> &MapMetadata {
        match self {
            Self::Classic(d) => d.metadata(),
            Self::Attributed(d) => d.metadata(),
        }
    }
    pub fn map(&self) -> &Map {
        match self {
            Self::Classic(d) => d.map(),
            Self::Attributed(d) => d.map(),
        }
    }
    pub fn map_mut(&mut self) -> &mut Map {
        match self {
            Self::Classic(d) => d.map_mut(),
            Self::Attributed(d) => d.map_mut(),
        }
    }
    pub fn save(&mut self) -> Result<(), ProjectError> {
        match self {
            Self::Classic(d) => d.save(),
            Self::Attributed(d) => d.save(),
        }
    }
    pub fn save_as(&mut self, path: &Path) -> Result<(), ProjectError> {
        match self {
            Self::Classic(d) => d.save_as(&polished_map_project::prepare_save_as(path)?),
            Self::Attributed(d) => d.save_as(&attributed::prepare_save_as(path)?),
        }
    }
    pub fn save_extensions(&self) -> &'static [&'static str] {
        self.storage().format().binary_extensions()
    }
    pub fn default_extension(&self) -> &'static str {
        self.save_extensions()[0]
    }
    pub fn open_events(&self, path: &Path) -> Result<EventDocument, ProjectError> {
        EventDocument::open_unified(path)
    }
    pub fn auto_load_events(&self) -> Result<Option<EventDocument>, ProjectError> {
        if !self.has_backing_file() {
            return Ok(None);
        }

        let discovered = self
            .metadata()
            .root
            .as_deref()
            .map(|root| polished_map_project::event_script_path(root, &self.metadata().name))
            .transpose()?;
        let path = discovered
            .filter(|p| p.is_file())
            .unwrap_or_else(|| self.path().with_extension("asm"));
        let opened = self.open_events(&path);
        match opened {
            Ok(document) => Ok(Some(document)),
            Err(ProjectError::Io { source, .. })
                if source.kind() == std::io::ErrorKind::NotFound =>
            {
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }
    pub fn warp_path(&self, destination: &str) -> Result<PathBuf, String> {
        polished_map_project::resolve_warp_path(self.path(), destination).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests;
