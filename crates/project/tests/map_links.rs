//! Project map identities and the block file shared by several scripts.
use polished_map_project::{
    MapDocument, MapInspection, OpenOptions, discover_map, event_script_for_map, map_destination,
    resolve_warp_path,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn write(root: &Path, path: &str, data: impl AsRef<[u8]>) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, data).unwrap();
}

#[test]
fn reverse_lookup_requires_one_label_and_tracks_the_declared_spelling() {
    for legacy in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let attrs = if legacy {
            "maps/second_map_headers.asm"
        } else {
            "data/maps/attributes.asm"
        };
        let blocks = if legacy {
            "maps/blockdata_2.asm"
        } else {
            "data/maps/blocks.asm"
        };
        let command = if legacy {
            "map_header_2"
        } else {
            "map_attributes"
        };
        write(root, "main.asm", "");
        write(root, "maps/Start.2x1.blk", [0, 1]);
        write(root, "maps/House1.blk", [0; 6]);
        write(root, "maps/House1.asm", "; shared data has no events");
        write(root, "maps/Route2NuggetHouse.asm", "; script for the house");
        write(root, "maps/Other.blk", [0; 6]);
        write(
            root,
            "constants/map_constants.asm",
            "\tnewgroup\n\tmap_const ROUTE_2_NUGGET_HOUSE, 2, 3\n\tmap_const SECOND, 3, 2\n",
        );
        write(
            root,
            attrs,
            format!(
                "\t{command} Route2NuggetHouse, ROUTE_2_NUGGET_HOUSE, 0\n\t{command} MainShop, SECOND, 0\n"
            ),
        );
        write(
            root,
            blocks,
            "Route2NuggetHouse_BlockData::\n\tINCBIN \"maps/House1.blk\"\n",
        );
        let path = root.join("maps/House1.blk");
        let meta = discover_map(&path, None).unwrap();
        assert_eq!(meta.dimensions, Some((2, 3)));
        assert_eq!(meta.name, "Route2NuggetHouse");
        assert_eq!(
            discover_map(&root.join("maps/Other.blk"), None)
                .unwrap()
                .dimensions,
            None
        );
        write(
            root,
            blocks,
            "Route2NuggetHouse_BlockData: ; the house\nMainShop_Blocks: INCBIN \"maps/House1.blk.lzp\"\n",
        );
        let meta = discover_map(&path, None).unwrap();
        assert_eq!(meta.dimensions, None);
        assert_eq!(meta.name, "House1");
        let current =
            MapDocument::open(&root.join("maps/Start.2x1.blk"), &OpenOptions::default()).unwrap();
        let open = |target: &polished_map_project::MapDestination| {
            MapDocument::open_target_with_report(
                target.path(),
                &OpenOptions::default(),
                Some(root),
                Some(target),
            )
        };
        let first = map_destination(&current, "ROUTE_2_NUGGET_HOUSE").unwrap();
        let second = map_destination(&current, "SECOND").unwrap();
        assert_eq!(first.path(), second.path());
        let doc = open(&first).unwrap().document;
        assert_eq!(doc.metadata().dimensions, Some((2, 3)));
        assert!(
            event_script_for_map(&doc)
                .unwrap()
                .unwrap()
                .ends_with("Route2NuggetHouse.asm")
        );
        let other = open(&second).unwrap().document;
        assert_eq!(other.metadata().dimensions, Some((3, 2)));
        assert!(event_script_for_map(&other).unwrap().is_none());
        assert_eq!(other.metadata().constant, "SECOND");
        write(
            root,
            blocks,
            "Route2NuggetHouse_BlockData: INCBIN \"maps/Other.blk\"",
        );
        assert!(open(&first).is_err());
        assert!(
            polished_map_project::MapInput::prepare(
                first.path(),
                Some(root),
                Some(&first),
                Some("town")
            )
            .is_err()
        );
        write(
            root,
            blocks,
            "Route2NuggetHouse_BlockData: INCBIN \"maps/Other.blk\"\nRoute2NuggetHouse_BlockData: INCBIN \"maps/House1.blk\"",
        );
        assert!(map_destination(&current, "ROUTE_2_NUGGET_HOUSE").is_err());
        assert_eq!(fs::read(&path).unwrap(), [0; 6]);
    }
}

#[test]
#[ignore = "requires pinned POLISHED_CRYSTAL_FIXTURE"]
fn pinned_unambiguous_block_labels_supply_metadata_for_direct_opens() {
    let root = PathBuf::from(std::env::var_os("POLISHED_CRYSTAL_FIXTURE").unwrap());
    // The block table refers to the compressed outputs. The editor opens the source files.
    for (file, label, constant, tileset, size) in [
        (
            "JohtoPokeCenter2F",
            "PokeCenter2F",
            "POKECENTER_2F",
            "pokecenter",
            (8, 4),
        ),
        (
            "KantoNorthSouthGate1F",
            "Route12Gate",
            "ROUTE_12_GATE",
            "gate",
            (5, 5),
        ),
    ] {
        let path = root.join(format!("maps/{file}.ablk"));
        let original = fs::read(&path).unwrap();
        let detected = MapInspection::read(&path, None).unwrap();
        let metadata = detected.metadata();
        assert_eq!(metadata.name, label);
        assert_eq!(metadata.constant, constant);
        assert_eq!(metadata.tileset.as_deref(), Some(tileset));
        assert_eq!(metadata.dimensions, Some(size));
        assert_eq!(usize::from(size.0) * usize::from(size.1), original.len());
        let input =
            polished_map_project::MapInput::prepare(&path, Some(&root), None, None).unwrap();
        let polished_map_project::OpenedMap::Attributed(report) =
            input.open(&OpenOptions::default()).unwrap()
        else {
            panic!("expected an attributed map")
        };
        assert_eq!(report.document.metadata().name, label);
        assert_eq!(report.document.map().blocks(), original);
        assert_eq!(report.trailing_blocks, 0);
        assert_eq!(fs::read(&path).unwrap(), original);
    }
}

