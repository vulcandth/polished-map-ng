//! Project search from `config.cpp` and `option-dialogs.cpp`.
//! Read known metadata macros without execution of arbitrary RGBDS code.
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::{ProjectError, asset_paths::ProjectRoot};

pub(crate) use crate::ProjectFormat as Rules;

#[derive(Clone, Debug, Default, Serialize)]
/// Project metadata and the selected tileset.
///
/// Missing fields stay empty or contain `None`. The search does not execute assembly code or
/// test the game build.
pub struct MapMetadata {
    /// Explicit or discovered project directory.
    pub root: Option<PathBuf>,
    /// Script label or the part of the filename before its first dot.
    pub name: String,
    /// Assembly map constant from a declaration or the name.
    pub constant: String,
    /// Discovered width and height in blocks, if available.
    pub dimensions: Option<(u16, u16)>,
    /// File that supplied the selected dimensions.
    pub dimensions_source: Option<PathBuf>,
    /// Map group number, or zero if the search finds no group.
    pub group: usize,
    /// Unresolved tileset hint from filename or metadata.
    pub tileset_hint: Option<String>,
    /// Resolved or explicitly selected asset name.
    pub tileset: Option<String>,
    /// Names available under the selected discovery rules.
    pub available_tilesets: Vec<String>,
    /// Map header file with the environment and palette options.
    pub header_source: Option<PathBuf>,
    /// Assembly environment token, or an empty string when absent.
    pub environment: String,
    /// Assembly landmark token, or an empty string when absent.
    pub landmark: String,
    /// Assembly palette-selection token, or an empty string when absent.
    pub palette: String,
}

impl MapMetadata {
    /// True if the editor can load an outdoor roof pair automatically.
    pub fn has_outdoor_roof_group(&self) -> bool {
        self.group != 0 && matches!(self.environment.as_str(), "TOWN" | "ROUTE" | "1" | "2")
    }

    /// Return a filename hint if it identifies only the selected tileset.
    ///
    /// The editor checks the base name against the current project files.
    /// If the name is ambiguous or unavailable, select the tileset in Open.
    ///
    /// # Errors
    /// A search error occurs if the editor cannot read the tileset directory.
    pub fn filename_tileset_hint(&self) -> Result<Option<&str>, ProjectError> {
        let Some(name) = self.tileset.as_deref() else {
            return Ok(None);
        };
        let base = name.split_once('.').map_or(name, |(base, _)| base);
        let Some(root) = self.root.as_deref().filter(|_| valid_tileset_hint(base)) else {
            return Ok(None);
        };
        let options = tileset_options(root, Some(base))?;
        Ok(
            (options.matching_names.len() == 1 && options.matched_name() == Some(name))
                .then_some(base),
        )
    }
}

/// Find the nearest supported project root. Use [`crate::try_find_project_root`] to
/// distinguish a missing root from an I/O error.
pub fn find_project_root(map: &Path) -> Option<PathBuf> {
    crate::try_find_project_root(map).ok().flatten()
}

/// Read metadata without graphics or file changes. An explicit project root takes priority
/// over the automatic search.
/// If tileset hints conflict, the choice stays empty. [`crate::detect_map_format`] reports the
/// conflict.
///
/// # Errors
/// Rejects unreadable or oversized metadata and directory errors.
pub fn discover_map(map: &Path, root: Option<&Path>) -> Result<MapMetadata, ProjectError> {
    Ok(discover_context(map, root, None)?.metadata)
}

pub(crate) struct Discovery {
    pub metadata: MapMetadata,
    pub project: Option<ProjectRoot>,
    pub choices: Vec<TilesetChoice>,
    pub conflicting_tilesets: Option<(String, String)>,
}

