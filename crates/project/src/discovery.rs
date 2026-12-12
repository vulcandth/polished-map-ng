//! Explicit master/plusplus discovery rules from pinned config.cpp and option-dialogs.cpp.
//! This reads recognized metadata macros; it does not evaluate arbitrary RGBDS assembly.
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::{ProjectError, read_bounded};

pub(crate) use crate::ProjectFormat as Rules;

impl Rules {
    pub(crate) fn binary_extension(self, extension: &str) -> bool {
        extension.eq_ignore_ascii_case("blk")
            || (self == Self::PlusPlus && extension.eq_ignore_ascii_case("ablk"))
    }

    pub(crate) fn default_extension(self) -> &'static str {
        match self {
            Self::Master => "blk",
            Self::PlusPlus => "ablk",
        }
    }

    pub(crate) fn find_root(self, map: &Path) -> Option<PathBuf> {
        let markers = match self {
            Self::Master => ["Makefile", "makefile"],
            Self::PlusPlus => ["main.asm", "layout.link"],
        };
        let absolute = if map.is_absolute() {
            map.to_path_buf()
        } else {
            std::env::current_dir().ok()?.join(map)
        };
        absolute
            .ancestors()
            .skip(1)
            .find(|p| markers.iter().any(|name| p.join(name).is_file()))
            .map(Path::to_path_buf)
    }

    pub(crate) fn graphics_directory(self, root: &Path) -> PathBuf {
        root.join(if self == Self::Master && root.join("MAPDATA").is_dir() {
            "MAPDATA"
        } else {
            "gfx/tilesets"
        })
    }
}

#[derive(Clone, Debug, Default, Serialize)]
/// Discovered source metadata and the currently selected tileset.
///
/// Missing source fields remain empty/`None`; discovery does not evaluate
/// arbitrary assembly or establish that a game project builds successfully.
pub struct MapMetadata {
    /// Explicit or discovered project directory.
    pub root: Option<PathBuf>,
    /// Map name derived from the filename before its first dot.
    pub name: String,
    /// Assembly map constant derived from the name.
    pub constant: String,
    /// Discovered width and height in blocks, if available.
    pub dimensions: Option<(u16, u16)>,
    /// File that supplied the selected dimensions.
    pub dimensions_source: Option<PathBuf>,
    /// Discovered map-group number; zero is the fallback.
    pub group: usize,
    /// Unresolved tileset hint from filename or metadata.
    pub tileset_hint: Option<String>,
    /// Resolved or explicitly selected asset name.
    pub tileset: Option<String>,
    /// Names available under the selected discovery rules.
    pub available_tilesets: Vec<String>,
    /// Map-header file supplying environment and palette context.
    pub header_source: Option<PathBuf>,
    /// Assembly environment token, or an empty string when absent.
    pub environment: String,
    /// Assembly landmark token, or an empty string when absent.
    pub landmark: String,
    /// Assembly palette-selection token, or an empty string when absent.
    pub palette: String,
}

impl MapMetadata {
    /// Whether NG can automatically load an outdoor roof pair for this map.
    pub fn has_outdoor_roof_group(&self) -> bool {
        self.group != 0 && matches!(self.environment.as_str(), "TOWN" | "ROUTE" | "1" | "2")
    }

    /// Encode the selected tileset as a unified map filename hint when possible.
    ///
    /// Names use their base only when a fresh unified inventory proves that the
    /// hint uniquely resolves back to the selected name. Conflicts,
    /// missing assets/roots and unrepresentable names require explicit Open
    /// context instead. The fixed launchers retain their original save naming.
    pub fn filename_tileset_hint(&self) -> Result<Option<&str>, ProjectError> {
        let Some(name) = self.tileset.as_deref() else {
            return Ok(None);
        };
        let base = name.split_once('.').map_or(name, |(base, _)| base);
        let Some(root) = self.root.as_deref().filter(|_| valid_tileset_hint(base)) else {
            return Ok(None);
        };
        let options = unified_tileset_options(root, Some(base))?;
        Ok(
            (options.matching_names.len() == 1 && options.matched_name() == Some(name))
                .then_some(base),
        )
    }
}

