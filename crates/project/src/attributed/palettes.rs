//! Palette operations from `colors.cpp`, `Main_Window::open_map` and
//! `Main_Window::load_palettes` in Polished Map++.
//! The two formats share color edits, export, roof colors and import steps. Attributed maps
//! use eight palettes per set. LGPL-3.0-only.
use super::MapDocument;
use crate::{
    ClassicGraphicsOptions, ProjectError, RoofPaletteLayout, SaveTarget, discovery::Rules,
};
use polished_map_core::{ColorSlot, Palette, PaletteCommand, PaletteSet};
use std::path::Path;

#[derive(Clone, Debug, Default)]
/// Palette session with eight game palettes per set.
///
/// [`crate::PaletteDocument`] handles import, export and edit state. This adapter excludes
/// monochrome slots and monochrome-only imports.
pub struct PaletteDocument {
    inner: crate::PaletteDocument,
}

fn validate_slot(slot: ColorSlot) -> Result<(), ProjectError> {
    if slot.palette >= 8 {
        return Err(polished_map_core::attributed::Error::Palette(slot.palette).into());
    }
    Ok(())
}

impl PaletteDocument {
    /// Copy the eight game palettes for the chosen time/environment set.
    pub fn colors(&self, set: PaletteSet) -> [Palette; 8] {
        std::array::from_fn(|i| self.inner.bank().colors(set)[i])
    }
    /// Read an RGB8 color.
    ///
    /// # Errors
    /// Rejects a palette index above 7 or a hue index above 3.
    pub fn color(&self, slot: ColorSlot) -> Result<[u8; 3], ProjectError> {
        validate_slot(slot)?;
        Ok(self.inner.bank().color(slot)?)
    }
    /// Copy a color at RGB5 precision.
    ///
    /// # Errors
    /// Rejects a palette index above 7 or a hue index above 3.
    pub fn copy_color(&self, slot: ColorSlot) -> Result<[u8; 3], ProjectError> {
        validate_slot(slot)?;
        Ok(self.inner.bank().copy_color(slot)?)
    }
    /// Current display palette set.
    pub fn selected(&self) -> PaletteSet {
        self.inner.selected()
    }
    /// Select a set for display without a change to the edit state.
    pub fn select(&mut self, set: PaletteSet) {
        self.inner.select(set);
    }
    /// True if the session has edits or an accepted palette draft.
    pub fn is_modified(&self) -> bool {
        self.inner.is_modified()
    }
    /// Mark the draft as modified even if the values stayed the same.
    pub fn mark_modified(&mut self) {
        self.inner.mark_modified();
    }
    /// Hash the RGB8 colors, selection and import source. See
    /// [`crate::PaletteDocument::content_hash`].
    pub fn content_hash(&self) -> String {
        self.inner.content_hash()
    }
    /// Compare the imported file with the last recorded hash.
    ///
    /// # Errors
    /// Returns a read error or a conflict if the file changed.
    pub fn verify_source(&self) -> Result<(), ProjectError> {
        self.inner.verify_source()
    }
    /// Import game palettes. Keep sets outside the import unchanged.
    ///
    /// A monochrome-only file leaves the colors and selection unchanged. Every successful
    /// import records the file and clears the modified state.
    /// Resolve unsaved edits before import.
    ///
    /// # Errors
    /// A read error, invalid UTF-8 or RGB data, or a file conflict leaves the session
    /// unchanged.
    pub fn load(&mut self, path: &Path) -> Result<(), ProjectError> {
        self.inner
            .load_with_rules(path, Rules::PlusPlus)
            .map(|_| ())
    }
    /// Apply the roof colors for a map group. Keep the current selection and edit state.
    ///
    /// # Errors
    /// Invalid RGB data, a missing group or a read error leaves the colors unchanged.
    pub fn load_roof_colors(
        &mut self,
        path: &Path,
        group: usize,
        layout: RoofPaletteLayout,
    ) -> Result<(), ProjectError> {
        self.inner.load_roof_colors(path, group, layout)
    }
    /// Overlay the map group's colors from a project table.
    ///
    /// # Errors
    /// Propagates location, read and format errors from
    /// [the shared importer](crate::PaletteDocument::load_project_roof_colors).
    pub fn load_project_roof_colors(
        &mut self,
        source: &crate::RoofColorImport,
    ) -> Result<(), ProjectError> {
        self.inner.load_project_roof_colors(source)
    }

