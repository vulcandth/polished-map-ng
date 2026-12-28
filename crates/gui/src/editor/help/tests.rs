use super::*;
use egui_kittest::{Harness, kittest::Queryable};

#[test]
fn rules_and_list_boundaries_have_readable_spacing_even_when_wrapped() {
    #[cfg(feature = "visual-tests")]
    let mut snapshots = egui_kittest::SnapshotResults::new();
    let block = |kind, text: &str| Block {
        platforms: vec![],
        kind,
        spans: vec![Span {
            text: text.into(),
            bold: false,
            italic: false,
            mono: false,
            small: false,
            link: None,
        }],
    };
    let blocks = [
        block(Kind::Paragraph, "Before rule"),
        block(Kind::Rule, ""),
        block(Kind::Paragraph, "After rule"),
        block(Kind::Bullet, "First item"),
        block(Kind::Bullet, "Second item"),
        block(
            Kind::Paragraph,
            "Following paragraph wraps in a narrow window without overlapping the list above it.",
        ),
    ];
    for width in [220.0, 540.0] {
        for dark in [false, true] {
            let mut h = Harness::builder()
                .with_size(Vec2::new(width, 440.0))
                .with_theme(if dark {
                    egui::Theme::Dark
                } else {
                    egui::Theme::Light
                })
                .build_ui(|ui| render_document(ui, &blocks, &Default::default()));
            h.run();
            let before = h.get_by_label("Before rule").rect();
            let after = h.get_by_label("After rule").rect();
            assert!(after.top() - before.bottom() >= 24.0);
            let first = h.get_by_label("First item").rect();
            let second = h.get_by_label("Second item").rect();
            let following = h.get_by_label(&blocks[5].spans[0].text).rect();
            assert!(following.top() - second.bottom() >= second.top() - first.bottom() + 8.0);
            assert!(following.bottom() < 440.0);
            #[cfg(feature = "visual-tests")]
            snapshots.add(h.try_snapshot(format!(
                "help-spacing-{width}-{}",
                if dark { "dark" } else { "light" }
            )));
        }
    }
    #[cfg(feature = "visual-tests")]
    snapshots.unwrap();
}

#[test]
fn current_guide_covers_both_storage_models_and_retains_attribution() {
    let text = document()
        .iter()
        .flat_map(|b| &b.spans)
        .map(|s| s.text.as_str())
        .collect::<String>();
    for phrase in [
        "Polished Map NG",
        "vulcandth",
        "Copyright © 2021 Rangi",
        "Rust and egui/eframe",
        ".blk and .ablk",
        "classic",
        "attributed",
        "Ctrl+Shift+0-9",
        "Tools → Change Tileset",
        "File → Save As",
        "File → Print Blockset",
        "File → Export Tilemap",
        "Help → Check for Updates",
        "Data → Export Palettes",
        "View → Mark Unused Blocks",
        "View → Mark Unused Tiles",
        "Blocks on Right",
        "Monochrome is detected automatically",
    ] {
        assert!(text.contains(phrase), "missing {phrase}");
    }
    for obsolete in [
        "implemented with C++",
        "Run install.bat",
        "Workspace →",
        "unified development is in progress",
        "polishedmap-plusplus",
        "PROGRAM_",
        "DIR_SEP",
    ] {
        assert!(!text.contains(obsolete), "obsolete {obsolete}");
    }
    let links: Vec<_> = document()
        .iter()
        .flat_map(|b| &b.spans)
        .filter_map(|s| s.link.as_deref())
        .collect();
    assert!(links.contains(&"https://github.com/Rangi42/polished-map"));
    assert!(links.contains(&"https://github.com/vulcandth/polished-map-ng"));
    assert!(links.iter().all(|url| url.starts_with("https://")));
}

#[test]
fn help_uses_the_same_title_for_all_documents() {
    let mut help = HelpWindow::default();
    help.open();
    assert_eq!(
        help.companion()
            .builder(Rect::ZERO, Vec2::ZERO)
            .title
            .as_deref(),
        Some("Polished Map NG Help")
    );
}

#[cfg(windows)]
#[test]
fn help_caption_follows_editor_theme_when_opened_or_reopened() {
    use egui_winit::{create_winit_window_attributes, winit::window::Theme};
    let ctx = egui::Context::default();
    let mut help = HelpWindow::default();
    for (theme, caption) in [
        (egui::Theme::Light, Theme::Light),
        (egui::Theme::Dark, Theme::Dark),
    ] {
        ctx.set_theme(theme);
        help.open();
        let attrs =
            create_winit_window_attributes(&ctx, help.companion().builder(Rect::ZERO, Vec2::ZERO));
        assert_eq!(attrs.preferred_theme, Some(caption));
        assert!(attrs.resizable);
    }
}