/// Locate the nearest ancestor containing Makefile or makefile, as upstream does.
pub fn find_project_root(map: &Path) -> Option<PathBuf> {
    Rules::Master.find_root(map)
}

/// Inspect metadata without loading graphics or writing any project files.
/// An explicit root overrides the Makefile search. Missing metadata is optional;
/// unreadable or oversized files return an error rather than a guessed value.
pub fn discover_map(map: &Path, root: Option<&Path>) -> Result<MapMetadata, ProjectError> {
    discover_with_rules(map, root, Rules::Master)
}

pub(crate) fn discover_with_rules(
    map: &Path,
    root: Option<&Path>,
    rules: Rules,
) -> Result<MapMetadata, ProjectError> {
    Ok(discover_sources(map, root, rules, false)?.metadata)
}

/// Union metadata syntax, independent of the selected attribute model.
/// Ambiguous tileset hints leave the choice unset; detection explains the conflict.
pub fn discover_unified_map(map: &Path, root: Option<&Path>) -> Result<MapMetadata, ProjectError> {
    Ok(discover_unified_context(map, root)?.metadata)
}

pub(crate) struct Discovery {
    pub metadata: MapMetadata,
    pub conflicting_tilesets: Option<(String, String)>,
}

pub(crate) fn discover_unified_context(
    map: &Path,
    root: Option<&Path>,
) -> Result<Discovery, ProjectError> {
    let root = match root {
        Some(root) => Some(root.to_path_buf()),
        None => crate::find_unified_project_root(map)?,
    };
    discover_sources(map, root.as_deref(), Rules::PlusPlus, true)
}

fn discover_sources(
    map: &Path,
    root: Option<&Path>,
    rules: Rules,
    unified: bool,
) -> Result<Discovery, ProjectError> {
    let filename = map.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let name = filename.split('.').next().unwrap_or("").to_owned();
    let mut metadata = MapMetadata {
        root: root.map(Path::to_path_buf).or_else(|| rules.find_root(map)),
        constant: map_constant(&name),
        name,
        dimensions: filename_dimensions_with_rules(map, rules),
        tileset_hint: filename_tileset(map, rules),
        ..Default::default()
    };
    if metadata.dimensions.is_some() {
        metadata.dimensions_source = Some(map.into());
    }
    let Some(root) = metadata.root.clone() else {
        return Ok(Discovery {
            metadata,
            conflicting_tilesets: None,
        });
    };
    if let Some(path) = first_file(
        &root,
        &[
            "constants/map_dimension_constants.asm",
            "constants/map_constants.asm",
            "constants/map_constants.inc",
        ],
    ) {
        read_dimensions(
            &path,
            &mut metadata,
            if unified { Rules::Master } else { rules },
        )?;
    }
    let filename_hint = metadata.tileset_hint.take();
    if let Some(path) = first_file(&root, &["data/maps/maps.asm", "maps/map_headers.asm"]) {
        read_headers(&path, &mut metadata, false, unified)?;
    } else if (unified || rules == Rules::Master)
        && let Some(path) = first_file(
            &root,
            &[
                &format!("data/maps/headers/{}.asm", metadata.name),
                &format!("data/mapHeaders/{}.asm", metadata.name),
            ],
        )
    {
        read_headers(&path, &mut metadata, true, unified)?;
    }
    metadata.tileset_hint = filename_hint.or(metadata.tileset_hint);
    let options = if unified {
        unified_tileset_options(&root, metadata.tileset_hint.as_deref())?
    } else {
        tileset_options_with_rules(&root, metadata.tileset_hint.as_deref(), rules)?
    };
    metadata.tileset = options.matched_name().map(str::to_owned);
    metadata.available_tilesets = options.choices.into_iter().map(|c| c.name).collect();
    Ok(Discovery {
        metadata,
        conflicting_tilesets: options.conflicting_tilesets,
    })
}

