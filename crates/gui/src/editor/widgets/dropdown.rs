//! Full-width dropdown rows; labels retain padding inside the interactive area.
use super::scrollbar;
use eframe::egui::{
    self, AtomExt, ComboBox, Popup, Ui,
    class::{Classes, HasClasses},
    emath::GuiRounding as _,
};

mod editable;
pub(crate) use editable::Suggestions;

fn full_width_rows(style: &mut egui::Style) {
    // Move horizontal frame padding inside selectable rows. Both the text
    // inset and the clickable strip beside it belong to the row.
    style.spacing.button_padding.x += f32::from(style.spacing.menu_margin.left);
    style.spacing.menu_margin.left = 0;
    style.spacing.menu_margin.right = 0;
}

/// Use egui's combo button styling with our own popup body. ComboBox::show_ui
/// always inserts its own scroll area, which would create two scroll owners.
pub(in crate::editor) fn combo(
    ui: &mut Ui,
    name: &str,
    selected: &str,
    width: f32,
    height: Option<f32>,
    choices: impl FnOnce(&mut Ui),
) -> egui::Response {
    let id = ui.make_persistent_id(name);
    let popup = id.with("popup");
    let response = button(ui, id, selected, width, Popup::is_id_open(ui.ctx(), popup));
    let height = height.unwrap_or(ui.spacing().combo_height);
    let shown = Popup::menu(&response)
        .id(popup)
        .width(response.rect.width())
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .style(full_width_rows)
        .show(|ui| {
            list(ui, height, None, |ui, scroll, row| {
                let step = row + ui.spacing().item_spacing.y;
                scrollbar::show(ui, scroll, "choices", step, |ui, _| {
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                    choices(ui);
                });
            })
        });
    if shown.is_some() {
        ui.ctx()
            .accesskit_node_builder(popup, |node| node.set_role(egui::Role::ListBox));
    }
    response
}

/// ScrollArea snaps the rows to pixels but positions the track relative to
/// the original viewport. Give both the same origin even at fractional DPI.
fn list<R>(
    ui: &mut Ui,
    height: f32,
    reveal: Option<usize>,
    contents: impl FnOnce(&mut Ui, egui::ScrollArea, f32) -> R,
) -> R {
    let bounds = ui
        .available_rect_before_wrap()
        .round_to_pixels(ui.pixels_per_point())
        .round_ui();
    ui.scope_builder(egui::UiBuilder::new().max_rect(bounds), |ui| {
        ui.set_min_width(ui.available_width());
        let row = row_height(ui);
        let mut scroll = egui::ScrollArea::vertical()
            .max_height(height)
            .min_scrolled_height(0.0)
            .auto_shrink([false, true]);
        if let Some(index) = reveal {
            let step = row + ui.spacing().item_spacing.y;
            let center = (index as f32 + 0.5) * step;
            scroll = scroll.vertical_scroll_offset((center - height / 2.0).max(0.0));
        }
        contents(ui, scroll, row)
    })
    .inner
}

// Follow egui 0.37's containers/combo_box.rs button layout (MIT OR Apache-2.0).
fn button(ui: &mut Ui, id: egui::Id, selected: &str, width: f32, open: bool) -> egui::Response {
    let classes = Classes::default()
        .with_class(ComboBox::CLASS)
        .with_class_if(ComboBox::CLASS_OPEN, open);
    let style: egui::widget_style::ButtonStyle = ui.widget_style(id, &classes);
    let layout = style.atom_layout;
    let size = layout.min_size.max(egui::vec2(width, 0.0));
    let visuals = if open {
        ui.visuals().widgets.open
    } else if let Some(response) = ui.ctx().read_response(id) {
        *ui.style().interact(&response)
    } else {
        ui.visuals().widgets.inactive
    };
    let arrow = egui::Atom::paint(
        egui::Vec2::splat(ui.spacing().icon_width),
        move |ui, args| {
            paint_arrow(
                ui,
                args.rect.expand(visuals.expansion),
                visuals.fg_stroke.color,
            );
        },
    )
    .atom_grow(true)
    .atom_align(egui::Align2::RIGHT_CENTER);
    let response = layout
        .apply(
            egui::WidgetAtom::new((selected, arrow))
                .id(id)
                .sense(egui::Sense::click())
                .fallback_font(egui::TextStyle::Button)
                .wrap_mode(egui::TextWrapMode::Truncate),
        )
        .min_size(size)
        .show(ui)
        .response;
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::new(egui::Role::ComboBox);
        info.enabled = ui.is_enabled();
        info.current_text_value = Some(selected.to_owned());
        info
    });
    response
}

