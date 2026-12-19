use super::*;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

#[test]
fn menubar_labels_have_six_point_side_padding_and_adjacent_menu_navigation() {
    for dark in [false, true] {
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
            let mut h = Harness::builder()
                .with_size(Vec2::new(400.0, 300.0))
                .with_pixels_per_point(scale)
                .with_theme(if dark {
                    egui::Theme::Dark
                } else {
                    egui::Theme::Light
                })
                .build_eframe(|cc| Editor::new(cc));
            h.run();
            let file = h.get_by_label("File").rect();
            let mut right = file.right();
            for title in ["Data", "Edit", "View", "Mode", "Tools", "Options", "Help"] {
                let rect = h.get_by_label(title).rect();
                assert!(
                    (rect.left() - right).abs() < 0.01,
                    "{title}: {} vs {right}",
                    rect.left()
                );
                right = rect.right();
            }
            let text_width = h
                .output()
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.text() == "File" => Some(t.galley.size().x),
                    _ => None,
                })
                .unwrap();
            assert!((file.width() - text_width - 12.0).abs() < 1.0);
            h.get_by_label("File").click();
            h.run();
            assert!(h.query_by_label("Save Map").is_some());
            h.get_by_label("Data").hover();
            h.run();
            assert!(h.query_by_label("Load Event Script…").is_some());
            h.key_press(egui::Key::Escape);
            h.run();
            assert!(h.query_by_label("Load Event Script…").is_none());
        }
    }
}

#[test]
fn palettes_stays_highlighted_while_the_pointer_is_over_day() {
    for (theme, highlight) in [
        (egui::Theme::Light, Color32::from_rgb(61, 123, 187)),
        (egui::Theme::Dark, Color32::from_gray(214)),
    ] {
        let mut h = Harness::builder()
            .with_size(Vec2::new(800.0, 600.0))
            .build_eframe(|cc| Editor::new(cc));
        h.state_mut().dark = theme == egui::Theme::Dark;
        h.ctx.set_theme(theme);
        h.run();
        h.get_by_label("View").click();
        h.run();
        h.get_by_label("Palettes").hover();
        h.run();
        h.get_by_role_and_label(egui::Role::RadioButton, "Day")
            .hover();
        h.run();
        let parent = h.get_by_label("Palettes").rect().center();
        assert!(h.output().shapes.iter().any(|s| matches!(&s.shape,
            egui::Shape::Rect(r) if r.rect.contains(parent) && r.fill == highlight)));
        h.get_by_role_and_label(egui::Role::RadioButton, "Day")
            .click();
        h.run();
        assert!(h.query_by_label("Palettes").is_none());
    }
}

#[test]
fn minimum_window_width_keeps_every_menu_reachable() {
    let mut h = Harness::builder()
        .with_size(Vec2::new(335.0, 262.0))
        .build_eframe(|cc| Editor::new(cc));
    h.run();
    let help = h.get_by_label("Help").rect();
    assert!(help.right() <= 335.0, "{help:?}");
    h.get_by_label("Help").click();
    h.run();
    h.get_by_role_and_label(egui::Role::MenuItem, "About")
        .click();
    h.run();
    assert!(h.state().about.is_some());
}

#[test]
fn released_alt_in_the_same_native_frame_still_opens_both_profile_menus() {
    for attributed in [false, true] {
        let mut h = Harness::builder()
            .with_size(Vec2::new(800.0, 600.0))
            .build_eframe(move |cc| {
                if attributed {
                    Editor::with_attributed_palettes(cc)
                } else {
                    Editor::new(cc)
                }
            });
        // SendInput/native event queues can deliver the entire chord between
        // frames. The pressed event retains Alt even though current modifiers
        // are already empty when the editor processes the frame.
        for (modifiers, opens) in [
            (egui::Modifiers::NONE, false),
            (egui::Modifiers::CTRL | egui::Modifiers::ALT, false),
            (egui::Modifiers::COMMAND | egui::Modifiers::ALT, false),
            (egui::Modifiers::ALT | egui::Modifiers::SHIFT, true),
            (egui::Modifiers::ALT, true),
        ] {
            h.input_mut().events.extend([
                egui::Event::ModifiersChanged(modifiers),
                egui::Event::Key {
                    key: egui::Key::F,
                    physical_key: Some(egui::Key::F),
                    pressed: true,
                    repeat: false,
                    modifiers,
                },
                egui::Event::Key {
                    key: egui::Key::F,
                    physical_key: Some(egui::Key::F),
                    pressed: false,
                    repeat: false,
                    modifiers,
                },
                egui::Event::ModifiersChanged(egui::Modifiers::NONE),
            ]);
            h.run();
            assert_eq!(
                h.query_by_label("Save Map").is_some(),
                opens,
                "attributed={attributed}, {modifiers:?}"
            );
            h.key_press(egui::Key::Escape);
            h.run();
        }
    }
}

