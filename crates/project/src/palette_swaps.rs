//! Resolve static Polished Crystal map callbacks. See the palette test revision in
//! `upstream.lock.toml`, `macros/scripts/maps.asm` and `engine/tilesets/tileset_palettes.asm`.
//! No script runs. Only an unconditional callback with an explicit list is eligible.
mod area;
use crate::{
    EventDocument, MapDocument, asset_paths::ProjectRoot, parse_rgb_colors, parse_rgb_palettes,
};
pub use area::PaletteArea;
use polished_map_core::{
    Palette, PaletteSet,
    palette_swaps::{PalettePreview, SwapBounds, SwapColor},
};
use std::{collections::BTreeMap, path::PathBuf};

const LIMIT: usize = 4 * 1024 * 1024;
const SLOTS: [&str; 8] = [
    "GRAY", "RED", "GREEN", "WATER", "YELLOW", "BROWN", "ROOF", "TEXT",
];

/// The resolved map colors for morning, day, night and evening. Weather has a separate table.
#[derive(Clone, Debug)]
pub struct PaletteSwaps {
    normal: [PalettePreview; 4],
    overcast: Option<[PalettePreview; 4]>,
    path: PathBuf,
    areas: Vec<PaletteArea>,
}

impl PaletteSwaps {
    /// Read the map script and its palette data without changing any project files.
    /// A map without a swap callback returns `None`.
    ///
    /// # Errors
    /// Returns a diagnostic for an unsupported callback or incomplete palette data.
    pub fn for_map(map: &impl AsRef<MapDocument>) -> Result<Option<Self>, String> {
        Self::for_map_with_events(map, None)
    }

    /// Use the open event script if it belongs to this map. Otherwise, read the map script from disk.
    ///
    /// # Errors
    /// Returns a diagnostic for an unsupported callback or incomplete palette data.
    pub fn for_map_with_events(
        map: &impl AsRef<MapDocument>,
        events: Option<&EventDocument>,
    ) -> Result<Option<Self>, String> {
        let Some(path) = crate::event_script_for_map(map).map_err(|e| e.to_string())? else {
            return Ok(None);
        };
        let root = ProjectRoot::for_map(map.as_ref()).map_err(|e| e.to_string())?;
        let areas = if let Some(doc) = events.filter(|d| d.source().path() == path) {
            doc.script().swap_declarations().clone()?
        } else {
            let bytes = root.read(&path, LIMIT).map_err(|e| e.to_string())?;
            if !bytes.windows(14).any(|w| w == b"usepaletteswap") {
                return Ok(None);
            }
            declarations(std::str::from_utf8(&bytes).map_err(|_| "Invalid map script encoding")?)?
        };
        Self::load(&root, path, areas, map.as_ref().metadata().group)
    }

    /// Get the number of active declarations in this map.
    pub fn count(&self) -> usize {
        self.areas.len()
    }

    /// Return true if the open script supplies the declarations for this preview.
    pub fn can_edit(&self, events: Option<&EventDocument>) -> bool {
        events.is_some_and(|doc| {
            doc.source().path() == self.path && doc.script().palette_swaps().len() == self.count()
        })
    }

    /// Get the current rectangles. An unrelated event script cannot change the preview.
    pub fn areas<'a>(&'a self, events: Option<&'a EventDocument>) -> &'a [PaletteArea] {
        if let Some(doc) = events.filter(|_| self.can_edit(events)) {
            doc.script().palette_swaps()
        } else {
            &self.areas
        }
    }

    /// Return true if the project supplies all necessary overcast tables.
    pub fn has_overcast(&self) -> bool {
        self.overcast.is_some()
    }

    /// Select the colors for the active time. Indoor and Dark have no outdoor swaps.
    pub fn preview(&self, set: PaletteSet, overcast: bool) -> Option<&PalettePreview> {
        let index = match set {
            PaletteSet::Morn => 0,
            PaletteSet::Day => 1,
            PaletteSet::Nite => 2,
            PaletteSet::Custom => 3,
            _ => return None,
        };
        Some(
            &self
                .overcast
                .as_ref()
                .filter(|_| overcast)
                .unwrap_or(&self.normal)[index],
        )
    }

    /// Apply the current script bounds to the colors for the active time and weather.
    pub fn preview_with_events(
        &self,
        set: PaletteSet,
        overcast: bool,
        events: Option<&EventDocument>,
    ) -> Option<PalettePreview> {
        let mut preview = self.preview(set, overcast)?.clone();
        for (index, area) in self.areas(events).iter().enumerate() {
            preview.set_bounds(index, area.bounds());
        }
        Some(preview)
    }

