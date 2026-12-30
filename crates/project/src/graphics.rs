//! Classic graphics from `Config::tileset_{before,after}_path` and
//! `Tileset::{read_graphics,read_roof_graphics}`.
//! See `upstream.lock.toml` for source revisions.
use std::path::{Path, PathBuf};

use polished_map_core::{Graphics, RgbImage, Tile};

use crate::{ClassicGraphicsOptions, MapDocument, ProjectError, codecs, read_bounded};

/// Load classic graphics with project palettes, map metadata and roof colors.
///
/// # Errors
/// Returns an error if the map has no project root or the loader cannot read or interpret the
/// assets.
pub fn load_classic_map_graphics(
    doc: &MapDocument,
    tileset: &str,
    options: &ClassicGraphicsOptions,
) -> Result<Graphics, ProjectError> {
    let source = crate::ClassicTilesetDocument::open_for_map(doc, tileset, options)?;
    let root = doc.project_root()?;
    let blocks = crate::BlocksetDocument::open_in_project(root, tileset)?;
    source.graphics(blocks.blockset())
}

/// Load classic graphics with the Day palette and no map metadata.
///
/// # Errors
/// Returns an error if the project or asset data is invalid or inaccessible.
pub fn load_classic_graphics(
    root: &Path,
    tileset: &str,
    allow_256: bool,
) -> Result<Graphics, ProjectError> {
    let source = crate::ClassicTilesetDocument::open_in_project(
        root,
        tileset,
        &ClassicGraphicsOptions {
            allow_256,
            ..Default::default()
        },
    )?;
    let blocks = crate::BlocksetDocument::open_in_project(root, tileset)?;
    source.graphics(blocks.blockset())
}

pub(crate) fn validate_tileset(root: &Path, tileset: &str) -> Result<(), ProjectError> {
    if tileset.is_empty()
        || tileset.contains(['/', '\\', ':', '\0'])
        || matches!(tileset, "." | "..")
    {
        return Err(ProjectError::Format {
            path: root.into(),
            message: "tileset must be a project-local name".into(),
        });
    }
    Ok(())
}

pub(crate) fn tile_slot(i: usize, allow_256: bool) -> usize {
    if !allow_256 && i >= 0x60 {
        if i >= 0xe0 { i - 0x80 } else { i + 0x20 }
    } else {
        i
    }
}

pub(crate) fn graphics_path(directory: &Path, name: &str) -> Result<PathBuf, ProjectError> {
    validate_tileset(directory, name)?;
    let candidates = ["png", "2bpp", "CHR", "2bpp.lz"]
        .map(|extension| directory.join(format!("{name}.{extension}")));
    for path in &candidates {
        if crate::asset_paths::is_file(path)? {
            return Ok(path.clone());
        }
    }
    Ok(candidates[3].clone())
}

pub(crate) fn graphics_directories(
    project: &crate::asset_paths::ProjectRoot,
    format: crate::ProjectFormat,
) -> Vec<PathBuf> {
    let root = project.path();
    if let Some(directory) = &project.config().paths.graphics {
        return vec![root.join(directory)];
    }
    let mut paths = vec![root.join("MAPDATA"), root.join("gfx/tilesets")];
    if format == crate::ProjectFormat::PlusPlus {
        paths.reverse();
    }
    paths
}

/// Search for the selected asset in the preferred directory for the format first. Then try the
/// other graphics directory.
pub(crate) fn graphics_directory(
    project: &crate::asset_paths::ProjectRoot,
    name: &str,
    format: crate::ProjectFormat,
) -> Result<PathBuf, ProjectError> {
    let root = project.path();
    let directories = graphics_directories(project, format);
    if directories.len() == 1 {
        return Ok(directories[0].clone());
    }
    for directory in &directories {
        if crate::asset_paths::is_file(&graphics_path(directory, name)?)? {
            return Ok(directory.clone());
        }
    }
    // Keep the expected path in missing-asset diagnostics.
    if format == crate::ProjectFormat::Master && directories[0].is_dir() {
        Ok(directories[0].clone())
    } else {
        Ok(root.join("gfx/tilesets"))
    }
}

