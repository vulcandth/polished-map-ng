use polished_map_core::{Blockset, Point, TileCommand};
use polished_map_project::{
    ClassicGraphicsOptions, ClassicTilesetDocument, ProjectError, RoofDocument,
};
use std::{fs, path::Path};

#[test]
fn lz_roof_length_is_measured_in_complete_decoded_tiles() {
    use polished_map_project::{PngPlatform, attributed};
    let temp = tempfile::tempdir().unwrap();
    fixture(temp.path());
    let path = temp.path().join("gfx/tilesets/roofs/compressed.2bpp.lz");
    for bytes in [0_u8, 127, 143, 144, 159] {
        fs::write(&path, [0xe4, bytes, 0xff, 0xff]).unwrap();
        let classic = RoofDocument::open_in_project(temp.path(), "compressed", [0; 9]);
        let attributed = attributed::RoofDocument::open_in_project(
            temp.path(),
            "compressed",
            PngPlatform::default(),
        );
        assert_eq!(classic.is_ok(), bytes == 143);
        assert_eq!(attributed.is_ok(), bytes == 143);
        if let Ok(compressed) = classic {
            let raw = RoofDocument::open_in_project(temp.path(), "test", [0; 9]).unwrap();
            assert_eq!(
                compressed.roof().tileset().tiles(),
                raw.roof().tileset().tiles()
            );
        }
    }
}

#[test]
fn discovery_and_roof_switch_preserve_base_and_palette_state_and_failed_reads() {
    use polished_map_project::list_roofs;
    let dir = tempfile::tempdir().unwrap();
    assert!(list_roofs(dir.path()).unwrap().is_empty());
    fixture(dir.path());
    let roofs = dir.path().join("gfx/tilesets/roofs");
    fs::write(roofs.join("other.2bpp"), [0; 9 * 16]).unwrap();
    fs::write(roofs.join("other.chr"), [0; 9 * 16]).unwrap();
    fs::write(roofs.join("bad.png"), b"bad").unwrap();
    fs::write(roofs.join("notes.txt"), b"ignored").unwrap();
    fs::create_dir(roofs.join("directory.png")).unwrap();
    assert_eq!(list_roofs(dir.path()).unwrap(), ["bad", "other", "test"]);
    let mut doc = ClassicTilesetDocument::open_in_project(dir.path(), "demo", &options()).unwrap();
    doc.apply_batch(&[paint(0, 2)]).unwrap();
    let base = doc.tileset().tiles().to_vec();
    let bank = doc.palettes().bank().clone();
    let old_roof = doc.roof().unwrap().content_hash();
    assert!(doc.change_roof(Some("bad")).is_err());
    assert_eq!(doc.roof().unwrap().content_hash(), old_roof);
    doc.change_roof(Some("other")).unwrap();
    assert_eq!(doc.roof().unwrap().name(), "other");
    assert_eq!(
        doc.roof().unwrap().roof().tileset().tiles()[0].hues(),
        &[0; 64]
    );
    assert!(!doc.roof().unwrap().roof().tileset().is_modified());
    doc.roof_mut()
        .unwrap()
        .roof_mut()
        .apply_batch(&[paint(0, 1)])
        .unwrap();
    doc.change_roof(Some("test")).unwrap();
    assert!(doc.roof().unwrap().roof().tileset().is_modified());
    doc.change_roof(None).unwrap();
    assert!(doc.roof().is_none());
    assert_eq!(doc.tileset().tiles(), base);
    assert!(doc.tileset().is_modified());
    assert_eq!(doc.palettes().bank(), &bank);
}

fn fixture(root: &Path) {
    fs::create_dir_all(root.join("gfx/tilesets/roofs")).unwrap();
    fs::write(root.join("gfx/tilesets/demo.2bpp"), [0; 32 * 16]).unwrap();
    fs::write(
        root.join("gfx/tilesets/demo_palette_map.asm"),
        "\ttilepal 0, GRAY\n".repeat(32),
    )
    .unwrap();
    fs::write(root.join("gfx/tilesets/roofs/test.2bpp"), [255; 9 * 16]).unwrap();
}
fn options() -> ClassicGraphicsOptions {
    ClassicGraphicsOptions {
        roof: Some("test".into()),
        ..Default::default()
    }
}