#[test]
fn mac_option_mnemonic_text_does_not_edit_the_previous_focused_field() {
    let mut h = Harness::builder()
        .with_size(Vec2::new(800.0, 600.0))
        .build_ui_state(
            |ui, text: &mut String| {
                begin(ui.ctx());
                egui::MenuBar::new().config(config()).ui(ui, |ui| {
                    menu(ui, "File", |ui| {
                        action(ui, false, "Save");
                    });
                });
                ui.add(egui::TextEdit::singleline(text).hint_text("Editor value"));
            },
            "unchanged".to_owned(),
        );
    h.get_by_role(egui::Role::TextInput).focus();
    h.run();
    // macOS Option+F reports the physical F key and the printable character ƒ.
    // Queue both in the same native input frame (harness key helpers otherwise
    // run after the raw input, which would type ƒ before pressing Option+F).
    h.input_mut().events.extend([
        egui::Event::ModifiersChanged(egui::Modifiers::ALT),
        egui::Event::Key {
            key: egui::Key::F,
            physical_key: Some(egui::Key::F),
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::ALT,
        },
        egui::Event::Text("ƒ".into()),
    ]);
    h.run();
    assert_eq!(h.state(), "unchanged");
    assert!(h.query_by_label("Save").is_some());
    h.input_mut().events.extend([
        egui::Event::ModifiersChanged(egui::Modifiers::NONE),
        egui::Event::Text("q".into()),
    ]);
    h.run();
    assert_eq!(
        h.state(),
        "unchanged",
        "the menu takes focus from the editor"
    );
}

#[test]
fn recent_filename_mnemonics_skip_escaped_ampersands_and_accept_unicode() {
    let mut h = Harness::builder()
        .with_size(Vec2::new(800.0, 600.0))
        .build_ui_state(
            |ui, chosen: &mut bool| {
                begin(ui.ctx());
                egui::MenuBar::new().config(config()).ui(ui, |ui| {
                    menu(ui, "File", |ui| {
                        let entries = [Spec::recent("Town&&Road&é.blk", "", false)];
                        submenu_with(ui, "Open Recent", &entries, |ui| {
                            if action(ui, true, entries[0].name) {
                                *chosen = true;
                            }
                        });
                    });
                });
            },
            false,
        );
    h.key_combination_modifiers(egui::Modifiers::ALT, &[egui::Key::F]);
    h.run();
    h.get_by_label("Open Recent").click();
    h.run();
    h.key_press(egui::Key::R);
    h.run();
    assert!(!h.state());
    h.input_mut().events.push(egui::Event::Text("é".into()));
    h.run();
    assert!(*h.state());
}

