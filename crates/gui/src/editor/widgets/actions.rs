//! Modal_Dialog action geometry shared by measured and fixed clients.
//! Keep logical order (primary first) separate from native display order.
use super::egui::{self, Rect, Ui, Vec2};

pub(in crate::editor) const SIZE: Vec2 = Vec2::new(80.0, 22.0);
pub(in crate::editor) const GAP: f32 = 14.0;
pub(in crate::editor) const MARGIN: f32 = 10.0;
pub(in crate::editor) const FOOTER: f32 = SIZE.y + MARGIN;

/// Allow eight clear points on each side, plus the inside stroke and pixel snapping.
pub(in crate::editor) fn width(label_width: f32) -> f32 {
    (label_width.ceil() + 2.0 * (8.0 + 2.0)).max(SIZE.x)
}

pub(in crate::editor) fn button<'a>(
    label: impl egui::IntoAtoms<'a> + 'a,
) -> impl egui::Widget + 'a {
    move |ui: &mut Ui| {
        // egui normally uses Active for both pressed and keyboard-focused
        // controls. Limit the focus treatment to standard dialog actions.
        let mut button = egui::Button::new(label);
        let id = ui.next_auto_id();
        if ui.is_enabled() && ui.memory(|m| m.has_focus(id)) && !ui.input(|i| i.pointer.any_down())
        {
            let (fill, edge) = if ui.visuals().dark_mode {
                (
                    ui.visuals().widgets.active.weak_bg_fill,
                    egui::Color32::from_rgb(0, 187, 255),
                )
            } else {
                (egui::Color32::WHITE, egui::Color32::from_rgb(0, 119, 170))
            };
            button = button.fill(fill).stroke((1.0, edge));
        }
        ui.add(button)
    }
}

pub(in crate::editor) fn add(ui: &mut Ui, label: &str) -> egui::Response {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let w = width(crate::editor::fonts::width(ui, &font, label));
    ui.add_sized([w, SIZE.y], button(label))
}

pub(in crate::editor) fn ordered<T, const N: usize>(forward: bool, mut items: [T; N]) -> [T; N] {
    if !forward {
        items.reverse();
    }
    items
}

fn slots<const N: usize>(area: Rect, windows: bool, step: Vec2) -> [Rect; N] {
    let last = area.right_bottom() - Vec2::splat(MARGIN) - SIZE;
    ordered(
        windows,
        std::array::from_fn(|i| Rect::from_min_size(last - step * (N - 1 - i) as f32, SIZE)),
    )
}

pub(in crate::editor) fn row<const N: usize>(area: Rect, windows: bool) -> [Rect; N] {
    slots(area, windows, Vec2::new(SIZE.x + GAP, 0.0))
}

/// The attributed tile inspector has room for a single column beside the sheet.
pub(in crate::editor) fn column(area: Rect, windows: bool) -> [Rect; 2] {
    slots(area, windows, Vec2::new(0.0, SIZE.y + 17.0))
}

/// Create fixed actions in reading order so Tab follows their positions.
/// Return the responses in logical order, regardless of the platform.
pub(in crate::editor) fn fixed<const N: usize>(
    ui: &mut Ui,
    buttons: [(Rect, &str, bool); N],
) -> [egui::Response; N] {
    let forward =
        buttons.is_sorted_by(|(a, _, _), (b, _, _)| (a.top(), a.left()) <= (b.top(), b.left()));
    let responses = ordered(forward, buttons).map(|(rect, label, enabled)| {
        // A position-based ID would transfer keyboard focus (and Enter)
        // to another action if the layout or button order changes.
        ui.scope_builder(
            egui::UiBuilder::new()
                .scope_id(ui.make_persistent_id(("dialog-action", label)))
                .max_rect(rect)
                .layout(egui::Layout::centered_and_justified(
                    egui::Direction::TopDown,
                )),
            |ui| ui.add_enabled(enabled, button(label)),
        )
        .inner
    });
    ordered(forward, responses)
}

pub(in crate::editor) fn pair(ui: &mut Ui, slots: [Rect; 2]) -> (egui::Response, egui::Response) {
    pair_enabled(ui, slots, true)
}

