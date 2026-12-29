//! The application identity stays the same for all map formats.
use crate::editor::{
    Editor,
    documents::{PaletteDocument, Storage},
};

impl Editor {
    pub(super) fn supports_classic_priority(&self) -> bool {
        self.loaded
            .as_ref()
            .and_then(|map| map.tileset.as_ref())
            .is_some_and(|tiles| !tiles.monochrome())
    }

    pub(super) fn can_show_priority(&self) -> bool {
        self.loaded.is_some()
            && (self.storage() == Storage::BlockOccurrences
                || (self.allow_priority && self.supports_classic_priority()))
    }

    pub(super) fn priority_visible(&self) -> bool {
        self.show_priority && self.can_show_priority()
    }

    /// Use the open document to determine which operations are available. Ignore unconfirmed
    /// requests.
    pub(super) fn storage(&self) -> Storage {
        self.loaded.as_ref().map_or_else(
            || self.unloaded_palettes.storage(),
            |loaded| loaded.document.storage(),
        )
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
                Storage::TilePaletteMap => PaletteDocument::default(),
                Storage::BlockOccurrences => {
                    polished_map_project::attributed::PaletteDocument::default().into()
                }
            };
            palettes.select(self.palette_document().selected());
            palettes
        }
    }
}