fn filename_dimensions_with_rules(map: &Path, rules: Rules) -> Option<(u16, u16)> {
    let name = map.file_name()?.to_str()?;
    let parts: Vec<_> = name.split('.').collect();
    if parts.len() < 3 || !rules.binary_extension(parts.last()?) {
        return None;
    }
    // The original regex permits either Name.WxH.blk or Name.WxH.tileset.blk.
    for index in [parts.len() - 2, parts.len().saturating_sub(3)] {
        if index == 0 {
            continue;
        }
        if index + 2 < parts.len() && !valid_suffix(parts[index + 1]) {
            continue;
        }
        if let Some(dimensions) = dimensions_suffix(parts[index]) {
            return Some(dimensions);
        }
    }
    None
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

fn filename_tileset(map: &Path, rules: Rules) -> Option<String> {
    let parts: Vec<_> = map.file_name()?.to_str()?.split('.').collect();
    if parts.len() < 3 || !rules.binary_extension(parts.last()?) {
        return None;
    }
    let hint = parts[parts.len() - 2];
    valid_tileset_hint(hint).then(|| hint.to_owned())
}

/// Suggest a binary-map path carrying the current dimensions and tileset.
///
/// Uses the pinned filename-hint grammar and its map identity (before the first
/// dot). This only proposes a name; it neither writes files nor changes headers.
/// Unrepresentable tileset names are omitted instead of inventing a lossy alias;
/// reopening those maps still requires explicit context. Non-UTF-8 paths and
/// nonbinary extensions have no hint representation and return `None`.
/// Use [`MapMetadata::filename_tileset_hint`] to validate a name's base
/// against the current project inventory before passing it to this encoder.
pub fn map_path_with_context(
    path: &Path,
    dimensions: (u8, u8),
    tileset: Option<&str>,
) -> Option<PathBuf> {
    let extension = path.extension()?.to_str()?;
    if !Rules::PlusPlus.binary_extension(extension) || dimensions.0 == 0 || dimensions.1 == 0 {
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

/// Match upstream's acronym/digit boundaries, including its uppercased first character.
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

fn read_text(path: &Path) -> Result<String, ProjectError> {
    String::from_utf8(read_bounded(path, 4 * 1024 * 1024)?).map_err(|e| ProjectError::Format {
        path: path.into(),
        message: e.to_string(),
    })
}

fn macro_args(line: &str, indented: bool) -> Option<(&str, Vec<&str>)> {
    if indented && !line.starts_with([' ', '\t']) {
        return None;
    }
    let line = line.split(';').next()?.trim();
    let end = line.find(char::is_whitespace).unwrap_or(line.len());
    let (name, rest) = line.split_at(end);
    Some((name, rest.trim().split(',').map(str::trim).collect()))
}

fn read_dimensions(
    path: &Path,
    metadata: &mut MapMetadata,
    rules: Rules,
) -> Result<(), ProjectError> {
    let mut group = 0;
    for line in read_text(path)?.lines() {
        let Some((name, args)) = macro_args(line, true) else {
            continue;
        };
        if name == "newgroup" {
            // Map_Attributes::group is uint8_t in the source; increment wraps.
            group = (group + 1) % 256;
            continue;
        }
        if !(matches!(name, "map_const" | "mapgroup")
            || (rules == Rules::Master && name == "mapconst"))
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
    path: &Path,
    metadata: &mut MapMetadata,
    individual: bool,
    unified: bool,
) -> Result<(), ProjectError> {
    for line in read_text(path)?.lines() {
        let Some((name, args)) = macro_args(line, false) else {
            continue;
        };
        if individual {
            let hint = match name {
                "map_header" => args.get(2).copied(),
                // Source uses stream >> token here, not comma-delimited parsing.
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
            // Polished Crystal inserts SIGN_* before the landmark. The
            // following phone flag is not the time of day. Keep the fixed
            // launchers' historical seven-argument interpretation intact.
            let shift = usize::from(
                unified && name == "map" && args.len() >= 8 && args[3].starts_with("SIGN_"),
            );
            metadata.landmark = args.get(3 + shift).unwrap_or(&"").to_ascii_lowercase();
            metadata.palette = args.get(6 + shift).unwrap_or(&"").to_string();
            metadata.header_source = Some(path.into());
            break;
        }
    }
    Ok(())
}

/// Graphics names in source file-list order, excluding generated colored previews.
pub fn list_tilesets(root: &Path) -> Result<Vec<String>, ProjectError> {
    Ok(tileset_choices(root)?.into_iter().map(|c| c.name).collect())
}

fn tileset_stems(root: &Path, rules: Rules) -> Result<Vec<String>, ProjectError> {
    let dir = rules.graphics_directory(root);
    let extensions: &[&str] = match rules {
        Rules::Master => &[".2bpp.lz", ".2bpp.unique.lz", ".2bpp", ".chr", ".png"],
        Rules::PlusPlus => &[".2bpp.lz", ".2bpp.unique.lz", ".2bpp", ".png"],
    };
    crate::asset_names::graphics_stems(&dir, extensions, true)
}

/// A selector label may decorate a numbered file; always load/save using `name`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TilesetChoice {
    /// Exact asset name used for loading.
    pub name: String,
    /// Human-readable menu label including any discovered annotation.
    pub label: String,
}

/// master Map_Options_Dialog::guess_tileset_names/add_tileset display labels.
pub fn tileset_choices(root: &Path) -> Result<Vec<TilesetChoice>, ProjectError> {
    Ok(tileset_options(root, None)?.choices)
}

/// Source selector state; no hint match defaults to the first GUI choice.
/// Metadata discovery separately retains `None` for an unmatched hint.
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
    /// Zero-based selected choice index, or `None` when no hint resolved.
    pub fn selected(&self) -> Option<usize> {
        self.matched
            .or_else(|| (!self.choices.is_empty()).then_some(0))
    }
}

/// master limit_blk_options: deduplicate labels after scanning sorted filenames.
pub fn tileset_options(root: &Path, hint: Option<&str>) -> Result<TilesetOptions, ProjectError> {
    tileset_options_with_rules(root, hint, Rules::Master)
}

pub(crate) fn tileset_options_with_rules(
    root: &Path,
    hint: Option<&str>,
    rules: Rules,
) -> Result<TilesetOptions, ProjectError> {
    Ok(tileset_options_from_stems(
        hint,
        tileset_stems(root, rules)?,
        &tileset_constant_names(root)?,
    ))
}

pub(crate) fn unified_tileset_options(
    root: &Path,
    hint: Option<&str>,
) -> Result<TilesetOptions, ProjectError> {
    let mut options = TilesetOptions::default();
    let constants = tileset_constant_names(root)?;
    for directory in ["MAPDATA", "gfx/tilesets"] {
        let names = crate::asset_names::graphics_stems(
            &root.join(directory),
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
            // Source assigns size()-2, even when add_tileset found a duplicate.
            options.matched = options.choices.len().checked_sub(1);
        }
    }
    options
}

fn tileset_constant_names(root: &Path) -> Result<Vec<(String, String)>, ProjectError> {
    let Some(path) = first_file(
        root,
        &[
            "constants/tileset_constants.asm",
            "constants/tileset_constants.inc",
            "constants/tilemap_constants.asm",
        ],
    ) else {
        return Ok(Vec::new());
    };
    let mut names = Vec::new();
    for line in read_text(&path)?.lines() {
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