pub(crate) fn palette_map_path(
    root: &crate::asset_paths::ProjectRoot,
    tileset: &str,
) -> Result<PathBuf, ProjectError> {
    crate::asset_paths::AssetKind::PaletteMap.path(root, tileset)
}

fn text<'a>(path: &Path, bytes: &'a [u8]) -> Result<&'a str, ProjectError> {
    std::str::from_utf8(bytes).map_err(|e| ProjectError::Format {
        path: path.into(),
        message: e.to_string(),
    })
}

pub(crate) fn read_project_tiles(
    project: &crate::asset_paths::ProjectRoot,
    path: &Path,
    platform: crate::PngPlatform,
    format: crate::ProjectFormat,
) -> Result<(Vec<Tile>, crate::SaveTarget), ProjectError> {
    let (source, tiles) =
        crate::file_io::read_verified(project.resolve(path)?, 8 * 1024 * 1024, |_, bytes| {
            decode_tiles(path, &bytes, platform, format)
        })?;
    Ok((tiles, source))
}

/// Read PNG, 2bpp, CHR or LZ tiles within the capacity of the format.
/// Count only decoded tiles to keep unused slots undefined.
///
/// # Errors
/// Rejects unreadable files, invalid or oversized data and unknown extensions.
pub fn read_tiles_for_storage(
    path: &Path,
    png_platform: crate::PngPlatform,
    format: crate::ProjectFormat,
) -> Result<Vec<Tile>, ProjectError> {
    let bytes = read_bounded(path, 8 * 1024 * 1024)?;
    decode_tiles(path, &bytes, png_platform, format)
}

fn decode_tiles(
    path: &Path,
    bytes: &[u8],
    png_platform: crate::PngPlatform,
    format: crate::ProjectFormat,
) -> Result<Vec<Tile>, ProjectError> {
    let extension = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let storage = format.attribute_storage();
    let decode = |bytes: &[u8]| {
        codecs::decode_tiles(bytes, storage).map_err(|e| ProjectError::codec(path, e))
    };
    match extension.as_str() {
        "2bpp" => decode(bytes),
        "lz" => decode(
            &codecs::decompress_lz(bytes, storage.tile_capacity() * 16)
                .map_err(|e| ProjectError::codec(path, e))?,
        ),
        "chr" => decode(
            &codecs::parse_asm(text(path, bytes)?).map_err(|e| ProjectError::codec(path, e))?,
        ),
        "png" => crate::png_import::read_png_tiles(path, bytes, png_platform, storage),
        _ => Err(ProjectError::Format {
            path: path.into(),
            message: "unsupported graphics extension".into(),
        }),
    }
}

/// Write RGB8 pixels to PNG. This operation can replace an existing file.
///
/// Use [`write_new_png`] for a new file or [`write_png_export`] for a checked replacement.
/// This function checks the image before it opens the file. A later failure can leave a
/// partial file.
///
/// # Errors
/// Rejects zero dimensions, an incorrect RGB byte count, encoding errors and file access
/// errors.
pub fn write_png(path: &Path, raster: &RgbImage) -> Result<(), ProjectError> {
    validate_rgb(path, raster)?;
    image::save_buffer_with_format(
        path,
        &raster.pixels,
        raster.width,
        raster.height,
        image::ColorType::Rgb8,
        image::ImageFormat::Png,
    )
    .map_err(|e| ProjectError::Format {
        path: path.into(),
        message: e.to_string(),
    })
}

/// Encode a complete PNG before you create the destination. Keep any existing file unchanged.
///
/// # Errors
/// Returns a conflict if the destination exists. Invalid dimensions, incorrect RGB data,
/// encoding errors and file access errors also prevent the write.
pub fn write_new_png(path: &Path, raster: &RgbImage) -> Result<(), ProjectError> {
    write_observed_png(path, None, raster)
}