#[test]
fn native_window_builder_uses_source_size_offset_and_reopen_position() {
    let mut help = HelpWindow::default();
    help.open();
    let builder = help.companion().builder(
        Rect::from_min_size(Pos2::new(100.0, 200.0), Vec2::new(900.0, 650.0)),
        Vec2::new(0.0, 32.0),
    );
    assert_eq!(builder.inner_size, Some(Vec2::new(700.0, 500.0)));
    assert_eq!(builder.position, Some(Pos2::new(148.0, 248.0)));
    assert_eq!(builder.active, Some(true));
    assert_eq!(builder.resizable, Some(true));
    assert_eq!(builder.min_inner_size, Some(Vec2::new(300., 180.)));
    help.reposition = false;
    help.native_size = Vec2::new(820.0, 620.0);
    assert!(
        help.companion()
            .builder(Rect::ZERO, Vec2::ZERO)
            .position
            .is_none()
    );
    assert!(
        help.companion()
            .builder(Rect::ZERO, Vec2::ZERO)
            .inner_size
            .is_none()
    );
    help.open();
    assert!(help.reposition && help.reset_scroll);
    assert_eq!(
        help.companion().builder(Rect::ZERO, Vec2::ZERO).inner_size,
        Some(Vec2::new(820.0, 620.0))
    );
}

#[test]
fn help_geometry_scrolling_links_and_close_without_a_native_window() {
    // Use the Windows example from the report for identical screenshots
    // across hosts. All three guides have independent content checks.
    let blocks = document_for("windows");
    let mut help = HelpWindow {
        ..Default::default()
    };
    help.open();
    let mut h = Harness::builder()
        .with_size(Vec2::new(700.0, 500.0))
        .with_context_setup(|ctx| {
            fonts::install_bundled(ctx);
            widgets::configure(ctx);
        })
        .with_theme(egui::Theme::Light)
        .build_ui_state(
            |ui, state: &mut HelpWindow| state.content(ui, &blocks),
            help,
        );
    h.run();
    let area = h.state().bounds;
    let ok = h.get_by_label("OK").rect();
    assert_eq!(ok.size(), Vec2::new(80.0, 22.0));
    assert_eq!(area.right() - ok.right(), 10.0);
    assert_eq!(area.bottom() - ok.bottom(), 10.0);
    assert_eq!(h.state().scroll, 0.0);
    h.set_size(Vec2::new(820.0, 620.0));
    h.run();
    let area = h.state().bounds;
    let ok = h.get_by_label("OK").rect();
    assert_eq!(area.right() - ok.right(), 10.0);
    assert_eq!(area.bottom() - ok.bottom(), 10.0);
    h.set_size(Vec2::new(700.0, 500.0));
    h.run();
    h.remove_cursor();
    h.run();
    #[cfg(feature = "visual-tests")]
    h.snapshot("help-document-top");
    h.get_by_role_and_label(
        egui::Role::Link,
        "https://github.com/vulcandth/polished-map-ng",
    )
    .click();
    let mut links = Vec::new();
    for _ in 0..4 {
        h.step();
        for command in &h.output().platform_output.commands {
            if let egui::OutputCommand::OpenUrl(url) = command {
                links.push(url.url.clone());
            }
        }
    }
    assert_eq!(links, ["https://github.com/vulcandth/polished-map-ng"]);
    h.hover_at(area.center());
    h.run();
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        delta: Vec2::new(0.0, -100000.0),
        modifiers: egui::Modifiers::NONE,
    });
    // Egui's smooth wheel animation needs more frames for this end-of-document jump.
    h.run_steps(8);
    h.run();
    assert!(h.state().scroll > 500.0);
    h.remove_cursor();
    h.run();
    #[cfg(feature = "visual-tests")]
    h.snapshot("help-document-bottom");
    h.get_by_label("OK").click();
    h.run();
    assert!(!h.state().open);
    h.state_mut().open();
    h.run();
    assert_eq!(h.state().scroll, 0.0);
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(!h.state().open);
}

