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
