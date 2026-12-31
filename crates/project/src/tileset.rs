//! Classic tilesets from `Tileset::{read_graphics,write_graphics}` and
//! `Main_Window::{save_tileset,change_tileset_cb}`.
//! Keep roof tiles separate from the base sheet. Prepare all outputs before the first file
//! replacement.
use crate::{
    BlocksetDocument, ClassicGraphicsOptions, MapDocument, PaletteDocument, ProjectError,
    RoofDocument, SaveTarget, TilesetOutput,
    asset_paths::ProjectRoot,
    codecs,
    file_io::{optional_hash, read_verified_text},
    graphics::{palette_map_path, tile_slot, validate_tileset},
    palettes::map_palette_bank,
    tile_palettes,
    tile_sources::{Part, TileSources, encode_parts},
    transaction::{Change, persist_pair},
};
use polished_map_core::{Blockset, Graphics, Palette, Tile, TileCommand, Tileset, tile_palette};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

struct Prepared {
    draft: Tileset,
    changes: Vec<Change>,
    palette_bytes: Option<Vec<u8>>,
    allow_priority: bool,
}

#[derive(Clone, Debug)]
/// Classic tiles and palette attributes with a separate roof overlay.
///
/// The base PNG excludes the roof. The palette map holds tile attributes. The user exports the
/// actual colors independently.
pub struct ClassicTilesetDocument {
    png_platform: crate::PngPlatform,
    root: PathBuf,
    name: String,
    model: Tileset,
    initial: Tileset,
    palettes: PaletteDocument,
    slots: Vec<Slot>,
    roof: Option<RoofDocument>,
    sources: Vec<SaveTarget>,
    parts: Vec<Part>,
    palette_source: Option<(SaveTarget, String)>,
    allow_256: bool,
    monochrome: bool,
    allow_priority: bool,
}

/// Options for a reload of classic graphics and their palette map.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClassicTileMode {
    /// Use the monochrome palette on reload.
    pub monochrome: bool,
    /// Use all 256 tile slots, including the reserved slots.
    pub allow_256: bool,
}

// The file can have gaps between components. Keep the display of these gaps separate from the final row padding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slot {
    Source,
    Padding,
    Gap,
}

impl Slot {
    /// An edit can give an empty slot its first tile before the next save.
    fn with_edits(self, initial: &Tileset, current: &Tileset, index: usize) -> Self {
        if current.tiles()[index] != initial.tiles()[index]
            || current.attributes()[index] != initial.attributes()[index]
        {
            Self::Source
        } else {
            self
        }
    }
}

impl ClassicTilesetDocument {
    /// Prepare a tileset and palette import plan from a copy of the session.
    /// Complete the plan with [`Self::palettes_mut`] before the final preview. The supplied
    /// session and project files stay unchanged.
    ///
    /// # Errors
    /// Rejects a missing project root, invalid paths, read or decode errors and incompatible
    /// graphics data.
    pub fn begin_for_map(
        doc: &MapDocument,
        name: &str,
        options: &ClassicGraphicsOptions,
        session: &PaletteDocument,
    ) -> Result<(Self, crate::MapPalettePlan), ProjectError> {
        let root = doc.project_root()?;
        let mut options = options.clone();
        options.monochrome |= !palette_map_path(doc.project()?, name)?.is_file();
        let plan = crate::MapPalettePlan::for_map(doc, name, &options)?;
        let tileset = Self::open_colors(root, name, &options, session.clone())?;
        Ok((tileset, plan))
    }
    /// Load palettes and graphics with the map metadata. Skip missing optional roof colors.
    /// If the user must review individual imports, use [`Self::begin_for_map`].
    ///
    /// # Errors
    /// Rejects missing roots, invalid names, file access errors, invalid palettes and
    /// incompatible graphics data.
    pub fn open_for_map(
        doc: &MapDocument,
        name: &str,
        options: &ClassicGraphicsOptions,
    ) -> Result<Self, ProjectError> {
        let root = doc.project_root()?;
        validate_tileset(root, name)?;
        let mut options = options.clone();
        options.monochrome |= !palette_map_path(doc.project()?, name)?.is_file();
        let (bank, selected) = map_palette_bank(doc, name, &options)?;
        Self::open_colors(root, name, &options, PaletteDocument::new(bank, selected))
    }

