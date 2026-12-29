use super::*;

#[test]
fn disabled_and_selected_colors_keep_source_contrast_rules() {
    assert_eq!(foreground(false, false, false), Color32::from_gray(157));
    assert_eq!(foreground(true, false, false), Color32::from_gray(139));
    assert_eq!(foreground(false, true, true), Color32::WHITE);
    assert_eq!(foreground(true, true, true), Color32::BLACK);
    for dark in [false, true] {
        assert_eq!(
            foreground(dark, false, true),
            foreground(dark, false, false)
        );
    }
}

#[test]
fn menu_rows_preserve_disabled_colors_marks_and_interaction_at_both_scales() {
    use egui_kittest::{
        Harness,
        kittest::{NodeT, Queryable},
    };
    #[cfg(feature = "visual-tests")]
    let mut snapshots = egui_kittest::SnapshotResults::new();
    let specs = [
        Spec::new("Check on", Mark::Check, "C+G", false),
        Spec::new("Check disabled", Mark::Check, "C+P", false),
        Spec::new("Check off", Mark::Check, "", false),
        Spec::new("Radio on", Mark::Radio, "", false),
        Spec::new("Radio disabled", Mark::Radio, "", false),
        Spec::new("Radio off", Mark::Radio, "", false),
    ];
    for dark in [false, true] {
        for dpi in [1.0, 2.0] {
            let mut h = Harness::builder()
                .with_size(Vec2::new(280.0, 150.0))
                .with_theme(if dark {
                    egui::Theme::Dark
                } else {
                    egui::Theme::Light
                })
                .with_pixels_per_point(dpi)
                .build_ui(|ui| {
                    fonts::test_control_size(ui.ctx(), 13.0);
                    // A menu clears the ambient button border even when forms have one.
                    egui::containers::menu::menu_style(ui.style_mut());
                    ui.painter().rect_filled(
                        ui.max_rect(),
                        0.0,
                        Color32::from_gray(if dark { 83 } else { 206 }),
                    );
                    scope(ui, "", &specs, |ui| {
                        for (index, spec) in specs.iter().enumerate() {
                            row_at(
                                ui,
                                !spec.name.contains("disabled"),
                                index,
                                Some(!spec.name.contains("off")),
                            );
                        }
                    });
                });
            widgets::configure(&h.ctx);
            h.remove_cursor();
            h.run();
            // A new painter must keep the calculated colors unchanged.
            for shape in &h.output().shapes {
                if let egui::Shape::Text(text) = &shape.shape
                    && text.galley.text().contains("disabled")
                {
                    assert_eq!(
                        text.override_text_color,
                        Some(foreground(dark, false, false))
                    );
                }
            }
            for name in ["Check disabled", "Radio disabled"] {
                assert!(h.get_by_label(name).accesskit_node().is_disabled());
            }
            let outlined = h
                .output()
                .shapes
                .iter()
                .filter(|s| match &s.shape {
                    egui::Shape::Rect(r) => r.stroke == widgets::outline(dark),
                    egui::Shape::Circle(c) => c.stroke == widgets::outline(dark),
                    _ => false,
                })
                .count();
            assert!(outlined >= 4, "enabled marks lost their outline in a menu");
            let ticks = h
                .output()
                .shapes
                .iter()
                .filter(|s| matches!(&s.shape, egui::Shape::Path(p) if p.points.len() == 3))
                .count();
            assert_eq!(ticks, 2);
            #[cfg(feature = "visual-tests")]
            snapshots.add(h.try_snapshot(format!(
                "menu-marks-{}-{dpi}x",
                if dark { "dark" } else { "light" }
            )));
            // A pointer over a row changes the label contrast only. The indicator keeps its
            // color.
            h.get_by_label("Check on").focus();
            h.run();
            for shape in &h.output().shapes {
                if let egui::Shape::Text(text) = &shape.shape
                    && text.galley.text() == " Check on         "
                {
                    assert_eq!(text.override_text_color, Some(foreground(dark, true, true)));
                }
            }
        }
    }
    #[cfg(feature = "visual-tests")]
    snapshots.unwrap();
}
