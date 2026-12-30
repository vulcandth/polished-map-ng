use std::{fs, path::Path};

use polished_map_core::{PaletteBank, PaletteSet};
use polished_map_project::{
    ClassicGraphicsOptions, MapDocument, OpenOptions, load_classic_map_graphics, parse_rgb_colors,
    parse_rgb_palettes,
};

fn write(root: &Path, path: &str, data: impl AsRef<[u8]>) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, data).unwrap();
}

fn setup(root: &Path, environment: &str, palette: &str, group: usize) -> MapDocument {
    write(root, "maps/Test.blk", [0]);
    write(
        root,
        "constants/map_constants.asm",
        format!("{}\tmap_const TEST, 1, 1\n", "\tnewgroup\n".repeat(group)),
    );
    write(
        root,
        "data/maps/maps.asm",
        format!("map Test, TILESET_DEMO, {environment}, LANDMARK_TEST, MUSIC, FALSE, {palette}\n"),
    );
    // A set bit in the first plane gives LIGHT (index 2).
    write(root, "gfx/tilesets/demo.2bpp", [255, 0].repeat(8));
    write(
        root,
        "gfx/tilesets/demo_palette_map.asm",
        "\ttilepal 0, ROOF\n",
    );
    write(root, "data/tilesets/demo_metatiles.bin", [0; 16]);
    MapDocument::open_in_project(
        &root.join("maps/Test.blk"),
        &OpenOptions::default(),
        Some(root),
    )
    .unwrap()
}

#[test]
fn explicit_session_imports_overlay_only_present_sets_and_select_after_imports() {
    use polished_map_core::{ColorSlot, PaletteCommand};
    use polished_map_project::{MapPalettePlan, PaletteDocument};
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let doc = setup(root, "TOWN", "PALETTE_NITE", 0);
    let mut palettes = PaletteDocument::default();
    palettes
        .apply_batch(&[PaletteCommand::SetRgb {
            slot: ColorSlot {
                set: PaletteSet::Custom,
                palette: 0,
                hue: 0,
            },
            rgb: [17, 34, 51],
        }])
        .unwrap();
    palettes.select(PaletteSet::Custom);
    write(
        root,
        "gfx/tilesets/bg_tiles.pal",
        "\tRGB 1,1,1, 2,2,2, 3,3,3, 4,4,4\n".repeat(16),
    );
    let mut plan =
        MapPalettePlan::for_map(&doc, "demo", &ClassicGraphicsOptions::default()).unwrap();
    assert!(plan.next_import_path().unwrap().ends_with("bg_tiles.pal"));
    plan.advance(&mut palettes, true).unwrap();
    assert!(!palettes.is_modified());
    assert_eq!(palettes.selected(), PaletteSet::Day);
    assert_eq!(
        palettes.bank().colors(PaletteSet::Custom)[0][0],
        [17, 34, 51]
    );
    assert_eq!(
        palettes.bank().colors(PaletteSet::Day)[0],
        [[8; 3], [24; 3], [16; 3], [33; 3]]
    );
    assert!(plan.next_import_path().is_none());
    plan.advance(&mut palettes, true).unwrap();
    assert!(plan.is_finished());
    assert_eq!(palettes.selected(), PaletteSet::Nite);
    // Fresh loads are deterministic and cannot inherit the caller's Custom edits.
    let fresh = polished_map_project::ClassicTilesetDocument::open_for_map(
        &doc,
        "demo",
        &ClassicGraphicsOptions::default(),
    )
    .unwrap();
    assert_ne!(
        fresh.palettes().bank().colors(PaletteSet::Custom)[0][0],
        [17, 34, 51]
    );
}

#[test]
fn exporting_color_and_monochrome_edits_requires_both_tables() {
    use polished_map_core::{ColorSlot, PaletteCommand};
    use polished_map_project::{PaletteDocument, prepare_palette_export};
    let dir = tempfile::tempdir().unwrap();
    let mut doc = PaletteDocument::default();
    for palette in [0, 8] {
        doc.apply_batch(&[PaletteCommand::SetRgb {
            slot: ColorSlot {
                set: PaletteSet::Day,
                palette,
                hue: 1,
            },
            rgb: [32, 64, 128],
        }])
        .unwrap();
    }
    let target = prepare_palette_export(&dir.path().join("color.pal")).unwrap();
    doc.export(&target, false).unwrap();
    assert!(doc.is_modified() && doc.export_monochrome(false));
    let target = prepare_palette_export(&dir.path().join("mono.pal")).unwrap();
    doc.export(&target, true).unwrap();
    assert!(!doc.is_modified());
}

