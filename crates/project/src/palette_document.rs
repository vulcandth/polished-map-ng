//! Palette session from
//! `Main_Window::{load_palettes,export_palettes,edit_current_palettes_cb}`.
//! The user exports colors independently of map and tileset saves.
use crate::{
    ProjectError, SaveTarget,
    file_io::{persist_bytes, prepare_target, read_verified_text},
    palettes::parse_palette_table,
};
use polished_map_core::{PaletteBank, PaletteCommand, PaletteSet};
use sha2::{Digest, Sha256};
use std::path::Path;

#[derive(Clone, Debug)]
/// Session colors, selection, edit state and optional source file.
///
/// The default bank starts with Day. A map or tileset save does not export palettes.
pub struct PaletteDocument {
    bank: PaletteBank,
    selected: PaletteSet,
    modified: bool,
    // Game colors and the ninth palette for monochrome use different output files.
    edited_tables: [bool; 2],
    source: Option<SaveTarget>,
}

impl Default for PaletteDocument {
    fn default() -> Self {
        Self::new(PaletteBank::default(), PaletteSet::Day)
    }
}
impl PaletteDocument {
    /// Create a clean palette session without an imported source.
    pub fn new(bank: PaletteBank, selected: PaletteSet) -> Self {
        Self {
            bank,
            selected,
            modified: false,
            edited_tables: [false; 2],
            source: None,
        }
    }
    /// Read all six color sets.
    pub fn bank(&self) -> &PaletteBank {
        &self.bank
    }
    /// Current display palette set.
    pub fn selected(&self) -> PaletteSet {
        self.selected
    }
    /// Select a set for display without a change to the edit state.
    pub fn select(&mut self, selected: PaletteSet) {
        self.selected = selected;
    }
    /// True if the session has edits or an accepted palette draft.
    pub fn is_modified(&self) -> bool {
        self.modified
    }
    /// Mark the draft as modified even if the values stayed the same.
    pub fn mark_modified(&mut self) {
        self.modified = true;
    }
    /// Select an export with pending edits. If the two tables have edits or only the dialog
    /// marked a change, prefer the specified display mode.
    pub fn export_monochrome(&self, preferred: bool) -> bool {
        match self.edited_tables {
            [true, false] => false,
            [false, true] => true,
            _ => preferred,
        }
    }
    pub(crate) fn accept_missing_import(&mut self) {
        // Main_Window::load_palettes clears the modified state even when the default file is
        // absent.
        self.modified = false;
        self.edited_tables = [false; 2];
    }
    /// Import the LIGHT and DARK roof colors for a group and table layout.
    /// Keep the selection, other colors, import source and edit state. The caller handles any
    /// prompt for edited palettes.
    ///
    /// # Errors
    /// An invalid group, incorrect colors or a file access error leaves the session unchanged.
    pub fn load_roof_colors(
        &mut self,
        path: &Path,
        group: usize,
        layout: crate::RoofPaletteLayout,
    ) -> Result<(), ProjectError> {
        let path = path.canonicalize().map_err(|e| ProjectError::io(path, e))?;
        self.load_resolved_roof_colors(&path, group, layout)
    }

    /// Examine the table location again after any prompt. Then apply the project roof colors.
    ///
    /// # Errors
    /// Rejects paths outside the project, unreadable tables and invalid colors or groups. The
    /// palette session stays unchanged on failure.
    pub fn load_project_roof_colors(
        &mut self,
        source: &crate::RoofColorImport,
    ) -> Result<(), ProjectError> {
        crate::palettes::apply_roofs(
            &mut self.bank,
            &source.resolve()?,
            source.group,
            source.layout,
            source.project.config().roof_sets.as_deref(),
        )
    }

    fn load_resolved_roof_colors(
        &mut self,
        path: &Path,
        group: usize,
        layout: crate::RoofPaletteLayout,
    ) -> Result<(), ProjectError> {
        crate::palettes::apply_roofs(&mut self.bank, path, group, layout, None)
    }
    /// Apply all commands as one edit. A nonempty batch marks the bank as modified.
    ///
    /// # Errors
    /// Invalid slots or color values leave the bank and edit state unchanged.
    pub fn apply_batch(&mut self, commands: &[PaletteCommand]) -> Result<(), ProjectError> {
        self.bank.edit(commands)?;
        for command in commands {
            let slot = match command {
                PaletteCommand::SetRgb { slot, .. }
                | PaletteCommand::Channel { slot, .. }
                | PaletteCommand::Hex { slot, .. }
                | PaletteCommand::Copy { to: slot, .. } => slot,
                PaletteCommand::Swap { a, b } => {
                    self.edited_tables[usize::from(a.palette == 8)] = true;
                    b
                }
            };
            self.edited_tables[usize::from(slot.palette == 8)] = true;
        }
        self.modified |= !commands.is_empty();
        Ok(())
    }
    /// Import a supported palette layout. Keep the other sets unchanged. Resolve unsaved edits
    /// before the import.
    ///
    /// # Errors
    /// Rejects file access errors, file changes during the read and invalid UTF-8 or RGB data.
    pub fn load(&mut self, path: &Path) -> Result<(), ProjectError> {
        self.load_with_rules(path, crate::discovery::Rules::Master)
            .map(|_| ())
    }