fn paint_arrow(ui: &Ui, rect: egui::Rect, color: egui::Color32) {
    let size = rect.size() * egui::vec2(0.7, 0.45);
    ui.painter().add(egui::Shape::rotated_triangle(
        egui::Rect::from_center_size(rect.center(), size),
        0.0,
        color,
    ));
}

fn row_height(ui: &Ui) -> f32 {
    ui.spacing()
        .interact_size
        .y
        .max(ui.text_style_height(&egui::TextStyle::Button) + 2.0 * ui.spacing().button_padding.y)
}

pub(crate) fn label<'a>(
    ui: &mut egui::Ui,
    selected: bool,
    text: impl egui::IntoAtoms<'a>,
) -> egui::Response {
    let response = ui.add(row(ui, selected, text, row_height(ui)));
    if response.clicked() {
        ui.close();
    }
    response
}

fn row<'a>(
    ui: &egui::Ui,
    selected: bool,
    text: impl egui::IntoAtoms<'a>,
    height: f32,
) -> egui::Button<'a> {
    egui::Button::selectable(selected, text).min_size(egui::vec2(ui.available_width(), height))
}

pub(crate) fn value<'a, T: PartialEq>(
    ui: &mut egui::Ui,
    current: &mut T,
    choice: T,
    text: impl egui::IntoAtoms<'a>,
) -> egui::Response {
    let mut response = label(ui, *current == choice, text);
    if response.clicked() && *current != choice {
        *current = choice;
        response.mark_changed();
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{Harness, kittest::Queryable};

    #[test]
    fn dropdown_rows_include_both_edges_and_preserve_disabled_and_keyboard_behavior() {
        for scale in [1.0, 1.5, 2.0] {
            for right_edge in [false, true] {
                let mut h = Harness::builder()
                    .with_size(egui::vec2(320.0, 220.0))
                    .with_pixels_per_point(scale)
                    .with_context_setup(crate::editor::widgets::configure)
                    .build_ui_state(
                        |ui, selected: &mut usize| {
                            combo(ui, "choices", "Choices", 230.0, Some(100.0), |ui| {
                                value(ui, selected, 0, "Short");
                                value(ui, selected, 1, "A longer label");
                                ui.add_enabled_ui(false, |ui| {
                                    value(ui, selected, 2, "Disabled");
                                });
                                for i in 3..40 {
                                    value(ui, selected, i, format!("Choice {i}"));
                                }
                            })
                            .widget_info(|| {
                                egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Choices")
                            });
                        },
                        1,
                    );
                h.get_by_label("Choices").click();
                h.run();
                let short = h.get_by_label("Short").rect();
                let long = h.get_by_label("A longer label").rect();
                assert_eq!(short.x_range(), long.x_range());
                assert!(short.width() > 190.0);
                let point = egui::pos2(
                    if right_edge {
                        short.right() - 1.0
                    } else {
                        short.left() + 1.0
                    },
                    short.center().y,
                );
                h.hover_at(point);
                h.run();
                for pressed in [true, false] {
                    h.event(egui::Event::PointerButton {
                        pos: point,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    });
                    h.run();
                }
                assert_eq!(
                    *h.state(),
                    0,
                    "scale={scale} right={right_edge} row={short:?} point={point:?}"
                );
                h.get_by_label("Choices").click();
                h.run();
                h.get_by_label("Disabled").click();
                h.run();
                assert_eq!(*h.state(), 0);
                if h.query_by_label("A longer label").is_none() {
                    h.get_by_label("Choices").click();
                    h.run();
                }
                h.get_by_label("A longer label").focus();
                h.run();
                h.key_press(egui::Key::Enter);
                h.run();
                assert_eq!(*h.state(), 1);
                assert!(!h.ctx.any_popup_open());
            }
        }
    }

    #[test]
    fn popup_scroll_controls_move_the_list_without_choosing_a_row() {
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            for scale in [1.0, 1.5, 2.0] {
                let mut h = Harness::builder()
                    .with_theme(theme)
                    .with_size(egui::vec2(320.0, 260.0))
                    .with_pixels_per_point(scale)
                    .with_context_setup(crate::editor::widgets::configure)
                    .build_ui_state(
                        |ui, selected: &mut usize| {
                            for (name, count) in [("Long", 60), ("Short", 2)] {
                                combo(ui, name, name, 205.0, Some(134.0), |ui| {
                                    for i in 0..count {
                                        value(ui, selected, i, format!("Item {i}"));
                                    }
                                })
                                .widget_info(|| {
                                    egui::WidgetInfo::labeled(egui::Role::ComboBox, true, name)
                                });
                            }
                        },
                        0,
                    );
                h.get_by_label("Long").click();
                h.run();
                let track = h.get_by_role(egui::Role::ScrollBar).rect();
                let down = h.get_by_label("Scroll down").rect();
                assert_eq!(track.width(), scrollbar::WIDTH);
                assert_eq!(down.size(), egui::Vec2::splat(scrollbar::WIDTH));
                assert_eq!(track.bottom(), down.top());
                assert_eq!(track.top(), h.get_by_label("Scroll up").rect().bottom());
                let first = h.get_by_label("Item 0").rect();
                // Rows snap to pixels. The unrounded track edge can fall
                // halfway between two device pixels at fractional scale.
                assert!(
                    (first.right() * scale).round() <= (track.left() * scale).round(),
                    "{scale}x row {first:?} track {track:?}"
                );
                // The first pixel inside the scrollbar belongs to the arrow.
                let edge = egui::pos2(down.left() + 0.5 / scale, down.center().y);
                h.hover_at(edge);
                h.run();
                h.drag_at(edge);
                h.run_steps(2);
                h.drop_at(edge);
                h.run();
                let next = h.get_by_label("Item 1").rect();
                assert!(
                    (first.top() - next.top()).abs() <= 1.0,
                    "{scale}x {first:?} {next:?}"
                );
                h.get_by_label("Scroll up").focus();
                h.run();
                h.key_press(egui::Key::Enter);
                h.run();
                assert_eq!(h.get_by_label("Item 0").rect(), first);
                h.hover_at(track.center());
                h.run();
                h.drag_at(track.center());
                h.run_steps(2);
                h.drop_at(track.center());
                h.run();
                assert!(h.get_by_label("Item 5").rect().top() < first.top());
                let thumb = egui::pos2(track.center().x, track.top() + 18.0);
                h.hover_at(thumb);
                h.run();
                h.drag_at(thumb);
                h.run_steps(2);
                h.hover_at(track.center_bottom());
                h.run_steps(2);
                h.drop_at(track.center_bottom());
                h.run();
                assert!(h.get_by_label("Item 59").rect().bottom() <= down.bottom() + 1.0);
                assert_eq!(*h.state(), 0);
                assert!(h.ctx.any_popup_open());
                h.key_press(egui::Key::Escape);
                h.run();
                assert!(!h.ctx.any_popup_open());
                h.get_by_label("Short").click();
                h.run();
                assert!(h.query_by_label("Scroll down").is_none());
                assert!(h.query_by_role(egui::Role::ScrollBar).is_none());
                h.get_by_label("Item 1").click();
                h.run();
                assert_eq!(*h.state(), 1);
                assert!(!h.ctx.any_popup_open());
            }
        }
    }
}