    /// Before the first edit, validate all color changes and each transfer source and
    /// destination.
    ///
    /// # Errors
    /// Rejects invalid slots, channels and color values without a partial edit.
    pub fn apply_batch(&mut self, commands: &[PaletteCommand]) -> Result<(), ProjectError> {
        for command in commands {
            match command {
                PaletteCommand::SetRgb { slot, .. }
                | PaletteCommand::Channel { slot, .. }
                | PaletteCommand::Hex { slot, .. } => validate_slot(*slot)?,
                PaletteCommand::Copy { from, to } | PaletteCommand::Swap { a: from, b: to } => {
                    validate_slot(*from)?;
                    validate_slot(*to)?;
                }
            }
        }
        self.inner.apply_batch(commands)
    }
    /// Export all six sets at RGB5 precision. The caller confirms an existing destination.
    ///
    /// # Errors
    /// Returns an error for a changed source or destination or if file access fails.
    pub fn export(&mut self, target: &SaveTarget) -> Result<(), ProjectError> {
        self.inner.export(target, false)
    }
}

#[derive(Clone, Debug)]
/// Palette options for an attributed map.
pub struct PaletteOptions {
    /// Explicit set, or automatic selection from map metadata.
    pub palette: Option<PaletteSet>,
    /// Compatibility field. The editor theme has no effect on the game palette.
    pub dark_theme: bool,
    /// Import special palettes for the map, landmark or tileset.
    pub special_palettes: bool,
    /// Apply roof colors for the map group.
    pub roof_colors: bool,
    /// Order of the sets in the roof color table.
    pub roof_layout: RoofPaletteLayout,
}

impl Default for PaletteOptions {
    fn default() -> Self {
        Self {
            palette: None,
            dark_theme: false,
            special_palettes: true,
            roof_colors: true,
            roof_layout: RoofPaletteLayout::DayNite,
        }
    }
}

/// Import the default and special palettes, select a set and apply the roof colors in that
/// order.
/// The two formats share the same user decisions and error checks.
#[derive(Clone, Debug)]
pub struct MapPalettePlan {
    inner: crate::MapPalettePlan,
}

impl MapPalettePlan {
    /// Prepare the palette import steps for an attributed map.
    ///
    /// # Errors
    /// Rejects invalid tileset names, missing project roots and path errors.
    pub fn for_map(
        doc: &MapDocument,
        tileset: &str,
        options: &PaletteOptions,
    ) -> Result<Self, ProjectError> {
        let shared = ClassicGraphicsOptions {
            palette: options.palette,
            special_palettes: options.special_palettes,
            roof_colors: options.roof_colors,
            roof_layout: options.roof_layout,
            ..Default::default()
        };
        Ok(Self {
            inner: crate::MapPalettePlan::for_map(&doc.inner, tileset, &shared)?,
        })
    }
    /// Inspect the import steps through a read-only reference.
    pub fn steps(&self) -> &crate::MapPalettePlan {
        &self.inner
    }
    /// True if the plan has completed all steps.
    pub fn is_finished(&self) -> bool {
        self.inner.is_finished()
    }
    /// True if the next step is an optional roof-color overlay.
    pub fn next_is_roof_colors(&self) -> bool {
        self.inner.next_is_roof_colors()
    }
    /// Path for the next import. `None` can indicate automatic selection or the end of the
    /// plan.
    pub fn next_import_path(&self) -> Option<&Path> {
        self.inner.next_import_path()
    }
    /// Run one step. If `load` is false, skip the file or roof import. Automatic selection
    /// still runs.
    ///
    /// # Errors
    /// A read or format error leaves the plan and session unchanged. The caller can report the
    /// error or skip that import.
    pub fn advance(
        &mut self,
        palettes: &mut PaletteDocument,
        load: bool,
    ) -> Result<(), ProjectError> {
        self.inner.advance(&mut palettes.inner, load)
    }
}