#[test]
fn mnemonics_open_switch_activate_and_respect_modal_and_disabled_state() {
    let mut h = Harness::builder()
        .with_size(Vec2::new(800.0, 600.0))
        .build_eframe(|cc| Editor::new(cc));
    for (key, item) in [
        (egui::Key::F, "Save Map"),
        (egui::Key::D, "Unload Event Script"),
        (egui::Key::E, "Undo"),
        (egui::Key::V, "Dark Theme"),
        (egui::Key::M, "Switch Mode"),
        (egui::Key::T, "Resize Map…"),
        (egui::Key::O, "Tile Priority"),
        (egui::Key::H, "About"),
    ] {
        h.key_combination_modifiers(egui::Modifiers::ALT, &[key]);
        h.run();
        assert!(h.get_all_by_label(item).count() > 0, "Alt+{key:?}");
    }
    h.key_press(egui::Key::A);
    h.run();
    assert!(h.state().about.is_some());
    h.key_combination_modifiers(egui::Modifiers::ALT, &[egui::Key::F]);
    h.run();
    assert!(h.query_by_label("Save Map").is_none());
    h.key_press(egui::Key::Escape);
    h.run();
    h.key_combination_modifiers(egui::Modifiers::ALT, &[egui::Key::F]);
    h.run();
    h.key_press(egui::Key::S);
    h.run();
    assert!(
        h.query_by_label("Save Map").is_some(),
        "disabled Save cannot activate"
    );
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.query_by_label("Save Map").is_none());
}

#[test]
fn mnemonics_enter_submenu_and_select_child_without_activating_parent() {
    let mut h = Harness::builder()
        .with_size(Vec2::new(800.0, 600.0))
        .build_eframe(|cc| Editor::new(cc));
    h.key_combination_modifiers(egui::Modifiers::ALT, &[egui::Key::V]);
    h.run();
    h.key_press(egui::Key::L);
    h.run();
    assert!(h.query_by_label("Night").is_some());
    // K selects the Dark palette.
    h.key_press(egui::Key::K);
    h.run();
    assert_eq!(
        h.state().palette_document().selected(),
        polished_map_core::PaletteSet::Darkness
    );
    assert!(h.query_by_label("Show Warp IDs").is_none());
}

#[test]
fn held_alt_prefers_open_items_and_submenus_fall_back_to_the_parent() {
    let mut h = Harness::builder()
        .with_size(Vec2::new(800.0, 600.0))
        .build_eframe(|cc| Editor::new(cc));
    h.key_combination_modifiers(egui::Modifiers::ALT, &[egui::Key::V]);
    h.run();
    // Alt+T toggles the View checkbox, not the top-level Tools menu.
    h.key_combination_modifiers(egui::Modifiers::ALT, &[egui::Key::T]);
    h.run();
    assert!(h.state().dark);
    assert!(h.query_by_label("Resize Map…").is_none());
    h.key_combination_modifiers(egui::Modifiers::ALT, &[egui::Key::V]);
    h.run();
    h.key_press(egui::Key::L);
    h.run();
    assert!(h.query_by_label("Night").is_some());
    // Palettes has no Z: search its parent and toggle map zoom.
    h.key_press(egui::Key::Z);
    h.run();
    assert!(h.state().zoom.enlarged());
    h.key_combination_modifiers(egui::Modifiers::ALT, &[egui::Key::V]);
    h.run();
    h.key_press(egui::Key::L);
    h.run();
    h.key_combination_modifiers(egui::Modifiers::ALT, &[egui::Key::N]);
    h.run();
    assert_eq!(
        h.state().palette_document().selected(),
        polished_map_core::PaletteSet::Nite
    );
    assert!(h.query_by_label("Show Warp IDs").is_none());
    // Closing the popup must invalidate cached mnemonic rows.
    h.key_press(egui::Key::D);
    h.run();
    assert_eq!(
        h.state().palette_document().selected(),
        polished_map_core::PaletteSet::Nite
    );
}

