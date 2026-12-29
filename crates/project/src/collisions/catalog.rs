//! Optional symbol completion for the four arguments to RGBDS tilecoll.
//! Read declarations only. Do not evaluate expressions or expand assembler code.
use crate::{
    ProjectError,
    asset_paths::{ProjectRoot, is_file},
};
use polished_map_core::{BlockCommand, Blockset, CollisionRow};
use std::{collections::HashSet, path::Path};

/// Names the current project declares with a COLL_ prefix. Each tilecoll
/// argument uses the suffix alone. An absent catalog never restricts editing.
#[derive(Debug, Default)]
pub struct CollisionCatalog {
    names: Vec<String>,
    floor_zero: bool,
}

impl CollisionCatalog {
    /// Read the first collision_constants.asm or .inc in the project's
    /// constants directory. Missing constants yield an empty catalog.
    ///
    /// # Errors
    /// The selected file must be readable UTF-8 of at most one MiB.
    /// A caller can fall back to free text if it is unavailable.
    pub fn discover(root: &Path) -> Result<Self, ProjectError> {
        let project = ProjectRoot::new(root)?;
        for file in ["collision_constants.asm", "collision_constants.inc"] {
            let path = root.join("constants").join(file);
            if is_file(&path)? {
                let bytes = project.read(&path, 1024 * 1024)?;
                let text = std::str::from_utf8(&bytes).map_err(|error| ProjectError::Format {
                    path,
                    message: error.to_string(),
                })?;
                return Ok(Self::parse(text));
            }
        }
        Ok(Self::default())
    }

    fn parse(text: &str) -> Self {
        let mut names = Vec::new();
        let mut seen = HashSet::new();
        let mut floor_zero = false;
        let mut conditional = false;
        for line in text.trim_start_matches('\u{feff}').lines() {
            let code = line.split(';').next().unwrap_or("").trim();
            let mut words = code.split_ascii_whitespace();
            let Some(first) = words.next() else { continue };
            if first.eq_ignore_ascii_case("if") || first.eq_ignore_ascii_case("macro") {
                // The names remain useful suggestions, but an unexpanded
                // conditional or macro cannot establish a safe default.
                conditional = true;
            }
            let enumerated = first.eq_ignore_ascii_case("const");
            let name = if enumerated
                || first.eq_ignore_ascii_case("def")
                || first.eq_ignore_ascii_case("redef")
            {
                let Some(name) = words.next() else { continue };
                name
            } else {
                first
            };
            let Some(name) = name.strip_prefix("COLL_") else {
                continue;
            };
            if name.is_empty()
                || name.len() > 255
                || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            {
                continue;
            }
            let value = if enumerated {
                None
            } else {
                let Some(op) = words.next() else { continue };
                if !op.eq_ignore_ascii_case("equ") && op != "=" {
                    continue;
                }
                let Some(value) = words.next() else { continue };
                Some(value)
            };
            if name == "FLOOR" {
                floor_zero = names.is_empty()
                    && !conditional
                    && matches!(value, Some("$00" | "$0" | "0" | "%0" | "%00000000"))
                    && words.next().is_none();
            }
            if seen.insert(name) {
                names.push(name.to_owned());
            }
        }
        Self { names, floor_zero }
    }

    /// Distinct suffixes in project declaration order. Numeric-looking names
    /// retain their spelling and leading zeros.
    pub fn names(&self) -> &[String] {
        &self.names
    }

    /// Resize and initialize only newly added assembly rows, in one batch.
    /// Use FLOOR when the first declaration explicitly defines it as zero.
    /// Otherwise preserve the existing blank placeholders. Binary rows always
    /// use zero. The blockset validates the count when applying the batch.
    pub fn resize_commands(&self, blocks: &Blockset, count: u16) -> Vec<BlockCommand> {
        let mut commands = vec![BlockCommand::Resize { count }];
        if self.floor_zero
            && count <= 256
            && let Some([CollisionRow::Asm(_), ..]) = blocks.collisions()
        {
            commands.extend((blocks.blocks().len()..usize::from(count)).map(|id| {
                BlockCommand::SetCollisions {
                    block: id as u8,
                    collision: CollisionRow::Asm(std::array::from_fn(|_| "FLOOR".into())),
                }
            }));
        }
        commands
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_keep_declaration_order_and_ignore_references_comments_and_expressions() {
        let root = tempfile::tempdir().unwrap();
        assert!(
            CollisionCatalog::discover(root.path())
                .unwrap()
                .names()
                .is_empty()
        );
        let dir = root.path().join("constants");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("collision_constants.inc"), "COLL_01 EQU 1\n").unwrap();
        assert_eq!(
            CollisionCatalog::discover(root.path()).unwrap().names(),
            ["01"]
        );
        let file = dir.join("collision_constants.asm");
        std::fs::write(&file, "\u{feff}DEF COLL_FLOOR EQU $00 ; COLL_UNUSED\r\nCOLL_01 equ 1\n; DEF COLL_NO EQU $10\n\tconst COLL_Cliff\nDEF COLL_WALL EQU COLL_01 + 1\nREDEF COLL_WALL EQU $07\n\tdb COLL_IGNORED\nDEF COLL_ EQU 2\nDEF COLL_BAD! EQU 1\nDEF OTHER EQU COLL_BAD\n").unwrap();
        let catalog = CollisionCatalog::discover(root.path()).unwrap();
        assert_eq!(catalog.names(), ["FLOOR", "01", "Cliff", "WALL"]);
        assert!(catalog.floor_zero);
        for data in [vec![0xff], vec![b';'; 1024 * 1024 + 1]] {
            std::fs::write(&file, data).unwrap();
            assert!(CollisionCatalog::discover(root.path()).is_err());
        }
    }

    #[test]
    fn growing_never_changes_existing_rows_or_guesses_at_custom_defaults() {
        let custom = CollisionRow::Asm(std::array::from_fn(|_| "CUSTOM + 2".into()));
        for (declaration, expected) in [
            (
                "DEF COLL_FLOOR EQU $00 ; base\nDEF COLL_WALL EQU $07",
                "FLOOR",
            ),
            ("COLL_WALL EQU $00", ""),
            ("COLL_FLOOR EQU 0 + 2", ""),
            ("COLL_FLOOR EQU $00\nREDEF COLL_FLOOR EQU $07", ""),
            ("IF USE_FLOOR\nDEF COLL_FLOOR EQU 0\nENDC", ""),
            ("const COLL_FLOOR", ""),
            ("", ""),
        ] {
            let catalog = CollisionCatalog::parse(declaration);
            for initial in [custom.clone(), CollisionRow::Binary([7; 4])] {
                let mut blocks = Blockset::from_bytes(&[0; 16])
                    .unwrap()
                    .with_collisions(vec![initial.clone()])
                    .unwrap();
                blocks
                    .apply_batch(&catalog.resize_commands(&blocks, 256))
                    .unwrap();
                let rows = blocks.collisions().unwrap();
                assert_eq!(rows[0], initial);
                let added = if initial.is_binary() {
                    CollisionRow::Binary([0; 4])
                } else {
                    CollisionRow::Asm(std::array::from_fn(|_| expected.into()))
                };
                assert!(rows[1..].iter().all(|row| row == &added));
                blocks
                    .apply_batch(&catalog.resize_commands(&blocks, 1))
                    .unwrap();
                assert_eq!(blocks.collisions().unwrap(), [initial]);
                assert!(
                    blocks
                        .apply_batch(&catalog.resize_commands(&blocks, 257))
                        .is_err()
                );
                assert_eq!(blocks.blocks().len(), 1);
            }
        }
    }
}