/// Save a PNG after the caller confirms the destination. Examine the file before and after
/// encoding.
/// An external program can change the file between the final check and the rename.
///
/// # Errors
/// Rejects a file conflict, invalid image data or dimensions, encoding errors and file access
/// errors.
pub fn write_png_export(
    target: &crate::PngExportTarget,
    raster: &RgbImage,
) -> Result<(), ProjectError> {
    write_observed_png(target.path(), target.observed.hash, raster)
}

fn write_observed_png(
    path: &Path,
    expected_hash: Option<[u8; 32]>,
    raster: &RgbImage,
) -> Result<(), ProjectError> {
    use image::ImageEncoder;
    validate_rgb(path, raster)?;
    if raster.width > 8160 || raster.height > 8160 {
        return Err(ProjectError::Format {
            path: path.into(),
            message: "invalid RGB image dimensions or byte count".into(),
        });
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    if crate::png_export::png_hash(path)? != expected_hash {
        return Err(ProjectError::Conflict(path.into()));
    }
    let mut staged =
        tempfile::NamedTempFile::new_in(parent).map_err(|e| ProjectError::io(path, e))?;
    if expected_hash.is_some() {
        staged
            .as_file()
            .set_permissions(fs_permissions(path)?)
            .map_err(|e| ProjectError::io(path, e))?;
    }
    image::codecs::png::PngEncoder::new(&mut staged)
        .write_image(
            &raster.pixels,
            raster.width,
            raster.height,
            image::ExtendedColorType::Rgb8,
        )
        .map_err(|e| ProjectError::Format {
            path: path.into(),
            message: e.to_string(),
        })?;
    staged
        .as_file()
        .sync_all()
        .map_err(|e| ProjectError::io(path, e))?;
    if crate::png_export::png_hash(path)? != expected_hash {
        return Err(ProjectError::Conflict(path.into()));
    }
    let result = if expected_hash.is_some() {
        staged.persist(path)
    } else {
        staged.persist_noclobber(path)
    };
    result.map_err(|e| {
        if e.error.kind() == std::io::ErrorKind::AlreadyExists {
            ProjectError::Conflict(path.into())
        } else {
            ProjectError::io(path, e.error)
        }
    })?;
    Ok(())
}

fn validate_rgb(path: &Path, raster: &RgbImage) -> Result<(), ProjectError> {
    let expected = usize::try_from(raster.width)
        .ok()
        .and_then(|w| {
            usize::try_from(raster.height)
                .ok()
                .and_then(|h| w.checked_mul(h))
        })
        .and_then(|pixels| pixels.checked_mul(3));
    if raster.width == 0 || raster.height == 0 || expected != Some(raster.pixels.len()) {
        return Err(ProjectError::Format {
            path: path.into(),
            message: "invalid RGB image dimensions or byte count".into(),
        });
    }
    Ok(())
}

fn fs_permissions(path: &Path) -> Result<std::fs::Permissions, ProjectError> {
    std::fs::metadata(path)
        .map(|m| m.permissions())
        .map_err(|e| ProjectError::io(path, e))
}

/// Encode two-bit grayscale as in `Image::write_image`.
pub(crate) fn encode_grayscale_png(
    path: &Path,
    raster: &RgbImage,
) -> Result<Vec<u8>, ProjectError> {
    // Image::write_image packs four samples per byte with the first in the high bits.
    // Keep that pixel order. The Rust encoder and libpng can produce different compressed
    // bytes.
    let packed: Vec<u8> = raster
        .pixels
        .as_chunks::<12>()
        .0
        .iter()
        .map(|pixels| {
            pixels
                .as_chunks::<3>()
                .0
                .iter()
                .fold(0, |byte, pixel| (byte << 2) | (pixel[0] / 64))
        })
        .collect();
    let mut bytes = Vec::new();
    let encoded = (|| -> Result<(), png::EncodingError> {
        let mut encoder = png::Encoder::new(&mut bytes, raster.width, raster.height);
        encoder.set_color(png::ColorType::Grayscale);
        encoder.set_depth(png::BitDepth::Two);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&packed)?;
        writer.finish()
    })();
    encoded.map_err(|e| ProjectError::Format {
        path: path.into(),
        message: e.to_string(),
    })?;
    Ok(bytes)
}