pub(crate) fn discover_context(
    map: &Path,
    root: Option<&Path>,
    target: Option<&crate::MapDestination>,
) -> Result<Discovery, ProjectError> {
    let root = match root {
        Some(root) => Some(root.to_path_buf()),
        None => crate::try_find_project_root(map)?,
    };
    let filename = map.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let name = filename.split('.').next().unwrap_or("").to_owned();
    let (dimensions, tileset_hint) = filename_hints(filename);
    let mut metadata = MapMetadata {
        root,
        constant: map_constant(&name),
        name,
        dimensions,
        tileset_hint,
        ..Default::default()
    };
    if metadata.dimensions.is_some() {
        metadata.dimensions_source = Some(map.into());
    }
    let Some(root) = metadata.root.clone() else {
        return Ok(Discovery {
            metadata,
            project: None,
            choices: Vec::new(),
            conflicting_tilesets: None,
        });
    };
    let project = ProjectRoot::new(&root)?;
    crate::map_links::associate(&project, map, &mut metadata, target)?;
    if let Some(path) = first_file(
        &root,
        &[
            "constants/map_dimension_constants.asm",
            "constants/map_constants.asm",
            "constants/map_constants.inc",
        ],
    ) {
        read_dimensions(&project, &path, &mut metadata)?;
    }
    let filename_hint = metadata.tileset_hint.take();
    if let Some(path) = first_file(&root, &["data/maps/maps.asm", "maps/map_headers.asm"]) {
        read_headers(&project, &path, &mut metadata, false)?;
    } else if let Some(path) = first_file(
        &root,
        &[
            &format!("data/maps/headers/{}.asm", metadata.name),
            &format!("data/mapHeaders/{}.asm", metadata.name),
        ],
    ) {
        read_headers(&project, &path, &mut metadata, true)?;
    }
    metadata.tileset_hint = filename_hint.or(metadata.tileset_hint);
    let options = project_tileset_options(&project, metadata.tileset_hint.as_deref())?;
    metadata.tileset = options.matched_name().map(str::to_owned);
    metadata.available_tilesets = options.choices.iter().map(|c| c.name.clone()).collect();
    Ok(Discovery {
        metadata,
        project: Some(project),
        choices: options.choices,
        conflicting_tilesets: options.conflicting_tilesets,
    })
}

fn binary_map_extension(extension: &str) -> bool {
    [Rules::Master, Rules::PlusPlus]
        .iter()
        .any(|format| format.binary_extension(extension))
}

fn filename_hints(filename: &str) -> (Option<(u16, u16)>, Option<String>) {
    let parts: Vec<_> = filename.split('.').collect();
    let [name @ .., last, extension] = parts.as_slice() else {
        return (None, None);
    };
    if name.is_empty() || !binary_map_extension(extension) {
        return (None, None);
    }
    // The filename can contain dimensions, a tileset name or the two together
    // (Name.WxH.tileset.blk).
    let dimensions = dimensions_suffix(last).or_else(|| {
        if name.len() > 1 && valid_suffix(last) {
            dimensions_suffix(name.last()?)
        } else {
            None
        }
    });
    (
        dimensions,
        valid_tileset_hint(last).then(|| (*last).to_owned()),
    )
}

fn dimensions_suffix(value: &str) -> Option<(u16, u16)> {
    let (width, height) = value.split_once('x')?;
    if width.is_empty()
        || height.is_empty()
        || !width.bytes().all(|b| b.is_ascii_digit())
        || !height.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    Some((width.parse().ok()?, height.parse().ok()?))
}

/// Suggest a binary map path with the current dimensions and an optional tileset.
///
/// Use the map name before the first dot. The function makes no file or header changes.
/// If the name cannot identify one tileset, the result has no tileset hint. A manual selection
/// can be necessary on the next open.
///
/// Returns `None` for a zero dimension, a missing name, a non-UTF-8 filename or a nonbinary
/// extension.
/// First check the tileset against the project with [`MapMetadata::filename_tileset_hint`].
pub fn map_path_with_context(
    path: &Path,
    dimensions: (u8, u8),
    tileset: Option<&str>,
) -> Option<PathBuf> {
    let extension = path.extension()?.to_str()?;
    if !binary_map_extension(extension) || dimensions.0 == 0 || dimensions.1 == 0 {
        return None;
    }
    let name = path.file_name()?.to_str()?.split('.').next()?;
    if name.is_empty() {
        return None;
    }
    let (width, height) = dimensions;
    let mut filename = format!("{name}.{width}x{height}");
    if let Some(tileset) = tileset.filter(|name| valid_tileset_hint(name)) {
        filename.push('.');
        filename.push_str(tileset);
    }
    filename.push('.');
    filename.push_str(extension);
    Some(path.with_file_name(filename))
}

