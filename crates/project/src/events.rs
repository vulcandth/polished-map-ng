//! Event scripts from `map-events.cpp` and `Event::parse` in the reference sources.
//! Preserve the text outside event macros and palette coordinates that the user edits.
//! LGPL-3.0-only. See `upstream.lock.toml` and `NOTICE.md`.
use crate::{
    ProjectError, SaveTarget, TilesetOutput,
    asset_paths::{ProjectRoot, is_file},
    file_io::{persist_bytes, read_verified_text},
    palette_swaps::{self, PaletteArea},
};
use polished_map_core::{
    EventCommand, EventDefinition, EventError, EventKind, Events, palette_swaps::SwapBounds,
};
use sha2::{Digest, Sha256};
use std::{
    ops::Range,
    path::{Path, PathBuf},
    sync::Arc,
};

const LIMIT: usize = 4 * 1024 * 1024;

/// Find the warp destination beside the current map. Keep the filename from disk, including
/// its case.
/// If the file is absent, return the expected path for the error message.
///
/// # Errors
/// Rejects invalid names, multiple matches, symbolic links and directory read errors.
pub fn resolve_warp_path(current: &Path, destination: &str) -> Result<PathBuf, ProjectError> {
    let root = crate::try_find_project_root(current)?;
    Ok(
        crate::map_links::destination(current, root.as_deref(), destination, destination)?
            .path()
            .to_owned(),
    )
}

pub(crate) fn sibling_map_path(current: &Path, destination: &str) -> Result<PathBuf, ProjectError> {
    validate_map_name(current, destination)?;
    let extension = current
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("blk");
    let expected = current.with_file_name(format!("{destination}.{extension}"));
    let directory = current
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(expected),
        Err(error) => return Err(ProjectError::io(directory, error)),
    };
    let mut resolved = None;
    for entry in entries {
        let entry = entry.map_err(|error| ProjectError::io(directory, error))?;
        let path = entry.path();
        let Some(filename) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let Some((stem, ext)) = filename.rsplit_once('.') else {
            continue;
        };
        if !ext.eq_ignore_ascii_case(extension)
            || !crate::discovery::matches_map_stem(stem, destination)
        {
            continue;
        }
        let kind = entry
            .file_type()
            .map_err(|error| ProjectError::io(&path, error))?;
        if kind.is_symlink() {
            return Err(ProjectError::Format {
                path,
                message: "Warp destination is a symbolic link".into(),
            });
        }
        if kind.is_file() && resolved.replace(path).is_some() {
            return Err(ProjectError::Format {
                path: directory.into(),
                message: format!("Multiple maps match warp destination {destination}"),
            });
        }
    }
    Ok(resolved.unwrap_or(expected))
}