    /// Load a tileset with the default Day colors and no map metadata. Use
    /// [`Self::open_for_map`] for map colors.
    ///
    /// # Errors
    /// Rejects invalid names, file access errors and incorrect graphics or palette data.
    pub fn open_in_project(
        root: &Path,
        name: &str,
        options: &ClassicGraphicsOptions,
    ) -> Result<Self, ProjectError> {
        Self::open_colors(root, name, options, PaletteDocument::default())
    }

    fn open_colors(
        root: &Path,
        name: &str,
        options: &ClassicGraphicsOptions,
        palettes: PaletteDocument,
    ) -> Result<Self, ProjectError> {
        let project = ProjectRoot::new(root)?;
        let root = project.path();
        let TileSources {
            before,
            main,
            after,
            main_offset: before_end,
            after_offset: middle_end,
            parts,
            mut sources,
        } = TileSources::open(
            &project,
            name,
            options.png_platform,
            crate::ProjectFormat::Master,
        )?;
        let path = palette_map_path(&project, name)?;
        let monochrome = options.monochrome || !path.is_file();
        let (ids, palette_source) = if !monochrome {
            let (observed, (ids, raw)) =
                read_verified_text(project.resolve(&path)?, 1024 * 1024, |_, raw| {
                    let ids = codecs::parse_palette_map(&raw)
                        .map_err(|e| ProjectError::codec(&path, e))?;
                    Ok((ids, raw))
                })?;
            sources.push(observed.clone());
            (ids, Some((observed, raw)))
        } else {
            (vec![8; if options.allow_256 { 256 } else { 96 }], None)
        };
        let allow_priority = options.allow_priority || ids.iter().any(|&id| id & 0x80 != 0);
        let blank = Tile::new([0; 64])?;
        let mut tiles = vec![blank.clone(); 256];
        let mut attributes = vec![9; 256];
        let mut slots = vec![Slot::Gap; 256];
        for i in 0..256 {
            let tile = if i < before.len() {
                Some(&before[i])
            } else if i >= before_end && i < before_end + main.len() {
                Some(&main[i - before_end])
            } else if i >= middle_end {
                Some(after.get(i - middle_end).unwrap_or(&blank))
            } else {
                None
            };
            if let Some(tile) = tile {
                let j = tile_slot(i, options.allow_256);
                tiles[j] = tile.clone();
                attributes[j] = ids.get(i).copied().unwrap_or(9);
                slots[j] = if i >= middle_end + after.len() {
                    Slot::Padding
                } else {
                    Slot::Source
                };
            }
        }
        let model = Tileset::new(tiles, attributes)?;
        let roof = options
            .roof
            .as_ref()
            .map(|name| {
                RoofDocument::open_in_project_with_png_platform(
                    root,
                    name,
                    std::array::from_fn(|i| ids.get(i + 0x0a).copied().unwrap_or(9)),
                    options.png_platform,
                )
            })
            .transpose()?;
        Ok(Self {
            png_platform: options.png_platform,
            root: root.to_owned(),
            name: name.into(),
            initial: model.clone(),
            model,
            palettes,
            slots,
            roof,
            sources,
            parts,
            palette_source,
            allow_256: options.allow_256,
            monochrome,
            allow_priority,
        })
    }

    /// Exact selected asset name, including compound suffixes.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// PNG alpha and grayscale rules for the source pixels.
    pub fn png_platform(&self) -> crate::PngPlatform {
        self.png_platform
    }
    /// Canonical project directory used for asset discovery.
    pub fn root(&self) -> &Path {
        &self.root
    }
    /// Prepare a replacement for Change Tileset. Keep the session palettes, tile mode and roof
    /// name.
    /// Reload the base and roof pixels, block definitions and collisions in a clean draft.
    ///
    /// Resolve unsaved asset edits before you accept the replacement. The operation keeps map
    /// bytes and history unchanged. This also applies to unavailable block IDs.
    ///
    /// # Errors
    /// Returns an error if the loader cannot read or validate the proposed assets.
    pub fn prepare_replacement(
        &self,
        name: &str,
    ) -> Result<(Self, BlocksetDocument), ProjectError> {
        self.prepare_replacement_in_mode(
            name,
            ClassicTileMode {
                monochrome: self.monochrome,
                allow_256: self.allow_256,
            },
        )
    }