fn valid_tileset_hint(value: &str) -> bool {
    valid_suffix(value) && dimensions_suffix(value).is_none()
}

pub(crate) fn matches_map_stem(stem: &str, destination: &str) -> bool {
    let mut parts = stem.split('.');
    if !parts
        .next()
        .is_some_and(|name| name.eq_ignore_ascii_case(destination))
    {
        return false;
    }
    match (parts.next(), parts.next(), parts.next()) {
        (None, None, None) => true,
        (Some(hint), None, None) => dimensions_suffix(hint).is_some() || valid_tileset_hint(hint),
        (Some(size), Some(tileset), None) => {
            dimensions_suffix(size).is_some() && valid_tileset_hint(tileset)
        }
        _ => false,
    }
}

fn valid_suffix(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Follow the original rules for acronyms and digits. Use uppercase for the first letter.
pub fn map_constant(name: &str) -> String {
    let name = name.split('.').next().unwrap_or("");
    let chars: Vec<_> = name.chars().collect();
    let Some(&first) = chars.first() else {
        return String::new();
    };
    let convert = |c: char| {
        if c.is_ascii_alphanumeric() {
            c.to_ascii_uppercase()
        } else {
            '_'
        }
    };
    let mut output = first.to_ascii_uppercase().to_string();
    let mut prev = convert(first);
    for (i, &c) in chars.iter().enumerate().skip(1) {
        if (prev.is_ascii_lowercase() && (c.is_ascii_uppercase() || c.is_ascii_digit()))
            || ((prev.is_ascii_uppercase() || prev.is_ascii_digit())
                && c.is_ascii_uppercase()
                && chars.get(i + 1).is_some_and(char::is_ascii_lowercase))
        {
            output.push('_');
        }
        output.push(convert(c));
        prev = c;
    }
    output
}

fn first_file(root: &Path, choices: &[&str]) -> Option<PathBuf> {
    choices.iter().map(|p| root.join(p)).find(|p| p.is_file())
}

fn read_text(project: &ProjectRoot, path: &Path) -> Result<String, ProjectError> {
    String::from_utf8(project.read(path, 4 * 1024 * 1024)?).map_err(|e| ProjectError::Format {
        path: path.into(),
        message: e.to_string(),
    })
}

pub(crate) fn macro_args(line: &str, indented: bool) -> Option<(&str, Vec<&str>)> {
    let (name, args) = macro_fields(line, indented)?;
    Some((name, args.collect()))
}

pub(crate) fn macro_fields(
    line: &str,
    indented: bool,
) -> Option<(&str, impl Iterator<Item = &str>)> {
    if indented && !line.starts_with([' ', '\t']) {
        return None;
    }
    let line = line.split(';').next()?.trim();
    let end = line.find(char::is_whitespace).unwrap_or(line.len());
    let (name, rest) = line.split_at(end);
    Some((name, rest.trim().split(',').map(str::trim)))
}

fn read_dimensions(
    project: &ProjectRoot,
    path: &Path,
    metadata: &mut MapMetadata,
) -> Result<(), ProjectError> {
    let mut group = 0;
    for line in read_text(project, path)?.lines() {
        let Some((name, args)) = macro_args(line, true) else {
            continue;
        };
        if name == "newgroup" {
            // Map_Attributes::group uses uint8_t. The next value after 255 is zero.
            group = (group + 1) % 256;
            continue;
        }
        if !matches!(name, "map_const" | "mapgroup" | "mapconst")
            || args.first() != Some(&metadata.constant.as_str())
        {
            continue;
        }
        metadata.group = group;
        let parse = |i: usize| args.get(i).and_then(|s| s.parse::<u16>().ok());
        if metadata.dimensions.is_none()
            && let (Some(a), Some(b)) = (parse(1), parse(2))
            && (1..=255).contains(&a)
            && (1..=255).contains(&b)
        {
            metadata.dimensions = Some(if name == "map_const" { (a, b) } else { (b, a) });
            metadata.dimensions_source = Some(path.into());
        }
        break;
    }
    Ok(())
}

fn read_headers(
    project: &ProjectRoot,
    path: &Path,
    metadata: &mut MapMetadata,
    individual: bool,
) -> Result<(), ProjectError> {
    for line in read_text(project, path)?.lines() {
        let Some((name, args)) = macro_args(line, false) else {
            continue;
        };
        if individual {
            let hint = match name {
                "map_header" => args.get(2).copied(),
                // The original stream reads a token up to whitespace. A comma alone does not
                // end the token.
                "db" => line
                    .split(';')
                    .next()
                    .and_then(|s| s.split_whitespace().nth(1)),
                _ => None,
            };
            if let Some(hint) = hint {
                metadata.tileset_hint = Some(hint.to_ascii_lowercase());
                metadata.header_source = Some(path.into());
                break;
            }
        } else if matches!(name, "map_header" | "map") {
            let Some(label) = args.first() else {
                continue;
            };
            let same = if cfg!(windows) {
                label.eq_ignore_ascii_case(&metadata.name)
            } else {
                *label == metadata.name
            };
            if !same {
                continue;
            }
            metadata.tileset_hint = args.get(1).and_then(|value| {
                if let Some(name) = value.strip_prefix("TILESET_") {
                    Some(name.to_ascii_lowercase())
                } else if let Some(hex) = value.strip_prefix('$') {
                    u32::from_str_radix(hex, 16).ok().map(|n| format!("{n:02}"))
                } else if !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()) {
                    Some(format!("{value:0>2}"))
                } else {
                    None
                }
            });
            metadata.environment = args.get(2).unwrap_or(&"").to_string();
            // Polished Crystal adds a SIGN_* field before the landmark. Skip it to avoid use
            // of the phone flag as a palette.
            let shift =
                usize::from(name == "map" && args.len() >= 8 && args[3].starts_with("SIGN_"));
            metadata.landmark = args.get(3 + shift).unwrap_or(&"").to_ascii_lowercase();
            metadata.palette = args.get(6 + shift).unwrap_or(&"").to_string();
            metadata.header_source = Some(path.into());
            break;
        }
    }
    Ok(())
}

