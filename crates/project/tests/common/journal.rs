//! Version 1 recovery files from a save that stopped after the first replacement.
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub fn interrupted(root: &Path) -> PathBuf {
    let directory = root.canonicalize().unwrap().join("data/tilesets");
    let journal = directory.join(".polished-map-recovery-0123456789abcdef0123456789abcdef");
    fs::create_dir_all(&journal).unwrap();
    let mut entries = Vec::new();
    let hash = |bytes: &[u8]| -> [u8; 32] { Sha256::digest(bytes).into() };
    for (i, part) in ["metatiles", "attributes"].into_iter().enumerate() {
        let target = directory.join(format!("town_{part}.bin"));
        let before = [0; 16];
        let after = [1; 16];
        fs::write(&target, if i == 0 { after } else { before }).unwrap();
        let original = format!("before-{i}.bin");
        let saved = format!("after-{i}.bin");
        fs::write(journal.join(&original), before).unwrap();
        fs::write(journal.join(&saved), after).unwrap();
        entries.push(
            json!({"target":target, "before_sha256":hash(&before), "after_sha256":hash(&after),
            "before_file":original,"after_file":saved}),
        );
    }
    let manifest = json!({"version":1,"purpose":"multi-file editor save","entries":entries});
    fs::write(journal.join("manifest.json"), manifest.to_string()).unwrap();
    journal
}
