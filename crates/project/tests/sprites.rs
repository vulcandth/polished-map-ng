//! Static project sprite lookup and fallback behavior.
use polished_map_core::{EventDefinition, EventKind, PaletteSet};
use polished_map_project::sprites::{SpriteLibrary, SpriteRequest};
use std::{fs, path::Path};

fn request(kind: EventKind, suffix: &str) -> Option<SpriteRequest> {
    SpriteRequest::from_event(&EventDefinition {
        kind,
        x: 0,
        y: 0,
        hex_coordinates: false,
        prefix: None,
        suffix: Some(suffix.into()),
        line: 1,
    })
}
fn object(name: &str, pose: &str) -> Option<SpriteRequest> {
    request(
        EventKind::ObjectEvent,
        &format!(
            ", SPRITE_{name}, SPRITEMOVEDATA_{pose}, 0, 0, -1, -1, 0, OBJECTTYPE_SCRIPT, 0, Script, -1 ; keep"
        ),
    )
}

fn write(root: &Path, file: &str, data: impl AsRef<[u8]>) {
    let path = root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, data).unwrap();
}

#[test]
fn optional_graphics_never_select_a_different_pose_or_an_unrelated_file() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let open = || SpriteLibrary::open(root).unwrap();
    assert!(open().is_none());
    write(
        root,
        "constants/sprite_constants.asm",
        "\tconst_def\n\tconst SPRITE_NONE\n\tconst SPRITE_LOCAL\n",
    );
    let headers =
        "OverworldSprites:\n\toverworld_sprite LocalGFX, 12, STANDING_SPRITE, PAL_OW_RED\n";
    write(root, "data/sprites/sprites.asm", headers);
    let table = "gfx/sprites.asm";
    let source = "LocalGFX::\n INCBIN \"gfx/sprites/local.2bpp\"";
    write(root, table, source);
    assert!(object("LOCAL", "CUSTOM_UP").is_none());
    let pos = object("LOCAL", "STANDING_DOWN").unwrap();
    assert!(open().unwrap().preview(&pos).is_none());
    write(root, "gfx/sprites/local.2bpp", [0xff; 64]);
    let mut library = open().unwrap();
    assert_eq!(library.preview(&pos).unwrap().size(), [16, 16]);
    assert!(
        library
            .preview(&object("LOCAL", "STANDING_LEFT").unwrap())
            .is_none()
    );
    assert!(
        library
            .preview(&object("ALIEN", "STANDING_DOWN").unwrap())
            .is_none()
    );
    write(root, "gfx/sprites/local.png", [0; 65537]);
    assert!(open().unwrap().preview(&pos).is_none());
    for file in [
        "other",
        "../../outside",
        "./local",
        "bad:stream",
        "..\\outside",
        "NUL.",
    ] {
        write(
            root,
            table,
            source.replace("local.2bpp", &format!("{file}.2bpp")),
        );
        assert!(open().is_none_or(|mut db| db.preview(&pos).is_none()));
    }
    write(root, table, format!("{source}\n{source}"));
    assert!(open().is_none());
    write(root, table, source);
    write(
        root,
        "data/sprites/sprites.asm",
        format!("{headers}{headers}"),
    );
    assert!(open().is_none());
    write(root, "data/sprites/sprites.asm", vec![0; 256 * 1024 + 1]);
    assert!(SpriteLibrary::open(root).is_err());
}

#[test]
#[ignore = "requires the pinned Gen II and Polished Crystal projects"]
fn known_objects_and_fruit_have_supported_frames() {
    for key in [
        "POLISHED_MAP_POKEGOLD",
        "POLISHED_MAP_POKECRYSTAL",
        "POLISHED_CRYSTAL_FIXTURE",
        "POLISHED_CRYSTAL_SWAPS",
    ] {
        let root = std::path::PathBuf::from(std::env::var_os(key).unwrap());
        let mut library = SpriteLibrary::open(&root)
            .unwrap()
            .unwrap_or_else(|| panic!("no table for {key}"));
        let pc = key.starts_with("POLISHED_CRYSTAL");
        let big = object("BIG_SNORLAX", if pc { "SNORLAX" } else { "BIGDOLLSYM" }).unwrap();
        let sprite = library.preview(&big).unwrap();
        assert_eq!(sprite.size(), [32, 32]);
        let img = sprite.rgba(PaletteSet::Day);
        assert!(
            img.as_chunks::<4>()
                .0
                .iter()
                .any(|p| p[0] != p[1] && p[3] > 0)
        );
        for row in img.as_chunks::<128>().0.iter() {
            assert!(
                row.as_chunks::<4>()
                    .0
                    .iter()
                    .eq(row.as_chunks::<4>().0.iter().rev())
            );
        }
        for facing in [
            "STANDING_DOWN",
            "STANDING_UP",
            "STANDING_LEFT",
            "STANDING_RIGHT",
            "WANDER",
        ] {
            assert_eq!(
                library
                    .preview(&object("YOUNGSTER", facing).unwrap())
                    .unwrap()
                    .size(),
                [16, 16]
            );
        }
        if pc {
            for (item, height) in [("ORAN_BERRY", 18), ("WHT_APRICORN", 16)] {
                let fruit = request(
                    EventKind::FruittreeEvent,
                    &format!(", FRUITTREE_ROUTE_29, {item}, PAL_NPC_BLUE"),
                )
                .unwrap();
                assert_eq!(library.preview(&fruit).unwrap().size(), [16, height]);
            }
            let cut = request(EventKind::CuttreeEvent, ", EVENT_CUT_TREE").unwrap();
            assert_eq!(library.preview(&cut).unwrap().size(), [16, 16]);
        }
    }
}

