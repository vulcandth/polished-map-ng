#[path = "../../project/tests/common/journal.rs"]
mod journal;
use serde_json::Value;
use std::{fs, process::Command};

#[test]
fn recovery_checks_the_requested_journal_and_requires_an_explicit_verified_action() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let path = journal::interrupted(root);
    let run = |args: &[&str]| -> Value {
        let output = Command::new(env!("CARGO_BIN_EXE_polished-map"))
            .arg("recover")
            .arg(root)
            .args(args)
            .output()
            .unwrap();
        let result: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(result["ok"], output.status.success());
        result
    };
    let result = run(&[]);
    let report = &result["result"]["journals"][0];
    let name = report["journal"].as_str().unwrap();
    let hash = report["fingerprint"].as_str().unwrap();
    assert_eq!(report["files"][0]["state"], "saved");
    assert_eq!(report["files"][1]["state"], "original");
    let choose = |extra: &[&str]| {
        let mut args = vec!["--journal", name, "--action", "finish"];
        args.extend_from_slice(extra);
        run(&args)
    };
    assert_eq!(run(&["--apply"])["error"]["code"], "decision_required");
    assert_eq!(
        choose(&["--apply"])["error"]["code"],
        "expected_hash_required"
    );
    assert_eq!(
        choose(&["--apply", "--expected-hash", "old"])["error"]["code"],
        "conflict"
    );
    assert_eq!(choose(&[])["result"]["applied"], false);
    let dst = root.join("data/tilesets/town_attributes.bin");
    assert_eq!(fs::read(&dst).unwrap(), [0; 16]);
    assert!(path.is_dir());
    let apply = ["--apply", "--expected-hash", hash];
    assert_eq!(choose(&apply)["result"]["applied"], true);
    assert_eq!(fs::read(dst).unwrap(), [1; 16]);
    assert!(!path.exists());
    assert_eq!(choose(&apply)["error"]["code"], "conflict");
}