#[derive(Debug, thiserror::Error)]
/// Event source exceeds bounds or contains invalid recognized macro data.
pub enum EventScriptError {
    #[error("event script exceeds four MiB")]
    /// Source text exceeds four MiB.
    Limit,
    #[error("event script contains NUL")]
    /// Source text contains a NUL byte.
    Nul,
    #[error("line {line}: {message}")]
    /// The parser found an error in a known event macro.
    Line {
        /// One-based source line.
        line: usize,
        /// Parser explanation for the invalid macro.
        message: String,
    },
    #[error(transparent)]
    /// Parsed event fields violate model invariants.
    Model(#[from] EventError),
}

/// Return the first project script in search order. If no file exists, return the last
/// candidate path for diagnostics.
///
/// # Errors
/// Rejects invalid names and file access errors during the search.
pub fn event_script_path(root: &Path, map_name: &str) -> Result<PathBuf, ProjectError> {
    let project = ProjectRoot::new(root)?;
    if let Some(path) = project_script(root, map_name)? {
        project.resolve(&path)?;
        return Ok(path);
    }
    Ok(root.join(SCRIPT_FALLBACK).join(format!("{map_name}.asm")))
}

const SCRIPT_FALLBACK: &str = "data/mapObjects";

fn project_script(root: &Path, map_name: &str) -> Result<Option<PathBuf>, ProjectError> {
    validate_map_name(root, map_name)?;
    let name = format!("{map_name}.asm");
    for dir in ["maps", "SXY", "data/maps/objects", SCRIPT_FALLBACK] {
        let path = root.join(dir).join(&name);
        if is_file(&path)? {
            return Ok(Some(path));
        }
    }
    Ok(None)
}

/// Look for a script in the project directories first and then beside the map.
/// A map without a file has no automatic script.
///
/// # Errors
/// Invalid map names and file access errors stop the search.
pub fn event_script_for_map(
    map: &impl AsRef<crate::MapDocument>,
) -> Result<Option<PathBuf>, ProjectError> {
    let map = map.as_ref();
    if !map.has_backing_file() {
        return Ok(None);
    }
    let project = ProjectRoot::for_map(map)?;
    if map.metadata().root.is_some()
        && let Some(path) = project_script(project.path(), &map.metadata().name)?
    {
        return project.resolve(&path).map(Some);
    }
    if map
        .path()
        .file_stem()
        .and_then(|s| s.to_str())
        .and_then(|name| name.split('.').next())
        .is_some_and(|base| !base.eq_ignore_ascii_case(&map.metadata().name))
    {
        // A shared file does not identify an event script for this particular map.
        return Ok(None);
    }
    let path = project.adjacent_asset(map.path(), "asm");
    if !is_file(&path)? {
        return Ok(None);
    }
    project.resolve(&path).map(Some)
}

pub(crate) fn validate_map_name(root: &Path, map_name: &str) -> Result<(), ProjectError> {
    if map_name.is_empty()
        || !map_name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_')
    {
        return Err(ProjectError::Format {
            path: root.into(),
            message: "invalid map name for event discovery".into(),
        });
    }
    Ok(())
}

#[derive(Clone, Debug)]
/// Events and their original text positions. An edit preserves the source bytes outside the
/// affected macros.
///
/// ```
/// use polished_map_core::EventCommand;
/// use polished_map_project::EventScript;
/// let source = "MapEvents:\r\n\twarp_event 1, 2, NEXT_MAP, 1 ; keep\r\n\tdb 99\r\n";
/// let mut script = EventScript::parse(source)?;
/// script.apply(&[EventCommand::Move { index: 0, x: 3, y: 4 }])?;
/// let edited = script.render();
/// assert!(edited.starts_with("MapEvents:\r\n\twarp_event "));
/// assert!(edited.ends_with(" ; keep\r\n\tdb 99\r\n"));
/// assert_eq!(script.events().entries()[0].definition().x, 3);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct EventScript {
    source: Arc<str>,
    spans: Arc<[Range<usize>]>,
    swaps: Result<Vec<PaletteArea>, String>,
    events: Events,
}
impl EventScript {
    /// Parse supported event macros. Keep the other assembly text unchanged.
    /// A map warp has four arguments. A script warp has three.
    ///
    /// # Errors
    /// Rejects text above 4 MiB, NUL bytes and invalid data in known event macros.
    pub fn parse(source: &str) -> Result<Self, EventScriptError> {
        if source.len() > LIMIT {
            return Err(EventScriptError::Limit);
        }
        if source.contains('\0') {
            return Err(EventScriptError::Nul);
        }
        let mut definitions = Vec::new();
        let mut spans = Vec::new();
        let mut offset = 0;
        for (line_index, line) in source.split_inclusive('\n').enumerate() {
            let body = line.strip_suffix('\n').unwrap_or(line);
            let body = body.strip_suffix('\r').unwrap_or(body);
            let start = offset;
            offset += line.len();
            if !body.starts_with([' ', '\t']) {
                continue;
            }
            let content = body.trim_start_matches(char::is_whitespace);
            let macro_end = content.find(char::is_whitespace).unwrap_or(content.len());
            let Some(kind) = EventKind::from_macro(&content[..macro_end]) else {
                continue;
            };
            let args = content[macro_end..].trim_start_matches(char::is_whitespace);
            if kind == EventKind::Warp
                && args
                    .split(';')
                    .next()
                    .unwrap_or("")
                    .bytes()
                    .filter(|c| *c == b',')
                    .count()
                    != 3
            {
                continue;
            }
            let parse = || -> Result<EventDefinition, String> {
                let (prefix, args) = if kind.has_prefix() {
                    let pos = args.find(',').ok_or("missing prefix argument")?;
                    (Some(args[..=pos].into()), &args[pos + 1..])
                } else {
                    (None, args)
                };
                let (a, tail) = args.split_once(',').ok_or("missing coordinate separator")?;
                let end = tail.find([',', ';']).unwrap_or(tail.len());
                let b = &tail[..end];
                let suffix = (end < tail.len()).then(|| tail[end..].to_owned());
                let hex_coordinates = a.trim().starts_with('$') || b.trim().starts_with('$');
                let (a, b) = (coordinate(kind, a)?, coordinate(kind, b)?);
                let (x, y) = if kind.y_first() { (b, a) } else { (a, b) };
                Ok(EventDefinition {
                    kind,
                    x,
                    y,
                    hex_coordinates,
                    prefix,
                    suffix,
                    line: line_index + 1,
                })
            };
            let definition = parse().map_err(|message| EventScriptError::Line {
                line: line_index + 1,
                message,
            })?;
            // Keep indentation and line ending outside the owned replacement span.
            spans.push(start + body.len() - content.len()..start + body.len());
            definitions.push(definition);
        }
        Ok(Self {
            source: source.into(),
            spans: spans.into(),
            swaps: palette_swaps::declarations(source),
            events: Events::new(definitions)?,
        })
    }
    /// Validated events in source order.
    pub fn events(&self) -> &Events {
        &self.events
    }
    // Unsupported callbacks disable palette edits. They must not prevent event edits.
    pub(crate) fn swap_declarations(&self) -> &Result<Vec<PaletteArea>, String> {
        &self.swaps
    }