#[test]
fn only_automatic_special_import_errors_name_the_option() {
    use polished_map_project::{MapPalettePlan, PaletteDocument};
    let dir = tempfile::tempdir().unwrap();
    let doc = setup(dir.path(), "INDOOR", "PALETTE_AUTO", 0);
    let path = doc.path().with_extension("pal");
    fs::write(&path, "\tRGB 35,0,0\n").unwrap();
    let mut plan = MapPalettePlan::for_map(
        &doc,
        "demo",
        &ClassicGraphicsOptions {
            special_palettes: true,
            ..Default::default()
        },
    )
    .unwrap();
    let mut colors = PaletteDocument::default();
    plan.advance(&mut colors, true).unwrap();
    let before = colors.content_hash();
    let automatic = plan.advance(&mut colors, true).unwrap_err().to_string();
    assert!(automatic.contains("Auto-Load Special Palettes") && automatic.contains("Test.pal"));
    assert!(
        !colors
            .load(&path)
            .unwrap_err()
            .to_string()
            .contains("Auto-Load")
    );
    assert_eq!(before, colors.content_hash());
}

#[test]
fn failed_plan_step_can_be_retried_or_skipped_without_partial_colors_or_cursor_changes() {
    use polished_map_project::{MapPalettePlan, PaletteDocument};
    let dir = tempfile::tempdir().unwrap();
    let doc = setup(dir.path(), "TOWN", "PALETTE_AUTO", 0);
    write(
        dir.path(),
        "gfx/tilesets/bg_tiles.pal",
        "\tRGB 1,2,3, 32,0,0\n",
    );
    let mut plan =
        MapPalettePlan::for_map(&doc, "demo", &ClassicGraphicsOptions::default()).unwrap();
    let mut palettes = PaletteDocument::default();
    palettes.mark_modified();
    let path = plan.next_import_path().unwrap().to_path_buf();
    let before = palettes.content_hash();
    assert!(plan.advance(&mut palettes, true).is_err());
    assert_eq!(palettes.content_hash(), before);
    assert!(palettes.is_modified());
    assert_eq!(plan.next_import_path(), Some(path.as_path()));
    plan.advance(&mut palettes, false).unwrap();
    assert!(palettes.is_modified());
    plan.advance(&mut palettes, true).unwrap();
    assert!(plan.is_finished());
}

fn color(doc: &MapDocument, options: &ClassicGraphicsOptions) -> [u8; 3] {
    let rgb = load_classic_map_graphics(doc, "demo", options)
        .unwrap()
        .render_block(0)
        .unwrap();
    rgb.pixels[..3].try_into().unwrap()
}

#[test]
fn four_group_evening_overlay_preserves_indoor_and_ordinary_files_replace_it() {
    use polished_map_project::PaletteDocument;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("area.pal");
    let mut doc = PaletteDocument::default();
    let group = |v| format!("\tRGB {v},0,0, {v},0,0, {v},0,0, {v},0,0\n").repeat(8);
    let first_three = group(1) + &group(2) + &group(3);
    let indoor = *doc.bank().colors(PaletteSet::Indoor);
    let dark = *doc.bank().colors(PaletteSet::Darkness);
    for label in ["; eve", "; indoor", ""] {
        doc.select(PaletteSet::Custom);
        fs::write(
            &path,
            format!(
                "{first_three}{label}\n{}",
                group(if label == "; eve" { 4 } else { 5 })
            ),
        )
        .unwrap();
        doc.load(&path).unwrap();
        assert_eq!(doc.bank().colors(PaletteSet::Day)[0][2], [16, 0, 0]);
        assert_eq!(*doc.bank().colors(PaletteSet::Darkness), dark);
        assert_eq!(doc.bank().colors(PaletteSet::Custom)[0][2], [33, 0, 0]);
        if label == "; eve" {
            assert_eq!(*doc.bank().colors(PaletteSet::Indoor), indoor);
            assert_eq!(doc.selected(), PaletteSet::Custom);
        } else {
            assert_eq!(doc.bank().colors(PaletteSet::Indoor)[0][2], [41, 0, 0]);
            assert_eq!(doc.selected(), PaletteSet::Day);
        }
    }
}

