//! Project discovery must not grant write access to an unrelated project.
#![cfg(any(unix, windows))]

#[path = "common/journal.rs"]
mod journal;

use polished_map_core::{BlockCommand, attributed::AttributeCommand};
use polished_map_project::{BlocksetDocument, ProjectError, attributed, prepare_blockset_save_as};
use std::{
    fs,
    path::{Path, PathBuf},
};

const BLOCKS: &str = "demo_metatiles.bin";
const ATTRS: &str = "demo_attributes.bin";

struct Fixture {
    _temp: tempfile::TempDir,
    root: PathBuf,
    sibling: PathBuf,
    assets: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("project");
        // A simple prefix test accepts this adjacent directory.
        let sibling = temp.path().join("project-shared");
        let assets = root.join("data/tilesets");
        fs::create_dir_all(root.join("data")).unwrap();
        fs::create_dir(&sibling).unwrap();
        Self {
            _temp: temp,
            root,
            sibling,
            assets,
        }
    }
}

fn blocks(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join(BLOCKS), [7; 32]).unwrap();
    fs::write(dir.join(ATTRS), [0; 32]).unwrap();
}

fn unchanged(dir: &Path) {
    assert_eq!(fs::read(dir.join(BLOCKS)).unwrap(), [7; 32]);
    assert_eq!(fs::read(dir.join(ATTRS)).unwrap(), [0; 32]);
    assert_eq!(fs::read_dir(dir).unwrap().count(), 2);
}

#[cfg(unix)]
fn link_dir(target: &Path, link: &Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}

#[cfg(windows)]
fn link_dir(target: &Path, link: &Path) {
    // Directory junctions work without the Create Symbolic Links privilege.
    let result = std::process::Command::new("cmd.exe")
        .args(["/D", "/C", "mklink", "/J"])
        .arg(link.components().collect::<PathBuf>())
        .arg(target.components().collect::<PathBuf>())
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
}

fn link_file(target: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    if let Err(error) = std::os::windows::fs::symlink_file(target, link) {
        if error.raw_os_error() == Some(1314) {
            eprintln!("File symbolic links require Developer Mode or the symlink privilege");
            return false;
        }
        panic!("{error}");
    }
    true
}

fn outside<T>(result: Result<T, ProjectError>) {
    assert!(matches!(result, Err(ProjectError::Format { message, .. })
        if message.contains("outside the project")));
}

#[test]
fn directory_link_cannot_supply_either_blockset_or_hide_behind_fallback() {
    let f = Fixture::new();
    blocks(&f.sibling);
    blocks(&f.root.join("tilesets"));
    link_dir(&f.sibling, &f.assets);
    outside(BlocksetDocument::open_in_project(&f.root, "demo"));
    outside(attributed::BlocksetDocument::open_in_project(
        &f.root, "demo",
    ));
    unchanged(&f.sibling);
    unchanged(&f.root.join("tilesets"));
}

#[test]
fn external_companion_links_stop_discovery_before_a_paired_save() {
    let f = Fixture::new();
    blocks(&f.sibling);
    fs::create_dir(&f.assets).unwrap();
    fs::write(f.assets.join(BLOCKS), [7; 32]).unwrap();
    if !link_file(&f.sibling.join(ATTRS), &f.assets.join(ATTRS)) {
        return;
    }
    outside(attributed::BlocksetDocument::open_in_project(
        &f.root, "demo",
    ));
    unchanged(&f.sibling);
    let collision = "demo_collision.bin";
    fs::write(f.sibling.join(collision), [0; 8]).unwrap();
    assert!(link_file(
        &f.sibling.join(collision),
        &f.assets.join(collision)
    ));
    outside(BlocksetDocument::open_in_project(&f.root, "demo"));
    assert_eq!(fs::read(f.sibling.join(collision)).unwrap(), [0; 8]);
    assert_eq!(fs::read(f.assets.join(BLOCKS)).unwrap(), [7; 32]);
}