    fn load(
        root: &ProjectRoot,
        path: PathBuf,
        rows: Vec<PaletteArea>,
        group: usize,
    ) -> Result<Option<Self>, String> {
        if rows.is_empty() {
            return Ok(None);
        }
        let files = Files::read(root, &rows)?;
        let normal = files.compile(&rows, group, false, root.config())?;
        let overcast = if files.clouds.is_some() && files.cloud_roofs.is_some() {
            Some(files.compile(&rows, group, true, root.config())?)
        } else {
            None
        };
        Ok(Some(Self {
            path,
            areas: rows,
            normal,
            overcast,
        }))
    }
}

fn script_lines(source: &str) -> impl Iterator<Item = &str> {
    source
        .lines()
        .map(|l| l.split(';').next().unwrap_or("").trim())
        .filter(|l| !l.is_empty())
}

fn command<'a>(line: &'a str, word: &str) -> Option<&'a str> {
    let (op, args) = line.split_once(char::is_whitespace)?;
    (op == word).then(|| args.trim())
}

fn symbol(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|x| x.is_ascii_alphanumeric() || x == b'_')
}

fn block(lines: &[&str], name: &str) -> Result<usize, String> {
    let mut matches = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l.ends_with(':') && l.trim_end_matches(':') == name);
    let index = matches
        .next()
        .ok_or_else(|| format!("Missing palette label {name}"))?
        .0;
    if matches.next().is_some() {
        return Err(format!("Ambiguous palette label {name}"));
    }
    Ok(index + 1)
}

fn slot(name: &str) -> Option<u8> {
    let id = name.strip_prefix("PAL_BG_")?;
    SLOTS
        .iter()
        .position(|s| *s == id)
        .and_then(|n| n.try_into().ok())
}

pub(crate) fn declarations(text: &str) -> Result<Vec<PaletteArea>, String> {
    if !text.contains("usepaletteswap") {
        return Ok(Vec::new());
    }
    let lines: Vec<_> = script_lines(text).collect();
    let mut calls = lines
        .iter()
        .filter(|l| command(l, "usepaletteswap").is_some());
    let Some(call) = calls.next() else {
        return Ok(Vec::new());
    };
    let unsupported = "Unsupported palette swap callback";
    if calls.next().is_some() {
        return Err(unsupported.into());
    }
    let mut handlers = lines
        .iter()
        .filter_map(|l| command(l, "callback")?.split_once(','))
        .filter(|(kind, _)| kind.trim() == "MAPCALLBACK_CMDQUEUE");
    let handler = handlers.next().ok_or(unsupported)?.1.trim();
    if handlers.next().is_some() || !symbol(handler) {
        return Err(unsupported.into());
    }
    let start = block(&lines, handler)?;
    if lines.get(start) != Some(call) || lines.get(start + 1) != Some(&"endcallback") {
        return Err(unsupported.into());
    }
    let name = command(call, "usepaletteswap").ok_or(unsupported)?;
    let begin = if let Some(local) = name.strip_prefix('.') {
        if !symbol(local) {
            return Err(unsupported.into());
        }
        let tail = &lines[start + 2..];
        let end = tail
            .iter()
            .position(|l| l.ends_with(':') && !l.starts_with('.'))
            .unwrap_or(tail.len());
        start + 2 + block(&tail[..end], name)?
    } else if symbol(name) {
        block(&lines, name)?
    } else {
        return Err(unsupported.into());
    };
    let mut rows = Vec::new();
    for line in &lines[begin..] {
        if command(line, "db") == Some("-1") {
            return Ok(rows);
        }
        let args = command(line, "paletteswap").ok_or(unsupported)?;
        let args: Vec<_> = args.split(',').map(str::trim).collect();
        if args.len() != 7 || rows.len() == 8 {
            return Err("Invalid palette swap list".into());
        }
        rows.push(PaletteArea::parse(text, &args)?);
    }
    Err("Missing palette swap terminator".into())
}

