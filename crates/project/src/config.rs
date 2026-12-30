//! Optional project conventions. The file contains data. The editor does not run commands
//! or expand environment variables in a project path.
use crate::{ProjectError, asset_paths::ProjectRoot};
use polished_map_core::PaletteSet;
use serde::Deserialize;
use std::path::Path;

pub(crate) const NAME: &str = "polished-map.cfg";

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(crate) struct Config {
    version: u8,
    #[serde(default)]
    pub paths: Paths,
    pub background_sets: Option<Vec<PaletteSet>>,
    pub roof_sets: Option<Vec<PaletteSet>>,
    #[serde(default)]
    pub tile_attribute_bit4: bool,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(crate) struct Paths {
    pub graphics: Option<String>,
    pub blocks: Option<String>,
    pub attributes: Option<String>,
    pub palette_map: Option<String>,
    pub collisions: Option<String>,
    pub background: Option<String>,
    pub roofs: Option<String>,
}

impl Config {
    pub fn read(root: &ProjectRoot) -> Result<Self, ProjectError> {
        let path = root.path().join(NAME);
        match std::fs::symlink_metadata(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(ProjectError::io(&path, e)),
            Ok(_) => {}
        }
        let bytes = root.read(&path, 64 * 1024)?;
        let bad = |message: String| ProjectError::Format {
            path: path.clone(),
            message,
        };
        let config: Self = serde_json::from_slice(&bytes).map_err(|e| bad(e.to_string()))?;
        if config.version != 1 {
            return Err(bad("Expected project configuration version 1".into()));
        }
        for (name, order) in [
            ("background_sets", &config.background_sets),
            ("roof_sets", &config.roof_sets),
        ] {
            if let Some(order) = order
                && (order.is_empty()
                    || order.len() > 6
                    || order
                        .iter()
                        .enumerate()
                        .any(|(i, set)| order[..i].contains(set)))
            {
                return Err(bad(format!(
                    "{name} must have one to six different palette sets"
                )));
            }
        }
        config.paths.check().map_err(bad)?;
        Ok(config)
    }
}

impl Paths {
    fn check(&self) -> Result<(), String> {
        let patterns: [(&str, &Option<String>, bool, &[&str]); 7] = [
            ("graphics", &self.graphics, false, &[]),
            ("blocks", &self.blocks, true, &["bin", "bst", "cel"]),
            ("attributes", &self.attributes, true, &["bin"]),
            ("palette_map", &self.palette_map, true, &["asm", "inc"]),
            ("collisions", &self.collisions, true, &["asm", "inc", "bin"]),
            ("background", &self.background, false, &["pal"]),
            ("roofs", &self.roofs, false, &["pal"]),
        ];
        let mut seen = Vec::new();
        for (name, value, template, extensions) in patterns {
            let Some(value) = value else { continue };
            let plain = value.replace("{tileset}", "sample");
            let suffix = Path::new(&plain)
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            if value.len() > 512
                || !plain.split('/').all(component)
                || value.matches("{tileset}").count() != usize::from(template)
                || template
                    && !value
                        .rsplit('/')
                        .next()
                        .unwrap_or_default()
                        .contains("{tileset}")
                || !extensions.is_empty()
                    && !extensions.iter().any(|e| e.eq_ignore_ascii_case(suffix))
                || seen.iter().any(|x: &String| x.eq_ignore_ascii_case(value))
            {
                return Err(format!("Invalid or duplicate path in paths.{name}"));
            }
            seen.push(value.clone());
        }
        Ok(())
    }
}

// Apply the same path rules on all systems. Do not permit hidden directories or device names.
pub(crate) fn component(name: &str) -> bool {
    if name.is_empty()
        || name.len() > 180
        || name.starts_with(['.', ' '])
        || name.ends_with(['.', ' '])
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b" _.-".contains(&b))
    {
        return false;
    }
    let stem = name
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_uppercase();
    !matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        && !(stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.as_bytes()[3].is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_paths_and_conventions_stop_project_access() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join(NAME);
        let invalid = |source: String| {
            std::fs::write(&file, source).unwrap();
            let e = ProjectRoot::new(dir.path()).unwrap_err();
            assert!(e.to_string().contains(NAME), "{e}");
        };
        for pattern in [
            "../{tileset}.bin",
            "C:/{tileset}.bin",
            "out\\{tileset}.bin",
            "tmp//{tileset}.bin",
            "{tileset}.asm",
            ".git/{tileset}.bin",
            "AUX/{tileset}.bin",
            "out/map.bin",
            "out/{tileset}.{tileset}.bin",
            "out/{path}.bin",
        ] {
            invalid(serde_json::json!({"version":1,"paths":{"blocks":pattern}}).to_string());
        }
        for entry in [
            r#"{"version":1,"roof_sets":[]}"#,
            r#"{"version":1,"background_sets":["day","day"]}"#,
            r#"{"version":2}"#,
            r#"{"version":1,"paths":{"typo":"example"}}"#,
            r#"{"version":1,"version":1}"#,
            r#"{"version":1,"roof_sets":["rain"]}"#,
        ] {
            invalid(entry.to_string());
        }
        invalid(" ".repeat(65537));
    }
}