#[test]
fn labeled_evening_background_and_group_roof_follow_custom_together() {
    use polished_map_project::{MapPalettePlan, PaletteDocument, RoofPaletteLayout};
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let doc = setup(root, "TOWN", "PALETTE_AUTO", 1);
    let table: String = ["morn", "day", "nite", "eve", "indoor"]
        .iter()
        .enumerate()
        .map(|(index, label)| {
            let v = index + 1;
            format!(
                "; {label}\n{}",
                format!("\tRGB {v},0,0, {v},0,0, {v},0,0, {v},0,0\n").repeat(8)
            )
        })
        .collect();
    write(root, "gfx/tilesets/bg_tiles.pal", &table);
    write(
        root,
        "gfx/tilesets/roofs.pal",
        "\tRGB 0,0,0, 0,0,0, 0,0,0, 0,0,0, 0,0,0, 0,0,0\n\tRGB 1,2,3, 4,5,6, 7,8,9, 10,11,12, 13,14,15, 16,17,18\n",
    );
    let options = ClassicGraphicsOptions {
        roof_layout: RoofPaletteLayout::DayNiteCustom,
        palette: Some(PaletteSet::Custom),
        ..Default::default()
    };
    let mut session = PaletteDocument::default();
    let original_dark = *session.bank().colors(PaletteSet::Darkness);
    let mut plan = MapPalettePlan::for_map(&doc, "demo", &options).unwrap();
    while !plan.is_finished() {
        plan.advance(&mut session, true).unwrap();
    }
    for (set, base, roof) in [
        (PaletteSet::Custom, 33, [107, 115, 123]),
        (PaletteSet::Day, 16, [8, 16, 24]),
        (PaletteSet::Nite, 24, [57, 66, 74]),
        (PaletteSet::Custom, 33, [107, 115, 123]),
    ] {
        session.select(set);
        let colors = session.bank().colors(session.selected());
        assert_eq!(colors[0][2], [base, 0, 0]);
        assert_eq!(colors[6][2], roof);
    }
    assert_eq!(*session.bank().colors(PaletteSet::Darkness), original_dark);
    assert_eq!(color(&doc, &options), [107, 115, 123]);

    // Conventional five-set tables still put their fourth group in Darkness.
    write(
        root,
        "gfx/tilesets/bg_tiles.pal",
        table.replace("; eve", "; dark"),
    );
    let mut session = PaletteDocument::default();
    session
        .load(&root.join("gfx/tilesets/bg_tiles.pal"))
        .unwrap();
    assert_eq!(
        session.bank().colors(PaletteSet::Darkness)[0][2],
        [33, 0, 0]
    );
}

#[test]
fn manual_roof_import_preserves_session_and_uses_all_five_source_layouts() {
    use PaletteSet::{Day, Indoor, Morn, Nite};
    use polished_map_project::{PaletteDocument, RoofPaletteLayout::*};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("roofs.pal");
    let table = (0..32)
        .map(|v| format!("\tRGB {v},{v},{v}\n"))
        .collect::<String>();
    fs::write(&path, &table).unwrap();
    for (layout, sets, copy_morn) in [
        (Custom, &[PaletteSet::Custom][..], false),
        (DayNite, &[Day, Nite][..], true),
        (MornDayNite, &[Morn, Day, Nite][..], false),
        (DayNiteCustom, &[Day, Nite, PaletteSet::Custom][..], true),
        (
            MornDayNiteCustom,
            &[Morn, Day, Nite, PaletteSet::Custom][..],
            false,
        ),
    ] {
        for edited in [false, true] {
            let mut palettes = PaletteDocument::default();
            palettes.select(Indoor);
            if edited {
                palettes.mark_modified();
            }
            let before = palettes.bank().clone();
            palettes.load_roof_colors(&path, 1, layout).unwrap();
            for set in PaletteSet::ALL {
                for p in 0..9 {
                    for hue in 0..4 {
                        let at = sets
                            .iter()
                            .position(|s| *s == set)
                            .or_else(|| (copy_morn && set == Morn).then_some(0));
                        let expected = match (p, hue, at) {
                            (6, 1 | 2, Some(i)) => {
                                let channel =
                                    (sets.len() * 2 + i * 2 + usize::from(hue == 1)) * 33 / 4;
                                [channel as u8; 3]
                            }
                            _ => before.colors(set)[p][hue],
                        };
                        assert_eq!(
                            palettes.bank().colors(set)[p][hue],
                            expected,
                            "{layout:?} {set:?} {p} {hue}"
                        );
                    }
                }
            }
            assert_eq!(palettes.selected(), Indoor);
            assert_eq!(palettes.is_modified(), edited);
        }
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), table);
}

