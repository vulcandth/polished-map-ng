//! Read-only marks on the block sidebar and the two tile sheets.
use super::*;

fn open_duplicates(storage: Storage) -> (tempfile::TempDir, Harness<'static, Editor>) {
    let dir = fixture();
    let root = dir.path();
    let (file, name) = match storage {
        Storage::TilePaletteMap => ("Classic.2x1.classic.blk", "classic"),
        Storage::BlockOccurrences => ("Modern.2x1.modern.ablk", "modern"),
    };
    fs::write(
        root.join(format!("data/tilesets/{name}_metatiles.bin")),
        [[0; 16], [1; 16], [0; 16], [1; 16]].concat(),
    )
    .unwrap();
    fs::write(
        root.join("data/tilesets/modern_attributes.bin"),
        [[0; 16], [1; 16], [0; 16], [0; 16]].concat(),
    )
    .unwrap();
    fs::write(
        root.join("gfx/tilesets/classic_palette_map.asm"),
        "\ttilepal 0, GRAY, RED, GRAY, GRAY\n",
    )
    .unwrap();
    let mut h = editor();
    open(&mut h, &root.join(file), storage);
    (dir, h)
}

#[test]
fn duplicate_marks_ignore_capacity_and_follow_drafts_without_edits_on_cancel() {
    for storage in [Storage::TilePaletteMap, Storage::BlockOccurrences] {
        let (_dir, mut h) = open_duplicates(storage);
        let editor = h.state();
        let loaded = editor.loaded.as_ref().unwrap();
        let classic = storage == Storage::TilePaletteMap;
        assert!(!editor.duplicate_tiles && !editor.duplicate_blocks);
        assert_eq!(
            loaded.duplicate_blocks(),
            [None, None, Some(0), classic.then_some(1)]
        );
        let labels = if classic {
            ["$00", "$02"]
        } else {
            ["$0:00", "$0:02"]
        };
        let ctx = h.ctx.clone();
        h.state_mut().duplicate_tiles = true;
        h.state_mut().prepare_block(&ctx);
        h.run();
        let marks = usage::TileMarks::for_block(h.state(), h.state().loaded.as_ref().unwrap());
        assert_eq!(marks.duplicate(0), None);
        assert_eq!(marks.duplicate(1), (!classic).then_some(0));
        assert_eq!(marks.duplicate(2), Some(0));
        assert!((16..512).all(|id| marks.duplicate(id).is_none()));
        let check_tip = |h: &mut Harness<'_, Editor>, prefix: &str, expected: bool| {
            let pos = h
                .get_by_label(&format!("{prefix} {}", labels[1]))
                .rect()
                .center();
            h.hover_at(pos);
            h.run();
            h.step();
            h.step();
            assert_eq!(
                h.query_by_label(&format!("Duplicate of tile {}", labels[0]))
                    .is_some(),
                expected,
                "{prefix}"
            );
        };
        check_tip(&mut h, "Tile", true);
        h.get_by_label("Cancel").click();
        h.run();
        h.state_mut().prepare_tileset();
        h.run();
        check_tip(&mut h, "Tileset tile", true);
        h.get_by_label(&format!("Tileset tile {}", labels[1]))
            .click();
        h.run();
        h.get_by_label("Swatch 4").click();
        h.run();
        h.get_by_label("Pixel 0, 0").click();
        h.run();
        check_tip(&mut h, "Tileset tile", false);
        h.get_by_label("Cancel").click();
        h.run();
        assert!(!h.state().is_modified());
        h.state_mut().prepare_tileset();
        h.run();
        check_tip(&mut h, "Tileset tile", true);
    }
}

#[cfg(feature = "visual-tests")]
#[test]
fn cyan_and_orange_marks_share_cells_on_both_tile_sheets_and_in_the_sidebar() {
    for storage in [Storage::TilePaletteMap, Storage::BlockOccurrences] {
        let (_dir, mut h) = open_duplicates(storage);
        let editor = h.state_mut();
        editor.duplicate_blocks = true;
        editor.unused_blocks = true;
        editor.duplicate_tiles = true;
        editor.unused_tiles = true;
        editor.ids = false;
        h.remove_cursor();
        h.run();
        let check = |h: &mut Harness<'_, Editor>, cell: Rect| {
            let image = h.render().unwrap();
            let top = cell.top() as u32;
            let middle = cell.center().y as u32;
            let bottom = cell.bottom() as u32;
            let left = cell.left() as u32;
            let right = cell.center().x as u32;
            let has = |y1, y2, cyan| {
                (left..right).any(|x| {
                    (y1..y2).any(|y| {
                        let [r, g, b, _] = image.get_pixel(x, y).0;
                        if cyan {
                            r < 80 && g > 165 && b > 165
                        } else {
                            r > 200 && g > 110 && g < 200 && b < 80
                        }
                    })
                })
            };
            assert!(has(top, middle, false), "missing unused flag at {cell:?}");
            assert!(has(middle, bottom, true), "missing duplicate at {cell:?}");
        };
        let layout = h.state().workspace_layout(h.ctx.content_rect());
        let p = Editor::workspace_rect(h.ctx.content_rect(), layout.sidebar).min;
        check(
            &mut h,
            Rect::from_min_size(p + Vec2::X * 64., Vec2::splat(32.)),
        );
        let label = if storage == Storage::TilePaletteMap {
            "$02"
        } else {
            "$0:02"
        };
        let ctx = h.ctx.clone();
        h.state_mut().prepare_block(&ctx);
        h.run();
        let area = h.get_by_label(&format!("Tile {label}")).rect();
        check(&mut h, area);
        h.get_by_label("Cancel").click();
        h.run();
        h.state_mut().prepare_tileset();
        h.remove_cursor();
        h.run();
        let area = h.get_by_label(&format!("Tileset tile {label}")).rect();
        check(&mut h, area);
    }
}