    // True if the import sets only the Custom palette set.
    pub(crate) fn load_with_rules(
        &mut self,
        path: &Path,
        rules: crate::discovery::Rules,
    ) -> Result<bool, ProjectError> {
        self.load_resolved(
            path.canonicalize().map_err(|e| ProjectError::io(path, e))?,
            rules,
            None,
        )
    }

    pub(crate) fn load_resolved(
        &mut self,
        path: std::path::PathBuf,
        rules: crate::discovery::Rules,
        order: Option<&[PaletteSet]>,
    ) -> Result<bool, ProjectError> {
        let (source, (palettes, evening_fourth)) =
            read_verified_text(path, 4 * 1024 * 1024, |path, text| {
                parse_palette_table(&text).map_err(|message| ProjectError::Format {
                    path: path.into(),
                    message,
                })
            })?;
        // Only classic maps use one to six monochrome palettes. Keep the colors and selection
        // of an attributed map unchanged.
        if let Some(order) = order {
            if palettes.len() != order.len() * 8 {
                return Err(ProjectError::Format {
                    path: source.path().into(),
                    message: format!(
                        "background_sets expects {} palettes but the file contains {}",
                        order.len() * 8,
                        palettes.len()
                    ),
                });
            }
            for (&set, chunk) in order.iter().zip(palettes.chunks_exact(8)) {
                self.bank
                    .set_background(set, chunk.try_into().expect("eight palettes in one set"));
            }
            if order.len() == 1 {
                self.selected = order[0];
            }
        } else if evening_fourth {
            self.selected = self.bank.apply_evening_table(&palettes, self.selected);
        } else if rules == crate::discovery::Rules::Master || palettes.len() > 6 {
            self.selected = self.bank.apply(&palettes, self.selected);
        }
        self.source = Some(source);
        self.modified = false;
        self.edited_tables = [false; 2];
        Ok(
            order.map_or(palettes.len() == 8, |sets| sets == [PaletteSet::Custom])
                || palettes.len() == 1 && rules == crate::discovery::Rules::Master,
        )
    }
    /// Hash the RGB8 bank, selection and optional import source.
    /// Export reduces the colors to RGB5, so a later import can give a different hash.
    pub fn content_hash(&self) -> String {
        let mut hash = Sha256::new();
        hash.update([self.selected as u8]);
        for set in PaletteSet::ALL {
            for palette in self.bank.colors(set) {
                for color in palette {
                    hash.update(color);
                }
            }
        }
        if let Some(source) = &self.source {
            let path = source.path.as_os_str().as_encoded_bytes();
            hash.update((path.len() as u64).to_le_bytes());
            hash.update(path);
            if let Some(value) = source.hash {
                hash.update(value);
            }
        }
        crate::file_io::hex_hash(hash.finalize().into())
    }
    /// Export the game colors or the monochrome table. Ask before replacement of an existing
    /// file.
    /// The writer checks the import source and the destination.
    ///
    /// # Errors
    /// Returns an error for a file change or a file access failure.
    pub fn export(&mut self, target: &SaveTarget, monochrome: bool) -> Result<(), ProjectError> {
        self.verify_source()?;
        let text = self.bank.export_rgb(monochrome);
        persist_bytes(&target.path, target.hash, text.as_bytes())?;
        if let Some(source) = &mut self.source
            && source.path == target.path
        {
            source.hash = Some(Sha256::digest(text.as_bytes()).into());
        }
        self.edited_tables[usize::from(monochrome)] = false;
        self.modified = self.edited_tables.contains(&true);
        Ok(())
    }
    /// If the session has a palette import, validate the last source.
    ///
    /// # Errors
    /// Returns a read error or a conflict if the file changed.
    pub fn verify_source(&self) -> Result<(), ProjectError> {
        if let Some(source) = &self.source {
            source.verify()?;
        }
        Ok(())
    }
}

/// Examine a palette export destination without a write. If the path has no extension, add
/// `.pal`.
///
/// # Errors
/// Rejects an invalid path or a file that fails the size or access checks.
pub fn prepare_palette_export(path: &Path) -> Result<SaveTarget, ProjectError> {
    let path = if path.extension().is_none() {
        path.with_extension("pal")
    } else {
        path.into()
    };
    prepare_target(&path)
}
