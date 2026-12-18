//! Compound graphics layout from the pinned Tileset::read_graphics and
//! Config::tileset_{before,after}_path. Both models load the same source parts.
//! Only the storage adapter knows how to assign tile slots and trim a region.
use crate::{
    PngPlatform, ProjectError, ProjectFormat, SaveTarget,
    file_io::prepare_target,
    graphics::{encode_grayscale_png, graphics_directory, graphics_path, read_tiles_for_storage},
    transaction::Change,
};
use polished_map_core::{RgbImage, Tile};
use std::path::Path;

#[derive(Clone, Debug)]
pub(crate) struct Part {
    pub source: Option<SaveTarget>,
    pub output: SaveTarget,
    pub offset: usize,
    pub count: Option<usize>,
}

/// Raw parts are deliberately separate from padding. A missing tile and a
/// defined, blank tile can produce different trim and export decisions.
pub(crate) struct TileSources {
    pub before: Vec<Tile>,
    pub main: Vec<Tile>,
    pub after: Vec<Tile>,
    pub main_offset: usize,
    pub after_offset: usize,
    pub parts: Vec<Part>,
    // Classic callers expose input observations in discovery order (main first).
    pub sources: Vec<SaveTarget>,
}

impl TileSources {
    pub fn open(
        root: &Path,
        name: &str,
        platform: PngPlatform,
        format: ProjectFormat,
    ) -> Result<Self, ProjectError> {
        let directory = graphics_directory(root, name, format)?;
        let (prefix, suffix) = name
            .split_once('.')
            .map(|(_, s)| s.split_once(',').unwrap_or((s, "")))
            .unwrap_or(("", ""));
        let load = |component: &str, optional: bool| -> Result<_, ProjectError> {
            if component.is_empty() {
                return Ok((Vec::new(), None));
            }
            let path = graphics_path(&directory, component)?;
            if optional && !crate::asset_paths::is_file(&path)? {
                return Ok((Vec::new(), None));
            }
            let source = prepare_target(&path)?;
            let tiles = read_tiles_for_storage(&path, platform, format)?;
            source.verify()?;
            Ok((tiles, Some(source)))
        };
        let (main, main_source) = load(name, false)?;
        let (before, before_source) = load(prefix, true)?;
        let (after, after_source) = load(suffix, true)?;
        let main_offset = before.len().div_ceil(16) * 16;
        let main_count = if after.is_empty() {
            main.len()
        } else {
            main.len().div_ceil(16) * 16
        };
        let after_offset = main_offset + main_count;
        if format == ProjectFormat::PlusPlus && after_offset + after.len() > 512 {
            return Err(ProjectError::Format {
                path: directory.join(name),
                message: "compound attributed graphics exceed 512 tiles including row padding"
                    .into(),
            });
        }
        let sources = main_source
            .iter()
            .chain(&before_source)
            .chain(&after_source)
            .cloned()
            .collect();
        let mut parts = Vec::new();
        for (stem, source, offset, count) in [
            (prefix, before_source, 0, Some(main_offset)),
            (
                name,
                main_source,
                main_offset,
                (!suffix.is_empty()).then_some(main_count),
            ),
            (suffix, after_source, after_offset, None),
        ] {
            if !stem.is_empty() {
                // Classic export rejects empty fixed regions. Raw sheets trim
                // an empty optional region from the current definition flags.
                let count = count.filter(|&n| n != 0 || format == ProjectFormat::Master);
                parts.push(Part {
                    source,
                    output: prepare_target(&directory.join(format!("{stem}.png")))?,
                    offset,
                    count,
                });
            }
        }
        Ok(Self {
            before,
            main,
            after,
            main_offset,
            after_offset,
            parts,
            sources,
        })
    }
}

/// Encode every output before starting a transaction. Repeated file names
/// would otherwise let one part overwrite a different part of the same sheet.
pub(crate) fn encode_parts(
    parts: &[Part],
    palette_path: Option<&Path>,
    tile_limit: Option<usize>,
    mut export: impl FnMut(usize, Option<usize>) -> Result<RgbImage, ProjectError>,
) -> Result<Vec<Change>, ProjectError> {
    let mut destinations = std::collections::BTreeSet::from_iter(palette_path);
    let mut output_tiles = 0;
    let mut changes = Vec::with_capacity(parts.len());
    for part in parts {
        if !destinations.insert(part.output.path.as_path()) {
            return Err(ProjectError::Format {
                path: part.output.path.clone(),
                message: "compound outputs resolve to the same destination".into(),
            });
        }
        let raster = export(part.offset, part.count)?;
        output_tiles += raster.width as usize * raster.height as usize / 64;
        if let Some(limit) = tile_limit
            && output_tiles > limit
        {
            return Err(ProjectError::Format {
                path: part.output.path.clone(),
                message: format!(
                    "saved compound graphics would exceed {limit} tiles when reopened"
                ),
            });
        }
        changes.push(Change {
            path: part.output.path.clone(),
            expected: part.output.hash,
            bytes: encode_grayscale_png(&part.output.path, &raster)?,
        });
    }
    Ok(changes)
}