#[test]
#[ignore = "requires the five pinned project fixtures"]
fn pinned_projects_duplicate_marks_compare_the_complete_block_and_skip_hidden_tiles() {
    let mut h = editor();
    h.state_mut().duplicate_blocks = true;
    h.state_mut().duplicate_tiles = true;
    for (variable, name, extension, storage) in PINNED_PROJECTS {
        let root = PathBuf::from(std::env::var_os(variable).expect("set pinned project fixture"));
        let path = root.join(format!("maps/{name}.{extension}"));
        let original = fs::read(&path).unwrap();
        open(&mut h, &path, storage);
        let editor = h.state();
        let loaded = editor.loaded.as_ref().unwrap();
        let ids = loaded.duplicate_blocks();
        assert_eq!(ids.len(), loaded.graphics.block_count());
        let rows: Vec<_> = (0..ids.len())
            .map(|i| {
                let row = loaded.block_snapshot(u8::try_from(i).unwrap()).unwrap();
                (row.tiles, row.attributes, row.collision)
            })
            .collect();
        for (id, first) in ids.iter().enumerate() {
            assert_eq!(
                first.map(usize::from),
                rows[..id].iter().position(|other| other == &rows[id]),
                "{variable} block {id}"
            );
        }
        let marks = usage::TileMarks::for_block(editor, loaded);
        let mut copies = 0;
        for index in 0..512 {
            let Some(first) = marks.duplicate(index).map(usize::from) else {
                continue;
            };
            copies += 1;
            assert!(first < index && marks.duplicate(first).is_none());
            if let Some(assets) = &loaded.attributed_assets {
                let sheet = assets.tiles.model();
                assert!(sheet.defined()[first] && sheet.defined()[index]);
                assert_eq!(sheet.tiles()[first], sheet.tiles()[index]);
            } else {
                let document = loaded.tileset.as_ref().unwrap();
                let sheet = document.tileset();
                for i in [first, index] {
                    assert!(document.tile_enabled(u16::try_from(i).unwrap()));
                }
                assert_eq!(sheet.tiles()[first], sheet.tiles()[index]);
                assert_eq!(sheet.attributes()[first], sheet.attributes()[index]);
            }
            if editor.can_edit_roof() {
                assert!(!(0x0a..=0x12).contains(&first) && !(0x0a..=0x12).contains(&index));
            }
        }
        eprintln!(
            "{name} ({variable}) has {} repeated blocks and {copies} repeated tiles",
            ids.iter().flatten().count()
        );
        assert!(!editor.is_modified());
        assert_eq!(fs::read(path).unwrap(), original);
    }
}

#[test]
#[ignore = "requires the pinned Crystal and Polished Crystal projects"]
fn pinned_projects_goldenrod_distinguishes_equal_blocks_from_lantern_floors() {
    let mut h = editor();
    h.state_mut().duplicate_blocks = true;
    for (variable, file, storage, first, second) in [
        (
            "POLISHED_MAP_POKECRYSTAL",
            "GoldenrodCity.blk",
            Storage::TilePaletteMap,
            19,
            21,
        ),
        (
            "POLISHED_CRYSTAL_FIXTURE",
            "GoldenrodCity.ablk",
            Storage::BlockOccurrences,
            27,
            39,
        ),
    ] {
        let root = PathBuf::from(std::env::var_os(variable).unwrap());
        open(&mut h, &root.join("maps").join(file), storage);
        let matches = h.state().loaded.as_ref().unwrap().duplicate_blocks();
        assert_eq!(matches[usize::from(first)], None);
        assert_eq!(matches[second], Some(first), "{variable}");
    }

    // In this revision, the lantern glow changes the collision data of two plain floor blocks.
    let root = PathBuf::from(std::env::var_os("POLISHED_CRYSTAL_SWAPS").unwrap());
    open(
        &mut h,
        &root.join("maps/GoldenrodCity.ablk"),
        Storage::BlockOccurrences,
    );
    let loaded = h.state().loaded.as_ref().unwrap();
    let floor = loaded.block_snapshot(1).unwrap();
    let matches = loaded.duplicate_blocks();
    for id in [0xaa, 0xab] {
        let lantern = loaded.block_snapshot(id).unwrap();
        assert_eq!(lantern.tiles, floor.tiles);
        assert_eq!(lantern.attributes, floor.attributes);
        assert_ne!(lantern.collision, floor.collision);
        assert_eq!(matches[usize::from(id)], None);
    }
    assert!(!h.state().is_modified());
}
