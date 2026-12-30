use super::*;
use crate::transaction::{Change, MANIFEST, interrupt};

fn change(root: &Path, name: &str, before: Option<&[u8]>, after: &[u8]) -> Change {
    let path = root.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    if let Some(bytes) = before {
        fs::write(&path, bytes).unwrap();
    }
    Change {
        expected: file_io::optional_hash(&path).unwrap(),
        path,
        bytes: after.into(),
    }
}

fn group(root: &Path) -> Vec<Change> {
    vec![
        change(
            root,
            "data/tilesets/town_metatiles.bin",
            Some(&[1; 16]),
            &[2; 32],
        ),
        change(
            root,
            "data/tilesets/town_attributes.bin",
            Some(&[0; 16]),
            &[7; 32],
        ),
        change(root, "data/tilesets/town_collision.bin", None, &[3; 8]),
    ]
}

fn stop(changes: &[Change], count: usize) -> PathBuf {
    interrupt(changes, count).directory.path
}

fn one(root: &Path) -> Report {
    let mut reports = inspect_assets(root).unwrap();
    assert_eq!(reports.len(), 1, "{reports:?}");
    reports.remove(0)
}

fn blocked(root: &Path, journal: &Path) {
    let r = one(root);
    assert!(r.blocked().is_some(), "{r:?}");
    assert!(r.fingerprint().is_none());
    assert!(r.apply(Action::Rollback).is_err());
    assert!(r.apply(Action::Finish).is_err());
    assert!(journal.is_dir());
}

#[test]
fn resume_or_undo_each_interruption_and_reject_repeated_recovery() {
    for count in 0..=3 {
        for action in [Action::Finish, Action::Rollback] {
            let temp = tempfile::tempdir().unwrap();
            let root = temp.path().canonicalize().unwrap();
            let untouched = root.join("other.asm");
            fs::write(&untouched, b"; keep\r\n").unwrap();
            let changes = group(&root);
            let path = stop(&changes, count);
            let r = one(&root);
            assert!(r.blocked().is_none(), "{r:?}");
            assert_eq!(inspect(&root).unwrap(), std::slice::from_ref(&r));
            assert_eq!(r.files().len(), 3);
            for (i, out) in r.files().iter().enumerate() {
                assert_eq!(out.path(), changes[i].path.strip_prefix(&root).unwrap());
                assert_eq!(
                    out.state(),
                    if i < count {
                        State::Saved
                    } else if i == 2 {
                        State::Absent
                    } else {
                        State::Original
                    }
                );
                assert_eq!(out.remove_on_rollback(), i == 2 && count == 3);
            }
            r.apply(action).unwrap();
            assert!(!path.exists());
            assert!(inspect(&root).unwrap().is_empty());
            assert!(r.apply(action).is_err());
            if action == Action::Finish {
                for change in &changes {
                    assert_eq!(fs::read(&change.path).unwrap(), change.bytes);
                }
            } else {
                for change in &changes {
                    assert_eq!(
                        file_io::optional_hash(&change.path).unwrap(),
                        change.expected
                    );
                }
            }
            assert_eq!(fs::read(&untouched).unwrap(), b"; keep\r\n");
        }
    }
}

#[test]
fn interruption_during_recovery_preserves_evidence_and_requires_a_fresh_preview() {
    for action in [Action::Finish, Action::Rollback] {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let changes = group(&root);
        let path = stop(&changes, if action == Action::Finish { 0 } else { 3 });
        let preview = one(&root);
        let checked = Checked::open(&ProjectRoot::new(&root).unwrap(), &path).unwrap();
        assert!(
            checked
                .apply_with(action, |step| if step == 1 {
                    Err(ProjectError::Conflict(path.clone()))
                } else {
                    Ok(())
                })
                .is_err()
        );
        assert!(path.join(MANIFEST).is_file());
        let fresh = one(&root);
        assert_ne!(preview.fingerprint(), fresh.fingerprint());
        assert!(preview.apply(action).is_err());
        fresh.apply(action).unwrap();
        assert!(!path.exists());
    }
}

#[test]
fn active_writer_and_simultaneous_recovery_are_exclusive() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let changes = group(&root);
    let writer = interrupt(&changes, 1);
    let path = writer.directory.path.clone();
    blocked(&root, &path);
    drop(writer);
    let preview = one(&root);
    let other = Checked::open(&ProjectRoot::new(&root).unwrap(), &path).unwrap();
    assert!(preview.apply(Action::Rollback).is_err());
    blocked(&root, &path);
    drop(other);
    preview.apply(Action::Rollback).unwrap();
}