    /// Get the static palette declarations in script order. An unsupported callback has no editable bounds.
    pub fn palette_swaps(&self) -> &[PaletteArea] {
        self.swaps.as_deref().unwrap_or_default()
    }

    /// Return true if the script has unsaved event or palette edits.
    pub fn is_modified(&self) -> bool {
        self.events.is_modified() || self.palette_swaps().iter().any(PaletteArea::is_modified)
    }

    /// Validate each event command and the size of the edited script.
    ///
    /// # Errors
    /// An invalid command or a script above 4 MiB leaves all events unchanged.
    pub fn apply(&mut self, commands: &[EventCommand]) -> Result<(), ProjectError> {
        let mut draft = self.events.clone();
        draft.apply_batch(commands)?;
        self.check_size(&draft, self.palette_swaps())?;
        self.events = draft;
        Ok(())
    }

    /// Set all static palette rectangles in declaration order. Return true for a change.
    ///
    /// # Errors
    /// Rejects unsupported callbacks, an incorrect rectangle count or a script above 4 MiB.
    pub fn set_palette_swap_bounds(&mut self, bounds: &[SwapBounds]) -> Result<bool, ProjectError> {
        let mut draft = self
            .swaps
            .as_ref()
            .map_err(|_| EventError::Syntax("unsupported palette swap callback"))?
            .clone();
        if bounds.len() != draft.len() {
            return Err(EventError::Syntax("incorrect palette swap count").into());
        }
        if draft
            .iter()
            .map(PaletteArea::bounds)
            .eq(bounds.iter().copied())
        {
            return Ok(false);
        }
        for (area, &next) in draft.iter_mut().zip(bounds) {
            area.set_bounds(next);
        }
        self.check_size(&self.events, &draft)?;
        self.swaps = Ok(draft);
        Ok(true)
    }

    fn replacements<'a>(
        &'a self,
        events: &'a Events,
        swaps: &'a [PaletteArea],
    ) -> impl Iterator<Item = (Range<usize>, String)> + 'a {
        self.spans
            .iter()
            .zip(events.entries())
            .filter(|(_, event)| event.is_rewritten())
            .map(|(span, event)| (span.clone(), event.text()))
            .chain(
                swaps
                    .iter()
                    .flat_map(|area| area.replacements(&self.source)),
            )
    }

    fn check_size(&self, events: &Events, swaps: &[PaletteArea]) -> Result<(), ProjectError> {
        let size = self
            .replacements(events, swaps)
            .fold(self.source.len(), |size, (span, text)| {
                size - span.len() + text.len()
            });
        if size > LIMIT {
            return Err(EventError::Syntax("edited event script exceeds four MiB").into());
        }
        Ok(())
    }

    /// Write the edited macros to a string. Keep all other source bytes unchanged.
    pub fn render(&self) -> String {
        let mut edits: Vec<_> = self
            .replacements(&self.events, self.palette_swaps())
            .collect();
        edits.sort_unstable_by_key(|(span, _)| span.start);
        let mut output = String::with_capacity(self.source.len());
        let mut offset = 0;
        for (span, text) in edits {
            output.push_str(&self.source[offset..span.start]);
            output.push_str(&text);
            offset = span.end;
        }
        output.push_str(&self.source[offset..]);
        output
    }

    fn mark_saved(&mut self) {
        self.events.mark_saved();
        if let Ok(areas) = &mut self.swaps {
            for area in areas {
                area.mark_saved();
            }
        }
    }
}

fn coordinate(kind: EventKind, token: &str) -> Result<i16, String> {
    let token = token.trim();
    let (base, digits) = if let Some(s) = token.strip_prefix('$') {
        (16, s)
    } else if let Some(s) = token.strip_prefix('%') {
        (2, s)
    } else {
        (10, token)
    };
    let number = i64::from_str_radix(digits, base)
        .map_err(|_| format!("unsupported coordinate {token:?}; expected an integer literal"))?;
    if !(i64::from(i32::MIN)..=i64::from(u32::MAX)).contains(&number) {
        return Err("coordinate literal exceeds 32 bits".into());
    }
    // Retain signed object positions such as −7 in Olivine City. They have no editable marker.
    let literal = number as i32;
    if kind.accepts_source_coordinate(literal) {
        return Ok(literal as i16);
    }
    // Keep the original signed remainder for the other literals.
    let number = literal.checked_add(6).ok_or("coordinate overflow")? % 256 - 6;
    if !Events::EDIT_COORDINATES.contains(&number) {
        return Err("coordinate wraps outside -6..=249".into());
    }
    Ok(number as i16)
}