#[test]
fn changing_the_parent_after_open_cannot_redirect_either_save() {
    let f = Fixture::new();
    blocks(&f.assets);
    blocks(&f.sibling);
    let mut classic = BlocksetDocument::open_in_project(&f.root, "demo").unwrap();
    let mut paired = attributed::BlocksetDocument::open_in_project(&f.root, "demo").unwrap();
    classic
        .blockset_mut()
        .apply(&BlockCommand::Resize { count: 1 })
        .unwrap();
    paired
        .blockset_mut()
        .apply(&AttributeCommand::Resize { count: 1 })
        .unwrap();
    let original = f.root.join("original");
    fs::rename(&f.assets, &original).unwrap();
    link_dir(&f.sibling, &f.assets);
    assert!(classic.save().is_err());
    assert!(paired.save().is_err());
    assert!(classic.blockset().is_modified());
    assert!(paired.blockset().is_modified());
    unchanged(&original);
    unchanged(&f.sibling);
}

#[test]
fn missing_second_output_under_a_replaced_parent_stops_the_entire_save() {
    let f = Fixture::new();
    blocks(&f.assets);
    let mut doc = attributed::BlocksetDocument::open_in_project(&f.root, "demo").unwrap();
    doc.blockset_mut()
        .apply(&AttributeCommand::Resize { count: 1 })
        .unwrap();
    let second = f.root.join("outputs");
    fs::create_dir(&second).unwrap();
    let a = attributed::prepare_binary_save_as(&f.assets.join(BLOCKS)).unwrap();
    let b = attributed::prepare_binary_save_as(&second.join(ATTRS)).unwrap();
    assert!(!b.exists());
    fs::remove_dir(&second).unwrap();
    link_dir(&f.sibling, &second);
    assert!(doc.save_as(&a, &b, None).is_err());
    assert!(doc.blockset().is_modified());
    unchanged(&f.assets);
    assert_eq!(fs::read_dir(&f.sibling).unwrap().count(), 0);
}

#[test]
fn internal_links_and_explicit_shared_assets_still_support_resize_and_save() {
    let f = Fixture::new();
    let shared = f.root.join("shared");
    blocks(&shared);
    link_dir(&shared, &f.assets);
    let selected_root = f.root.with_file_name("project-alias");
    link_dir(&f.root, &selected_root);
    let mut doc = attributed::BlocksetDocument::open_in_project(&selected_root, "demo").unwrap();
    doc.blockset_mut()
        .apply(&AttributeCommand::Resize { count: 1 })
        .unwrap();
    doc.save().unwrap();
    assert_eq!(fs::read(shared.join(BLOCKS)).unwrap(), [7; 16]);
    assert_eq!(fs::read(shared.join(ATTRS)).unwrap(), [0; 16]);

    blocks(&f.sibling);
    let mut selected = BlocksetDocument::open(&f.sibling.join(BLOCKS)).unwrap();
    selected
        .blockset_mut()
        .apply(&BlockCommand::Resize { count: 1 })
        .unwrap();
    selected.save().unwrap();
    let selected_folder = f.root.join("exports");
    link_dir(&f.sibling, &selected_folder);
    let target = prepare_blockset_save_as(&selected_folder.join("copy.bin")).unwrap();
    selected.save_as(&target).unwrap();
    assert_eq!(fs::read(f.sibling.join(BLOCKS)).unwrap(), [7; 16]);
    assert_eq!(fs::read(f.sibling.join("copy.bin")).unwrap(), [7; 16]);
}