struct Files {
    normal: Vec<Palette>,
    clouds: Option<Vec<Palette>>,
    roofs: Vec<[u8; 3]>,
    cloud_roofs: Option<Vec<[u8; 3]>>,
    groups: BTreeMap<String, usize>,
    named: BTreeMap<String, Vec<Palette>>,
}
impl Files {
    fn read(root: &ProjectRoot, rows: &[PaletteArea]) -> Result<Self, String> {
        let read = |path: &str| -> Result<String, String> {
            let data = root
                .read(&root.path().join(path), LIMIT)
                .map_err(|e| e.to_string())?;
            String::from_utf8(data).map_err(|_| format!("Invalid palette source {path}"))
        };
        let bg = |path| parse_rgb_palettes(&read(path)?);
        let roofs = |path| parse_rgb_colors(&read(path)?);
        let normal = bg(root
            .config()
            .paths
            .background
            .as_deref()
            .unwrap_or("gfx/tilesets/bg_tiles.pal"))?;
        let cloudy = "gfx/tilesets/bg_tiles_overcast.pal";
        let roof_cloudy = "gfx/tilesets/roofs_overcast.pal";
        let clouds = root
            .path()
            .join(cloudy)
            .is_file()
            .then(|| bg(cloudy))
            .transpose()?;
        let cloud_roofs = root
            .path()
            .join(roof_cloudy)
            .is_file()
            .then(|| roofs(roof_cloudy))
            .transpose()?;
        let mut groups = BTreeMap::new();
        let mut group = 0;
        let refs = rows.iter().flat_map(PaletteArea::operands);
        let needs_roofs = refs.clone().any(|n| n.starts_with("GROUP_"));
        let roofs = if needs_roofs {
            for line in script_lines(&read("constants/map_constants.asm")?) {
                if line.split_whitespace().next() == Some("newgroup") {
                    group += 1;
                }
                if let Some((name, _)) = command(line, "map_const").and_then(|a| a.split_once(','))
                {
                    let name = name.trim();
                    if group == 0 || groups.insert(name.to_owned(), group).is_some() {
                        return Err(format!("Ambiguous map group {name}"));
                    }
                }
            }
            roofs(
                root.config()
                    .paths
                    .roofs
                    .as_deref()
                    .unwrap_or("gfx/tilesets/roofs.pal"),
            )?
        } else {
            Vec::new()
        };
        let mut named = BTreeMap::new();
        let labels: std::collections::BTreeSet<_> = refs
            .filter(|n| *n != "NULL" && !n.starts_with("GROUP_") && slot(n).is_none())
            .collect();
        if !labels.is_empty() {
            let index = read("data/tileset_palettes.asm")?;
            let lines: Vec<_> = script_lines(&index).collect();
            for name in labels {
                let start = block(&lines, name)?;
                let include = lines[start..]
                    .iter()
                    .find(|l| !l.ends_with(':'))
                    .and_then(|l| command(l, "INCLUDE"))
                    .and_then(|p| p.strip_prefix('"')?.strip_suffix('"'))
                    .ok_or_else(|| format!("Missing palette path for {name}"))?;
                if !include.ends_with(".pal")
                    || include
                        .split('/')
                        .any(|s| s == ".." || s.is_empty() || s.contains([':', '\\']))
                {
                    return Err(format!("Invalid palette path for {name}"));
                }
                let colors = bg(include)?;
                if colors.len() != 8 {
                    return Err(format!("Expected eight palettes for {name}"));
                }
                named.insert(name.to_owned(), colors);
            }
        }
        Ok(Self {
            normal,
            clouds,
            roofs,
            cloud_roofs,
            groups,
            named,
        })
    }