#[derive(Clone, Debug)]
/// Event script with a source hash to detect file changes.
///
/// The script parser, edits and file operations are independent of the map format.
pub struct EventDocument {
    source: SaveTarget,
    script: EventScript,
}
impl EventDocument {
    /// Find and open the event script for the map. Returns `None` if no script exists.
    ///
    /// # Errors
    /// Returns search or format errors. An error in the preferred script stops the search for
    /// other scripts.
    pub fn open_for_map(
        map: &impl AsRef<crate::MapDocument>,
    ) -> Result<Option<Self>, ProjectError> {
        event_script_for_map(map)?
            .map(Self::open_resolved)
            .transpose()
    }

    /// Open a UTF-8 script with all supported event macros.
    ///
    /// # Errors
    /// Rejects read errors, invalid UTF-8 or event syntax, files above 4 MiB and file changes
    /// during the read.
    pub fn open(path: &Path) -> Result<Self, ProjectError> {
        let path = std::fs::canonicalize(path).map_err(|e| ProjectError::io(path, e))?;
        Self::open_resolved(path)
    }

    /// Reopen the original script. Do not follow a new link at the source path.
    ///
    /// # Errors
    /// Returns an error if the file moves, becomes a link or fails a read or format check.
    pub fn reload(&self) -> Result<Self, ProjectError> {
        Self::open_resolved(self.source.path.clone())
    }

    fn open_resolved(path: PathBuf) -> Result<Self, ProjectError> {
        let (source, script) = read_verified_text(path, LIMIT, |path, text| {
            EventScript::parse(&text).map_err(|error| ProjectError::Format {
                path: path.into(),
                message: error.to_string(),
            })
        })?;
        Ok(Self { source, script })
    }
    /// Observed path and content hash used for conflict detection.
    pub fn source(&self) -> &SaveTarget {
        &self.source
    }
    /// SHA-256 for edits by event index, or `None` if there is no source hash.
    /// The hash includes the event sequence that the parser recognizes. Unsaved coordinate and
    /// field changes keep this value unchanged.
    pub fn edit_hash(&self) -> Option<String> {
        let mut hash = Sha256::new();
        hash.update(b"polished-map-ng/event-index/v1\0");
        hash.update(self.source.hash?);
        for event in self.script.events().entries() {
            let definition = event.definition();
            hash.update((definition.line as u64).to_le_bytes());
            hash.update(definition.kind.macro_name().as_bytes());
            hash.update([0]);
        }
        Some(crate::file_io::hex_hash(hash.finalize().into()))
    }

    /// Read parsed events and the source-preserving serialization state.
    pub fn script(&self) -> &EventScript {
        &self.script
    }
    /// Validate each event command and the size of the edited script.
    ///
    /// # Errors
    /// An invalid command or a script above 4 MiB leaves all events unchanged.
    pub fn apply(&mut self, commands: &[EventCommand]) -> Result<(), ProjectError> {
        self.script.apply(commands)
    }
    /// Set the limits of all static palette swaps in declaration order. Return true for a change.
    ///
    /// # Errors
    /// See [`EventScript::set_palette_swap_bounds`].
    pub fn set_palette_swap_bounds(&mut self, bounds: &[SwapBounds]) -> Result<bool, ProjectError> {
        self.script.set_palette_swap_bounds(bounds)
    }

    /// Preview a script change without a write. Returns `None` for a script without edits.
    ///
    /// # Errors
    /// Rejects a changed source hash or a read error.
    pub fn preview_save(&self) -> Result<Option<TilesetOutput>, ProjectError> {
        self.source.verify()?;
        if !self.script.is_modified() {
            return Ok(None);
        }
        let bytes = self.script.render();
        Ok(Some(TilesetOutput::preview(
            &self.source.path,
            self.source.hash,
            bytes.as_bytes(),
        )))
    }
    /// Save event and palette edits together. Clear the modified state only after success.
    ///
    /// # Errors
    /// A source change or file access error leaves the edits in memory.
    pub fn save(&mut self) -> Result<(), ProjectError> {
        if self.preview_save()?.is_none() {
            return Ok(());
        }
        let text = self.script.render();
        persist_bytes(self.source.path(), self.source.hash, text.as_bytes())?;
        self.source.hash = Some(Sha256::digest(text.as_bytes()).into());
        self.script.mark_saved();
        Ok(())
    }
}