/// List tileset names in file search order. Exclude generated color previews.
///
/// # Errors
/// Returns directory or constants file errors from [`tileset_choices`].
pub fn list_tilesets(root: &Path) -> Result<Vec<String>, ProjectError> {
    Ok(tileset_choices(root)?.into_iter().map(|c| c.name).collect())
}

/// A menu label can include an annotation for a numbered file. Use `name` for file access.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TilesetChoice {
    /// Exact asset name used for loading.
    pub name: String,
    /// Human-readable menu label including any discovered annotation.
    pub label: String,
}

/// List the assets and their labels from the two graphics directories.
///
/// # Errors
/// Returns directory or constants file errors from [`tileset_options`].
pub fn tileset_choices(root: &Path) -> Result<Vec<TilesetChoice>, ProjectError> {
    Ok(tileset_options(root, None)?.choices)
}

/// Menu choices and the result of the tileset hint search.
/// The selector can use the first item as a default. The metadata keeps an absent match as
/// `None`.
#[derive(Clone, Debug, Default)]
pub struct TilesetOptions {
    choices: Vec<TilesetChoice>,
    matched: Option<usize>,
    conflicting_tilesets: Option<(String, String)>,
    matching_names: Vec<String>,
}

impl TilesetOptions {
    fn matched_name(&self) -> Option<&str> {
        self.matched.map(|i| self.choices[i].name.as_str())
    }