    fn compile(
        &self,
        rows: &[PaletteArea],
        group: usize,
        cloudy: bool,
        config: &crate::config::Config,
    ) -> Result<[PalettePreview; 4], String> {
        let mut result = std::array::from_fn(|_| PalettePreview::default());
        for (time, preview) in result.iter_mut().enumerate() {
            let set = [
                PaletteSet::Morn,
                PaletteSet::Day,
                PaletteSet::Nite,
                PaletteSet::Custom,
            ][time];
            let index = |sets: &[PaletteSet]| {
                sets.iter()
                    .position(|&s| s == set)
                    .ok_or_else(|| format!("No palette swap table for {set:?}"))
            };
            let background = config
                .background_sets
                .as_deref()
                .map(index)
                .transpose()?
                .unwrap_or(time);
            let roof_sets = config.roof_sets.as_deref();
            let bg = if cloudy {
                self.clouds.as_ref().ok_or("Missing overcast palettes")?
            } else {
                &self.normal
            };
            let mut base: [Palette; 8] = bg
                .get(background * 8..background * 8 + 8)
                .and_then(|p| p.try_into().ok())
                .ok_or("Incomplete background palettes")?;
            let roof = |id: usize| -> Result<_, String> {
                let table = if cloudy {
                    self.cloud_roofs.as_ref().ok_or("Missing overcast roofs")?
                } else {
                    &self.roofs
                };
                let period = roof_sets
                    .map(index)
                    .transpose()?
                    .unwrap_or_else(|| time.saturating_sub(1));
                let start = id
                    .checked_mul(roof_sets.map_or(3, <[_]>::len) * 2)
                    .and_then(|v| v.checked_add(period * 2))
                    .ok_or("Invalid roof group")?;
                Ok((
                    *table.get(start).ok_or("Missing roof color")?,
                    *table.get(start + 1).ok_or("Missing roof color")?,
                ))
            };
            if cloudy {
                if group != 0 {
                    let (light, dark) = roof(group)?;
                    base[6][2] = light;
                    base[6][1] = dark;
                }
                *preview = PalettePreview::default().with_background(base);
            }
            let resolve = |name: &str| -> Result<SwapColor, String> {
                if name == "NULL" {
                    return Ok(SwapColor::Keep);
                }
                if let Some(index) = slot(name) {
                    return Ok(SwapColor::Full(bg[background * 8 + usize::from(index)]));
                }
                if let Some(map) = name.strip_prefix("GROUP_") {
                    let (light, dark) = roof(
                        *self
                            .groups
                            .get(map)
                            .ok_or_else(|| format!("Unknown group {name}"))?,
                    )?;
                    return Ok(SwapColor::Roof(light, dark));
                }
                let colors = self
                    .named
                    .get(name)
                    .ok_or_else(|| format!("Missing palette {name}"))?;
                Ok(SwapColor::Full(colors[time + 4 * usize::from(cloudy)]))
            };
            for row in rows {
                preview.push(
                    row.bounds().values(),
                    row.slot,
                    resolve(&row.outside)?,
                    resolve(&row.inside)?,
                )?;
            }
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_conditional_scripts_unknown_expressions_and_truncated_lists() {
        let script = "callback MAPCALLBACK_CMDQUEUE, Setup\nSetup:\nusepaletteswap .List\nendcallback\n.List:\npaletteswap 0,3,2,5,PAL_BG_RED,PAL_BG_WATER,NULL\ndb -1";
        assert_eq!(declarations(script).unwrap().len(), 1);
        for invalid in [
            script.replace("usepaletteswap", "iftrue .skip\nusepaletteswap"),
            script.replace("0,3", "x+1,3"),
            script.replace("db -1", ""),
            script.replace(".List:", "Other:\n.List:"),
        ] {
            assert!(declarations(&invalid).is_err(), "{invalid}");
        }
        assert!(declarations("; usepaletteswap .List").unwrap().is_empty());
    }
    #[test]
    #[ignore = "Requires POLISHED_CRYSTAL_SWAPS at the pinned revision"]
    fn all_current_callbacks_and_reference_colors() {
        let root = ProjectRoot::new(std::path::Path::new(
            &std::env::var_os("POLISHED_CRYSTAL_SWAPS").unwrap(),
        ))
        .unwrap();
        let mut totals = (0, 0);
        for f in std::fs::read_dir(root.path().join("maps")).unwrap() {
            let path = f.unwrap().path();
            if !path.extension().is_some_and(|x| x == "asm") {
                continue;
            }
            let s = std::fs::read_to_string(&path).unwrap();
            if !s.contains("usepaletteswap") {
                continue;
            }
            let data = PaletteSwaps::load(&root, path.clone(), declarations(&s).unwrap(), 11)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
                .unwrap();
            totals.0 += 1;
            totals.1 += data.count();
            assert!(data.has_overcast());
            let day = data.preview(PaletteSet::Day, false).unwrap();
            let night = data.preview(PaletteSet::Nite, true).unwrap();
            assert!(data.preview(PaletteSet::Indoor, true).is_none());
            let rgb = |c: [u16; 3]| c.map(|n| (n * 33 / 4) as u8);
            if path.ends_with("GoldenrodCity.asm") {
                let base = [[0; 3]; 4];
                assert_eq!(
                    day.resolve(3, base, day.state([22, 7]))[2],
                    rgb([19, 18, 17])
                );
                assert_eq!(
                    day.resolve(3, base, day.state([39, 7]))[2],
                    rgb([18, 19, 31])
                );
                assert_eq!(
                    night.resolve(3, base, night.state([22, 7]))[2],
                    rgb([8, 8, 10])
                );
                assert_ne!(
                    day.resolve(3, base, day.state([30, 26])),
                    day.resolve(3, base, day.state([30, 12]))
                );
            }
            if path.ends_with("FuchsiaCity.asm") {
                let base = [[7; 3]; 4];
                let a = day.resolve(6, base, day.state([9, 0]));
                assert_eq!(a[2], rgb([24, 22, 12]));
                assert_eq!(a[0], base[0]);
                assert_eq!(
                    day.resolve(6, base, day.state([31, 0]))[2],
                    rgb([31, 18, 29])
                );
            }
        }
        assert_eq!(totals, (22, 30));
    }
}
