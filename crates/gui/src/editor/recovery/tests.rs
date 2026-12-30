use super::*;
use egui_kittest::{Harness, kittest::Queryable};
use std::fs;

#[path = "../../../../project/tests/common/journal.rs"]
mod journal;

fn wait(h: &mut Harness<'_, Editor>) {
    map_loading::wait_for_project_worker(h, "recovery", |e| {
        !e.open_form
            .as_ref()
            .and_then(|f| f.recovery.as_ref())
            .is_some_and(|r| r.worker.is_some())
    });
}

fn fixture() -> (tempfile::TempDir, PathBuf, Harness<'static, Editor>) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let journal = journal::interrupted(root);
    fs::create_dir_all(root.join("gfx/tilesets")).unwrap();
    fs::write(root.join("gfx/tilesets/town.2bpp"), [0; 64]).unwrap();
    let mut h = Harness::builder()
        .with_size(Vec2::new(800., 500.))
        .build_eframe(|cc| Editor::new(cc));
    h.state_mut().prepare_new_in(root.into());
    wait(&mut h);
    (temp, journal, h)
}

#[test]
fn map_options_require_an_explicit_recovery_choice_and_preserve_files_on_cancel() {
    for choice in ["Finish Save", "Roll Back", "Skip", "Cancel"] {
        let (temp, journal, mut h) = fixture();
        let blocks = temp.path().join("data/tilesets/town_metatiles.bin");
        let attrs = temp.path().join("data/tilesets/town_attributes.bin");
        assert_eq!(h.state().dialog_kind(), Some("interrupted-save"));
        h.key_press(egui::Key::Enter);
        h.run();
        assert_eq!(h.state().dialog_kind(), Some("interrupted-save"));
        assert_eq!(fs::read(&blocks).unwrap(), [1; 16]);
        assert_eq!(fs::read(&attrs).unwrap(), [0; 16]);
        let mut bounds = Vec::new();
        for label in ["Roll Back", "Finish Save", "Cancel", "Skip"] {
            let rect = h.get_by_label(label).rect();
            assert!(h.ctx.content_rect().contains_rect(rect), "{label} {rect:?}");
            assert!(bounds.iter().all(|other| !rect.intersects(*other)));
            bounds.push(rect);
        }
        match choice {
            "Cancel" => h.key_press(egui::Key::Escape),
            "Roll Back" => {
                h.get_by_label(choice).focus();
                h.run();
                h.key_press(egui::Key::Enter);
            }
            _ => h.get_by_label(choice).click(),
        }
        h.run();
        wait(&mut h);
        assert_eq!(h.state().error, None);
        assert_eq!(
            h.state().dialog_kind(),
            (choice != "Cancel").then_some("map-options")
        );
        assert_eq!(journal.exists(), matches!(choice, "Skip" | "Cancel"));
        assert_eq!(
            fs::read(&blocks).unwrap(),
            [u8::from(choice != "Roll Back"); 16]
        );
        assert_eq!(
            fs::read(&attrs).unwrap(),
            [u8::from(choice == "Finish Save"); 16]
        );
    }
}

#[test]
fn stale_recovery_and_changed_files_do_not_offer_or_apply_overwrites() {
    let (temp, journal, mut h) = fixture();
    let attrs = temp.path().join("data/tilesets/town_attributes.bin");
    fs::write(&attrs, [9; 16]).unwrap();
    h.get_by_label("Finish Save").click();
    h.run();
    wait(&mut h);
    assert_eq!(fs::read(&attrs).unwrap(), [9; 16]);
    assert!(journal.is_dir());
    assert!(h.state().error.is_some());
    h.get_by_label("OK").click();
    h.run();
    h.state_mut().prepare_new_in(temp.path().into());
    wait(&mut h);
    assert!(h.query_by_label("Finish Save").is_none());
    assert!(h.query_by_label("Roll Back").is_none());
    h.get_by_label("Cancel").click();
    h.run();
    assert!(h.state().open_form.is_none());
    assert!(journal.is_dir());
}
