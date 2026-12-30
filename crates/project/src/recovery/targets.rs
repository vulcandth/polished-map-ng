//! Identify the output group from the project paths. A hash alone cannot identify an asset.

use super::*;
use crate::{
    AttributeStorage, PngPlatform, ProjectFormat,
    asset_paths::{AssetKind, ProjectRoot},
    collisions::CollisionDocument,
    graphics::graphics_directories,
    png_import::read_png_tiles,
};
use std::collections::BTreeSet;

const SLOT: &str = "{tileset}";

pub(super) fn folders(project: &ProjectRoot) -> BTreeSet<PathBuf> {
    let mut result = BTreeSet::from([project.path().to_owned()]);
    result.extend(graphics_directories(project, ProjectFormat::Master));
    for kind in [
        AssetKind::ClassicBlocks,
        AssetKind::AttributedBlocks,
        AssetKind::Attributes,
        AssetKind::Collisions,
        AssetKind::PaletteMap,
    ] {
        for path in kind.candidates(project, SLOT) {
            if let Some(parent) = path.parent() {
                result.insert(parent.to_owned());
            }
        }
    }
    result
}

fn stem<'a>(path: &'a Path, pattern: &Path) -> Option<&'a str> {
    if path.parent()?.as_os_str() != pattern.parent()?.as_os_str() {
        return None;
    }
    let (left, right) = pattern.file_name()?.to_str()?.split_once(SLOT)?;
    let name = path
        .file_name()?
        .to_str()?
        .strip_prefix(left)?
        .strip_suffix(right)?;
    // A compound tileset name can include both a prefix and a suffix.
    if name.is_empty() || name.len() > 180 || !crate::config::component(&name.replace(',', "_")) {
        return None;
    }
    Some(name)
}

fn asset<'a>(project: &ProjectRoot, path: &'a Path, kind: AssetKind) -> Option<&'a str> {
    kind.candidates(project, SLOT)
        .iter()
        .find_map(|p| stem(path, p))
}

fn matches_asset(project: &ProjectRoot, path: &Path, kind: AssetKind, name: &str) -> bool {
    kind.candidates(project, name)
        .iter()
        .any(|p| p.as_os_str() == path.as_os_str())
}

fn graphic<'a>(project: &ProjectRoot, path: &'a Path) -> Option<&'a str> {
    graphics_directories(project, ProjectFormat::Master)
        .into_iter()
        .find_map(|dir| stem(path, &dir.join(format!("{SLOT}.png"))))
}

pub(super) enum Group {
    Blocks { attributes: bool, collisions: bool },
    Tiles { palette: bool },
}

impl Group {
    pub(super) fn identify(
        project: &ProjectRoot,
        journal: &Path,
        entries: &[Entry],
    ) -> Result<Self, ProjectError> {
        let bad = || {
            invalid(
                journal,
                "The targets do not form one project blockset or tileset.",
            )
        };
        let first = &entries[0].target;
        if first.parent().map(Path::as_os_str) != journal.parent().map(Path::as_os_str) {
            return Err(bad());
        }
        if let Some(name) = asset(project, first, AssetKind::ClassicBlocks) {
            let attrs = entries.get(1).is_some_and(|e| {
                matches_asset(project, first, AssetKind::AttributedBlocks, name)
                    && matches_asset(project, &e.target, AssetKind::Attributes, name)
            });
            let index = 1 + usize::from(attrs);
            let collisions = entries
                .get(index)
                .is_some_and(|e| matches_asset(project, &e.target, AssetKind::Collisions, name));
            if (attrs || collisions) && entries.len() == index + usize::from(collisions) {
                return Ok(Self::Blocks {
                    attributes: attrs,
                    collisions,
                });
            }
        }
        // A split tileset has up to three PNG files in this order. The full name identifies
        // the main file. A classic palette map can follow the last image.
        for e in entries {
            let Some(name) = graphic(project, &e.target) else {
                continue;
            };
            let components = crate::tile_sources::component_names(name);
            let mut parts = components.into_iter().filter(|n| !n.is_empty());
            let mut targets = entries.iter();
            if parts.all(|part| {
                targets.next().is_some_and(|entry| {
                    entry.target.parent() == e.target.parent()
                        && graphic(project, &entry.target) == Some(part)
                })
            }) {
                let palette = match targets.next() {
                    None => false,
                    Some(last)
                        if matches_asset(project, &last.target, AssetKind::PaletteMap, name) =>
                    {
                        true
                    }
                    Some(_) => continue,
                };
                if targets.next().is_none() {
                    return Ok(Self::Tiles { palette });
                }
            }
        }
        Err(bad())
    }

