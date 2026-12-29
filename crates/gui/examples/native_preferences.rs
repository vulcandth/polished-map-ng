//! Test the storage of preferences across restarts.
//! The test opens temporary windows and uses a separate directory for settings.
//! On Linux, use a private display.
use std::{
    fs,
    process::{Command, ExitStatus},
    time::{Duration, Instant},
};

fn wait(child: &mut std::process::Child) -> ExitStatus {
    let deadline = Instant::now() + Duration::from_secs(45);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("native settings probe timed out");
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

fn main() -> eframe::Result {
    assert_eq!(
        std::env::var("POLISHED_MAP_NATIVE_PREFERENCES_PROBE").as_deref(),
        Ok("1")
    );
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if !args.is_empty() {
        assert_eq!(args.len(), 2);
        return polished_map_gui::run_native_preferences_probe(
            std::path::Path::new(&args[0]),
            args[1].to_str().unwrap(),
        );
    }
    let directory = tempfile::tempdir().unwrap();
    fs::write(
        directory.path().join("probe-marker"),
        b"temporary native settings fixture",
    )
    .unwrap();
    for phase in ["initial", "restore", "future", "preserve", "preserve"] {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .arg(directory.path())
            .arg(phase)
            .spawn()
            .unwrap();
        assert!(wait(&mut child).success(), "{phase}");
        println!("PASS {phase} native NG save/restart");
    }
    Ok(())
}