#[test]
fn overlapping_journals_and_later_changes_block_the_whole_group() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let changes = group(&root);
    let path = stop(&changes, 1);
    let preview = one(&root);
    fs::write(&changes[2].path, b"other").unwrap();
    blocked(&root, &path);
    assert_eq!(one(&root).files()[2].state(), State::Conflict);
    assert!(preview.apply(Action::Rollback).is_err());
    assert_eq!(fs::read(&changes[0].path).unwrap(), changes[0].bytes);
    assert_eq!(fs::read(&changes[2].path).unwrap(), b"other");
    fs::remove_file(&changes[2].path).unwrap();
    fs::write(&changes[0].path, [1; 16]).unwrap();
    let second = stop(&changes, 0);
    for r in inspect(&root).unwrap() {
        assert!(r.blocked().unwrap().contains("Two journals"));
        assert!(r.apply(Action::Finish).is_err());
    }
    assert!(path.is_dir() && second.is_dir());
}

#[test]
fn invalid_recovery_copies_paths_manifest_fields_and_extra_files_never_write() {
    for case in 0..15 {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let changes = group(&root);
        let path = stop(&changes, 1);
        let preview = one(&root);
        let manifest = path.join(MANIFEST);
        let mut json: serde_json::Value =
            serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
        let first = json["entries"][0]["target"].clone();
        use serde_json::json;
        match case {
            0 => json["version"] = json!(2),
            1 => json["purpose"] = json!("other data"),
            2 => json["entries"][0]["after_file"] = json!("../another-file"),
            3 => json["entries"][0]["before_file"] = json!(null),
            4 => json["entries"][1]["target"] = first,
            5 => json["entries"][1]["target"] = json!(root.parent().unwrap().join("other.bin")),
            6 => json["entries"][1]["target"] = json!("data/tilesets/town_attributes.bin"),
            7 => {
                json["entries"][1]["target"] =
                    json!(root.join("data/tilesets/other_attributes.bin"))
            }
            8 => json["entries"][1]["target"] = json!(root.join(".git/config")),
            9 => json["entries"][1]["unknown"] = json!(false),
            10 => {
                json["entries"][2]
                    .as_object_mut()
                    .unwrap()
                    .remove("before_file");
            }
            11 => fs::write(path.join("before-0.bin"), [7; 16]).unwrap(),
            12 => fs::write(path.join("foreign.txt"), b"do not delete").unwrap(),
            13 => fs::remove_file(path.join("after-1.bin")).unwrap(),
            _ => {}
        }
        fs::write(&manifest, serde_json::to_vec(&json).unwrap()).unwrap();
        if case == 14 {
            fs::remove_file(&manifest).unwrap();
        }
        blocked(&root, &path);
        assert!(preview.apply(Action::Finish).is_err(), "{case}");
        assert_eq!(fs::read(&changes[0].path).unwrap(), changes[0].bytes);
        assert_eq!(fs::read(&changes[1].path).unwrap(), [0; 16]);
        assert!(!changes[2].path.exists());
    }
}

#[test]
fn classic_custom_paths_and_assembly_preserve_other_text() {
    for safe in [true, false] {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        fs::write(root.join("polished-map.cfg"),r#"{"version":1,"paths":{"blocks":"regions/{tileset}.bst","collisions":"asm/{tileset}.inc"}}"#).unwrap();
        let before = b"Label:\r\n\ttilecoll WALL, WALL, WALL, WALL ; 00\r\n";
        let after = if safe {
            b"Label:\r\n\ttilecoll WALL, FLOOR, WALL, WALL ; 00\r\n".as_slice()
        } else {
            b"Other:\r\n\ttilecoll WALL, FLOOR, WALL, WALL ; 00\r\n".as_slice()
        };
        let changes = [
            change(&root, "regions/town.bst", Some(&[0; 16]), &[0; 16]),
            change(&root, "asm/town.inc", Some(before), after),
        ];
        let path = stop(&changes, 0);
        if safe {
            let preview = one(&root);
            assert_eq!(preview.files()[0].state(), State::Unchanged);
            preview.apply(Action::Finish).unwrap();
            assert_eq!(fs::read(&changes[1].path).unwrap(), after);
        } else {
            blocked(&root, &path);
        }
    }
}

#[test]
fn matching_hashes_do_not_authorize_changes_to_comments_or_another_table() {
    for after in [
        b"\ttilecoll WALL, WALL, WALL, WALL ; changed\n".as_slice(),
        b"\ttilecoll WALL, WALL, WALL, WALL ; keep\n\ttilecoll WALL, WALL, WALL, WALL\n",
    ] {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let before = b"\ttilecoll WALL, WALL, WALL, WALL ; keep\n";
        let changes = [
            change(
                &root,
                "data/tilesets/town_metatiles.bin",
                Some(&[0; 16]),
                &[1; 16],
            ),
            change(
                &root,
                "data/tilesets/town_collision.asm",
                Some(before),
                after,
            ),
        ];
        let path = stop(&changes, 1);
        blocked(&root, &path);
        assert_eq!(fs::read(&changes[1].path).unwrap(), before);
    }
}

#[test]
fn a_resized_table_can_keep_unrelated_binary_data_but_cannot_replace_it() {
    for tail in [3, 4] {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let mut after = [1; 12];
        after[8..].fill(tail);
        let changes = [
            change(
                &root,
                "data/tilesets/town_metatiles.bin",
                Some(&[0; 16]),
                &[0; 32],
            ),
            change(
                &root,
                "data/tilesets/town_collision.bin",
                Some(&[3; 8]),
                &after,
            ),
        ];
        let path = stop(&changes, 0);
        if tail == 3 {
            one(&root).apply(Action::Finish).unwrap();
            assert_eq!(fs::read(&changes[1].path).unwrap(), after);
        } else {
            blocked(&root, &path);
        }
    }
}

fn png(value: u8) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, 8, 8);
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&[value; 64])
        .unwrap();
    bytes
}