    /// Prepare a replacement with explicit Monochrome and 256 Tiles options.
    /// If the palette map is absent, `Palette_Map::read` rules still permit monochrome.
    ///
    /// # Errors
    /// A read or validation error leaves the original document and files unchanged.
    pub fn prepare_replacement_in_mode(
        &self,
        name: &str,
        mode: ClassicTileMode,
    ) -> Result<(Self, BlocksetDocument), ProjectError> {
        let options = ClassicGraphicsOptions {
            png_platform: self.png_platform,
            allow_256: mode.allow_256,
            monochrome: mode.monochrome,
            roof: self.roof.as_ref().map(|r| r.name().to_owned()),
            ..Default::default()
        };
        let mut tileset = Self::open_colors(&self.root, name, &options, self.palettes.clone())?;
        // Priority data enables the option. A later map without priority data keeps the
        // current setting.
        tileset.allow_priority |= self.allow_priority;
        let blocks = BlocksetDocument::open_in_project(&self.root, name)?;
        // Validate the definitions before you give the replacement to the adapter.
        tileset.graphics(blocks.blockset())?;
        Ok((tileset, blocks))
    }
    /// Change only the roof overlay. Resolve unsaved roof edits first.
    /// A replacement keeps the previous roof edit flag. Removal clears it.
    ///
    /// # Errors
    /// If the name, file data or tile attributes are invalid, the previous roof stays
    /// unchanged. A read error has the same effect.
    pub fn change_roof(&mut self, name: Option<&str>) -> Result<(), ProjectError> {
        let modified = self
            .roof
            .as_ref()
            .is_some_and(|roof| roof.roof().tileset().is_modified());
        let roof = name
            .map(|name| {
                let mut roof = RoofDocument::open_in_project_with_png_platform(
                    &self.root,
                    name,
                    std::array::from_fn(|i| self.model.attributes()[i + 0x0a]),
                    self.png_platform,
                )?;
                if modified {
                    let value = roof.roof().tileset().snapshot(0)?;
                    roof.roof_mut()
                        .apply_batch(&[TileCommand::Set { tile: 0, value }])?;
                }
                Ok::<_, ProjectError>(roof)
            })
            .transpose()?;
        self.roof = roof;
        Ok(())
    }
    /// Read the base pixels and tile attributes without the roof overlay.
    pub fn tileset(&self) -> &Tileset {
        &self.model
    }
    /// Read the selected roof overlay, if present.
    pub fn roof(&self) -> Option<&RoofDocument> {
        self.roof.as_ref()
    }
    /// Edit the independent roof document, if present.
    pub fn roof_mut(&mut self) -> Option<&mut RoofDocument> {
        self.roof.as_mut()
    }
    /// Nine palettes for the current display set, including monochrome.
    pub fn colors(&self) -> &[Palette; 9] {
        self.palettes.bank().colors(self.palettes.selected())
    }
    /// Read the session colors, selection and edit state.
    pub fn palettes(&self) -> &PaletteDocument {
        &self.palettes
    }
    /// Edit palette colors or resolve a pending palette import plan.
    pub fn palettes_mut(&mut self) -> &mut PaletteDocument {
        &mut self.palettes
    }
    /// Return true for an editable tile ID in the current layout.
    pub fn tile_enabled(&self, id: u16) -> bool {
        id < 256
            && (self.allow_256 || id < 0x60 || (!self.monochrome && (0x80..0xe0).contains(&id)))
    }

    /// Find exact matches in the base tileset. Skip gaps and empty capacity until a change adds data.
    /// The filter can exclude slots that a roof covers in the block editor.
    pub fn duplicate_tiles(&self, include: impl Fn(u16) -> bool) -> Vec<Option<u16>> {
        self.model.duplicate_tiles(|id| {
            let i = usize::from(id);
            self.tile_enabled(id)
                && include(id)
                && self.slots[i].with_edits(&self.initial, &self.model, i) == Slot::Source
        })
    }

