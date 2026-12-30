//! Asset paths from the `Config` methods for blocks, attributes, palette maps and collisions.
//! Use the same compound name and directory order for detection and file access.
//! LGPL-3.0-only. See `upstream.lock.toml`.
use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::{ProjectError, SaveTarget, file_io};

#[cfg(windows)]
pub(crate) mod wsl;

/// Resolve the project root before any asset search. Use only the checked physical path for a
/// save.
#[derive(Clone, Debug)]
pub(crate) struct ProjectRoot(PathBuf, std::sync::Arc<crate::config::Config>);

impl ProjectRoot {
    pub(crate) fn new(root: &Path) -> Result<Self, ProjectError> {
        let root = fs::canonicalize(root).map_err(|e| ProjectError::io(root, e))?;
        if !root.is_dir() {
            return Err(ProjectError::Format {
                path: root,
                message: "project root must be a directory".into(),
            });
        }
        let mut project = Self(root, Default::default());
        project.1 = crate::config::Config::read(&project)?.into();
        Ok(project)
    }

    pub(crate) fn config(&self) -> &crate::config::Config {
        &self.1
    }

    /// For a map without project markers, search the physical directory of the selected map.
    pub(crate) fn for_map(map: &crate::MapDocument) -> Result<Self, ProjectError> {
        match &map.metadata().root {
            Some(_) => map.project().cloned(),
            None => Ok(Self(
                map.path()
                    .parent()
                    .ok_or(ProjectError::DestinationRequired)?
                    .to_owned(),
                Default::default(),
            )),
        }
    }

    /// Find a possible palette or event file beside a map. Validate the result against the
    /// project root before use.
    pub(crate) fn adjacent_asset(&self, map: &Path, extension: &str) -> PathBuf {
        self.on_project_share(map).with_extension(extension)
    }

    /// Keep the selected WSL host spelling for files in the same distribution and project.
    /// This step does not authorize file access.
    pub(crate) fn on_project_share(&self, path: &Path) -> PathBuf {
        #[cfg(windows)]
        if let Some(relative) = wsl::relative_map(self.path(), path) {
            return self.path().join(relative);
        }
        path.to_owned()
    }

    pub(crate) fn read(&self, path: &Path, limit: usize) -> Result<Vec<u8>, ProjectError> {
        file_io::read_resolved(&self.resolve(path)?, limit)
    }

    pub(crate) fn verify(&self) -> Result<(), ProjectError> {
        file_io::Directory::open(&self.0)
            .map(|_| ())
            .map_err(|error| ProjectError::io(&self.0, error))
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }

    /// Report the selected project path. Use the physical path for file access.
    pub(crate) fn display_path(&self, source: &Path, selected: Option<&Path>) -> PathBuf {
        selected
            .and_then(|root| {
                source
                    .strip_prefix(self.path())
                    .ok()
                    .map(|tail| root.join(tail))
            })
            .unwrap_or_else(|| source.to_owned())
    }

    pub(crate) fn resolve(&self, path: &Path) -> Result<PathBuf, ProjectError> {
        let resolved = fs::canonicalize(path).map_err(|e| ProjectError::io(path, e))?;
        // Path::starts_with compares complete components, including the volume.
        if !resolved.starts_with(&self.0) {
            return Err(ProjectError::Format {
                path: path.into(),
                message: format!(
                    "automatic asset is outside the project directory {}",
                    self.0.display()
                ),
            });
        }
        Ok(resolved)
    }

    /// A new output has no directory entry. A broken link has an entry and must pass the full
    /// path check.
    pub(crate) fn output(
        &self,
        path: &Path,
        source: Option<&SaveTarget>,
    ) -> Result<SaveTarget, ProjectError> {
        let resolved = match fs::symlink_metadata(path) {
            Ok(_) => self.resolve(path)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
                    return Err(ProjectError::io(path, e));
                };
                self.resolve(parent)?.join(name)
            }
            Err(e) => return Err(ProjectError::io(path, e)),
        };
        // A PNG can also be its own output. Keep the hash of the bytes that the decoder read
        // to detect later changes.
        if let Some(source) = source.filter(|source| source.path() == resolved) {
            return Ok(source.clone());
        }
        file_io::observe(resolved)
    }
}

