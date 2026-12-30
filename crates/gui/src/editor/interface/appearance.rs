//! Editor colors and control states. The map renderer uses the project palettes.

use super::*;

#[derive(Debug, Default, Serialize, Deserialize, Copy, Clone, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(in crate::editor) enum Appearance {
    #[default]
    Standard,
    Cool,
    HighContrast,
}

impl Appearance {
    pub const ALL: [Self; 3] = [Self::Standard, Self::Cool, Self::HighContrast];
    pub const fn label(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Cool => "Cool",
            Self::HighContrast => "High Contrast",
        }
    }

    pub fn apply(self, v: &mut egui::Visuals) {
        let dark = v.dark_mode;
        let high = self == Self::HighContrast;
        let pair = |day, night| if dark { night } else { day };
        let rgb = |day: u32, night: u32| {
            let [_, r, g, b] = pair(day, night).to_be_bytes();
            Color32::from_rgb(r, g, b)
        };
        let (panel, field, button) = match self {
            Self::Standard => (
                rgb(0xf0f0f0, 0x232323),
                rgb(0xfafafa, 0x16161d),
                rgb(0xfafafa, 0x353537),
            ),
            Self::Cool => (
                rgb(0xeaf1f8, 0x1d2531),
                rgb(0xfcfdff, 0x121921),
                rgb(0xf6faff, 0x304052),
            ),
            Self::HighContrast => (rgb(0xffffff, 0), rgb(0xffffff, 0), rgb(0xffffff, 0)),
        };
        let (text, weak, border, blue, hover, pressed) = if high {
            let text = rgb(0, 0xffffff);
            (
                text,
                rgb(0x444444, 0xbebebe),
                text,
                rgb(0x003b91, 0x7fdfff),
                rgb(0xc1e3ff, 0x003054),
                rgb(0x91cafb, 0x004777),
            )
        } else {
            (
                rgb(0x1c222b, 0xedefef),
                rgb(0x59616d, 0xb1bac3),
                rgb(0x777f89, 0x888f9a),
                rgb(0x005397, 0x77c5ff),
                rgb(0xddecfc, 0x273f57),
                rgb(0xbddbf8, 0x224c71),
            )
        };
        v.panel_fill = panel;
        v.window_fill = panel;
        v.extreme_bg_color = field;
        v.text_edit_bg_color = Some(field);
        v.faint_bg_color = match self {
            Self::Standard => rgb(0xe6e6e6, 0x3c3c3c),
            Self::Cool => rgb(0xc6d3e3, 0x405067),
            Self::HighContrast => button,
        };
        v.weak_text_color = Some(weak);
        v.hyperlink_color = blue;
        v.selection.stroke = egui::Stroke::new(1.5, blue);
        v.selection.bg_fill = pressed;
        v.disabled_alpha = if high { 0.72 } else { 0.63 };
        v.window_stroke = egui::Stroke::new(1., border);
        v.window_corner_radius = egui::CornerRadius::same(4);
        v.menu_corner_radius = egui::CornerRadius::same(3);
        let widgets = &mut v.widgets;
        widgets.noninteractive.fg_stroke.color = text;
        widgets.noninteractive.bg_stroke = v.window_stroke;
        for (widget, fill, edge) in [
            (&mut widgets.inactive, button, border),
            (&mut widgets.hovered, hover, blue),
            (&mut widgets.open, hover, blue),
            (&mut widgets.active, pressed, blue),
        ] {
            widget.bg_stroke = egui::Stroke::new(if high && edge == blue { 2. } else { 1. }, edge);
            widget.weak_bg_fill = fill;
            widget.bg_fill = fill;
            widget.fg_stroke.color = text;
            widget.corner_radius = egui::CornerRadius::same(if high { 1 } else { 3 });
            widget.expansion = 0.;
        }
    }
}

pub(in crate::editor) fn high_contrast(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<Appearance>(egui::Id::unique("editor-appearance")))
        == Some(Appearance::HighContrast)
}