pub(in crate::editor) fn pair_enabled(
    ui: &mut Ui,
    [ok, cancel]: [Rect; 2],
    ready: bool,
) -> (egui::Response, egui::Response) {
    let [ok, cancel] = fixed(ui, [(ok, "OK", ready), (cancel, "Cancel", true)]);
    (
        ok.on_hover_text("OK (Enter)"),
        cancel.on_hover_text(cancel_hint(ui.ctx(), "Cancel")),
    )
}

pub(in crate::editor) fn cancel_hint(ctx: &egui::Context, label: &str) -> String {
    if ctx.os().is_mac() {
        format!("{label} (Esc or ⌘.)")
    } else {
        format!("{label} (Esc)")
    }
}

/// A modal has one outcome even if a key activates a focused button.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(in crate::editor) enum Decision {
    #[default]
    Pending,
    Accept,
    Cancel,
}

impl Decision {
    pub fn clicked(ok: &egui::Response, cancel: &egui::Response) -> Self {
        if cancel.clicked() {
            Self::Cancel
        } else if ok.clicked() {
            Self::Accept
        } else {
            Self::Pending
        }
    }
}

pub(in crate::editor) fn confirm(ui: &mut Ui, area: Rect, windows: bool) -> Decision {
    let (ok, cancel) = pair(ui, row(area, windows));
    Decision::clicked(&ok, &cancel)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Pos2;

    #[test]
    fn focus_border_moves_between_fixed_and_measured_actions() {
        use egui_kittest::{Harness, kittest::Queryable};
        for (dark, edge) in [
            (false, egui::Color32::from_rgb(0, 119, 170)),
            (true, egui::Color32::from_rgb(0, 187, 255)),
        ] {
            let mut h = Harness::builder().build_ui(|ui| {
                ui.visuals_mut().dark_mode = dark;
                ui.add_sized(SIZE, button("OK"));
                add(ui, "A wider action");
            });
            for name in ["OK", "A wider action"] {
                h.get_by_label(name).focus();
                h.run();
                let focused = h.get_by_label(name).rect();
                let outlines: Vec<_> = h
                    .output()
                    .shapes
                    .iter()
                    .filter_map(|shape| match &shape.shape {
                        egui::Shape::Rect(r) if r.stroke.color == edge => Some(r.rect),
                        _ => None,
                    })
                    .collect();
                assert_eq!(outlines.len(), 1);
                assert!(outlines[0].contains(focused.center()));
            }
        }
    }

    #[test]
    fn tab_follows_the_visible_order_in_rows_and_columns() {
        use egui_kittest::{Harness, kittest::Queryable};
        for windows in [true, false] {
            for stacked in [true, false] {
                let mut h = Harness::builder().build_ui(|ui| {
                    let _ = ui.button("Before");
                    let area = ui.max_rect();
                    let slots = if stacked {
                        column(area, windows)
                    } else {
                        row(area, windows)
                    };
                    pair(ui, slots);
                    let _ = ui.button("After");
                });
                h.get_by_label("Before").focus();
                h.run();
                let expected = ordered(windows, ["OK", "Cancel"]);
                for name in expected.into_iter().chain(["After"]) {
                    h.key_press(egui::Key::Tab);
                    h.run();
                    assert!(
                        h.get_by_label(name).is_focused(),
                        "{name}, {windows}, {stacked}"
                    );
                }
                for name in expected.into_iter().rev().chain(["Before"]) {
                    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::Tab);
                    h.run();
                    assert!(
                        h.get_by_label(name).is_focused(),
                        "{name}, reverse {windows} {stacked}"
                    );
                }
            }
        }
    }

    #[test]
    fn action_insets_and_gaps_hold_for_translated_and_stacked_forms() {
        let area = Rect::from_min_size(Pos2::new(53.0, 17.0), Vec2::new(300.0, 180.0));
        let [a, b, c] = row(area, true);
        assert_eq!(row(area, false), [c, b, a]);
        assert_eq!(c.right_bottom(), Pos2::new(343.0, 187.0));
        assert_eq!(b.left() - a.right(), 14.0);
        let [top, bottom] = column(area, true);
        assert_eq!(column(area, false), [bottom, top]);
        assert_eq!(bottom, c);
        assert_eq!(bottom.top() - top.bottom(), 17.0);
        for label in [10.0, 70.25, 108.5] {
            assert!((width(label) - label) / 2.0 - 2.0 >= 8.0);
        }
    }
}