#[test]
#[ignore = "requires pinned POLISHED_MAP_POKECRYSTAL"]
fn pinned_shared_house_resolves_the_requested_identity() {
    let root = PathBuf::from(std::env::var_os("POLISHED_MAP_POKECRYSTAL").unwrap());
    let map = root.join("maps/NewBarkTown.blk");
    let current = MapDocument::open(&map, &OpenOptions::default()).unwrap();
    let dest = map_destination(&current, "ROUTE_2_NUGGET_HOUSE").unwrap();
    assert_eq!(
        resolve_warp_path(&map, "ROUTE_2_NUGGET_HOUSE").unwrap(),
        dest.path()
    );
    assert!(dest.path().ends_with("maps/House1.blk"));
    let input =
        polished_map_project::MapInput::prepare(dest.path(), Some(&root), Some(&dest), None)
            .unwrap();
    let polished_map_project::OpenedMap::Classic(report) =
        input.open(&OpenOptions::default()).unwrap()
    else {
        panic!("expected a classic map")
    };
    assert_eq!(report.document.metadata().name, "Route2NuggetHouse");
    assert_eq!(report.trailing_blocks, 0);
    let meta = MapInspection::read_target(dest.path(), Some(&root), Some(&dest)).unwrap();
    assert_eq!(meta.metadata().dimensions, Some((4, 4)));
    assert_eq!(meta.metadata().tileset.as_deref(), Some("house"));
    assert_eq!(meta.metadata().name, "Route2NuggetHouse");
    assert_eq!(meta.metadata().environment, "INDOOR");
    assert_eq!(discover_map(dest.path(), None).unwrap().dimensions, None);
}

#[test]
fn only_declared_connections_with_known_targets_use_half_block_offsets() {
    use polished_map_project::{Edge, map_connections};
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    write(root, "main.asm", "");
    write(root, "maps/Here.2x1.blk", [0, 0]);
    write(root, "maps/There.1x2.blk", [1, 1]);
    write(
        root,
        "data/maps/attributes.asm",
        "map_attributes Here,HERE,0\nconnection east, There, THERE, -1\nfake_connection south, There, THERE, 1.5, -0.5\nconnection north, There, THERE, 0\nfake_connection west, There, THERE, -1.5, 1\nconnection north, There, THERE, offset\nconnection north, Missing, MISSING, 0\nmap_attributes There,THERE,0\nconnection west, Here,HERE,0\n",
    );
    let map = MapDocument::open(&root.join("maps/Here.2x1.blk"), &OpenOptions::default()).unwrap();
    let links = map_connections(&map).unwrap();
    assert_eq!(links.len(), 4);
    assert_eq!(links[0].edge, Edge::East);
    assert!(!links[0].preview_only);
    assert!(links[1].preview_only);
    assert_eq!(
        links
            .iter()
            .map(|link| link.origin([2, 1], [1, 2]))
            .collect::<Vec<_>>(),
        [[4, -2], [3, 1], [0, -4], [-4, -3]]
    );
    write(root, "maps/There.2x1.blk", [0, 0]);
    assert!(map_connections(&map).unwrap().is_empty());
}

#[test]
#[ignore = "requires the pinned project fixtures"]
fn pinned_connections_are_resolved_from_both_header_layouts() {
    for (var, source, want) in [
        ("POLISHED_MAP_POKERED", "PalletTown.blk", 2),
        ("POLISHED_MAP_POKEYELLOW", "PalletTown.blk", 2),
        ("POLISHED_MAP_POKEGOLD", "NewBarkTown.blk", 2),
        ("POLISHED_MAP_POKECRYSTAL", "NewBarkTown.blk", 2),
        ("POLISHED_CRYSTAL_SWAPS", "GoldenrodCity.ablk", 4),
    ] {
        let root = PathBuf::from(std::env::var_os(var).unwrap());
        let path = root.join("maps").join(source);
        let links = if path.extension().unwrap() == "ablk" {
            polished_map_project::map_connections(
                &polished_map_project::attributed::MapDocument::open(&path, &Default::default())
                    .unwrap(),
            )
            .unwrap()
        } else {
            polished_map_project::map_connections(
                &MapDocument::open(&path, &Default::default()).unwrap(),
            )
            .unwrap()
        };
        assert_eq!(links.len(), want, "{var}: {links:?}");
        if want == 4 {
            assert_eq!(links[3].gap, -12);
        }
    }
}