#[test]
fn split_png_and_palette_saves_validate_all_components() {
    for count in 0..=4 {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let changes = [
            change(&root, "gfx/tilesets/common.png", Some(&png(255)), &png(0)),
            change(
                &root,
                "gfx/tilesets/town.common,extra.png",
                Some(&png(0)),
                &png(85),
            ),
            change(&root, "gfx/tilesets/extra.png", None, &png(170)),
            change(
                &root,
                "gfx/tilesets/town_palette_map.asm",
                Some(b"\ttilepal 0, GRAY\n"),
                b"\ttilepal 0, GREEN\n",
            ),
        ];
        stop(&changes, count);
        let r = one(&root);
        assert!(r.blocked().is_none(), "{r:?}");
        r.apply(Action::Finish).unwrap();
        for change in &changes {
            assert_eq!(fs::read(&change.path).unwrap(), change.bytes);
        }
    }
}

#[test]
fn additional_export_folders_are_discoverable_but_do_not_authorize_unrelated_files() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let changes = [
        change(&root, "custom/output.bin", None, &[1; 16]),
        change(&root, "custom/other.bin", None, &[2; 16]),
    ];
    let path = stop(&changes, 0);
    let reports = inspect(&root).unwrap();
    assert_eq!(reports.len(), 1);
    assert!(reports[0].blocked().is_some());
    assert!(reports[0].apply(Action::Finish).is_err());
    assert!(path.is_dir());
    for change in &changes {
        assert!(!change.path.exists());
    }
}

// Keep all the outputs from the first save. The next command must start from that state.
fn consecutive_saves(root: &Path, alias: &Path) {
    let changes = group(root);
    let writer = interrupt(&changes, 1);
    let path = writer.directory.path.clone();
    blocked(root, &path);
    blocked(alias, &path);
    drop(writer);
    let r = one(alias);
    assert!(r.blocked().is_none(), "{r:?}");
    r.apply(Action::Finish).unwrap();
    assert!(!path.exists());
    let next = changes
        .iter()
        .map(|saved| Change {
            path: saved.path.clone(),
            expected: file_io::optional_hash(&saved.path).unwrap(),
            bytes: saved.bytes.iter().map(|byte| byte ^ 1).collect(),
        })
        .collect::<Vec<_>>();
    stop(&next, 2);
    let pending = one(alias);
    assert!(pending.blocked().is_none(), "{pending:?}");
    pending.apply(Action::Rollback).unwrap();
    for saved in &changes {
        assert_eq!(fs::read(&saved.path).unwrap(), saved.bytes);
    }
    transaction::persist_pair(&next).unwrap();
    assert!(inspect_assets(alias).unwrap().is_empty());
    for saved in &next {
        assert_eq!(fs::read(&saved.path).unwrap(), saved.bytes);
    }
}

#[test]
fn rollback_a_second_save_restores_the_first_recovered_group() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    consecutive_saves(&root, &root);
}

#[cfg(windows)]
#[test]
#[ignore = "Set POLISHED_MAP_WSL_TEMP to a temporary directory on a WSL share."]
fn resume_with_the_other_wsl_share_name() {
    let base = PathBuf::from(std::env::var_os("POLISHED_MAP_WSL_TEMP").unwrap());
    for other in ["wsl.localhost", "wsl$"] {
        let original = if other == "wsl$" {
            "wsl.localhost"
        } else {
            "wsl$"
        };
        let base = PathBuf::from(base.to_str().unwrap().replace("wsl.localhost", original));
        let temp = tempfile::tempdir_in(base).unwrap();
        let root = temp.path().canonicalize().unwrap();
        let alias = PathBuf::from(temp.path().to_str().unwrap().replace(original, other));
        consecutive_saves(&root, &alias);
    }
}
