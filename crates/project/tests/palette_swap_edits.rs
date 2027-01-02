//! An event edit and a palette edit must use the same source and the same save check.
use polished_map_core::{EventCommand, palette_swaps::SwapBounds};
use polished_map_project::{EventDocument, EventScript, ProjectError};
use std::fs;

const SOURCE: &str = concat!(
    "; café: 00, $0f\r\n",
    "\twarp_event  2,  3, TOWN, 1 ; before\r\n",
    "\tcallback MAPCALLBACK_CMDQUEUE, Setup\r\nSetup:\r\n",
    "\tusepaletteswap .List\r\n\tendcallback\r\n.List:\r\n",
    "\tpaletteswap 00, $0f ,  4,\t255, PAL_BG_WATER, NULL, Museum ; $0f\r\n",
    "\t; paletteswap 0,9,2,3,PAL_BG_RED,NULL,NULL\r\n",
    "\tpaletteswap $08, 12, 0, 4, PAL_BG_RED, PAL_BG_GREEN, NULL\r\n",
    "\tdb -1\r\n",
    "\twarp_event  1,  9, CITY, 2 ; after"
);
fn bounds(a: [u8; 4]) -> SwapBounds {
    SwapBounds::new(a).unwrap()
}

#[test]
fn bounds_change_only_the_requested_literals_and_share_the_script_save() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Map.asm");
    fs::write(&path, SOURCE).unwrap();
    let mut doc = EventDocument::open(&path).unwrap();
    let rows = doc.script().palette_swaps();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].line(), 8);
    assert_eq!(rows[1].line(), 10);
    assert_eq!(rows[0].slot_name(), "WATER");
    assert_eq!(rows[0].operands(), ["NULL", "Museum"]);
    let initial = [bounds([0, 15, 4, 255]), bounds([8, 12, 0, 4])];
    assert!(!doc.set_palette_swap_bounds(&initial).unwrap());
    assert!(doc.preview_save().unwrap().is_none());
    assert!(doc.set_palette_swap_bounds(&initial[..1]).is_err());
    assert_eq!(doc.script().render(), SOURCE);
    let next = [bounds([3, 26, 5, 255]), bounds([10, 13, 0, 4])];
    assert!(doc.set_palette_swap_bounds(&next).unwrap());
    assert!(doc.script().is_modified());
    assert!(!doc.script().events().is_modified());
    assert!(doc.preview_save().unwrap().is_some());
    let edited = SOURCE
        .replace("00, $0f ,  4", "03, $1a ,  5")
        .replace("$08, 12", "$0A, 13");
    assert_eq!(doc.script().render(), edited);
    assert_eq!(fs::read_to_string(&path).unwrap(), SOURCE);
    assert!(doc.set_palette_swap_bounds(&initial).unwrap());
    assert!(!doc.script().is_modified());
    assert_eq!(doc.script().render(), SOURCE);
    doc.set_palette_swap_bounds(&next).unwrap();
    doc.apply(&[
        EventCommand::Move {
            index: 0,
            x: 17,
            y: 10,
        },
        EventCommand::Move {
            index: 1,
            x: 16,
            y: 12,
        },
    ])
    .unwrap();
    let moved = |s: &str| {
        s.replace("  2,  3, TOWN", " 17, 10, TOWN")
            .replace("  1,  9, CITY", " 16, 12, CITY")
    };
    assert_eq!(doc.script().render(), moved(&edited));
    doc.save().unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), moved(&edited));
    assert!(!doc.script().is_modified());
    assert!(doc.preview_save().unwrap().is_none());
    assert!(!doc.set_palette_swap_bounds(&next).unwrap());
    assert!(doc.set_palette_swap_bounds(&initial).unwrap());
    assert!(doc.script().is_modified());
    doc.save().unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), moved(SOURCE));
    let reopened = doc.reload().unwrap();
    assert_eq!(reopened.script().palette_swaps()[1].bounds(), initial[1]);
    assert_eq!(reopened.script().events().entries()[0].definition().x, 17);
    doc.set_palette_swap_bounds(&next).unwrap();
    fs::write(&path, "a concurrent change").unwrap();
    assert!(matches!(doc.save(), Err(ProjectError::Conflict(_))));
    assert_eq!(fs::read_to_string(&path).unwrap(), "a concurrent change");
    assert!(doc.script().is_modified());
}