/// An explicit open request permits access to the selected file independently of the project.
pub(crate) fn read_source(
    project: Option<&ProjectRoot>,
    path: &Path,
    limit: usize,
) -> Result<(PathBuf, Vec<u8>), ProjectError> {
    let resolved = match project {
        Some(root) => root.resolve(path)?,
        None => fs::canonicalize(path).map_err(|e| ProjectError::io(path, e))?,
    };
    let bytes = file_io::read_resolved(&resolved, limit)?;
    Ok((resolved, bytes))
}

#[derive(Clone, Copy)]
pub(crate) enum AssetKind {
    ClassicBlocks,
    AttributedBlocks,
    Attributes,
    PaletteMap,
    Collisions,
}

impl AssetKind {
    pub(crate) fn candidates(self, project: &ProjectRoot, tileset: &str) -> Vec<PathBuf> {
        let root = project.path();
        let paths = &project.config().paths;
        let template = match self {
            Self::ClassicBlocks | Self::AttributedBlocks => &paths.blocks,
            Self::Attributes => &paths.attributes,
            Self::PaletteMap => &paths.palette_map,
            Self::Collisions => &paths.collisions,
        };
        if let Some(template) = template {
            return vec![root.join(template.replace("{tileset}", tileset))];
        }
        std::iter::once(tileset)
            .chain(tileset.split_once('.').map(|(base, _)| base))
            .flat_map(|name| match self {
                Self::ClassicBlocks => vec![
                    root.join(format!("data/tilesets/{name}_metatiles.bin")),
                    root.join(format!("gfx/blocksets/{name}.bst")),
                    root.join(format!("MAPDATA/{name}.CEL")),
                    root.join(format!("tilesets/{name}_metatiles.bin")),
                ],
                Self::AttributedBlocks | Self::Attributes => {
                    let kind = if matches!(self, Self::Attributes) {
                        "attributes"
                    } else {
                        "metatiles"
                    };
                    vec![
                        root.join(format!("data/tilesets/{name}_{kind}.bin")),
                        root.join(format!("tilesets/{name}_{kind}.bin")),
                    ]
                }
                Self::PaletteMap => vec![
                    root.join(format!("gfx/tilesets/{name}_palette_map.asm")),
                    root.join(format!("gfx/tilesets/{name}_palette_map.inc")),
                    root.join(format!("color/tilesets/{name}.asm")),
                    root.join(format!("tilesets/{name}_palette_map.asm")),
                ],
                Self::Collisions => vec![
                    root.join(format!("data/tilesets/{name}_collision.asm")),
                    root.join(format!("data/tilesets/{name}_collision.inc")),
                    root.join(format!("data/tilesets/{name}_collision.bin")),
                    root.join(format!("tilesets/{name}_collision.asm")),
                    root.join(format!("tilesets/{name}_collision.bin")),
                ],
            })
            .collect()
    }

    pub(crate) fn existing(
        self,
        root: &ProjectRoot,
        tileset: &str,
    ) -> Result<Option<PathBuf>, ProjectError> {
        crate::graphics::validate_tileset(root.path(), tileset)?;
        for path in self.candidates(root, tileset) {
            if is_file(&path)? {
                return Ok(Some(path));
            }
        }
        Ok(None)
    }

    pub(crate) fn path(self, root: &ProjectRoot, tileset: &str) -> Result<PathBuf, ProjectError> {
        Ok(self.existing(root, tileset)?.unwrap_or_else(|| {
            // Each asset type has at least one candidate. If none exists, use the final Config
            // path as the output.
            self.candidates(root, tileset)
                .pop()
                .expect("asset candidates")
        }))
    }
}

pub(crate) fn is_file(path: &Path) -> Result<bool, ProjectError> {
    match fs::metadata(path) {
        Ok(metadata) => Ok(metadata.is_file()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            // Windows can report PATH_NOT_FOUND when a file occupies a parent directory.
            // Report the error to prevent an unintended change of asset.
            for parent in path
                .ancestors()
                .skip(1)
                .filter(|p| !p.as_os_str().is_empty())
            {
                match fs::metadata(parent) {
                    Ok(metadata) if metadata.is_dir() => break,
                    Ok(_) => {
                        return Err(ProjectError::io(
                            parent,
                            std::io::Error::new(
                                std::io::ErrorKind::NotADirectory,
                                "asset path parent is not a directory",
                            ),
                        ));
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => return Err(ProjectError::io(parent, error)),
                }
            }
            Ok(false)
        }
        Err(error) => Err(ProjectError::io(path, error)),
    }
}