#[test]
fn graphics_priority_flags_follow_roof_attributes_without_altering_plain_exports() {
    let dir = tempfile::tempdir().unwrap();
    fixture(dir.path());
    let mut doc = ClassicTilesetDocument::open_in_project(dir.path(), "demo", &options()).unwrap();
    let blocks = Blockset::from_bytes(&[0x0a; 16]).unwrap();
    let plain = doc.graphics(&blocks).unwrap();
    doc.roof_mut()
        .unwrap()
        .roof_mut()
        .synchronize_attributes(std::array::from_fn(|i| if i == 0 { 0x80 } else { 0 }))
        .unwrap();
    let priority = doc.graphics(&blocks).unwrap();
    assert_eq!(priority.block_priorities(0), Some([true; 16]));
    assert_eq!(priority.render_block(0), plain.render_block(0));
    doc.set_allow_priority(false);
    assert_eq!(
        doc.graphics(&blocks).unwrap().block_priorities(0),
        Some([true; 16])
    );
    doc.change_roof(None).unwrap();
    assert_eq!(
        doc.graphics(&blocks).unwrap().block_priorities(0),
        Some([false; 16])
    );
}
fn paint(tile: u8, hue: u8) -> TileCommand {
    TileCommand::Paint {
        tile,
        points: vec![Point { x: 0, y: 0 }],
        hue,
    }
}

#[test]
fn roof_save_preserves_base_files_and_dirty_state_and_reopens_in_file_order() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fixture(root);
    let mut doc = ClassicTilesetDocument::open_in_project(root, "demo", &options()).unwrap();
    let palette_before = fs::read(root.join("gfx/tilesets/demo_palette_map.asm")).unwrap();
    doc.apply_batch(&[paint(0, 2)]).unwrap();
    let roof = doc.roof_mut().unwrap();
    assert!(!roof.roof().tileset().is_modified());
    roof.roof_mut().apply_batch(&[paint(6, 0)]).unwrap();
    let before_hash = roof.content_hash();
    let preview = roof.preview_save().unwrap().unwrap();
    assert!(preview.previous_hash.is_none());
    assert!(!root.join("gfx/tilesets/roofs/test.png").exists());
    roof.save().unwrap();
    assert_ne!(roof.content_hash(), before_hash);
    let reopened = RoofDocument::open_in_project(root, "test", [0; 9]).unwrap();
    assert_eq!(reopened.content_hash(), roof.content_hash());
    assert_eq!(reopened.roof().tileset().tiles()[6].hues()[0], 0);
    assert_eq!(reopened.roof().tileset().tiles()[0].hues()[0], 3);
    let image = image::open(root.join("gfx/tilesets/roofs/test.png"))
        .unwrap()
        .to_rgb8();
    assert_eq!(image.dimensions(), (24, 24));
    assert_eq!(image.get_pixel(0, 16).0, [255; 3]); // GUI top-left, file bottom-left
    assert_eq!(
        &fs::read(root.join("gfx/tilesets/roofs/test.png")).unwrap()[24..26],
        &[2, 0]
    );
    assert!(doc.tileset().is_modified());
    assert!(!doc.roof().unwrap().roof().tileset().is_modified());
    assert!(!root.join("gfx/tilesets/demo.png").exists());
    assert_eq!(
        fs::read(root.join("gfx/tilesets/demo_palette_map.asm")).unwrap(),
        palette_before
    );
    assert_eq!(
        fs::read(root.join("gfx/tilesets/roofs/test.2bpp")).unwrap(),
        [255; 9 * 16]
    );
    // A save of the base graphics must keep new roof edits unchanged.
    doc.roof_mut()
        .unwrap()
        .roof_mut()
        .apply_batch(&[paint(0, 1)])
        .unwrap();
    doc.save(&Blockset::from_bytes(&[0; 16]).unwrap()).unwrap();
    assert!(doc.roof().unwrap().roof().tileset().is_modified());
    assert_eq!(
        RoofDocument::open_in_project(root, "test", [0; 9])
            .unwrap()
            .roof()
            .tileset()
            .tiles()[0]
            .hues()[0],
        3
    );
    assert_eq!(
        doc.graphics(&Blockset::from_bytes(&[0x10; 16]).unwrap())
            .unwrap()
            .render_block(0)
            .unwrap()
            .pixels[..3],
        polished_map_core::day_palettes()[0][0]
    );
}

#[test]
fn roof_sources_and_outputs_are_conflict_checked_independently() {
    for changed in ["test.2bpp", "test.png"] {
        let dir = tempfile::tempdir().unwrap();
        fixture(dir.path());
        let mut doc = RoofDocument::open_in_project(dir.path(), "test", [0; 9]).unwrap();
        doc.roof_mut().apply_batch(&[paint(6, 0)]).unwrap();
        let path = dir.path().join("gfx/tilesets/roofs").join(changed);
        fs::write(&path, b"external").unwrap();
        assert!(matches!(doc.preview_save(), Err(ProjectError::Conflict(_))));
        assert!(matches!(doc.save(), Err(ProjectError::Conflict(_))));
        assert!(doc.roof().tileset().is_modified());
        assert_eq!(fs::read(path).unwrap(), b"external");
    }
}