#[cfg(feature = "visual-tests")]
#[test]
fn popup_panels_and_reviewed_divider_gaps_are_pixel_aligned_at_both_scales() {
    for dark in [false, true] {
        for size in [12.0, 13.0] {
            for dpi in [1_u32, 2] {
                let mut h = Harness::builder()
                    .with_size(Vec2::new(800.0, 600.0))
                    .with_pixels_per_point(dpi as f32)
                    .with_theme(if dark {
                        egui::Theme::Dark
                    } else {
                        egui::Theme::Light
                    })
                    .with_context_setup(move |ctx| fonts::test_control_size(ctx, size))
                    .build_eframe(|cc| Editor::new(cc));
                h.state_mut().dark = dark;
                let check = |h: &mut Harness<'_, Editor>, group: &str| {
                    h.remove_cursor();
                    h.run();
                    let items = specs::group(group);
                    let role = |item: &Spec<'_>| match item.mark {
                        Mark::Check => egui::Role::CheckBox,
                        Mark::Radio => egui::Role::RadioButton,
                        Mark::Blank | Mark::Submenu => egui::Role::MenuItem,
                    };
                    let first_item = items.first().unwrap();
                    let last_item = items.last().unwrap();
                    let first = h
                        .get_by_role_and_label(role(first_item), first_item.name)
                        .rect();
                    let last = h
                        .get_by_role_and_label(role(last_item), last_item.name)
                        .rect();
                    let bounds = Rect::from_min_max(
                        first.min - Vec2::splat(1.0),
                        last.max + Vec2::splat(1.0),
                    );
                    let image = h.render().unwrap();
                    let pixel = |x: f32, y: f32, gray: u8| {
                        // Verify every physical pixel in the source logical pixel,
                        // including the outer edge at 2× (no half-pixel strokes).
                        for dx in 0..dpi {
                            for dy in 0..dpi {
                                assert_eq!(
                                    image
                                        .get_pixel(
                                            (x * dpi as f32) as u32 + dx,
                                            (y * dpi as f32) as u32 + dy
                                        )
                                        .0,
                                    [gray, gray, gray, 255],
                                    "{group}, dark={dark}, font={size}, dpi={dpi}, ({x},{y})"
                                );
                            }
                        }
                    };
                    let style = h.ctx.style_of(if dark {
                        egui::Theme::Dark
                    } else {
                        egui::Theme::Light
                    });
                    let border = style.visuals.widgets.noninteractive.bg_stroke.color.r();
                    pixel(bounds.left(), bounds.top() + 2.0, border);
                    pixel(bounds.right() - 1.0, bounds.top() + 2.0, border);
                    pixel(bounds.left() + 2.0, bounds.bottom() - 1.0, border);
                    for item in items.iter().filter(|item| item.divider) {
                        let role = match item.mark {
                            Mark::Check => egui::Role::CheckBox,
                            Mark::Radio => egui::Role::RadioButton,
                            Mark::Blank | Mark::Submenu => egui::Role::MenuItem,
                        };
                        let row = h.get_by_role_and_label(role, item.name).rect();
                        let (upper, lower) = if dark { (56, 116) } else { (186, 218) };
                        // The row's own trailing padding also contributes to
                        // the visible space. Place the bevel two points into
                        // the gap to center it between adjacent row contents.
                        for column in 3..row.width() as u32 - 3 {
                            let x = row.left() + column as f32;
                            pixel(x, row.bottom() + 2.0, upper);
                            pixel(x, row.bottom() + 3.0, lower);
                        }
                        pixel(
                            row.left() + 2.0,
                            row.bottom() + 2.0,
                            style.visuals.window_fill.r(),
                        );
                    }
                };
                h.get_by_label("File").click();
                h.run();
                check(&mut h, "File");
                h.key_press(egui::Key::Escape);
                h.run();
                h.get_by_label("View").click();
                h.run();
                check(&mut h, "View");
            }
        }
    }
}

#[test]
fn original_width_and_height_vectors() {
    let metrics = Metrics::measured(
        &[
            (Vec2::new(100.0, 16.0), false, Vec2::new(29.0, 12.0)),
            (Vec2::new(110.0, 15.0), true, Vec2::ZERO),
            (Vec2::new(75.0, 14.0), false, Vec2::new(60.0, 20.0)),
        ],
        20.0,
    );
    assert_eq!(metrics.width, 213.0);
    assert_eq!(metrics.row, 20.0);
    assert_eq!(metrics.height(), 61.0);
    assert_eq!(metrics.key_width, 20.0);
    let radio = Metrics::measured(&[(Vec2::new(80.0, 15.0), false, Vec2::ZERO)], 100.0);
    assert_eq!(radio.width, 112.0);
    assert_eq!(radio.row, 19.0);
    assert_eq!(radio.height(), 20.0);
}

