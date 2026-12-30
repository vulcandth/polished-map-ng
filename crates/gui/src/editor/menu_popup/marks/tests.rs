use super::*;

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
                    popup_style(ui.style_mut());
                    ui.painter()
                        .rect_filled(ui.max_rect(), 0.0, ui.visuals().window_fill);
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
            let style = h.ctx.style_of(if dark {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            });
            let v = &style.visuals;
            h.remove_cursor();
            h.run();
            // A new painter must keep the calculated colors unchanged.
            for shape in &h.output().shapes {
                if let egui::Shape::Text(text) = &shape.shape
                    && text.galley.text().contains("disabled")
                {
                    assert_eq!(text.override_text_color, Some(v.weak_text_color()));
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
                    egui::Shape::Rect(r) => r.stroke == v.window_stroke,
                    egui::Shape::Circle(c) => c.stroke == v.window_stroke,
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
            // The focus color must keep the text visible.
            h.get_by_label("Check on").focus();
            h.run();
            for shape in &h.output().shapes {
                if let egui::Shape::Text(text) = &shape.shape
                    && text.galley.text() == " Check on         "
                {
                    assert_eq!(
                        text.override_text_color,
                        Some(v.widgets.hovered.fg_stroke.color)
                    );
                }
            }
        }
    }
    #[cfg(feature = "visual-tests")]
    snapshots.unwrap();
}
