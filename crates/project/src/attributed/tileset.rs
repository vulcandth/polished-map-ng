//! Raw graphics from `Tileset::read_graphics`, `Tileset::write_graphics` and the `Config` PNG
//! paths in Polished Map++.
//! The two formats share the codecs and file writer. LGPL-3.0-only.
use crate::{
    PngPlatform, ProjectError, SaveTarget, TilesetOutput,
    tile_sources::{Part, TileSources, encode_parts},
    transaction::{Change, persist_pair},
};
use polished_map_core::{
    Palette, Tile,
    attributed::{AttributeBlockset, BankOrder, Graphics, RawTileCommand, RawTileset},
};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
/// Raw graphics, definition flags and component files for attributed blocks.
///
/// The model has 512 slots. The blockset owns palettes, flips and priority. Each component of
/// a compound tileset has its own output file.
pub struct TilesetDocument {
    root: PathBuf,
    name: String,
    platform: PngPlatform,
    model: RawTileset,
    loaded_tiles: usize,
    parts: Vec<Part>,
}

impl TilesetDocument {
    /// Read PNG, 2bpp, CHR or LZ graphics for attributed blocks.
    ///
    /// # Errors
    /// Rejects invalid names, read or decode failures, layouts above 512 slots and file
    /// changes during the read.
    pub fn open_in_project(
        root: &Path,
        name: &str,
        platform: PngPlatform,
    ) -> Result<Self, ProjectError> {
        let project = crate::asset_paths::ProjectRoot::new(root)?;
        let TileSources {
            before,
            main,
            after,
            main_offset: before_count,
            after_offset,
            parts,
            ..
        } = TileSources::open(&project, name, platform, crate::ProjectFormat::PlusPlus)?;
        let loaded_tiles = after_offset + after.len();
        let mut tiles = vec![Tile::new([0; 64])?; 512];
        let mut defined = vec![false; 512];
        for (offset, component) in [(0, &before), (before_count, &main), (after_offset, &after)] {
            for (i, tile) in component.iter().enumerate() {
                tiles[offset + i] = tile.clone();
                defined[offset + i] = true;
            }
        }
        let model = RawTileset::new(tiles, defined)?;
        Ok(Self {
            root: project.path().to_owned(),
            name: name.into(),
            platform,
            model,
            loaded_tiles,
            parts,
        })
    }
    /// Load replacement graphics from the same project with the same PNG options.
    ///
    /// # Errors
    /// Returns the errors from [`Self::open_in_project`].
    pub fn replacement(&self, name: &str) -> Result<Self, ProjectError> {
        Self::open_in_project(&self.root, name, self.platform)
    }

