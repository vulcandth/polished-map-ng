//! Shared master/plusplus map-events.cpp/Event::parse adaptations.
//! Untouched assembly bytes are retained, including CRLF and the final newline.
//! LGPL-3.0-only; see upstream.lock.toml and NOTICE.md.
use crate::{
    ProjectError, SaveTarget, TilesetOutput,
    asset_paths::{ProjectRoot, is_file},
    file_io::{observe, persist_bytes, read_resolved},
};
use polished_map_core::{EventCommand, EventDefinition, EventError, EventKind, Events};
use sha2::{Digest, Sha256};
use std::{
    ops::Range,
    path::{Path, PathBuf},
};

const LIMIT: usize = 4 * 1024 * 1024;

/// Resolve a warp's inferred map name against the actual sibling files, retaining
/// their spelling on case-sensitive systems. A missing destination returns its
/// expected path so the caller can identify it in a diagnostic.
///
/// # Errors
/// Rejects invalid names, ambiguous matches, symlink destinations and directory I/O failures.
pub fn resolve_warp_path(current: &Path, destination: &str) -> Result<PathBuf, ProjectError> {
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
    /// A recognized event macro could not be parsed.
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

/// Return the first project script in discovery order, or the final candidate
/// path for diagnostics when no script exists.
///
/// # Errors
/// Rejects invalid names and I/O failures while looking for scripts.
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

/// Locate an existing event script, trying project directories before an
/// adjacent file. A map without a backing file has no automatic script.
///
/// # Errors
/// Invalid map names and filesystem errors stop discovery.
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
    let path = map.path().with_extension("asm");
    if !is_file(&path)? {
        return Ok(None);
    }
    project.resolve(&path).map(Some)
}

fn validate_map_name(root: &Path, map_name: &str) -> Result<(), ProjectError> {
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
/// Parsed events and original source spans for byte-preserving assembly edits.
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
    source: String,
    spans: Vec<Range<usize>>,
    events: Events,
}
impl EventScript {
    /// Compatibility alias for [`Self::parse`].
    pub fn parse_unified(source: &str) -> Result<Self, EventScriptError> {
        Self::parse(source)
    }

    /// Parse all supported event macros, retaining other assembly verbatim.
    /// Four-argument map warps are distinct from three-argument script warps.
    ///
    /// # Errors
    /// Rejects oversized/NUL-containing text and malformed recognized events.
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
                let (a, b) = (coordinate(a)?, coordinate(b)?);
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
            spans,
            events: Events::new(definitions)?,
        })
    }
    /// Validated events in source order.
    pub fn events(&self) -> &Events {
        &self.events
    }
    /// Validate a complete event batch and the resulting four-MiB source bound.
    ///
    /// # Errors
    /// Invalid commands or oversized output leave all current events unchanged.
    pub fn apply(&mut self, commands: &[EventCommand]) -> Result<(), ProjectError> {
        let mut draft = self.events.clone();
        draft.apply_batch(commands)?;
        let mut length = self.source.len();
        for (span, event) in self.spans.iter().zip(draft.entries()) {
            if event.is_rewritten() {
                length = length - span.len() + event.text().len();
                if length > LIMIT {
                    return Err(EventError::Syntax("edited event script exceeds four MiB").into());
                }
            }
        }
        self.events = draft;
        Ok(())
    }
    /// Serialize rewritten event spans while preserving every untouched source byte.
    pub fn render(&self) -> String {
        let mut output = String::with_capacity(self.source.len());
        let mut offset = 0;
        for (span, event) in self.spans.iter().zip(self.events.entries()) {
            output.push_str(&self.source[offset..span.start]);
            if event.is_rewritten() {
                output.push_str(&event.text());
            } else {
                output.push_str(&self.source[span.clone()]);
            }
            offset = span.end;
        }
        output.push_str(&self.source[offset..]);
        output
    }
}

fn coordinate(token: &str) -> Result<i16, String> {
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
    // C++ narrows strtol to int, then uses signed remainder (not Euclidean modulo).
    let number = (number as i32)
        .checked_add(6)
        .ok_or("coordinate overflow")?
        % 256
        - 6;
    if !(-6..=249).contains(&number) {
        return Err("coordinate wraps outside -6..=249".into());
    }
    Ok(number as i16)
}