#[test]
fn roof_import_path_precedence_and_errors_preserve_the_complete_palette_session() {
    use polished_map_project::{PaletteDocument, RoofPaletteLayout, roof_palette_path};
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let modern = root.join("gfx/tilesets/roofs.pal");
    let legacy = root.join("tilesets/roof.pal");
    assert_eq!(roof_palette_path(root), legacy);
    write(root, "tilesets/roof.pal", "\tRGB 1,2,3\n".repeat(8));
    assert_eq!(roof_palette_path(root), legacy);
    write(root, "gfx/tilesets/roofs.pal", "\tRGB 32,0,0\n");
    assert_eq!(roof_palette_path(root), modern); // An invalid preferred file must stop the search.
    let mut palettes = PaletteDocument::default();
    palettes.select(PaletteSet::Custom);
    palettes.mark_modified();
    let before = palettes.content_hash();
    for (path, group) in [
        (modern.as_path(), 1),
        (legacy.as_path(), usize::MAX),
        (legacy.as_path(), 99),
        (root.join("missing.pal").as_path(), 1),
    ] {
        assert!(
            palettes
                .load_roof_colors(path, group, RoofPaletteLayout::DayNite)
                .is_err()
        );
        assert_eq!(palettes.content_hash(), before);
        assert!(palettes.is_modified());
    }
}

#[test]
fn rgb_macros_preserve_hue_order_and_reject_malformed_channels() {
    let text = "RGB 31,31,31\n\tRGB 0,1,2, 3,4,5 ; two colors\n\tRGB 6,7,8, 9,10,31\n";
    let rgb = parse_rgb_colors(text).unwrap();
    assert_eq!(rgb, [[0, 8, 16], [24, 33, 41], [49, 57, 66], [74, 82, 255]]);
    assert_eq!(
        parse_rgb_palettes(text).unwrap()[0],
        [rgb[0], rgb[2], rgb[1], rgb[3]]
    );
    for malformed in [
        "\tRGB 32,0,0",
        "\tRGB -1,0,0",
        "\tRGB $1,0,0",
        "\tRGB 1,2",
        "\tRGB 1,2,3,",
    ] {
        assert!(parse_rgb_colors(malformed).is_err(), "{malformed}");
    }
    assert!(parse_rgb_palettes("\tRGB 1,2,3").is_err());
}

#[test]
fn explicit_time_wins_over_environment_and_theme_unless_overridden() {
    use PaletteSet::*;
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    for (environment, palette, dark_theme, expected) in [
        ("TOWN", "PALETTE_AUTO", false, Day),
        ("INDOOR", "PALETTE_NITE", false, Nite),
        ("INDOOR", "PALETTE_MORN", false, Morn),
        ("INDOOR", "PALETTE_DAY", true, Day),
        ("INDOOR", "PALETTE_AUTO", true, Indoor),
        ("TOWN", "PALETTE_MORN", true, Morn),
        ("TOWN", "PALETTE_AUTO", true, Day),
    ] {
        let doc = setup(root, environment, palette, 0);
        let options = ClassicGraphicsOptions {
            dark_theme,
            ..Default::default()
        };
        assert_eq!(
            color(&doc, &options),
            PaletteBank::default().colors(expected)[6][2]
        );
        assert_eq!(
            color(
                &doc,
                &ClassicGraphicsOptions {
                    palette: Some(Darkness),
                    ..options
                }
            ),
            PaletteBank::default().colors(Darkness)[6][2]
        );
    }
}