    /// True if all 256 tile slots are available.
    pub fn allow_256(&self) -> bool {
        self.allow_256
    }
    /// True if graphics use the monochrome palette.
    pub fn monochrome(&self) -> bool {
        self.monochrome
    }
    /// True if the session enables priority editing and priority palette output.
    pub fn allow_priority(&self) -> bool {
        self.allow_priority
    }
    /// Change the Tile Priority option. Keep attributes and pixel edit state unchanged.
    /// This option controls the available edits and the output for gaps and padding in the
    /// palette map.
    pub fn set_allow_priority(&mut self, enabled: bool) {
        self.allow_priority = enabled;
    }
    /// Observed component PNG and palette-map destinations.
    pub fn outputs(&self) -> Vec<&SaveTarget> {
        self.parts
            .iter()
            .map(|p| &p.output)
            .chain(self.palette_source.iter().map(|(target, _)| target))
            .collect()
    }
    /// Observed files that supplied this tileset’s source data.
    pub fn source_files(&self) -> &[SaveTarget] {
        &self.sources
    }
    /// Hash the file records, tile mode and block definitions for the trim operation.
    /// The hash depends on local paths. Use it only with the same project copy.
    pub fn content_hash(&self, blocks: &Blockset) -> String {
        let mut hash = Sha256::new();
        hash.update([
            self.png_platform as u8,
            u8::from(self.allow_256),
            u8::from(self.monochrome),
            u8::from(self.allow_priority),
        ]);
        hash.update(blocks.bytes());
        let observations: std::collections::BTreeMap<_, _> = self
            .sources
            .iter()
            .chain(self.outputs())
            .map(|s| (&s.path, s.hash))
            .collect();
        for (path, observed) in observations {
            let path = path.as_os_str().as_encoded_bytes();
            hash.update((path.len() as u64).to_le_bytes());
            hash.update(path);
            hash.update([u8::from(observed.is_some())]);
            if let Some(observed) = observed {
                hash.update(observed);
            }
        }
        crate::file_io::hex_hash(hash.finalize().into())
    }
    /// Describe the trimmed files and their hashes. Keep the files and draft unchanged.
    ///
    /// # Errors
    /// Rejects changed sources or destinations, unsupported layouts, encoding errors and read
    /// errors.
    pub fn preview_save(&self, blocks: &Blockset) -> Result<Vec<TilesetOutput>, ProjectError> {
        let prepared = self.prepare_save(blocks)?;
        Ok(prepared.changes.iter().map(TilesetOutput::from).collect())
    }
    /// Apply tile commands as one edit and update the roof palette attributes.
    ///
    /// # Errors
    /// An invalid command leaves the model unchanged. The roof keeps its pixel edit state when
    /// the attributes change.
    pub fn apply_batch(&mut self, commands: &[TileCommand]) -> Result<(), ProjectError> {
        self.model.apply_batch(commands)?;
        if !commands.is_empty()
            && let Some(roof) = &mut self.roof
        {
            roof.roof_mut()
                .synchronize_attributes(std::array::from_fn(|i| {
                    self.model.attributes()[i + 0x0a]
                }))?;
        }
        Ok(())
    }

    /// Build CPU graphics from the base tiles, display palettes and optional roof.
    ///
    /// # Errors
    /// Rejects invalid block references or inconsistent graphics lengths.
    pub fn graphics(&self, blocks: &Blockset) -> Result<Graphics, ProjectError> {
        self.graphics_with_palettes(blocks, &self.palettes)
    }

    /// Preview the map and roof with proposed palettes. Keep the document, selection and
    /// history unchanged.
    ///
    /// # Errors
    /// Rejects invalid graphics lengths, block references or palette attributes.
    pub fn graphics_with_palettes(
        &self,
        blocks: &Blockset,
        session: &PaletteDocument,
    ) -> Result<Graphics, ProjectError> {
        let colors = session.bank().colors(session.selected());
        let mut tiles = self.model.tiles().to_vec();
        let mut priorities: Vec<_> = self
            .model
            .attributes()
            .iter()
            .map(|a| a & 0x80 != 0)
            .collect();
        let mut palettes = Vec::with_capacity(256);
        for i in 0..256 {
            let attr = self.model.attributes()[i];
            palettes.push(
                if self.slots[i].with_edits(&self.initial, &self.model, i) == Slot::Gap {
                    [[255; 3]; 4]
                } else {
                    tile_palette(attr, colors, self.monochrome)?
                },
            );
        }
        if let Some(roof) = &self.roof {
            for (i, tile) in roof.roof().tileset().tiles().iter().enumerate() {
                let slot = i + 0x0a;
                tiles[slot] = tile.clone();
                let attr = roof.roof().tileset().attributes()[i];
                priorities[slot] = attr & 0x80 != 0;
                palettes[slot] = tile_palette(attr, colors, self.monochrome)?;
            }
        }
        Ok(Graphics::new(tiles, palettes, blocks.blocks().to_vec())?
            .with_tile_priorities(priorities)?)
    }