#[test]
fn shortcut_columns_keep_shift_command_and_function_keys() {
    for (source, windows, mac) in [
        ("CS+S", ("Ctrl+Shift+", "S"), ("⇧⌘", "S")),
        (
            commands::CHANGE_TILESET.shortcut.for_host(false),
            ("Ctrl+Shift+", "T"),
            ("⇧⌘", "T"),
        ),
        (
            commands::CHANGE_ROOF.shortcut.for_host(false),
            ("Ctrl+Shift+", "F"),
            ("⇧⌘", "F"),
        ),
        ("C+=", ("Ctrl+", "="), ("⌘", "=")),
        ("C++", ("Ctrl+", "+"), ("⌘", "+")),
        ("A+F4", ("Alt+", "F4"), ("⌥", "F4")),
        ("F11", ("", "F11"), ("", "F11")),
    ] {
        assert_eq!(
            shortcut_parts(source, false),
            (windows.0.into(), windows.1.into())
        );
        assert_eq!(shortcut_parts(source, true), (mac.0.into(), mac.1.into()));
    }
}

#[test]
fn popup_rows_reserve_images_and_align_shortcuts_at_both_font_sizes_and_dpi_scales() {
    for size in [12.0, 13.0] {
        for dpi in [1.0, 2.0] {
            let mut h = Harness::builder()
                .with_size(Vec2::new(800.0, 600.0))
                .with_pixels_per_point(dpi)
                .with_context_setup(move |ctx| fonts::test_control_size(ctx, size))
                .build_eframe(|cc| Editor::new(cc));
            h.get_by_label("File").click();
            h.remove_cursor();
            h.run();
            let mut previous: Option<Rect> = None;
            let mut previous_divider = false;
            let mut width: Option<f32> = None;
            for item in specs::group("File") {
                let node = h.get_by_role_and_label(egui::Role::MenuItem, item.name);
                let rect = node.rect();
                if let Some(previous) = previous {
                    assert_eq!(
                        rect.top(),
                        previous.bottom()
                            + if previous_divider {
                                SEPARATOR_HEIGHT
                            } else {
                                0.0
                            }
                    );
                }
                if let Some(width) = width {
                    assert_eq!(rect.width(), width);
                }
                assert_eq!(rect.height(), if item.name == "Exit" { 19.0 } else { 20.0 });
                previous = Some(rect);
                previous_divider = item.divider;
                width = Some(rect.width());
            }
            assert_eq!(
                h.get_by_role_and_label(egui::Role::MenuItem, "Save As…")
                    .accesskit_node()
                    .data()
                    .keyboard_shortcut(),
                Some("Ctrl+Shift+S")
            );

            // Text paint positions are checked independently of widget bounds.
            let mut key_x = Vec::new();
            for shape in &h.output().shapes {
                // Inspect popup text independently of the separate toolbar layer.
                if shape.clip_rect.height() <= geometry::TOOLBAR_HEIGHT {
                    continue;
                }
                if let egui::Shape::Text(text) = &shape.shape {
                    if ["N", "O", "W", "S", "P", "F4"].contains(&text.galley.text()) {
                        key_x.push(text.pos.x);
                    }
                    if text.galley.text() == " Open...         " {
                        let button = h
                            .get_by_role_and_label(egui::Role::MenuItem, "Open…")
                            .rect();
                        assert_eq!(text.pos.x - button.left(), 19.0);
                    }
                }
            }
            assert_eq!(key_x.len(), 7);
            assert!(key_x.iter().all(|x| *x == key_x[0]));
        }
    }
}

