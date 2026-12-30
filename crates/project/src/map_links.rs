//! Associations between map constants, script labels and shared block files.
//! Read static declarations only. Never expand a macro or execute a build step.
//! The test projects in `upstream.lock.toml` include both generations of the block tables.

use crate::{
    MapDocument, ProjectError,
    asset_paths::{ProjectRoot, is_file},
    discovery::macro_args,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

const MAX_FILE: usize = 4 * 1024 * 1024;
const MAX_INDEX: usize = 12 * 1024 * 1024;
const MAX_TABLES: usize = 128;
const MAX_ENTRIES: usize = 16_384;

/// A logical map and its physical file. More than one map can use the same file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapDestination {
    path: PathBuf,
    identity: Option<Identity>,
}

impl From<PathBuf> for MapDestination {
    fn from(path: PathBuf) -> Self {
        Self {
            path,
            identity: None,
        }
    }
}

impl MapDestination {
    /// Return the block file path. The file can be absent.
    pub fn path(&self) -> &Path {
        &self.path
    }
    /// Return the destination constant if the project associates it with a script label.
    pub fn constant(&self) -> Option<&str> {
        self.identity.as_ref().map(|i| i.constant.as_str())
    }
    /// Return the map label for the destination, if known.
    pub fn label(&self) -> Option<&str> {
        self.identity.as_ref().map(|i| i.label.as_str())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Identity {
    constant: String,
    label: String,
}

#[derive(Default)]
struct Index {
    labels: BTreeMap<String, BTreeSet<String>>,
    files: BTreeMap<String, BTreeSet<PathBuf>>,
    remaining: usize,
}

fn failure(path: &Path, message: impl Into<String>) -> ProjectError {
    ProjectError::Format {
        path: path.into(),
        message: message.into(),
    }
}

fn symbol(s: &str) -> bool {
    !s.is_empty() && s.len() <= 160 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn source_path(name: &str) -> Option<PathBuf> {
    let name = name.strip_prefix('"')?.strip_suffix('"')?;
    let name = name
        .strip_suffix(".lzp")
        .or_else(|| name.strip_suffix(".lz"))
        .unwrap_or(name);
    if !name.starts_with("maps/")
        || name.len() > 512
        || name.split('/').any(|c| {
            c.is_empty()
                || c.starts_with('.')
                || c.ends_with('.')
                || !c
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_-. ".contains(&b))
        })
    {
        return None;
    }
    let path = Path::new(name);
    matches!(path.extension()?.to_str()?, "blk" | "ablk" | "map")
        .then(|| path.components().collect())
}

fn table(root: &ProjectRoot, paths: &[&str]) -> Result<Option<PathBuf>, ProjectError> {
    for candidate in paths {
        let path = root.path().join(candidate);
        if is_file(&path)? {
            return Ok(Some(path));
        }
    }
    Ok(None)
}

fn tables(root: &ProjectRoot) -> Result<Vec<PathBuf>, ProjectError> {
    if let Some(path) = table(
        root,
        &[
            "data/maps/blocks.asm",
            "maps/blocks.asm",
            "maps/blockdata.asm",
        ],
    )? {
        return Ok(vec![path]);
    }
    let dir = root.path().join("maps");
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let dir = root.resolve(&dir)?;
    let mut files = Vec::new();
    if attributes_path(root)?.is_none()
        && let Some(old) = table(root, &["maps.asm"])?
    {
        return Ok(vec![old]);
    }
    for entry in std::fs::read_dir(&dir).map_err(|e| ProjectError::io(&dir, e))? {
        let entry = entry.map_err(|e| ProjectError::io(&dir, e))?;
        if entry
            .file_name()
            .to_str()
            .is_some_and(|s| s.starts_with("blockdata_") && s.ends_with(".asm"))
        {
            if files.len() >= MAX_TABLES {
                return Err(failure(&dir, "Too many split block tables"));
            }
            files.push(entry.path());
        }
    }
    if files.is_empty()
        && let Some(old) = table(root, &["maps.asm"])?
    {
        files.push(old);
    }
    files.sort();
    Ok(files)
}

fn attributes_path(root: &ProjectRoot) -> Result<Option<PathBuf>, ProjectError> {
    table(
        root,
        &[
            "data/maps/attributes.asm",
            "maps/second_map_headers.asm",
            "data/maps/second_map_headers.asm",
        ],
    )
}

fn header(line: &str) -> Option<(&str, &str)> {
    let (name, args) = macro_args(line, false)?;
    if !matches!(name, "map_attributes" | "map_header_2" | "map_header") {
        return None;
    }
    let [label, constant, ..] = args.as_slice() else {
        return None;
    };
    (symbol(label) && symbol(constant)).then_some((*label, *constant))
}

fn text(root: &ProjectRoot, path: &Path, limit: usize) -> Result<String, ProjectError> {
    String::from_utf8(root.read(path, limit)?)
        .map_err(|_| failure(path, "Invalid UTF-8 in map table"))
}

impl Index {
    fn read(root: &ProjectRoot) -> Result<Self, ProjectError> {
        let mut index = Self {
            remaining: MAX_INDEX,
            ..Default::default()
        };
        if let Some(path) = attributes_path(root)? {
            let source = text(root, &path, MAX_FILE)?;
            index.remaining -= source.len();
            for (label, constant) in source.lines().filter_map(header) {
                if index.labels.len() >= MAX_ENTRIES {
                    return Err(failure(&path, "Too many map labels"));
                }
                index
                    .labels
                    .entry(constant.to_owned())
                    .or_default()
                    .insert(label.to_owned());
            }
        }
        for path in tables(root)? {
            let source = text(root, &path, index.remaining.min(MAX_FILE))?;
            index.remaining -= source.len();
            index.blocks(&source, &path)?;
        }
        Ok(index)
    }

    fn blocks(&mut self, source: &str, source_file: &Path) -> Result<(), ProjectError> {
        let mut pending = Vec::new();
        for line in source.lines() {
            let mut line = line.split(';').next().unwrap_or_default().trim();
            if line.is_empty() {
                continue;
            }
            let (first, rest) = line.split_once(':').unwrap_or((line, ""));
            if let Some(label) = first
                .strip_suffix("_BlockData")
                .or_else(|| first.strip_suffix("_Blocks"))
                && symbol(label)
            {
                if pending.len() >= MAX_ENTRIES {
                    return Err(failure(source_file, "Too many block labels"));
                }
                pending.push(label);
                line = rest.trim_start_matches(':').trim();
                if line.is_empty() {
                    continue;
                }
            }
            if let Some((instruction, operand)) = line.split_once(char::is_whitespace)
                && instruction.eq_ignore_ascii_case("INCBIN")
                && let Some(path) = source_path(operand.trim())
            {
                for label in pending.drain(..) {
                    if self.files.len() >= MAX_ENTRIES {
                        return Err(failure(source_file, "Too many block paths"));
                    }
                    self.files
                        .entry(label.to_owned())
                        .or_default()
                        .insert(path.clone());
                }
            }
            pending.clear();
        }
        Ok(())
    }

    fn target(
        &self,
        root: &ProjectRoot,
        current: &Path,
        constant: &str,
        filename: &str,
    ) -> Result<MapDestination, ProjectError> {
        let fallback = || crate::events::sibling_map_path(current, filename);
        let label = match self.labels.get(constant) {
            Some(set) if set.len() > 1 => {
                return Err(failure(current, format!("Multiple labels for {constant}")));
            }
            Some(set) => set.first().map(String::as_str),
            None => None,
        };
        let Some(label) = label else {
            return Ok(fallback()?.into());
        };
        let path = match self.files.get(label) {
            Some(set) if set.len() > 1 => {
                return Err(failure(
                    current,
                    format!("Multiple block files for {label}"),
                ));
            }
            Some(set) => {
                let relative = set.first().expect("block path set is nonempty");
                let path = root.path().join(relative);
                if is_file(&path)? {
                    let resolved = root.resolve(&path)?;
                    if !resolved.starts_with(root.resolve(&root.path().join("maps"))?)
                        || path.is_symlink()
                    {
                        return Err(failure(&path, "Invalid linked block destination"));
                    }
                }
                path
            }
            None => crate::events::sibling_map_path(current, label)?,
        };
        Ok(MapDestination {
            path,
            identity: Some(Identity {
                constant: constant.into(),
                label: label.into(),
            }),
        })
    }

    fn reverse(&self, relative: &Path) -> Option<Identity> {
        let mut candidates = self.labels.iter().flat_map(|(constant, labels)| {
            labels.iter().filter_map(move |label| {
                let paths = self.files.get(label)?;
                (paths.contains(relative)).then_some((
                    constant,
                    label,
                    paths.len() == 1 && labels.len() == 1,
                ))
            })
        });
        let (constant, label, true) = candidates.next()? else {
            return None;
        };
        candidates.next().is_none().then(|| Identity {
            constant: constant.clone(),
            label: label.clone(),
        })
    }
}

/// Resolve a destination in the current project. Preserve the script name for shared files.
///
/// # Errors
/// Returns an error for invalid names, conflicting associations or inaccessible project tables.
pub fn map_destination(
    map: &impl AsRef<MapDocument>,
    constant: &str,
) -> Result<MapDestination, ProjectError> {
    let doc = map.as_ref();
    destination(
        doc.path(),
        doc.metadata().root.as_deref(),
        constant,
        constant,
    )
}

/// Follow a warp. Use its original assembly constant before the filename approximation.
///
/// # Errors
/// Rejects non-warp events and the same invalid associations as [`map_destination`].
pub fn warp_target(
    map: &impl AsRef<MapDocument>,
    event: &polished_map_core::Event,
) -> Result<MapDestination, ProjectError> {
    let doc = map.as_ref();
    let Some((name, _)) = event.warp_destination() else {
        return Err(failure(doc.path(), "Expected a warp destination"));
    };
    destination(
        doc.path(),
        doc.metadata().root.as_deref(),
        event.warp_constant().unwrap_or_default(),
        &name,
    )
}

pub(crate) fn destination(
    current: &Path,
    root: Option<&Path>,
    constant: &str,
    filename: &str,
) -> Result<MapDestination, ProjectError> {
    crate::events::validate_map_name(current, constant)?;
    if let Some(root) = root {
        let project = ProjectRoot::new(root)?;
        return Index::read(&project)?.target(&project, current, constant, filename);
    }
    Ok(crate::events::sibling_map_path(current, filename)?.into())
}

pub(crate) fn associate(
    project: &ProjectRoot,
    path: &Path,
    metadata: &mut crate::MapMetadata,
    target: Option<&MapDestination>,
) -> Result<(), ProjectError> {
    let identity = if let Some(expected) = target.and_then(|t| t.identity.as_ref()) {
        let found =
            Index::read(project)?.target(project, path, &expected.constant, &expected.label)?;
        if found.identity.as_ref() != Some(expected)
            || project.resolve(found.path())? != project.resolve(path)?
        {
            return Err(failure(
                path,
                "The requested map association changed. Open the destination again.",
            ));
        }
        Some(expected.clone())
    } else {
        let relative = path
            .strip_prefix(project.path())
            .or_else(|_| path.strip_prefix(metadata.root.as_deref().unwrap_or(project.path())));
        let Ok(relative) = relative else {
            return Ok(());
        };
        if !relative.starts_with("maps") {
            return Ok(());
        }
        Index::read(project)?.reverse(relative)
    };
    if let Some(identity) = identity {
        metadata.name = identity.label;
        metadata.constant = identity.constant;
    }
    Ok(())
}

mod connections;
pub use connections::{Connection, Edge, map_connections};