    /// Prepare PNG outputs even for 2bpp, CHR and LZ imports. Keep those source files
    /// unchanged.
    /// Validate the source and destination files. Encode every output before replacement.
    fn prepare_save(&self, blocks: &Blockset) -> Result<Prepared, ProjectError> {
        for source in &self.sources {
            source.verify()?;
        }
        let mut draft = self.model.clone();
        if !draft.is_modified() {
            return Ok(Prepared {
                draft,
                changes: Vec::new(),
                palette_bytes: None,
                allow_priority: self.allow_priority,
            });
        }
        draft.trim_unused(blocks);
        let mut changes = encode_parts(
            &self.parts,
            self.palette_source
                .as_ref()
                .map(|(target, _)| target.path()),
            None,
            |offset, count| Ok(draft.export_region(offset, count, self.allow_256)?),
        )?;
        let allow_priority = self.allow_priority;
        let palette_bytes = if let Some((target, raw)) = &self.palette_source {
            let canonical = draft.palette_map_asm(self.allow_256, allow_priority)?;
            let bytes = tile_palettes::encode(&target.path, raw, &canonical)?;
            changes.push(Change {
                path: target.path.clone(),
                expected: target.hash,
                bytes: bytes.clone(),
            });
            Some(bytes)
        } else {
            None
        };
        // Validate the sources again after PNG encoding and before the first write.
        for source in &self.sources {
            source.verify()?;
        }
        for change in &changes {
            if optional_hash(&change.path)? != change.expected {
                return Err(ProjectError::Conflict(change.path.clone()));
            }
        }
        Ok(Prepared {
            draft,
            changes,
            palette_bytes,
            allow_priority,
        })
    }

    /// Trim and save changed graphics and palette map files. Use the saved draft only after
    /// success.
    ///
    /// # Errors
    /// A conflict, export error or file access failure leaves the edits in memory.
    /// If restoration fails after a partial write, the error identifies the recovery files.
    pub fn save(&mut self, blocks: &Blockset) -> Result<(), ProjectError> {
        let Prepared {
            mut draft,
            changes,
            palette_bytes,
            allow_priority,
        } = self.prepare_save(blocks)?;
        if changes.is_empty() {
            return Ok(());
        }
        persist_pair(&changes)?;
        let old_assets: Vec<_> = self
            .parts
            .iter()
            .filter_map(|p| p.source.as_ref().map(|s| s.path.clone()))
            .collect();
        // Record the exact bytes from the save. A later external edit must remain detectable.
        for change in &changes {
            let hash = Some(<[u8; 32]>::from(Sha256::digest(&change.bytes)));
            for source in &mut self.sources {
                if source.path == change.path {
                    source.hash = hash;
                }
            }
            for part in &mut self.parts {
                if part.output.path == change.path {
                    part.output.hash = hash;
                    if part.source.as_ref().is_none_or(|s| s.path != change.path) {
                        self.sources.push(part.output.clone());
                    }
                    part.source = Some(part.output.clone());
                }
            }
            if let Some((target, _)) = &mut self.palette_source
                && target.path == change.path
            {
                target.hash = hash;
            }
        }
        self.sources.retain(|s| {
            !old_assets.contains(&s.path)
                || self.parts.iter().any(|p| {
                    p.source
                        .as_ref()
                        .is_some_and(|current| current.path == s.path)
                })
        });
        if let Some(bytes) = palette_bytes
            && let Some((_, raw)) = &mut self.palette_source
        {
            *raw = String::from_utf8(bytes).expect("palette encoder emits UTF-8");
        }
        for (i, slot) in self.slots.iter_mut().enumerate() {
            *slot = slot.with_edits(&self.initial, &draft, i);
        }
        draft.mark_saved();
        self.initial = draft.clone();
        self.model = draft;
        self.allow_priority = allow_priority;
        Ok(())
    }
}