    pub(super) fn validate(
        &self,
        entries: &[Entry],
        copies: &[Copies],
    ) -> Result<(), ProjectError> {
        for original in [false, true] {
            let data = |index: usize| {
                if original {
                    copies[index].before.as_deref()
                } else {
                    Some(copies[index].after.as_slice())
                }
            };
            match *self {
                Self::Blocks {
                    attributes,
                    collisions,
                } => {
                    let blocks = data(0)
                        .map(polished_map_core::Blockset::from_bytes)
                        .transpose()?;
                    if attributes && let Some(attrs) = data(1) {
                        polished_map_core::Blockset::from_bytes(attrs)?;
                        if data(0).is_some_and(|offsets| offsets.len() != attrs.len()) {
                            return Err(invalid(
                                &entries[1].target,
                                "The block and attribute counts are different.",
                            ));
                        }
                    }
                    let index = 1 + usize::from(attributes);
                    if collisions && let Some(bytes) = data(index) {
                        let path = &entries[index].target;
                        let count = blocks.as_ref().map_or(256, |b| b.blocks().len());
                        let collision =
                            CollisionDocument::from_bytes(path.clone(), bytes.to_vec(), count)?;
                        if let Some(blocks) = blocks {
                            blocks.with_collisions(collision.rows())?;
                        }
                        if !original {
                            check_collisions(path, &copies[index], &collision, &copies[0])?;
                        }
                    }
                }
                Self::Tiles { palette } => {
                    let images = copies.len() - usize::from(palette);
                    let mut count = 0;
                    for (i, entry) in entries.iter().take(images).enumerate() {
                        if let Some(bytes) = data(i) {
                            count += read_png_tiles(
                                &entry.target,
                                bytes,
                                PngPlatform::default(),
                                AttributeStorage::BlockOccurrences,
                            )?
                            .len();
                        }
                    }
                    if count > 512 {
                        return Err(invalid(
                            &entries[0].target,
                            "The graphics contain more than 512 tiles.",
                        ));
                    }
                    if palette && !original {
                        check_palettes(&entries[images].target, &copies[images])?;
                    }
                }
            }
        }
        Ok(())
    }
}

// Repeat the normal encoders. The hash verifies the copy, but it does not identify
// which bytes belong to this blockset or palette table.
fn check_collisions(
    path: &Path,
    copies: &Copies,
    saved: &CollisionDocument,
    blocks: &Copies,
) -> Result<(), ProjectError> {
    let rows = saved.rows();
    if let Some(before) = &copies.before {
        let count = if let Some(original) = &blocks.before {
            polished_map_core::Blockset::from_bytes(original)?
                .blocks()
                .len()
        } else {
            rows.len()
        };
        let old = CollisionDocument::from_bytes(path.to_owned(), before.clone(), count)?;
        if old.encode(&rows)? == copies.after {
            return Ok(());
        }
    } else if saved.is_binary() {
        if copies.after.len() == rows.len() * 4 {
            return Ok(());
        }
    } else {
        // A new collision file has no local source for labels or other assembly.
        // Permit comments and complete rows only. The decoder checked each of these rows.
        let text = std::str::from_utf8(&copies.after).map_err(|_| unrelated(path))?;
        let mut count = 0;
        for line in text.lines() {
            let code = line.split(';').next().unwrap_or_default().trim_end();
            if code.is_empty() {
                continue;
            }
            if !code.starts_with([' ', '\t'])
                || !code
                    .trim_start_matches([' ', '\t'])
                    .strip_prefix("tilecoll")
                    .is_some_and(|s| s.starts_with(char::is_whitespace))
            {
                return Err(unrelated(path));
            }
            count += 1;
        }
        if count == rows.len() {
            return Ok(());
        }
    }
    Err(unrelated(path))
}

fn check_palettes(path: &Path, copies: &Copies) -> Result<(), ProjectError> {
    let original = copies
        .before
        .as_deref()
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
        .ok_or_else(|| unrelated(path))?;
    let saved = std::str::from_utf8(&copies.after).map_err(|_| unrelated(path))?;
    if crate::tile_palettes::matches_save(path, original, saved)? {
        Ok(())
    } else {
        Err(unrelated(path))
    }
}

fn unrelated(path: &Path) -> ProjectError {
    invalid(
        path,
        "The recovery copies contain changes outside the project table.",
    )
}