#[test]
fn replacing_a_leaf_with_an_identical_file_link_stops_both_writes() {
    let f = Fixture::new();
    blocks(&f.assets);
    blocks(&f.sibling);
    let mut doc = attributed::BlocksetDocument::open_in_project(&f.root, "demo").unwrap();
    doc.blockset_mut()
        .apply(&AttributeCommand::Resize { count: 1 })
        .unwrap();
    fs::remove_file(f.assets.join(ATTRS)).unwrap();
    if !link_file(&f.sibling.join(ATTRS), &f.assets.join(ATTRS)) {
        return;
    }
    assert!(doc.verify_unchanged().is_err());
    assert!(doc.save().is_err());
    assert!(doc.blockset().is_modified());
    assert!(f.assets.join(ATTRS).is_symlink());
    unchanged(&f.sibling);
    unchanged(&f.assets);
}

#[test]
fn internal_file_links_remain_links_when_their_contents_change() {
    let f = Fixture::new();
    let shared = f.root.join("shared");
    blocks(&shared);
    fs::create_dir(&f.assets).unwrap();
    if !link_file(&shared.join(BLOCKS), &f.assets.join(BLOCKS)) {
        return;
    }
    let alias = f.assets.join(BLOCKS);
    // Save As must reject the link without replacement or automatic approval of its target.
    assert!(matches!(
        prepare_blockset_save_as(&alias),
        Err(ProjectError::Format { .. })
    ));
    let mut doc = BlocksetDocument::open_in_project(&f.root, "demo").unwrap();
    doc.blockset_mut()
        .apply(&BlockCommand::Resize { count: 1 })
        .unwrap();
    doc.save().unwrap();
    assert!(f.assets.join(BLOCKS).is_symlink());
    assert_eq!(fs::read(shared.join(BLOCKS)).unwrap(), [7; 16]);
}

#[test]
fn graphics_and_roofs_cannot_generate_new_png_files_outside_the_project() {
    use polished_map_project::{ClassicTilesetDocument, RoofDocument};
    let f = Fixture::new();
    fs::create_dir(f.root.join("gfx")).unwrap();
    fs::create_dir(f.sibling.join("roofs")).unwrap();
    fs::write(f.sibling.join("demo.2bpp"), [0; 16]).unwrap();
    fs::write(f.sibling.join("roofs/demo.2bpp"), [0; 144]).unwrap();
    link_dir(&f.sibling, &f.root.join("gfx").join("tilesets"));
    outside(ClassicTilesetDocument::open_in_project(
        &f.root,
        "demo",
        &Default::default(),
    ));
    outside(attributed::TilesetDocument::open_in_project(
        &f.root,
        "demo",
        Default::default(),
    ));
    outside(RoofDocument::open_in_project(&f.root, "demo", [0; 9]));
    outside(attributed::RoofDocument::open_in_project(
        &f.root,
        "demo",
        Default::default(),
    ));
    assert!(!f.sibling.join("demo.png").exists());
    assert!(!f.sibling.join("roofs/demo.png").exists());
}

#[test]
fn a_valid_input_does_not_authorize_a_new_output_in_an_external_directory() {
    use polished_map_project::ClassicTilesetDocument;
    let f = Fixture::new();
    let inside = f.root.join("source.2bpp");
    fs::write(&inside, [0; 16]).unwrap();
    if !link_file(&inside, &f.sibling.join("demo.2bpp")) {
        return;
    }
    fs::create_dir(f.root.join("gfx")).unwrap();
    link_dir(&f.sibling, &f.root.join("gfx").join("tilesets"));
    outside(ClassicTilesetDocument::open_in_project(
        &f.root,
        "demo",
        &Default::default(),
    ));
    assert!(!f.sibling.join("demo.png").exists());
}

