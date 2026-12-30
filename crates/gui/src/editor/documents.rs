//! Map, palette, event and display adapters for each format. LGPL-3.0-only.
//! See `Main_Window` and `map-events` in the reference sources.
//! The open document determines how to read and write files. An unconfirmed selection cannot
//! change the active format.
use polished_map_core::Map;
pub(super) use polished_map_project::{AttributeStorage as Storage, EventDocument};
use polished_map_project::{MapMetadata, ProjectError, attributed};
use std::path::{Path, PathBuf};

mod assets;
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

impl AsRef<polished_map_project::MapDocument> for MapDocument {
    fn as_ref(&self) -> &polished_map_project::MapDocument {
        match self {
            Self::Classic(document) => document,
            Self::Attributed(document) => document.as_ref(),
        }
    }
}

impl MapDocument {
    pub fn open(
        input: polished_map_project::MapInput,
        size: &polished_map_project::OpenOptions,
    ) -> Result<(Self, usize), ProjectError> {
        use polished_map_project::OpenedMap;
        Ok(match input.open(size)? {
            OpenedMap::Classic(report) => (report.document.into(), report.trailing_blocks),
            OpenedMap::Attributed(report) => (report.document.into(), report.trailing_blocks),
        })
    }

    // A change of extension alone can keep old assets. Update the file hints when the format
    // changes.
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
                // An unreadable inventory gives no reliable tileset name. Save As can continue
                // without the hint.
                self.metadata().filename_tileset_hint().ok().flatten(),
            )
            .unwrap_or(suggested)
        } else {
            suggested
        }
    }

    pub fn needs_save_as(&self) -> bool {
        self.as_ref().needs_save_as()
    }
    pub fn select_tileset(&mut self, name: &str) -> Result<(), ProjectError> {
        match self {
            Self::Classic(d) => d.select_tileset(name),
            Self::Attributed(d) => d.select_tileset(name),
        }
    }
    /// Keep the map and its history across format changes. If the format stays the same,
    /// change the tileset name in place.
    pub fn with_other_storage(&self, name: &str) -> Result<Self, ProjectError> {
        match self {
            Self::Classic(d) => d.with_attributed_tileset(name).map(Self::Attributed),
            Self::Attributed(d) => d.with_classic_tileset(name).map(Self::Classic),
        }
    }

    pub fn storage(&self) -> Storage {
        match self {
            Self::Classic(_) => Storage::TilePaletteMap,
            Self::Attributed(_) => Storage::BlockOccurrences,
        }
    }
    pub fn path(&self) -> &Path {
        self.as_ref().path()
    }
    pub fn has_backing_file(&self) -> bool {
        self.as_ref().has_backing_file()
    }
    pub fn metadata(&self) -> &MapMetadata {
        self.as_ref().metadata()
    }
    pub fn map(&self) -> &Map {
        self.as_ref().map()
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
        self.storage().binary_extensions()
    }
    pub fn default_extension(&self) -> &'static str {
        self.storage().default_extension()
    }
    pub fn auto_load_events(&self) -> Result<Option<EventDocument>, ProjectError> {
        EventDocument::open_for_map(self)
    }
}

#[cfg(test)]
mod tests;