const BALLS: [(EventKind, &str, &str, &str); 3] = [
    (
        EventKind::ItemballEvent,
        "RED",
        "Route29",
        ", POTION, 1, EVENT_ITEM",
    ),
    (
        EventKind::KeyitemballEvent,
        "GREEN",
        "GoldenrodUnderground",
        ", COIN_CASE, EVENT_ITEM",
    ),
    (
        EventKind::TmhmballEvent,
        "YELLOW",
        "IcePath1F",
        ", HM_WATERFALL, EVENT_ITEM",
    ),
];

#[test]
fn ball_macros_use_the_matching_object_frame_and_environment_palette() {
    let tree = request(EventKind::CuttreeEvent, ", EVENT_CUT_TREE").unwrap();
    for (kind, color, _, args) in BALLS {
        let actual = request(kind, args).unwrap();
        assert!(request(kind, ", ITEM").is_none());
        assert!(request(kind, &format!("{args}, CUSTOM")).is_none());
        assert!(request(kind, &args.replace("EVENT_ITEM", " ")).is_none());
        let explicit = request(
            EventKind::ObjectEvent,
            &format!(", SPRITE_BALL_CUT_TREE, SPRITEMOVEDATA_STANDING_DOWN, 0, 0, -1, PAL_NPC_ENV_{color}, OBJECTTYPE_ITEMBALL, 0, EVENT_ITEM"),
        ).unwrap();
        assert_eq!(actual, explicit);
        assert_ne!(actual, tree);
        assert_ne!(
            Some(actual),
            request(
                EventKind::ObjectEvent,
                &format!(
                    ", SPRITE_BALL_CUT_TREE, SPRITEMOVEDATA_STANDING_DOWN, 0, 0, -1, PAL_NPC_{color}, OBJECTTYPE_ITEMBALL, 0, EVENT_ITEM"
                )
            )
        );
    }
}

#[test]
#[ignore = "requires pinned POLISHED_CRYSTAL_SWAPS"]
fn pinned_item_balls_have_distinct_colors_and_share_the_ball_frame() {
    let root = std::path::PathBuf::from(std::env::var_os("POLISHED_CRYSTAL_SWAPS").unwrap());
    let mut library = SpriteLibrary::open(&root).unwrap().unwrap();
    let mut images: Vec<Vec<u8>> = Vec::new();
    for (kind, _, map, _) in BALLS {
        let path = root.join(format!("maps/{map}.asm"));
        let script = polished_map_project::EventDocument::open(&path).unwrap();
        let def = script
            .script()
            .events()
            .entries()
            .iter()
            .map(|e| e.definition())
            .find(|d| d.kind == kind)
            .unwrap();
        let request = SpriteRequest::from_event(def).unwrap();
        let sprite = library.preview(&request).unwrap();
        assert_eq!(sprite.size(), [16, 16]);
        let day = sprite.rgba(PaletteSet::Day);
        assert_ne!(day, sprite.rgba(PaletteSet::Nite));
        assert!(day.as_chunks::<4>().0.iter().any(|p| p[3] == 0));
        assert!(
            day.as_chunks::<4>()
                .0
                .iter()
                .any(|p| p[3] != 0 && p[0] != p[2])
        );
        for prior in &images {
            assert_ne!(&day, prior);
            assert!(
                day.iter()
                    .skip(3)
                    .step_by(4)
                    .eq(prior.iter().skip(3).step_by(4))
            );
        }
        images.push(day);
        assert!(script.preview_save().unwrap().is_none());
    }
}

