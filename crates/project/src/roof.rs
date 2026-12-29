//! Roof file paths and saves from `Config::roof_png_path` and `Main_Window::save_roof`.
//! A roof has its own edit state.
use crate::{
    ProjectError, SaveTarget, TilesetOutput,
    file_io::persist_bytes,
    graphics::{encode_grayscale_png, graphics_path, read_project_tiles},
};
use polished_map_core::Roof;
use sha2::{Digest, Sha256};
use std::path::Path;

/// List roof names as in `Map_Options_Dialog`. Ignore case in the extension. Keep each
/// distinct filename stem once.
///
/// # Errors
/// Returns an error for an invalid project root or a directory or file access failure.
pub fn list_roofs(root: &Path) -> Result<Vec<String>, ProjectError> {
    let project = crate::asset_paths::ProjectRoot::new(root)?;
    let dir = project.path().join("gfx/tilesets/roofs");
    let mut names = crate::asset_names::graphics_stems(
        &project,
        &dir,
        &[".2bpp.lz", ".2bpp", ".chr", ".png"],
        false,
    )?;
    let mut seen = std::collections::HashSet::new();
    names.retain(|name| seen.insert(name.clone()));
    Ok(names)
}

#[derive(Clone, Debug)]
/// Nine roof tiles with input and PNG output paths.
///
/// The editor saves roof pixels independently of base tiles, maps and palettes.
pub struct RoofDocument {
    png_platform: crate::PngPlatform,
    name: String,
    model: Roof,
    source: SaveTarget,
    output: SaveTarget,
}
impl RoofDocument {
    /// Find and load exactly nine roof tiles.
    ///
    /// # Errors
    /// Rejects invalid names, read or decode failures, incorrect tile counts and changes
    /// during the read.
    pub fn open_in_project(
        root: &Path,
        name: &str,
        attributes: [u8; 9],
    ) -> Result<Self, ProjectError> {
        Self::open_in_project_with_png_platform(
            root,
            name,
            attributes,
            crate::PngPlatform::default(),
        )
    }
    /// Load a roof with explicit PNG alpha rules and nine palette attributes.
    ///
    /// # Errors
    /// Rejects invalid names or attributes, read or decode failures, incorrect tile counts and
    /// changes during the read.
    pub fn open_in_project_with_png_platform(
        root: &Path,
        name: &str,
        attributes: [u8; 9],
        png_platform: crate::PngPlatform,
    ) -> Result<Self, ProjectError> {
        let project = crate::asset_paths::ProjectRoot::new(root)?;
        let directory = project.path().join("gfx/tilesets/roofs");
        let path = graphics_path(&directory, name)?;
        let (tiles, source) =
            read_project_tiles(&project, &path, png_platform, crate::ProjectFormat::Master)?;
        let tiles = tiles.try_into().map_err(|_| ProjectError::Format {
            path: path.clone(),
            message: "roof graphics must contain exactly nine tiles".into(),
        })?;
        let output = project.output(&directory.join(format!("{name}.png")), Some(&source))?;
        Self::from_source(name, png_platform, tiles, attributes, source, output)
    }
    fn from_source(
        name: &str,
        png_platform: crate::PngPlatform,
        tiles: [polished_map_core::Tile; 9],
        attributes: [u8; 9],
        source: SaveTarget,
        output: SaveTarget,
    ) -> Result<Self, ProjectError> {
        Ok(Self {
            png_platform,
            name: name.into(),
            model: Roof::new(tiles, attributes)?,
            source,
            output,
        })
    }
    /// Selected roof asset name without its graphics extension.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// PNG alpha and grayscale rules for this document.
    pub fn png_platform(&self) -> crate::PngPlatform {
        self.png_platform
    }
    /// Read the nine roof tiles and their edit state.
    pub fn roof(&self) -> &Roof {
        &self.model
    }
    /// Edit the roof with commands that the model checks as a batch.
    pub fn roof_mut(&mut self) -> &mut Roof {
        &mut self.model
    }
    /// Input path and hash. After a save, the PNG output becomes the source.
    pub fn source(&self) -> &SaveTarget {
        &self.source
    }
    /// Observed PNG destination used by [`Self::save`].
    pub fn output(&self) -> &SaveTarget {
        &self.output
    }
    /// Recorded input and output state. Excludes unsaved edits.
    pub fn content_hash(&self) -> String {
        let mut hash = Sha256::new();
        hash.update([self.png_platform as u8]);
        for file in [&self.source, &self.output] {
            let path = file.path.as_os_str().as_encoded_bytes();
            hash.update((path.len() as u64).to_le_bytes());
            hash.update(path);
            hash.update([u8::from(file.hash.is_some())]);
            if let Some(observed) = file.hash {
                hash.update(observed);
            }
        }
        crate::file_io::hex_hash(hash.finalize().into())
    }
    fn prepared_bytes(&self) -> Result<Option<Vec<u8>>, ProjectError> {
        for file in [&self.source, &self.output] {
            file.verify()?;
        }
        if !self.model.tileset().is_modified() {
            return Ok(None);
        }
        encode_grayscale_png(&self.output.path, &self.model.export()).map(Some)
    }
    /// Describe the PNG output without a file or state change. Returns `None` if the roof has
    /// no edits.
    ///
    /// # Errors
    /// Returns an error for file changes, read errors or PNG encoding failures.
    pub fn preview_save(&self) -> Result<Option<TilesetOutput>, ProjectError> {
        Ok(self
            .prepared_bytes()?
            .map(|bytes| TilesetOutput::preview(&self.output.path, self.output.hash, &bytes)))
    }
    /// Save roof edits to PNG. The file checks also apply to a save without edits.
    ///
    /// # Errors
    /// File changes, encoding errors and file access errors leave the edits in memory.
    pub fn save(&mut self) -> Result<(), ProjectError> {
        let Some(bytes) = self.prepared_bytes()? else {
            return Ok(());
        };
        self.source.verify()?;
        persist_bytes(&self.output.path, self.output.hash, &bytes)?;
        self.output.hash = Some(Sha256::digest(&bytes).into());
        self.source = self.output.clone();
        self.model.mark_saved();
        Ok(())
    }
}
