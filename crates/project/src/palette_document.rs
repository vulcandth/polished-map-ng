//! master Main_Window::{load_palettes,export_palettes,edit_current_palettes_cb}.
//! Export is explicit and independent of map/tileset saves.
use crate::{
    ProjectError, SaveTarget,
    file_io::{observe, persist_bytes, prepare_target, read_resolved},
    palettes::parse_palette_table,
};
use polished_map_core::{PaletteBank, PaletteCommand, PaletteSet};
use sha2::{Digest, Sha256};
use std::path::Path;

#[derive(Clone, Debug)]
/// Session colors, selected set, dirty state and optional imported source.
///
/// Exports are explicit and separate from map/tileset saves. The default
/// uses the upstream palette bank with Day selected.
pub struct PaletteDocument {
    bank: PaletteBank,
    selected: PaletteSet,
    modified: bool,
    // RGB tables and the ninth (monochrome) palette export to separate files.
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
    /// Change the display set without marking colors dirty.
    pub fn select(&mut self, selected: PaletteSet) {
        self.selected = selected;
    }
    /// Whether palette edits or dialog acceptance have marked the session dirty.
    pub fn is_modified(&self) -> bool {
        self.modified
    }
    /// Dialog acceptance is dirty even if the values did not change.
    pub fn mark_modified(&mut self) {
        self.modified = true;
    }
    /// Select an export containing pending edits, preferring the given display
    /// mode when both tables (or only the dialog's acceptance flag) are dirty.
    pub fn export_monochrome(&self, preferred: bool) -> bool {
        match self.edited_tables {
            [true, false] => false,
            [false, true] => true,
            _ => preferred,
        }
    }
    pub(crate) fn accept_missing_import(&mut self) {
        // Main_Window::load_palettes clears edited state even if no file was read.
        self.modified = false;
        self.edited_tables = [false; 2];
    }
    /// Import a map group's LIGHT/DARK roof colors using the selected table
    /// layout. This leaves the selected set, other colors, import source and
    /// edited flag intact. Failure changes nothing. Callers handle consent for
    /// edited palettes; this API has no GUI or display dependency.
    pub fn load_roof_colors(
        &mut self,
        path: &Path,
        group: usize,
        layout: crate::RoofPaletteLayout,
    ) -> Result<(), ProjectError> {
        let path = path.canonicalize().map_err(|e| ProjectError::io(path, e))?;
        self.load_resolved_roof_colors(&path, group, layout)
    }

    /// Overlay a project table after validating its location, including after a prompt.
    ///
    /// # Errors
    /// Rejects paths outside the project, unreadable tables and invalid colors or
    /// groups. Failure preserves the palette contents, selection and dirty state.
    pub fn load_project_roof_colors(
        &mut self,
        source: &crate::RoofColorImport,
    ) -> Result<(), ProjectError> {
        self.load_resolved_roof_colors(&source.resolve()?, source.group, source.layout)
    }

    fn load_resolved_roof_colors(
        &mut self,
        path: &Path,
        group: usize,
        layout: crate::RoofPaletteLayout,
    ) -> Result<(), ProjectError> {
        crate::palettes::apply_roofs(&mut self.bank, path, group, layout)
    }
    /// Atomically validate/apply colors and mark nonempty batches dirty.
    ///
    /// # Errors
    /// Invalid slots or color values leave the bank and dirty state unchanged.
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
    /// Import overlays the layouts recognized by upstream; other sets survive.
    /// Callers decide whether to discard pending color edits before invoking this.
    pub fn load(&mut self, path: &Path) -> Result<(), ProjectError> {
        self.load_with_rules(path, crate::discovery::Rules::Master)
            .map(|_| ())
    }

    // True when this import supplies just the destination Custom slot.
    pub(crate) fn load_with_rules(
        &mut self,
        path: &Path,
        rules: crate::discovery::Rules,
    ) -> Result<bool, ProjectError> {
        self.load_resolved(
            path.canonicalize().map_err(|e| ProjectError::io(path, e))?,
            rules,
        )
    }

    pub(crate) fn load_resolved(
        &mut self,
        path: std::path::PathBuf,
        rules: crate::discovery::Rules,
    ) -> Result<bool, ProjectError> {
        let source = observe(path)?;
        let path = source.path();
        let raw = read_resolved(path, 4 * 1024 * 1024)?;
        let text = std::str::from_utf8(&raw).map_err(|e| ProjectError::Format {
            path: path.into(),
            message: e.to_string(),
        })?;
        let (palettes, evening_fourth) =
            parse_palette_table(text).map_err(|message| ProjectError::Format {
                path: path.into(),
                message,
            })?;
        source.verify()?;
        // Plusplus has eight game palettes; 1..6-palette monochrome imports
        // are a master-only format and do not change its selection or colors.
        if evening_fourth {
            self.selected = self.bank.apply_evening_table(&palettes, self.selected);
        } else if rules == crate::discovery::Rules::Master || palettes.len() > 6 {
            self.selected = self.bank.apply(&palettes, self.selected);
        }
        self.source = Some(source);
        self.modified = false;
        self.edited_tables = [false; 2];
        Ok(palettes.len() == 8 || palettes.len() == 1 && rules == crate::discovery::Rules::Master)
    }
    /// Fingerprint of this exact RGB8 bank, selection and optional import source.
    /// Exports quantize to RGB5, so reopening need not yield this draft fingerprint.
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
    /// Existing destination authorization is the caller's responsibility, as for Save As.
    /// Verify observed input and output contents immediately before publication.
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
    /// Check the last imported palette source, if any.
    ///
    /// # Errors
    /// Returns read errors or a conflict if observed content changed.
    pub fn verify_source(&self) -> Result<(), ProjectError> {
        if let Some(source) = &self.source {
            source.verify()?;
        }
        Ok(())
    }
}

/// Observe a palette export destination, adding `.pal` when no suffix exists.
///
/// # Errors
/// Returns invalid-path or bounded observation errors; no files are written.
pub fn prepare_palette_export(path: &Path) -> Result<SaveTarget, ProjectError> {
    let path = if path.extension().is_none() {
        path.with_extension("pal")
    } else {
        path.into()
    };
    prepare_target(&path)
}