#[test]
fn red_and_yellow_resolve_named_directions_and_two_field_rows_without_shifting_ids() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let constants = " const_def\n const SPRITE_NONE\n const SPRITE_LOCAL\nDEF FIRST_STILL_SPRITE EQU const_value\n const SPRITE_STILL\nDEF NUM_SPRITES EQU const_value - 1\n";
    write(root, "constants/sprite_constants.asm", constants);
    let table = "SpriteSheetPointerTable:\n overworld_sprite Person, 12\n overworld_sprite Still, 4\n assert_table_length NUM_SPRITES\n";
    write(root, "data/sprites/sprites.asm", table);
    write(
        root,
        "gfx/sprites.asm",
        "Person:: INCBIN \"gfx/sprites/local.2bpp\"\nStill:: INCBIN \"gfx/sprites/still.2bpp\"",
    );
    let mut tiles = [0; 12 * 16];
    for (frame, marker) in [0x80, 0x40, 0x20].into_iter().enumerate() {
        tiles[frame * 64] = marker;
    }
    write(root, "gfx/sprites/local.2bpp", tiles);
    write(root, "gfx/sprites/still.2bpp", [0xff; 64]);
    let mut library = SpriteLibrary::open(root).unwrap().unwrap();
    let object = |motion: &str| {
        request(
            EventKind::ObjectEvent,
            &format!(", SPRITE_LOCAL, {motion}, TEXT_EXAMPLE"),
        )
    };
    for (motion, x) in [
        ("STAY, DOWN", 0),
        ("STAY, NONE", 0),
        ("STAY, UP", 1),
        ("STAY, LEFT", 2),
        ("STAY, RIGHT", 13),
        ("WALK, ANY_DIR", 0),
        ("WALK, UP_DOWN", 0),
        ("WALK, LEFT_RIGHT", 0),
        ("WALK, 1", 0),
    ] {
        let frame = library
            .preview(&object(motion).unwrap())
            .unwrap()
            .rgba(PaletteSet::Day);
        assert_eq!(
            frame.as_chunks::<4>().0.iter().position(|p| p[3] != 0),
            Some(x),
            "{motion}"
        );
    }
    let boulder = request(
        EventKind::ObjectEvent,
        ", SPRITE_STILL, STAY, BOULDER_MOVEMENT_BYTE_2, TEXT_BOULDER",
    )
    .unwrap();
    assert!(library.preview(&boulder).is_some());
    for motion in [
        "STAY, CUSTOM",
        "STAY",
        "WALK, UNKNOWN",
        "SPIN, UP",
        "WALK, LEFT",
    ] {
        assert!(object(motion).is_none(), "{motion}");
    }
    write(
        root,
        "data/sprites/sprites.asm",
        table.replace(" overworld_sprite Person, 12\n", ""),
    );
    assert!(SpriteLibrary::open(root).unwrap().is_none());
    write(
        root,
        "data/sprites/sprites.asm",
        table.replace("Person, 12", "Person, COMPUTE_SIZE"),
    );
    let mut safe = SpriteLibrary::open(root).unwrap().unwrap();
    assert!(safe.preview(&object("STAY, UP").unwrap()).is_none());
    assert!(safe.preview(&boulder).is_some());
}

#[test]
#[ignore = "requires the pinned pokered and pokeyellow projects"]
fn pinned_red_and_yellow_can_preview_every_object_event() {
    use polished_map_project::EventDocument;
    for (key, expected) in [
        ("POLISHED_MAP_POKERED", 918),
        ("POLISHED_MAP_POKEYELLOW", 943),
    ] {
        let root = std::path::PathBuf::from(std::env::var_os(key).unwrap());
        let mut library = SpriteLibrary::open(&root).unwrap().unwrap();
        let mut count = 0;
        for file in fs::read_dir(root.join("data/maps/objects")).unwrap() {
            let path = file.unwrap().path();
            if path.extension().is_none_or(|s| s != "asm") {
                continue;
            }
            let doc = EventDocument::open(&path).unwrap();
            let script = doc.script();
            for event in script.events().entries() {
                let definition = event.definition();
                if definition.kind == EventKind::ObjectEvent {
                    let sprite = SpriteRequest::from_event(definition)
                        .and_then(|r| library.preview(&r))
                        .unwrap_or_else(|| panic!("{path:?} {definition:?}"));
                    assert_eq!(sprite.size(), [16, 16]);
                    count += 1;
                }
            }
            assert!(!script.is_modified());
            assert_eq!(script.render().as_bytes(), fs::read(&path).unwrap());
        }
        assert_eq!(count, expected, "{key}");
    }
}

#[test]
#[ignore = "requires the pinned Polished Crystal palette revision"]
fn pinned_polished_crystal_item_macros_all_resolve_without_executing_scripts() {
    let root = std::path::PathBuf::from(std::env::var_os("POLISHED_CRYSTAL_SWAPS").unwrap());
    let mut library = SpriteLibrary::open(&root).unwrap().unwrap();
    let mut counts = [0; 3];
    for entry in fs::read_dir(root.join("maps")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|s| s != "asm") {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        if !source.contains("ball_event") {
            continue;
        }
        let script = polished_map_project::EventScript::parse(&source).unwrap();
        for event in script.events().entries() {
            let d = event.definition();
            if let Some(i) = BALLS.iter().position(|&(kind, ..)| d.kind == kind) {
                let key = SpriteRequest::from_event(d).unwrap_or_else(|| panic!("{path:?} {d:?}"));
                assert!(library.preview(&key).is_some(), "{path:?} {d:?}");
                counts[i] += 1;
            }
        }
        assert_eq!(source, script.render());
    }
    assert_eq!(counts, [319, 3, 26]);
}