    /// Available tilesets in discovery order, with UI labels.
    pub fn choices(&self) -> &[TilesetChoice] {
        &self.choices
    }
    /// Zero-based index of the match or the first available item. Returns `None` only for an
    /// empty list.
    pub fn selected(&self) -> Option<usize> {
        self.matched
            .or_else(|| (!self.choices.is_empty()).then_some(0))
    }
}

/// Resolve menu labels and a filename hint in the two graphics directories. Each name occurs
/// once.
/// [`crate::detect_map_format`] reports distinct matches in different directories.
///
/// # Errors
/// Returns an error if the directory or constants file search fails.
pub fn tileset_options(root: &Path, hint: Option<&str>) -> Result<TilesetOptions, ProjectError> {
    project_tileset_options(&ProjectRoot::new(root)?, hint)
}

fn project_tileset_options(
    project: &ProjectRoot,
    hint: Option<&str>,
) -> Result<TilesetOptions, ProjectError> {
    let mut options = TilesetOptions::default();
    let constants = tileset_constant_names(project)?;
    let custom = project.config().paths.graphics.as_deref();
    let directories = custom.as_slice();
    let directories = if directories.is_empty() {
        &["MAPDATA", "gfx/tilesets"][..]
    } else {
        directories
    };
    for directory in directories {
        let names = crate::asset_names::graphics_stems(
            project,
            &project.path().join(directory),
            &[".2bpp.lz", ".2bpp.unique.lz", ".2bpp", ".chr", ".png"],
            true,
        )?;
        let part = tileset_options_from_stems(hint, names, &constants);
        let matched = part.matched_name().map(str::to_owned);
        for name in part.matching_names {
            if !options.matching_names.contains(&name) {
                options.matching_names.push(name);
            }
        }
        for choice in part.choices {
            if !options.choices.iter().any(|c| c.name == choice.name) {
                options.choices.push(choice);
            }
        }
        if let Some(name) = matched {
            if let Some(previous) = options.matched
                && options.choices[previous].name != name
            {
                options.conflicting_tilesets =
                    Some((options.choices[previous].name.clone(), name.clone()));
            }
            options.matched = options.choices.iter().position(|c| c.name == name);
        }
    }
    if options.conflicting_tilesets.is_some() {
        options.matched = None;
    }
    Ok(options)
}

fn tileset_options_from_stems(
    hint: Option<&str>,
    names: Vec<String>,
    constants: &[(String, String)],
) -> TilesetOptions {
    let mut options = TilesetOptions::default();
    for name in names {
        let label = constants
            .iter()
            .find(|(number, _)| name.len() == 2 && number == &name)
            .map_or_else(|| name.clone(), |(_, token)| format!("{name}: {token}"));
        if !options.choices.iter().any(|c| c.label == label) {
            options.choices.push(TilesetChoice {
                name: name.clone(),
                label,
            });
        }
        let base = name.split('.').next().unwrap_or(&name);
        let alias = constants
            .iter()
            .find(|(number, _)| number == base)
            .map(|(_, token)| token.to_ascii_lowercase());
        if hint.is_some_and(|h| h == base || Some(h) == alias.as_deref()) {
            if !options.matching_names.contains(&name) {
                options.matching_names.push(name);
            }
            // The original selector uses the last index even if add_tileset found a duplicate.
            options.matched = options.choices.len().checked_sub(1);
        }
    }
    options
}

fn tileset_constant_names(project: &ProjectRoot) -> Result<Vec<(String, String)>, ProjectError> {
    let Some(path) = first_file(
        project.path(),
        &[
            "constants/tileset_constants.asm",
            "constants/tileset_constants.inc",
            "constants/tilemap_constants.asm",
        ],
    ) else {
        return Ok(Vec::new());
    };
    let mut names = Vec::new();
    for line in read_text(project, &path)?.lines() {
        if let Some(("const", args)) = macro_args(line, true)
            && let Some(token) = args.first().and_then(|s| s.split_whitespace().next())
        {
            names.push((
                format!("{:02}", names.len() + 1),
                token.strip_prefix("TILESET_").unwrap_or(token).to_owned(),
            ));
        }
    }
    Ok(names)
}