impl Editor {
    pub(in crate::editor) fn select_appearance(
        &mut self,
        ctx: &egui::Context,
        appearance: Appearance,
    ) {
        self.appearance = appearance;
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique("editor-appearance"), appearance));
        ctx.all_styles_mut(|style| appearance.apply(&mut style.visuals));
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accent_follows_keyboard_and_pointer_across_toolbar_menu_dropdown_and_dialog() {
        use crate::editor::roof_editor_tests;
        use egui_kittest::{Harness, kittest::Queryable};
        let (_dir, mut h) = roof_editor_tests::fixture();
        h.set_size(Vec2::new(960., 540.));
        let ctx = h.ctx.clone();
        for appearance in Appearance::ALL {
            for theme in [egui::Theme::Light, egui::Theme::Dark] {
                h.state_mut().select_appearance(&ctx, appearance);
                h.state_mut().dark = theme == egui::Theme::Dark;
                ctx.set_theme(theme);
                h.remove_cursor();
                h.run();
                let style = ctx.style_of(theme);
                let v = &style.visuals;
                let check = |h: &Harness<'_, Editor>, name: &str| {
                    let center = h.get_by_label(name).rect().center();
                    assert!(h.output().shapes.iter().any(|shape| {
                        matches!(&shape.shape, egui::Shape::Rect(r)
                            if r.rect.contains(center) && (r.stroke.color==v.hyperlink_color
                                || r.fill==v.widgets.hovered.weak_bg_fill || r.fill==v.widgets.active.weak_bg_fill))
                    }),"no accent on {name} in {appearance:?}, {theme:?}");
                };
                for name in ["New", "Map palette set"] {
                    h.get_by_label(name).hover();
                    h.run();
                    check(&h, name);
                    h.remove_cursor();
                    h.get_by_label(name).focus();
                    h.run();
                    check(&h, name);
                }
                h.get_by_label("View").click();
                h.run();
                h.get_by_label("Dark Theme").hover();
                h.run_steps(3);
                check(&h, "Dark Theme");
                h.key_press(egui::Key::Escape);
                h.run();
                h.get_by_label("Edit current palettes").click();
                h.run();
                h.get_by_label("Cancel").hover();
                h.run();
                check(&h, "Cancel");
                h.get_by_label("OK").focus();
                h.run();
                check(&h, "OK");
                h.key_press(egui::Key::Escape);
                h.run();
                assert!(!h.state().is_modified());
            }
        }
    }
    fn contrast(a: Color32, b: Color32) -> f32 {
        let luminance = |c: Color32| {
            let [r, g, b, _] = egui::Rgba::from(c).to_array();
            r * 0.2126 + g * 0.7152 + b * 0.0722 + 0.05
        };
        let (a, b) = (luminance(a), luminance(b));
        a.max(b) / a.min(b)
    }

    #[test]
    fn text_selection_and_control_outlines_have_contrast_in_each_style() {
        for style in Appearance::ALL {
            for mut v in [egui::Visuals::light(), egui::Visuals::dark()] {
                style.apply(&mut v);
                let w = &v.widgets;
                let floor = if style == Appearance::HighContrast {
                    7.
                } else {
                    4.5
                };
                for base in [
                    v.panel_fill,
                    v.extreme_bg_color,
                    v.window_fill,
                    w.inactive.weak_bg_fill,
                ] {
                    for ink in [v.text_color(), v.weak_text_color()] {
                        assert!(contrast(ink, base) >= floor, "{style:?} {ink:?} {base:?}");
                    }
                    for edge in [
                        w.inactive.bg_stroke.color,
                        w.hovered.bg_stroke.color,
                        v.window_stroke.color,
                    ] {
                        assert!(contrast(edge, base) >= 3., "{style:?} {edge:?} {base:?}");
                    }
                }
                for widget in [w.hovered, w.active, w.open] {
                    let fill = widget.weak_bg_fill;
                    assert!(contrast(widget.fg_stroke.color, fill) >= floor, "{style:?}");
                    assert!(contrast(widget.bg_stroke.color, fill) >= 3., "{style:?}");
                    assert_ne!(fill, w.inactive.weak_bg_fill);
                }
                assert!(contrast(v.text_color(), v.selection.bg_fill) >= floor);
            }
        }
    }
}