#[test]
fn a_directory_change_before_roof_save_cannot_create_a_new_png() {
    use polished_map_core::{Point, TileCommand};
    use polished_map_project::RoofDocument;
    let f = Fixture::new();
    let roofs = f.root.join("gfx/tilesets/roofs");
    fs::create_dir_all(&roofs).unwrap();
    for path in [&roofs, &f.sibling] {
        fs::write(path.join("demo.2bpp"), [0; 144]).unwrap();
    }
    let mut doc = RoofDocument::open_in_project(&f.root, "demo", [0; 9]).unwrap();
    assert!(!doc.output().exists());
    doc.roof_mut()
        .apply_batch(&[TileCommand::Paint {
            tile: 0,
            points: vec![Point { x: 0, y: 0 }],
            hue: 1,
        }])
        .unwrap();
    fs::rename(&roofs, f.root.join("original")).unwrap();
    link_dir(&f.sibling, &roofs);
    assert!(doc.preview_save().is_err());
    assert!(doc.save().is_err());
    assert!(doc.roof().tileset().is_modified());
    assert!(!f.sibling.join("demo.png").exists());
    assert_eq!(fs::read(f.sibling.join("demo.2bpp")).unwrap(), [0; 144]);
}

#[test]
fn format_inspection_keeps_the_physical_project_and_reports_the_selected_path() {
    use polished_map_project::{MapInspection, ProjectFormat};
    let f = Fixture::new();
    blocks(&f.assets);
    let alias = f.root.with_file_name("chosen");
    link_dir(&f.root, &alias);
    let scan = MapInspection::read(&alias.join("Town.blk"), Some(&alias)).unwrap();
    fs::rename(&alias, f.root.with_file_name("previous")).unwrap();
    link_dir(&f.sibling, &alias);

    let context = scan.detect(Some("demo")).unwrap();
    assert_eq!(context.format(), ProjectFormat::PlusPlus);
    assert_eq!(
        context.evidence()[0].path,
        alias.join("data/tilesets").join(ATTRS)
    );
}

#[test]
fn a_selected_project_alias_is_not_looked_up_again_for_later_imports() {
    use polished_map_project::{
        ClassicGraphicsOptions, EventDocument, MapDocument, MapPalettePlan, PaletteDocument,
    };
    let f = Fixture::new();
    let alias = f.root.with_file_name("chosen");
    let path = f.root.join("Town.1x1.blk");
    fs::write(&path, [0]).unwrap();
    for root in [&f.root, &f.sibling] {
        fs::create_dir(root.join("maps")).unwrap();
        fs::write(root.join("maps/Town.asm"), "\twarp_event 1, 2, TOWN, 1\n").unwrap();
    }
    let table = Path::new("gfx/tilesets/bg_tiles.pal");
    for root in [&f.root, &f.sibling] {
        fs::create_dir_all(root.join("gfx/tilesets")).unwrap();
    }
    fs::write(f.root.join(table), "\tRGB 31, 31, 31\n".repeat(32)).unwrap();
    fs::write(f.sibling.join(table), "\tRGB 32, 0, 0\n").unwrap();
    link_dir(&f.root, &alias);
    let map = MapDocument::open_in_project(&path, &Default::default(), Some(&alias)).unwrap();
    let options = ClassicGraphicsOptions {
        special_palettes: false,
        ..Default::default()
    };
    let mut plan = MapPalettePlan::for_map(&map, "demo", &options).unwrap();
    assert_eq!(plan.next_import_path().unwrap(), alias.join(table));
    fs::rename(&alias, f.root.with_file_name("previous")).unwrap();
    link_dir(&f.sibling, &alias);
    let mut palettes = PaletteDocument::default();
    plan.advance(&mut palettes, true).unwrap();
    palettes.verify_source().unwrap();
    let events = EventDocument::open_for_map(&map).unwrap().unwrap();
    assert_eq!(
        events.source().path(),
        f.root.join("maps/Town.asm").canonicalize().unwrap()
    );
}