#[test]
fn unsupported_callbacks_cannot_change_and_do_not_block_event_edits() {
    for unsupported in [
        SOURCE.replace("usepaletteswap", "iftrue .Other\r\n\tusepaletteswap"),
        SOURCE.replace("$0f ,", "WIDTH ,"),
        SOURCE.replace("Museum ;", "Museum + 2 ;"),
        SOURCE.replace("$0f ,", "256 ,"),
        SOURCE.replace("$0f ,", "0 ,"),
        SOURCE.replace("  4,\t255", "  4,\t3"),
        SOURCE.replace("db -1", "db 0"),
    ] {
        let mut script = EventScript::parse(&unsupported).unwrap();
        assert!(script.palette_swaps().is_empty());
        assert!(
            script
                .set_palette_swap_bounds(&[bounds([0, 2, 0, 2])])
                .is_err()
        );
        assert_eq!(script.render(), unsupported);
        script
            .apply(&[EventCommand::Move {
                index: 1,
                x: 6,
                y: 7,
            }])
            .unwrap();
        assert_eq!(
            script.render(),
            unsupported.replace("  1,  9, CITY", "  6,  7, CITY")
        );
    }
}

#[test]
fn long_literal_padding_is_bounded_by_the_script_size() {
    let zeros = "0".repeat(70_000);
    let script_text = |start, end| {
        SOURCE.replace(
            "00, $0f ,  4",
            &format!("{zeros}{start}, ${zeros}{end} ,  4"),
        )
    };
    let mut script = EventScript::parse(&script_text(0, "f")).unwrap();
    script
        .set_palette_swap_bounds(&[bounds([2, 12, 4, 255]), bounds([8, 12, 0, 4])])
        .unwrap();
    assert_eq!(script.render(), script_text(2, "c"));
}

#[test]
fn an_edit_cannot_exceed_the_combined_source_limit() {
    let source = format!(
        "{SOURCE}\n;{}",
        " ".repeat(4 * 1024 * 1024 - SOURCE.len() - 2)
    );
    let mut script = EventScript::parse(&source).unwrap();
    let next = [bounds([0, 15, 104, 255]), bounds([8, 12, 0, 4])];
    assert!(script.set_palette_swap_bounds(&next).is_err());
    assert!(!script.is_modified());
    assert_eq!(script.render(), source);
    // One extra byte fits. The second edit needs one more.
    let mut script = EventScript::parse(&source[..source.len() - 1]).unwrap();
    let first = [bounds([0, 15, 14, 255]), bounds([8, 12, 0, 4])];
    assert!(script.set_palette_swap_bounds(&first).unwrap());
    assert!(
        script
            .apply(&[EventCommand::Move {
                index: 1,
                x: 106,
                y: 7
            }])
            .is_err()
    );
    assert_eq!(script.events().entries()[1].definition().x, 1);
    assert_eq!(script.palette_swaps()[0].bounds(), first[0]);
}

#[test]
#[ignore = "requires the pinned Polished Crystal palette revision"]
fn pinned_swaps_round_trip_without_changes_to_other_script_text() {
    let root = std::path::PathBuf::from(std::env::var_os("POLISHED_CRYSTAL_SWAPS").unwrap());
    let mut totals = (0, 0);
    for f in fs::read_dir(root.join("maps")).unwrap() {
        let path = f.unwrap().path();
        if path.extension().is_none_or(|s| s != "asm") {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        if !source.contains("usepaletteswap") {
            continue;
        }
        let mut script = EventScript::parse(&source).unwrap();
        let initial: Vec<_> = script
            .palette_swaps()
            .iter()
            .map(|area| area.bounds())
            .collect();
        assert!(!initial.is_empty());
        totals.0 += 1;
        totals.1 += initial.len();
        for index in 0..initial.len() {
            let mut next = initial.clone();
            next[index] = bounds([1, 254, 2, 255]);
            assert!(script.set_palette_swap_bounds(&next).unwrap());
            let edited = EventScript::parse(&script.render()).unwrap();
            assert!(edited.palette_swaps().iter().map(|a| a.bounds()).eq(next));
            assert!(script.set_palette_swap_bounds(&initial).unwrap());
            assert_eq!(script.render(), source);
            assert!(!script.is_modified());
        }
    }
    assert_eq!(totals, (22, 30));
}