#[test]
fn unix_and_mac_menus_have_glyphs_checked_state_and_keyboard_submenus() {
    #[cfg(feature = "visual-tests")]
    let mut snapshots = egui_kittest::SnapshotResults::new();
    for (mac, dark, dpi, _name) in [
        (false, true, 2.0, "popup-unix-dark-2x"),
        (true, false, 1.0, "popup-mac-shortcuts"),
    ] {
        let mut h = Harness::builder()
            .with_size(Vec2::new(800.0, 600.0))
            .with_pixels_per_point(dpi)
            .with_theme(if dark {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            })
            .with_os(if mac {
                egui::os::OperatingSystem::Mac
            } else {
                egui::os::OperatingSystem::Nix
            })
            .with_context_setup(move |ctx| {
                fonts::test_control_size(ctx, 13.0);
            })
            .build_eframe(|cc| Editor::new(cc));
        h.state_mut().dark = dark;
        h.run();
        if mac {
            assert!(
                h.ctx
                    .fonts_mut(|fonts| fonts.has_glyphs(&fonts::symbol_font(13.0), "⇧⌥⌘^"))
            );
        }
        h.get_by_label("View").click();
        h.remove_cursor();
        h.run();
        assert_eq!(
            h.get_by_label("Full Screen")
                .accesskit_node()
                .data()
                .keyboard_shortcut(),
            Some(if mac { "⌃⌘F" } else { "F11" })
        );
        assert_eq!(
            h.get_by_label("Show Warp IDs")
                .accesskit_node()
                .data()
                .keyboard_shortcut(),
            Some(if mac { "⇧⌘3" } else { "Ctrl+Shift+3" })
        );
        assert!(
            h.get_by_role_and_label(egui::Role::CheckBox, "Show Priority")
                .accesskit_node()
                .is_disabled()
        );
        #[cfg(feature = "visual-tests")]
        snapshots.add(h.try_snapshot(_name));
        h.get_by_label("Palettes").focus();
        h.run();
        h.key_press(egui::Key::ArrowRight);
        h.run();
        assert_eq!(
            h.get_by_role_and_label(egui::Role::RadioButton, "Day")
                .accesskit_node()
                .toggled(),
            Some(egui::accesskit::Toggled::True)
        );
        h.get_by_role_and_label(egui::Role::RadioButton, "Night")
            .focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        assert_eq!(
            h.state().palette_document().selected(),
            polished_map_core::PaletteSet::Nite
        );
        assert!(h.query_by_label("Show Warp IDs").is_none());
    }
    #[cfg(feature = "visual-tests")]
    snapshots.unwrap();
}

#[test]
fn keyboard_menu_activation_opens_about_without_dismissing_it_in_the_same_frame() {
    let mut h = Harness::builder()
        .with_size(Vec2::new(800.0, 600.0))
        .build_eframe(|cc| Editor::new(cc));
    h.get_by_label("Help").click();
    h.run();
    h.get_by_role_and_label(egui::Role::MenuItem, "About")
        .focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(h.state().about.is_some());
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.state().about.is_none());
}

#[test]
fn recent_labels_keep_literal_ellipsis_and_duplicate_names_have_distinct_rows() {
    let mut h = Harness::builder()
        .with_size(Vec2::new(500.0, 300.0))
        .build_ui_state(
            |ui, chosen: &mut Option<usize>| {
                let items = [
                    Spec::recent("Town…&.blk", "A+1", false),
                    Spec::recent("Town…&.blk", "A+2", true),
                    Spec::recent("Clear Recent", "", false),
                ];
                scope(ui, "", &items, |ui| {
                    for i in 0..items.len() {
                        if row_at(ui, true, i, None).clicked() {
                            *chosen = Some(i);
                        }
                    }
                });
            },
            None,
        );
    let rows: Vec<_> = h
        .get_all_by_role_and_label(egui::Role::MenuItem, "Town…&.blk")
        .collect();
    assert_eq!(rows.len(), 2);
    assert_ne!(rows[0].rect(), rows[1].rect());
    assert_eq!(
        rows[1].accesskit_node().data().keyboard_shortcut(),
        Some("Alt+2")
    );
    rows[1].click();
    h.run();
    assert_eq!(*h.state(), Some(1));
    assert!(h.output().shapes.iter().any(|s| matches!(&s.shape,
        egui::Shape::Text(t) if t.galley.text() == " Town…&.blk         ")));
}

#[test]
fn popup_and_submenu_ignore_area_fade_without_affecting_parent() {
    let mut h = Harness::builder().build_ui(|ui| {
        ui.set_opacity(0.2);
        popup_scope(ui, "Options", specs::group("Options"), |menu| {
            assert_eq!(menu.opacity(), 1.);
            menu.set_opacity(0.3);
            popup_scope(menu, "", specs::group("Roof Palettes"), |child| {
                assert_eq!(child.opacity(), 1.);
            });
            assert_eq!(menu.opacity(), 0.3);
        });
        assert_eq!(ui.opacity(), 0.2);
    });
    h.run();
}