#[test]
fn event_discovery_and_reload_reject_an_external_script_directory() {
    use polished_map_project::{EventDocument, MapDocument, event_script_path};
    let f = Fixture::new();
    let scripts = f.root.join("maps");
    fs::create_dir(&scripts).unwrap();
    let path = f.root.join("Town.1x1.blk");
    fs::write(&path, [0]).unwrap();
    let text = "\twarp_event 1, 2, TOWN, 1\n";
    for directory in [&scripts, &f.sibling] {
        fs::write(directory.join("Town.asm"), text).unwrap();
    }
    let map = MapDocument::open_in_project(&path, &Default::default(), Some(&f.root)).unwrap();
    let events = EventDocument::open_for_map(&map).unwrap().unwrap();
    fs::rename(&scripts, f.root.join("original")).unwrap();
    link_dir(&f.sibling, &scripts);
    outside(event_script_path(&f.root, "Town"));
    outside(EventDocument::open_for_map(&map));
    assert!(events.reload().is_err());
    assert!(EventDocument::open(&f.sibling.join("Town.asm")).is_ok());
    assert_eq!(
        fs::read(f.sibling.join("Town.asm")).unwrap(),
        text.as_bytes()
    );
}

#[test]
fn linked_assets_cannot_supply_format_evidence_or_automatic_palette_data() {
    use polished_map_project::{ClassicTilesetDocument, detect_tileset_format};

    let f = Fixture::new();
    fs::create_dir(&f.assets).unwrap();
    fs::create_dir(f.root.join("color")).unwrap();
    fs::write(f.assets.join(BLOCKS), [0; 16]).unwrap();
    let gfx = f.root.join("gfx/tilesets");
    fs::create_dir_all(&gfx).unwrap();
    fs::write(gfx.join("demo.2bpp"), [0; 16]).unwrap();
    let palette = f.sibling.join("demo.asm");
    fs::write(&palette, "\ttilepal 0, GRAY\n").unwrap();
    link_dir(&f.sibling, &f.root.join("color").join("tilesets"));
    assert!(detect_tileset_format(&f.root, "demo").is_err());
    outside(ClassicTilesetDocument::open_in_project(
        &f.root,
        "demo",
        &Default::default(),
    ));
    assert_eq!(fs::read_to_string(palette).unwrap(), "\ttilepal 0, GRAY\n");
}

#[test]
fn a_replaced_parent_cannot_redirect_recovery_to_another_project() {
    use polished_map_project::recovery::{self, Action};
    let fixture = Fixture::new();
    let journal = journal::interrupted(&fixture.root);
    let reports = recovery::inspect_assets(&fixture.root).unwrap();
    let [report] = reports.as_slice() else {
        panic!("missing recovery report")
    };
    assert!(report.blocked().is_none());
    let external = fixture.sibling.join("tilesets");
    fs::rename(&fixture.assets, &external).unwrap();
    link_dir(&external, &fixture.assets);
    assert!(recovery::inspect(&fixture.root).unwrap().is_empty());
    for action in [Action::Finish, Action::Rollback] {
        assert!(report.apply(action).is_err());
    }
    assert_eq!(
        fs::read(external.join("town_metatiles.bin")).unwrap(),
        [1; 16]
    );
    assert_eq!(
        fs::read(external.join("town_attributes.bin")).unwrap(),
        [0; 16]
    );
    assert!(
        external
            .join(journal.file_name().unwrap())
            .join("manifest.json")
            .is_file()
    );
}

#[test]
fn a_directory_change_after_format_detection_cannot_redirect_a_prepared_open() {
    let fixture = Fixture::new();
    let maps = fixture.root.join("maps");
    fs::create_dir(&maps).unwrap();
    let path = maps.join("Example.2x1.ablk");
    fs::write(&path, [0, 1]).unwrap();
    fs::write(fixture.sibling.join("Example.2x1.ablk"), [2, 3]).unwrap();
    let input =
        polished_map_project::MapInput::prepare(&path, Some(&fixture.root), None, None).unwrap();
    fs::rename(&maps, fixture.root.join("old-maps")).unwrap();
    link_dir(&fixture.sibling, &maps);
    let error = input.open(&Default::default()).unwrap_err();
    assert!(matches!(error, ProjectError::Conflict(_)), "{error}");
}