#[test]
fn menu_f1_and_nonmodal_help_preserve_editor_state_and_modal_guards() {
    let (dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
    h.get_by_label("Help").click();
    h.run();
    h.get_by_role_and_label(egui::Role::MenuItem, "Help")
        .click();
    h.run();
    assert!(h.state().help_window.open);
    // Help is not included in the editor's modal guard: controls outside its
    // embedded test window and the native parent remain usable.
    h.get_by_label("View").click();
    h.run();
    h.get_by_role_and_label(egui::Role::CheckBox, "Grid")
        .click();
    h.run();
    assert!(!h.state().grid && h.state().help_window.open);
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(!h.state().help_window.open);
    h.key_press(egui::Key::F1);
    h.run();
    assert!(h.state().help_window.open);
    h.get_by_label("Close window").click();
    h.run();
    assert!(!h.state().help_window.open);
    h.state_mut().prepare_resize();
    h.run();
    h.key_press(egui::Key::F1);
    h.run();
    assert!(!h.state().help_window.open);
    h.get_by_label("Cancel").click();
    h.run();
    assert!(!h.state().is_modified());
    assert_eq!(
        std::fs::read(dir.path().join("Map.2x1.blk")).unwrap(),
        [0, 1]
    );
    h.state_mut().close_map();
    h.key_press(egui::Key::F1);
    h.run();
    assert!(h.state().help_window.open);
}

#[test]
fn platform_shortcuts_and_launch_instructions_match_the_displayed_document() {
    for platform in ["windows", "linux", "macos"] {
        let blocks = document_for(platform);
        let text: String = blocks
            .iter()
            .flat_map(|b| &b.spans)
            .map(|s| s.text.as_str())
            .collect();
        let mac = platform == "macos";
        assert!(!text.contains("{{"));
        assert!(text.contains("Ctrl+0-9"));
        let command = if mac { "Command" } else { "Ctrl" };
        for action in [
            ", left-click and drag",
            " and left-click a block to replace",
            " and left-click a pixel to replace",
            " and left-click to place a contiguous",
        ] {
            assert!(text.contains(&format!("Hold {command}{action}")));
        }
        assert!(text.contains("Shift and right-click a block"));
        assert_eq!(text.contains("Hold Ctrl"), !mac);
        assert!(text.contains(&format!("Events mode ({command}+Shift+E")));
        assert!(text.contains(if mac { "Option+X" } else { "Alt+X" }));
        let prefix = if mac { "Shift+Command+" } else { "Ctrl+Shift+" };
        for (key, noun) in [("T", "tilesets"), ("F", "roofs")] {
            assert!(text.contains(&format!("{prefix}{key} to change {noun}")));
        }
        assert_eq!(text.contains("Ctrl+H"), !mac);
        assert_eq!(text.contains("Command+H"), mac);
        assert_eq!(text.contains("Command+Q"), mac);
        assert_eq!(text.contains("Command+period"), mac);
        assert_eq!(text.contains("Alt+F4"), !mac);
        assert!(text.contains(if mac { "Shift+Command+Z" } else { "Ctrl+Y" }));
        assert!(text.contains(if mac { "Control+Command+F" } else { "F11" }));
        assert!(text.contains(&format!("{command}+Plus")));
        assert!(text.contains(&format!("{command}+Minus")));
        assert!(!text.contains(&format!("Zoom ({command}+=)")));
        assert!(text.contains(if mac { "Command+3" } else { "Ctrl+Shift+3" }));
        assert!(text.contains(if mac { "Command+4" } else { "Ctrl+Shift+4" }));
        assert_eq!(text.contains("File Explorer"), platform == "windows");
        assert_eq!(text.contains(".exe"), platform == "windows");
        assert_eq!(text.contains("NG.app"), mac);
        assert!(blocks[1].spans[0].text.starts_with(if mac {
            "Press Command+F"
        } else {
            "Press Ctrl+F"
        }));
    }
}

#[test]
fn help_wrap_width_stays_fixed_across_frames_and_resizes() {
    for scale in [1., 1.25, 1.5, 1.75, 2.] {
        let mut help = HelpWindow::default();
        help.open();
        let mut h = Harness::builder()
            .with_size(Vec2::new(700., 500.))
            .with_pixels_per_point(scale)
            .with_context_setup(fonts::install_bundled)
            .build_ui_state(
                |ui, state: &mut HelpWindow| state.content(ui, document()),
                help,
            );
        for width in [701., 397., 820.] {
            h.set_size(Vec2::new(width, 500.));
            h.run();
            let link = |h: &Harness<'_, HelpWindow>| {
                h.get_by_role_and_label(
                    egui::Role::Link,
                    "https://github.com/vulcandth/polished-map-ng",
                )
                .rect()
            };
            let start = link(&h);
            for i in 0..8 {
                h.hover_at(Pos2::new(
                    if i % 2 == 0 { width - 18. } else { width / 2. },
                    100.,
                ));
                h.step();
                assert_eq!(link(&h), start);
            }
            h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F);
            h.run();
            let with_search = link(&h);
            assert_eq!(with_search.width(), start.width());
            h.key_press(egui::Key::Escape);
            h.run();
            assert!(h.state().open);
        }
    }
}

#[cfg(feature = "visual-tests")]
#[test]
fn help_paints_native_margins_and_footer_in_both_themes() {
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let mut help = HelpWindow::default();
        let mut h = Harness::builder()
            .with_size(Vec2::new(700.0, 500.0))
            .with_theme(theme)
            .with_context_setup(fonts::install_bundled)
            .build_ui(|ui| {
                ui.painter()
                    .rect_filled(ui.max_rect(), 0.0, egui::Color32::RED);
                help.content(ui, document());
            });
        h.run();
        let panel = h.ctx.global_style().visuals.panel_fill.to_array();
        let image = h.render().unwrap();
        for (x, y) in [(12, 45), (250, 470)] {
            assert_eq!(image.get_pixel(x, y).0, panel);
        }
    }
}
