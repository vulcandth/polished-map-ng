//! Relative map names for the `wsl$` and `wsl.localhost` UNC aliases of the same WSL
//! distribution.
//! This calculation cannot grant file access or change the selected map path.
use std::{
    ffi::OsStr,
    path::{Component, Path, Prefix},
};

fn distribution_path(path: &Path) -> Option<(&OsStr, &Path)> {
    let mut components = path.components();
    let Component::Prefix(prefix) = components.next()? else {
        return None;
    };
    let (Prefix::UNC(host, distro) | Prefix::VerbatimUNC(host, distro)) = prefix.kind() else {
        return None;
    };
    if !host.eq_ignore_ascii_case("wsl$") && !host.eq_ignore_ascii_case("wsl.localhost") {
        return None;
    }
    Some((distro, components.as_path()))
}

/// Windows checks exclusive access separately for the two WSL host names.
/// Use one host name for every handle that protects a journal.
pub(crate) fn lock_path(path: &Path) -> std::path::PathBuf {
    let Some((distribution, tail)) = distribution_path(path) else {
        return path.to_owned();
    };
    let mut prefix = std::ffi::OsString::from(r"\\?\UNC\wsl$\");
    prefix.push(distribution);
    std::path::PathBuf::from(prefix).join(tail)
}

/// The two inputs are canonical paths. The distribution and each Linux path component must
/// match.
pub(super) fn relative_map<'a>(root: &Path, map: &'a Path) -> Option<&'a Path> {
    let (distribution, project) = distribution_path(root)?;
    let (other, path) = distribution_path(map)?;
    if distribution != other {
        return None;
    }
    let tail = path.strip_prefix(project).ok()?;
    if tail.as_os_str().is_empty() || !tail.components().all(|c| matches!(c, Component::Normal(_)))
    {
        return None;
    }
    Some(tail)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::asset_paths::ProjectRoot;

    #[test]
    fn adjacent_assets_use_the_selected_share_for_both_wsl_spellings() {
        for (a, b) in [("wsl$", "wsl.localhost"), ("wsl.localhost", "WSL$")] {
            for prefix in [r"\\", r"\\?\UNC\"] {
                let root = ProjectRoot(
                    format!(r"{prefix}{a}\Ubuntu\home\user\my project").into(),
                    Default::default(),
                );
                let map = format!(r"{prefix}{b}\Ubuntu\home\user\my project\maps\Town.blk");
                for ext in ["pal", "asm"] {
                    let candidate = root.adjacent_asset(Path::new(&map), ext);
                    assert_eq!(candidate, root.path().join(format!(r"maps\Town.{ext}")));
                }
            }
        }
    }

    #[test]
    fn only_matching_wsl_distribution_and_directory_components_can_be_rebased() {
        let project = Path::new(r"\\?\UNC\wsl$\Ubuntu\home\user\project");
        for path in [
            r"\\?\UNC\wsl.localhost\Debian\home\user\project\Town.blk",
            r"\\?\UNC\fileserver\Ubuntu\home\user\project\Town.blk",
            r"\\?\UNC\wsl.localhost\Ubuntu\home\user\project-copy\Town.blk",
            r"\\?\UNC\wsl.localhost\Ubuntu\home\user\Project\Town.blk",
            r"\\?\UNC\wsl.localhost\Ubuntu\home\user\project\..\Town.blk",
            r"C:\home\user\project\Town.blk",
        ] {
            assert!(relative_map(project, Path::new(path)).is_none(), "{path}");
        }
    }
}
