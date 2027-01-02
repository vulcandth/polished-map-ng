//! Static object graphics from the map projects in `upstream.lock.toml`.
//! Read the sprite tables in `data/sprites/sprites.asm` without executing assembly.
//! The editor can still edit a marker if the project does not supply a supported pose.

use crate::{
    AttributeStorage, PngPlatform, ProjectError,
    asset_paths::{ProjectRoot, is_file},
    codecs,
    discovery::macro_args,
    palettes::parse_rgb_palettes,
    png_import::read_png_tiles,
};
use polished_map_core::{
    EventDefinition, EventKind, Palette, PaletteSet, Tile,
    sprites::{Frame, Pose},
};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

const MAX_SHEET: usize = 64 * 1024;
const MAX_TABLE: usize = 256 * 1024;
const MAX_NAMES: usize = 512;

fn symbol(s: &str) -> bool {
    !s.is_empty() && s.len() <= 96 && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

// Red and Yellow use separate movement and facing bytes. Numeric 1 is UP_DOWN
// in the Summer Beach House script. A moving character uses the standing front frame.
fn gen_one_pose(movement: &str, direction: &str) -> Option<Pose> {
    use Pose::*;
    Some(match (movement, direction) {
        ("STAY", "DOWN" | "NONE" | "ANY_DIR" | "BOULDER_MOVEMENT_BYTE_2")
        | ("WALK", "ANY_DIR" | "LEFT_RIGHT" | "UP_DOWN" | "1") => Down,
        ("STAY", "UP") => Up,
        ("STAY", "LEFT") => Left,
        ("STAY", "RIGHT") => Right,
        _ => return None,
    })
}

fn pose(movement: &str) -> Option<Pose> {
    use Pose::*;
    Some(match movement.strip_prefix("SPRITEMOVEDATA_")? {
        "STANDING_DOWN"
        | "STILL"
        | "WANDER"
        | "SWIM_WANDER"
        | "SWIM_AROUND"
        | "WALK_LEFT_RIGHT"
        | "WALK_UP_DOWN"
        | "SWIM_LEFT_RIGHT"
        | "SWIM_UP_DOWN"
        | "SPINRANDOM_FAST"
        | "SPINRANDOM_SLOW"
        | "SPINCLOCKWISE"
        | "SPINCOUNTERCLOCKWISE"
        | "STRENGTH_BOULDER"
        | "SMASHABLE_ROCK"
        | "SUDOWOODO" => Down,
        "STANDING_UP" | "CUTTABLE_TREE" => Up,
        "STANDING_LEFT" => Left,
        "STANDING_RIGHT" => Right,
        "STANDING_DOWN_FLIP" => DownFlipped,
        "STANDING_UP_FLIP" => UpFlipped,
        "BIGDOLLSYM" | "SNORLAX" => Symmetric,
        _ => return None,
    })
}

fn color_key(s: &str) -> Option<String> {
    let s = s
        .strip_prefix("PAL_NPC_")
        .or_else(|| s.strip_prefix("PAL_OW_"))?;
    let s = s.strip_prefix("COPY_BG_").unwrap_or(s);
    symbol(s).then(|| s.to_ascii_lowercase())
}

/// A sprite request does not contain the event coordinates or the script reference.
/// A move can use the same image.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SpriteRequest {
    name: String,
    pose: Pose,
    palette: Option<String>,
}

impl SpriteRequest {
    /// Return the static sprite and pose for a supported event.
    /// An unknown movement does not select a default frame.
    pub fn from_event(event: &EventDefinition) -> Option<Self> {
        use EventKind::*;
        let suffix = event
            .suffix
            .as_deref()?
            .strip_prefix(',')?
            .split(';')
            .next()?;
        let mut fields = suffix.split(',').map(str::trim);
        let (name, pose, palette) = match event.kind {
            ObjectEvent => {
                let name = fields.next()?;
                if !name.starts_with("SPRITE_") || !symbol(name) {
                    return None;
                }
                let movement = fields.next()?;
                if matches!(movement, "STAY" | "WALK") {
                    (name, gen_one_pose(movement, fields.next()?)?, None)
                } else {
                    // Gold and Crystal have two hour fields. Polished Crystal has one.
                    let palette = fields.skip(3).take(2).find_map(color_key);
                    (name, pose(movement)?, palette)
                }
            }
            FruittreeEvent => {
                let tree = fields.next()?;
                if !tree.starts_with("FRUITTREE_") || !symbol(tree) {
                    return None;
                }
                let item = fields.next()?;
                if !symbol(item) {
                    return None;
                }
                let pose = if item.ends_with("_BERRY") || item == "BERRY" {
                    Pose::Berry
                } else if item.ends_with("_APRICORN") || item.ends_with("_APRICORN_ITEM") {
                    Pose::Apricorn
                } else {
                    return None;
                };
                (
                    "SPRITE_BLANK_FRUIT",
                    pose,
                    fields.next().and_then(color_key),
                )
            }
            // The Polished Crystal macros use opposite frames of one sheet for balls and trees.
            ItemballEvent | KeyitemballEvent | TmhmballEvent => {
                let (palette, count) = match event.kind {
                    ItemballEvent => ("PAL_NPC_ENV_RED", 3),
                    KeyitemballEvent => ("PAL_NPC_ENV_GREEN", 2),
                    _ => ("PAL_NPC_ENV_YELLOW", 2),
                };
                // Only ordinary items have a quantity. Do not guess a custom macro layout.
                for _ in 0..count {
                    if fields.next()?.is_empty() {
                        return None;
                    }
                }
                if fields.next().is_some() {
                    return None;
                }
                ("SPRITE_BALL_CUT_TREE", Pose::Down, color_key(palette))
            }
            CuttreeEvent => ("SPRITE_BALL_CUT_TREE", Pose::Up, Some("green".into())),
            _ => return None,
        };
        Some(Self {
            name: name.to_owned(),
            pose,
            palette,
        })
    }
}