#[derive(Clone, Debug)]
/// Event script plus an observed source hash for conflict-checked saving.
///
/// Parsing, editing and persistence are independent of map storage.
pub struct EventDocument {
    source: SaveTarget,
    script: EventScript,
}
impl EventDocument {
    /// Compatibility alias for [`Self::open`].
    pub fn open_unified(path: &Path) -> Result<Self, ProjectError> {
        Self::open(path)
    }

    /// Discover and open a map's event script, or return `None` when absent.
    ///
    /// # Errors
    /// Returns discovery or parse errors, including a malformed preferred
    /// script even when a lower-priority alternative is available.
    pub fn open_for_map(
        map: &impl AsRef<crate::MapDocument>,
    ) -> Result<Option<Self>, ProjectError> {
        event_script_for_map(map)?
            .map(Self::open_resolved)
            .transpose()
    }

    /// Open UTF-8 source with all supported event macros.
    ///
    /// # Errors
    /// Rejects read failures, invalid UTF-8/event syntax, and files changing
    /// during observation. Source input is bounded to four MiB.
    pub fn open(path: &Path) -> Result<Self, ProjectError> {
        let path = std::fs::canonicalize(path).map_err(|e| ProjectError::io(path, e))?;
        Self::open_resolved(path)
    }

    /// Reopen the original script without following a replacement link.
    ///
    /// # Errors
    /// Returns an error if the source moved, became a link, or cannot be parsed.
    pub fn reload(&self) -> Result<Self, ProjectError> {
        Self::open_resolved(self.source.path.clone())
    }

    fn open_resolved(path: PathBuf) -> Result<Self, ProjectError> {
        let source = observe(path)?;
        let bytes = read_resolved(source.path(), LIMIT)?;
        let text = std::str::from_utf8(&bytes).map_err(|e| ProjectError::Format {
            path: source.path.clone(),
            message: e.to_string(),
        })?;
        let script = EventScript::parse(text).map_err(|error| ProjectError::Format {
            path: source.path.clone(),
            message: error.to_string(),
        })?;
        if Some(Sha256::digest(&bytes).into()) != source.hash {
            return Err(ProjectError::Conflict(source.path));
        }
        Ok(Self { source, script })
    }
    /// Observed path and content hash used for conflict detection.
    pub fn source(&self) -> &SaveTarget {
        &self.source
    }
    /// SHA-256 precondition for applying commands by index to the observed
    /// script, or `None` without a source hash. Unlike a file checksum, this
    /// changes when a parser update recognizes a different sequence of events.
    /// Unsaved coordinate and field edits leave the precondition unchanged.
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
    /// Validate a complete event batch and the resulting four-MiB source bound.
    ///
    /// # Errors
    /// Invalid commands or oversized output leave all current events unchanged.
    pub fn apply(&mut self, commands: &[EventCommand]) -> Result<(), ProjectError> {
        self.script.apply(commands)
    }
    /// Describe a pending rewrite without writing; clean scripts return `None`.
    ///
    /// # Errors
    /// A changed source hash or failed read rejects the preview.
    pub fn preview_save(&self) -> Result<Option<TilesetOutput>, ProjectError> {
        self.source.verify()?;
        if !self.script.events.is_modified() {
            return Ok(None);
        }
        let bytes = self.script.render();
        Ok(Some(TilesetOutput::preview(
            &self.source.path,
            self.source.hash,
            bytes.as_bytes(),
        )))
    }
    /// Write changed event spans and clear dirty state after guarded persistence.
    ///
    /// # Errors
    /// Changed source content or I/O failure leaves the in-memory edits unsaved.
    pub fn save(&mut self) -> Result<(), ProjectError> {
        if self.preview_save()?.is_none() {
            return Ok(());
        }
        let text = self.script.render();
        persist_bytes(self.source.path(), self.source.hash, text.as_bytes())?;
        self.source.hash = Some(Sha256::digest(text.as_bytes()).into());
        self.script.events.mark_saved();
        Ok(())
    }
}