#[test]
fn special_palette_precedence_and_roof_group_colors_are_isolated() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let doc = setup(root, "TOWN", "PALETTE_AUTO", 1);
    let palette = |value: u8| {
        format!("\tRGB {value},{value},{value}, {value},{value},{value}, {value},{value},{value}, {value},{value},{value}\n").repeat(8)
    };
    write(root, "gfx/tilesets/demo.pal", palette(1));
    write(root, "gfx/tilesets/landmark_test.pal", palette(2));
    write(root, "maps/Test.pal", palette(3));
    assert_eq!(color(&doc, &ClassicGraphicsOptions::default()), [24; 3]);
    // A map-specific custom set wins over automatic night/indoor selection.
    assert_eq!(
        color(
            &doc,
            &ClassicGraphicsOptions {
                dark_theme: true,
                ..Default::default()
            }
        ),
        [24; 3]
    );
    fs::remove_file(root.join("maps/Test.pal")).unwrap();
    assert_eq!(color(&doc, &ClassicGraphicsOptions::default()), [16; 3]);
    fs::remove_file(root.join("gfx/tilesets/landmark_test.pal")).unwrap();
    assert_eq!(color(&doc, &ClassicGraphicsOptions::default()), [8; 3]);
    fs::remove_file(root.join("gfx/tilesets/demo.pal")).unwrap();
    write(
        root,
        "gfx/tilesets/roofs.pal",
        "\tRGB 0,0,0, 0,0,0, 0,0,0, 0,0,0\n\tRGB 1,2,3, 4,5,6, 7,8,9, 10,11,12\n",
    );
    assert_eq!(color(&doc, &ClassicGraphicsOptions::default()), [8, 16, 24]);
    assert_eq!(
        color(
            &doc,
            &ClassicGraphicsOptions {
                palette: Some(PaletteSet::Nite),
                ..Default::default()
            }
        ),
        [57, 66, 74]
    );
    let second = tempfile::tempdir().unwrap();
    let other_doc = setup(second.path(), "TOWN", "PALETTE_AUTO", 0);
    assert_eq!(
        color(&other_doc, &ClassicGraphicsOptions::default()),
        PaletteBank::default().colors(PaletteSet::Day)[6][2]
    );
}

#[test]
fn project_configuration_maps_evening_and_roofs_independently() {
    use polished_map_project::{MapPalettePlan, PaletteDocument};
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(
        root,
        "polished-map.cfg",
        r#"{
        "version":1,
        "background_sets":["morn","nite","day","custom","indoor"],
        "roof_sets":["custom","nite","day"],
        "paths":{"background":"colors/base.pal","roofs":"colors/roof.pal"}
    }"#,
    );
    let doc = setup(root, "TOWN", "PALETTE_AUTO", 1);
    let table: String = (1..=5)
        .map(|n| format!("\tRGB {n}, 0, 0\n").repeat(32))
        .collect();
    write(root, "colors/base.pal", &table);
    write(
        root,
        "colors/roof.pal",
        "\tRGB 0,0,0\n".repeat(6)
            + "\tRGB 0,31,0, 0,12,0\n\tRGB 0,6,0, 0,3,0\n\tRGB 0,1,0, 0,2,0\n",
    );
    let options = ClassicGraphicsOptions {
        palette: Some(PaletteSet::Custom),
        ..Default::default()
    };
    let mut plan = MapPalettePlan::for_map(&doc, "demo", &options).unwrap();
    let mut colors = PaletteDocument::default();
    let dark = colors.bank().colors(PaletteSet::Darkness).to_owned();
    while !plan.is_finished() {
        plan.advance(&mut colors, true).unwrap();
    }
    assert_eq!(colors.selected(), PaletteSet::Custom);
    assert_eq!(colors.bank().colors(PaletteSet::Custom)[0][1], [33, 0, 0]);
    assert_eq!(colors.bank().colors(PaletteSet::Custom)[6][2], [0, 255, 0]);
    assert_eq!(colors.bank().colors(PaletteSet::Nite)[6][2], [0, 49, 0]);
    assert_eq!(colors.bank().colors(PaletteSet::Day)[0][2], [24, 0, 0]);
    assert_eq!(colors.bank().colors(PaletteSet::Darkness), &dark);
    let snapshot = colors.clone();
    write(root, "colors/base.pal", &table[..table.len() / 5]);
    let mut plan = MapPalettePlan::for_map(&doc, "demo", &options).unwrap();
    assert!(
        plan.advance(&mut colors, true)
            .unwrap_err()
            .to_string()
            .contains("background_sets")
    );
    assert_eq!(colors.content_hash(), snapshot.content_hash());
}