struct Entry {
    path: PathBuf,
    palette: Option<String>,
}

fn tables(constants: &str, headers: &str, source: &str) -> Option<HashMap<String, Entry>> {
    let mut names = Vec::new();
    for line in constants.lines() {
        let code = line.split(';').next()?.trim();
        let mut fields = code.split_whitespace();
        match fields.next() {
            None => continue,
            Some("const_def") if names.is_empty() && fields.next().is_none() => continue,
            Some("DEF") => match fields.next()? {
                "NUM_OVERWORLD_SPRITES" | "NUM_SPRITES" => break,
                // This constant aliases the next index. It does not add a row.
                "FIRST_STILL_SPRITE" if fields.eq(["EQU", "const_value"]) => continue,
                _ => return None,
            },
            Some("const") => (),
            _ => return None,
        }
        let name = fields.next()?;
        if !name.starts_with("SPRITE_")
            || !symbol(name)
            || fields.next().is_some()
            || names.len() > MAX_NAMES
        {
            return None;
        }
        names.push(name);
    }
    if names.first() != Some(&"SPRITE_NONE") {
        return None;
    }
    let mut names = names[1..].iter().copied();
    let mut paths = HashMap::new();
    let mut label = None;
    for line in source.lines() {
        let mut code = line.split(';').next()?.trim();
        if code.is_empty() {
            continue;
        }
        if let Some((key, rest)) = code.split_once(':') {
            label = symbol(key).then_some(key);
            code = rest.trim_start_matches(':').trim();
            if code.is_empty() {
                continue;
            }
        }
        let Some(key) = label.take() else {
            continue;
        };
        let Some((op, file)) = code.split_once(char::is_whitespace) else {
            continue;
        };
        if !op.eq_ignore_ascii_case("INCBIN") {
            continue;
        }
        if paths.len() >= MAX_NAMES {
            return None;
        }
        let file = file
            .trim()
            .strip_prefix('"')
            .and_then(|f| f.strip_suffix('"'))
            .and_then(sheet_path);
        paths
            .entry(key)
            .and_modify(|prior| *prior = None)
            .or_insert(file);
    }
    let mut entries = HashMap::new();
    for line in headers.lines() {
        let (op, fields) = macro_args(line, false)?;
        if op != "overworld_sprite" {
            continue;
        }
        let name = names.next()?;
        let (label, palette) = match fields.as_slice() {
            [key, "4" | "12"] => (*key, None),
            [key, kind, color] | [key, _, kind, color]
                if matches!(*kind, "WALKING_SPRITE" | "STANDING_SPRITE" | "STILL_SPRITE") =>
            {
                (*key, color_key(color))
            }
            _ => continue,
        };
        if let Some(Some(path)) = paths.get(label) {
            let entry = Entry {
                path: path.clone(),
                palette,
            };
            if entries.insert(name.to_owned(), entry).is_some() {
                return None;
            }
        }
    }
    // A missing row could assign every following image to the wrong constant.
    (names.next().is_none() && !entries.is_empty()).then_some(entries)
}

fn sheet_path(filename: &str) -> Option<PathBuf> {
    let path = filename
        .strip_suffix(".lzp")
        .or_else(|| filename.strip_suffix(".lz"))
        .unwrap_or(filename);
    let stem = path.strip_prefix("gfx/sprites/")?.strip_suffix(".2bpp")?;
    if stem.len() > 192 || !stem.split('/').all(symbol) {
        return None;
    }
    Some(PathBuf::from(path))
}