    /// Canonical project directory used for component discovery.
    pub fn root(&self) -> &Path {
        &self.root
    }
    /// Exact selected asset name, including compound component suffixes.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// PNG alpha and grayscale rules for this document.
    pub fn png_platform(&self) -> PngPlatform {
        self.platform
    }
    /// Number of tiles after row padding for compound files and before expansion to 512 slots.
    pub fn loaded_tile_count(&self) -> usize {
        self.loaded_tiles
    }
    /// True if the loaded extent uses more than the first 256 slots.
    pub fn enables_512_tiles(&self) -> bool {
        self.loaded_tiles > 256
    }
    /// Read raw tile pixels, definition flags and dirty state.
    pub fn model(&self) -> &RawTileset {
        &self.model
    }
    /// Clear unused definitions in memory as in `Main_Window::save_tileset`.
    /// This operation keeps the edit state and source files unchanged.
    pub fn trim_unused(&mut self, blocks: &AttributeBlockset, order: BankOrder) {
        self.model.trim_unused(blocks, order);
    }
    /// Apply a batch of raw tile commands as one edit.
    ///
    /// # Errors
    /// If a command fails validation, the model keeps all previous tiles.
    pub fn apply_batch(&mut self, commands: &[RawTileCommand]) -> Result<(), ProjectError> {
        self.model.apply_batch(commands)?;
        Ok(())
    }
    /// Observed PNG destinations in compound component order.
    pub fn outputs(&self) -> Vec<&SaveTarget> {
        self.parts.iter().map(|p| &p.output).collect()
    }
    /// Files that supplied pixels. The list excludes missing optional components.
    pub fn sources(&self) -> Vec<&SaveTarget> {
        self.parts
            .iter()
            .filter_map(|p| p.source.as_ref())
            .collect()
    }
    /// Build CPU graphics from copies of the tiles and blocks, eight palettes and the bank
    /// order.
    pub fn graphics(
        &self,
        blocks: &AttributeBlockset,
        palettes: [Palette; 8],
        order: BankOrder,
    ) -> Graphics {
        Graphics::new(self.model.clone(), blocks.clone(), palettes, order)
    }
    /// Validate the hashes of all input and output files.
    ///
    /// # Errors
    /// Returns an error if a file changed or a read fails.
    pub fn verify_unchanged(&self) -> Result<(), ProjectError> {
        for target in self
            .parts
            .iter()
            .flat_map(|p| p.source.iter().chain(std::iter::once(&p.output)))
        {
            target.verify()?;
        }
        Ok(())
    }
    /// Hash the source and output records and PNG options. Exclude unsaved edits.
    pub fn content_hash(&self) -> String {
        let mut hash = Sha256::new();
        hash.update([self.platform as u8]);
        for target in self
            .parts
            .iter()
            .flat_map(|p| p.source.iter().chain(std::iter::once(&p.output)))
        {
            let path = target.path.as_os_str().as_encoded_bytes();
            hash.update((path.len() as u64).to_le_bytes());
            hash.update(path);
            hash.update([u8::from(target.hash.is_some())]);
            if let Some(h) = target.hash {
                hash.update(h);
            }
        }
        crate::file_io::hex_hash(hash.finalize().into())
    }
    fn prepare_save(
        &self,
        blocks: &AttributeBlockset,
        order: BankOrder,
    ) -> Result<(RawTileset, Vec<Change>), ProjectError> {
        self.verify_unchanged()?;
        let mut draft = self.model.clone();
        let mut changes = Vec::new();
        if draft.is_modified() {
            draft.trim_unused(blocks, order);
            changes = encode_parts(&self.parts, None, Some(512), |offset, count| {
                Ok(draft.export_region(offset, count)?)
            })?;
            self.verify_unchanged()?;
        }
        Ok((draft, changes))
    }
    /// Describe the PNG files after a trim. Keep the draft and files unchanged.
    ///
    /// # Errors
    /// Rejects changed files, invalid export layouts, encoding errors and read errors.
    pub fn preview_save(
        &self,
        blocks: &AttributeBlockset,
        order: BankOrder,
    ) -> Result<Vec<TilesetOutput>, ProjectError> {
        Ok(self
            .prepare_save(blocks, order)?
            .1
            .iter()
            .map(TilesetOutput::from)
            .collect())
    }
    /// Save the component PNG files to their original destinations. Encode all files before
    /// the first replacement.
    /// Imported binary files stay unchanged.
    ///
    /// # Errors
    /// Rejects changed files, invalid export layouts, encoding errors and file access errors.
    pub fn save(
        &mut self,
        blocks: &AttributeBlockset,
        order: BankOrder,
    ) -> Result<(), ProjectError> {
        let (mut draft, changes) = self.prepare_save(blocks, order)?;
        if changes.is_empty() {
            return Ok(());
        }
        persist_pair(&changes)?;
        for part in &mut self.parts {
            // The file writer checks for duplicate destinations before the first write.
            if let Some(c) = changes.iter().find(|c| c.path == part.output.path) {
                part.output.hash = Some(Sha256::digest(&c.bytes).into());
                part.source = Some(part.output.clone());
            }
        }
        draft.mark_saved();
        self.model = draft;
        Ok(())
    }
}