#[test]
fn usage_marks_and_sidebar_are_reachable_at_minimum_size() {
    let (_tmp, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
    h.set_size(Vec2::new(400., 300.));
    h.run();
    for (menu, label) in [
        ("View", "Mark Unused Blocks"),
        ("View", "Mark Unused Tiles"),
        ("Options", "Blocks on Right"),
    ] {
        h.get_by_label(menu).click();
        h.run();
        assert!(h.query_by_label("Workspace").is_none());
        if menu == "View" {
            h.get_by_label("Full Screen").focus();
            h.run();
            assert!(h.get_by_label("Full Screen").rect().bottom() <= 300.);
        } else {
            assert_eq!(
                h.get_by_label(label).rect().bottom(),
                h.get_by_label("Drag and Drop").rect().top()
            );
        }
        let entry = h.get_by_label(label);
        assert!(entry.rect().top() >= 21.0 && entry.rect().bottom() <= 300.0);
        entry.click();
        h.run();
        h.key_press(egui::Key::Escape);
        h.run();
    }
    assert!(h.state().unused_blocks && h.state().unused_tiles && h.state().sidebar_right);
    assert!(!h.state().is_modified());
}

#[test]
fn mac_menu_and_hint_align_painted_modifier_ink_with_the_key() {
    check_mac_shortcut_ink(fonts::install_bundled);
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "reads host-installed fonts; run in the native OS CI matrix"]
fn installed_native_fonts_align_mac_menu_and_hint_ink() {
    check_mac_shortcut_ink(|ctx| {
        fonts::install_native(ctx);
    });
}

fn check_mac_shortcut_ink(install: fn(&egui::Context)) {
    for dark in [false, true] {
        for dpi in [1., 1.5, 2.] {
            for size in [12., 13.] {
                let mut h = Harness::builder()
                    .with_pixels_per_point(dpi)
                    .with_theme(if dark {
                        egui::Theme::Dark
                    } else {
                        egui::Theme::Light
                    })
                    .with_os(egui::os::OperatingSystem::Mac)
                    .with_context_setup(move |ctx| {
                        install(ctx);
                        fonts::configure_text(ctx, size == 12.);
                        fonts::test_control_size(ctx, size);
                    })
                    .build_ui(|ui| {
                        let items = [
                            Spec::new("Grid", Mark::Check, "C+G", false),
                            Spec::new("Rulers", Mark::Check, "CS+R", false),
                            Spec::new("Tools", Mark::Check, "A+1", false),
                            Spec::command(commands::FULL_SCREEN, Mark::Check, false),
                        ];
                        scope(ui, "View", &items, |ui| {
                            row_at(ui, true, 0, Some(false));
                            row_at(ui, true, 1, Some(true));
                            row_at(ui, true, 2, Some(false));
                            row_at(ui, true, 3, Some(false));
                        });
                        shortcut_tooltip(ui, "Grid", "C+G");
                        shortcut_tooltip(ui, "Rulers", "CS+R");
                        shortcut_tooltip(ui, "Tools", "A+1");
                        shortcut_tooltip(
                            ui,
                            "Full Screen",
                            commands::FULL_SCREEN.shortcut.for_host(true),
                        );
                    });
                h.run();
                for (mods, key) in [("⌘", "G"), ("⇧⌘", "R"), ("⌥", "1"), ("^⌘", "F")] {
                    let centers = |s: &str| {
                        h.output()
                            .shapes
                            .iter()
                            .filter_map(|shape| match &shape.shape {
                                egui::Shape::Text(t) if t.galley.text() == s => {
                                    let ink = t.visual_bounding_rect();
                                    assert!(
                                        shape.clip_rect.contains_rect(ink),
                                        "{s}: {ink:?} {:?}",
                                        shape.clip_rect
                                    );
                                    Some(ink.center().y)
                                }
                                _ => None,
                            })
                            .collect::<Vec<_>>()
                    };
                    let (glyphs, letters) = (centers(mods), centers(key));
                    assert_eq!((glyphs.len(), letters.len()), (2, 2));
                    for (symbol, letter) in glyphs.into_iter().zip(letters) {
                        assert!(
                            (symbol - letter).abs() * dpi <= 0.51,
                            "{mods}{key} {dpi}x {size}: {symbol} vs {letter}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn short_windows_leave_the_menubar_and_last_command_reachable() {
    for (name, first, last) in [("View", "Grid", "Full Screen"), ("File", "New…", "Exit")] {
        let mut h = Harness::builder()
            .with_size(Vec2::new(335.0, 262.0))
            .build_eframe(|cc| Editor::new(cc));
        h.get_by_label(name).click();
        h.run();
        let start = h.get_by_role_and_label(
            if name == "View" {
                egui::Role::CheckBox
            } else {
                egui::Role::MenuItem
            },
            first,
        );
        assert!(
            start.rect().top() >= 21.0,
            "{name} first row {:?}",
            start.rect()
        );
        start.focus();
        h.run();
        for _ in 0..specs::group(name).len() {
            if h.get_by_label(last).is_focused() {
                break;
            }
            h.key_press(egui::Key::ArrowDown);
            h.run();
        }
        assert!(
            h.get_by_label(last).is_focused(),
            "{name} stopped before {last}"
        );
        let end = h.get_by_label(last).rect();
        assert!(
            end.top() >= 21.0 && end.bottom() <= 262.0,
            "{name} last row {end:?}"
        );
    }
}

#[test]
fn scrollable_menu_keeps_pointer_commands_and_adjacent_menus_available() {
    for (dark, dpi) in [(false, 1.0), (true, 1.5), (true, 2.0)] {
        let mut h = Harness::builder()
            .with_size(Vec2::new(335.0, 262.0))
            .with_pixels_per_point(dpi)
            .with_context_setup(|ctx| fonts::test_control_size(ctx, fonts::ui_size(true)))
            .with_theme(if dark {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            })
            .build_eframe(|cc| Editor::new(cc));
        h.state_mut().dark = dark;
        h.run();
        h.get_by_label("View").click();
        h.run();
        let first = h.get_by_role_and_label(egui::Role::CheckBox, "Grid").rect();
        let end = h.get_by_label("Full Screen").rect();
        assert!(end.bottom() > 262.0);
        let arrow = h.get_by_label("Scroll down");
        assert_eq!(arrow.rect().width(), widgets::scrollbar::WIDTH);
        let down = arrow.rect().center();
        assert!(down.x < 335.0 && down.y <= 262.0);
        arrow.click();
        h.run();
        assert!(h.ctx.any_popup_open());
        assert!(h.get_by_label("Full Screen").rect().bottom() < end.bottom());
        h.hover_at(Pos2::new(first.center().x, 130.0));
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            delta: Vec2::new(0.0, -150.0),
            modifiers: egui::Modifiers::NONE,
        });
        h.run();
        let bottom = h.get_by_label("Full Screen").rect().bottom();
        assert!(bottom <= 262.0 && bottom > 236.0, "{bottom}");
        h.get_by_label("Dark Theme").hover();
        h.run();
        #[cfg(feature = "visual-tests")]
        if dpi == 1.0 {
            h.snapshot("short-menu-scrolled");
        }
        h.get_by_label("Dark Theme").click();
        h.run();
        assert!(!h.ctx.any_popup_open());
        assert_ne!(h.state().dark, dark);
        h.get_by_label("View").click();
        h.run();
        let reopened = h.get_by_role_and_label(egui::Role::CheckBox, "Grid").rect();
        assert!(reopened.top() >= 21.0, "stale menu scroll: {reopened:?}");
        h.get_by_label("Mode").hover();
        h.run();
        assert!(
            h.query_by_role_and_label(egui::Role::RadioButton, "Blocks")
                .is_some()
        );
        h.key_press(egui::Key::Escape);
        h.run();
        assert!(!h.ctx.any_popup_open());
    }
}