fn sheet(root: &ProjectRoot, file: &Path) -> Option<Vec<Tile>> {
    let path = root.path().join(file);
    let png = path.with_extension("png");
    if is_file(&png).ok()? {
        let data = root.read(&png, MAX_SHEET).ok()?;
        // Only two tiles fit in one row of a supported sprite sheet.
        let dimensions = data.get(16..24)?;
        if dimensions[..4] != 16u32.to_be_bytes()
            || u32::from_be_bytes(dimensions[4..].try_into().ok()?) > 256
        {
            return None;
        }
        read_png_tiles(
            &png,
            &data,
            PngPlatform::Unix,
            AttributeStorage::TilePaletteMap,
        )
        .ok()
    } else {
        codecs::decode_2bpp(&root.read(&path, 1024).ok()?).ok()
    }
}

fn colors(source: &str) -> HashMap<(usize, String), Palette> {
    let mut colors = HashMap::new();
    let mut set = PaletteSet::Day;
    for line in source.lines() {
        let code = line.trim();
        if matches!(code, "else" | "ELSE") {
            break;
        }
        if let Some(label) = code.strip_prefix(';') {
            set = match label.trim() {
                "morn" => PaletteSet::Morn,
                "day" => PaletteSet::Day,
                "nite" => PaletteSet::Nite,
                "eve" => PaletteSet::Custom,
                "dark" => PaletteSet::Darkness,
                _ => continue,
            };
        } else if let Some((_, name)) = code.split_once(';') {
            let name = name.trim().replace(' ', "_").to_ascii_lowercase();
            if symbol(&name)
                && let Ok(rows) = parse_rgb_palettes(line)
                && let [row] = rows.as_slice()
            {
                colors.insert((set as usize, name), *row);
            }
        }
    }
    colors
}

/// A project index for the static sprite preview. Read each sheet on its first request.
pub struct SpriteLibrary {
    root: ProjectRoot,
    entries: HashMap<String, Entry>,
    tiles: HashMap<PathBuf, Option<Vec<Tile>>>,
    colors: HashMap<(usize, String), Palette>,
}

/// One supported frame with the project colors for each time of day.
pub struct SpritePreview {
    frame: Frame,
    palettes: [Palette; 6],
}

impl SpritePreview {
    /// Width and height in pixels.
    pub fn size(&self) -> [usize; 2] {
        self.frame.size()
    }

    /// Return RGBA8 pixels for the selected palette set.
    /// If a color name is missing, use neutral grays.
    pub fn rgba(&self, set: PaletteSet) -> Vec<u8> {
        self.frame.rgba(&self.palettes[set as usize])
    }
}

impl SpriteLibrary {
    /// Read constant, header and graphics declarations. Return `None` for an unsupported layout.
    ///
    /// # Errors
    /// Return an error for an invalid root or an unreadable, oversized or invalid UTF-8 table.
    pub fn open(root: &Path) -> Result<Option<Self>, ProjectError> {
        let root = ProjectRoot::new(root)?;
        let read = |name: &str| -> Result<Option<String>, ProjectError> {
            let path = root.path().join(name);
            if !is_file(&path)? {
                return Ok(None);
            }
            let data = root.read(&path, MAX_TABLE)?;
            String::from_utf8(data)
                .map(Some)
                .map_err(|_| ProjectError::Format {
                    path,
                    message: "Invalid UTF-8 in sprite table".into(),
                })
        };
        let Some(constants) = read("constants/sprite_constants.asm")? else {
            return Ok(None);
        };
        let Some(headers) = read("data/sprites/sprites.asm")? else {
            return Ok(None);
        };
        let Some(source) = read("gfx/sprites.asm")? else {
            return Ok(None);
        };
        let Some(entries) = tables(&constants, &headers, &source) else {
            return Ok(None);
        };
        let colors = read("gfx/overworld/npc_sprites.pal")
            .ok()
            .flatten()
            .map_or_else(HashMap::new, |s| colors(&s));
        Ok(Some(Self {
            root,
            entries,
            tiles: HashMap::new(),
            colors,
        }))
    }

    /// Return `None` for an unknown constant, a missing or invalid sheet, or a missing pose.
    /// Use the regular event marker in these cases.
    pub fn preview(&mut self, request: &SpriteRequest) -> Option<SpritePreview> {
        let entry = self.entries.get(&request.name)?;
        let tiles = self
            .tiles
            .entry(entry.path.clone())
            .or_insert_with(|| sheet(&self.root, &entry.path))
            .as_ref()?;
        let frame = Frame::from_tiles(tiles, request.pose)?;
        let palette = request.palette.as_ref().or(entry.palette.as_ref());
        let palettes = PaletteSet::ALL.map(|set| {
            palette
                .and_then(|name| {
                    // Some projects only supply the ordinary red, green and yellow rows.
                    let get = |key: &str| {
                        [set, PaletteSet::Day]
                            .into_iter()
                            .find_map(|s| self.colors.get(&(s as usize, key.to_owned())))
                    };
                    get(name).or_else(|| name.strip_prefix("env_").and_then(get))
                })
                .copied()
                .unwrap_or([[255; 3], [90; 3], [202; 3], [16; 3]])
        });
        Some(SpritePreview { frame, palettes })
    }
}
