//! Application identity is independent of the active document's storage.
//! Parity launchers remain fixed; the unified launcher has no mode selector.
use crate::editor::{
    Editor,
    documents::{PaletteDocument, Storage},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Application {
    Parity(Storage),
    Ng,
}

impl Default for Application {
    fn default() -> Self {
        Self::Parity(Storage::Classic)
    }
}

impl Application {
    pub fn list_roofs(
        self,
        storage: Storage,
        root: &std::path::Path,
    ) -> Result<Vec<String>, polished_map_project::ProjectError> {
        if self.is_ng() {
            polished_map_project::list_roofs(root)
        } else {
            storage.list_roofs(root)
        }
    }
    pub fn is_ng(self) -> bool {
        self == Self::Ng
    }
    pub fn map_modified(self, map: &polished_map_core::Map) -> bool {
        if self.is_ng() {
            map.differs_from_saved()
        } else {
            map.is_modified()
        }
    }

    pub fn initial_storage(self) -> Storage {
        match self {
            Self::Parity(storage) => storage,
            Self::Ng => Storage::Classic,
        }
    }
    pub fn accepts(self, storage: Storage) -> bool {
        self.is_ng() || self.initial_storage() == storage
    }
    pub fn app_id(self) -> &'static str {
        match self {
            Self::Parity(Storage::Classic) => "polished-map-ng",
            Self::Parity(Storage::Attributed) => "polished-map-ng-plusplus",
            Self::Ng => "polished-map-ng-unified",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Parity(Storage::Classic) => crate::editor::WINDOW_TITLE,
            Self::Parity(Storage::Attributed) => "Polished Map NG++ — development",
            Self::Ng => "Polished Map NG — development",
        }
    }
}

impl Editor {
    /// NG discovers the active tileset's palette map on every open or replacement.
    pub(super) fn monochrome_preference(&self) -> bool {
        !self.application.is_ng() && self.monochrome
    }

    pub(super) fn supports_classic_priority(&self) -> bool {
        !self.application.is_ng()
            || self
                .loaded
                .as_ref()
                .and_then(|map| map.tileset.as_ref())
                .is_some_and(|tiles| !tiles.monochrome())
    }

    pub(super) fn can_show_priority(&self) -> bool {
        (!self.application.is_ng() || self.loaded.is_some())
            && (self.storage() == Storage::Attributed
                || (self.allow_priority && self.supports_classic_priority()))
    }

    pub(super) fn priority_visible(&self) -> bool {
        self.show_priority && (!self.application.is_ng() || self.can_show_priority())
    }

    /// Derive capabilities from the document, never from a pending open request.
    pub(super) fn storage(&self) -> Storage {
        match self.application {
            Application::Parity(storage) => storage,
            Application::Ng => self.loaded.as_ref().map_or_else(
                || self.unloaded_palettes.storage(),
                |loaded| loaded.document.storage(),
            ),
        }
    }

    pub(super) fn palettes_for_open(&self, storage: Storage) -> PaletteDocument {
        if self.storage() == storage {
            self.palette_document().to_owned()
        } else if let Some(palettes) = &self.inactive_palettes {
            debug_assert!(palettes.storage() == storage);
            let mut palettes = palettes.clone();
            palettes.select(self.palette_document().selected());
            palettes
        } else {
            let mut palettes = match storage {
                Storage::Classic => PaletteDocument::default(),
                Storage::Attributed => {
                    polished_map_project::attributed::PaletteDocument::default().into()
                }
            };
            palettes.select(self.palette_document().selected());
            palettes
        }
    }
}
