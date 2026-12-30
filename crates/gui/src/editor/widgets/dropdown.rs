//! Dropdown rows include the text margins in the input area.
use super::scrollbar;
use eframe::egui::{
    self, AtomExt, ComboBox, Popup, Ui,
    class::{Classes, HasClasses},
    emath::GuiRounding as _,
};

mod editable;
pub(crate) use editable::Suggestions;

/// Set the shadow direction from the actual popup position. Point it away from the field and
/// toward the other controls.
fn choices_popup<'a>(popup: Popup<'a>, field: &egui::Response) -> Popup<'a> {
    let align = popup.get_best_align();
    let above = align.parent.y() == egui::Align::Min && align.child.y() == egui::Align::Max;
    let left = field.rect.center().x > field.ctx.content_rect().center().x;
    popup.style(move |style: &mut egui::Style| {
        let [x, y] = &mut style.visuals.popup_shadow.offset;
        if above {
            *y = -y.abs();
        }
        if left {
            *x = -x.abs();
        }
        // Include the text inset in the clickable width of each row.
        style.spacing.button_padding.x += f32::from(style.spacing.menu_margin.left);
        style.spacing.menu_margin.left = 0;
        style.spacing.menu_margin.right = 0;
    })
}

/// Use the egui combo button with a separate popup body.
/// [`ComboBox::show_ui`] adds a scroll area that conflicts with the list scrollbar.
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
    let menu = Popup::menu(&response)
        .id(popup)
        .width(response.rect.width())
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    let shown = choices_popup(menu, &response).show(|ui| {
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

/// `ScrollArea` aligns the rows to pixels. Give the track the same origin at fractional
/// display scales.
fn list<R>(
    ui: &mut Ui,
    height: f32,
    reveal: Option<usize>,
    contents: impl FnOnce(&mut Ui, egui::ScrollArea, f32) -> R,
) -> R {
    let available = ui.available_rect_before_wrap();
    let scale = ui.pixels_per_point();
    let mut bounds = available.round_to_pixels(scale).round_ui();
    // A popup can end on a partial row pixel. Round that edge outwards so a short list
    // does not lose part of the last row and acquire a scrollbar.
    bounds.max.y = ((available.max.y * scale).ceil() / scale).round_ui();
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
    fn placement_casts_the_shadow_away_from_the_field_in_both_themes() {
        use egui::os::OperatingSystem::{Mac, Windows};
        for (os, scale) in [(Windows, 1.), (Mac, 1.), (Mac, 1.25), (Mac, 1.5)] {
            check_shadow_placement(os, scale);
        }
    }

    fn check_shadow_placement(os: egui::os::OperatingSystem, scale: f32) {
        for dark in [false, true] {
            for above in [false, true] {
                for editable in [false, true] {
                    let mut h = Harness::builder()
                        .with_size(egui::vec2(360.0, 260.0))
                        .with_os(os)
                        .with_pixels_per_point(scale)
                        .with_context_setup(move |ctx| {
                            crate::editor::widgets::configure(ctx);
                            crate::editor::fonts::test_text(ctx, crate::editor::fonts::for_os(os));
                            ctx.set_theme(if dark {
                                egui::Theme::Dark
                            } else {
                                egui::Theme::Light
                            });
                        })
                        .build_ui_state(
                            |ui, state: &mut (Suggestions, String)| {
                                let bounds = ui.ctx().content_rect();
                                let pos = if above {
                                    egui::pos2(204.0, 222.0)
                                } else {
                                    egui::pos2(14.0, 14.0)
                                };
                                let field = egui::Rect::from_min_size(pos, egui::vec2(140.0, 22.0));
                                let choices = ["FLOOR".to_owned(), "WALL".to_owned()];
                                if editable {
                                    state.0.field(
                                        ui,
                                        field,
                                        bounds,
                                        "Choice",
                                        &mut state.1,
                                        Some(&choices),
                                    );
                                } else {
                                    ui.scope_builder(
                                        egui::UiBuilder::new().max_rect(field),
                                        |ui| {
                                            combo(ui, "test", "Value", field.width(), None, |ui| {
                                                for item in choices {
                                                    label(ui, false, item);
                                                }
                                            })
                                            .widget_info(|| {
                                                egui::WidgetInfo::labeled(
                                                    egui::Role::ComboBox,
                                                    true,
                                                    "Choice",
                                                )
                                            });
                                        },
                                    );
                                }
                            },
                            (Suggestions::default(), "WALL".into()),
                        );
                    h.get_by_label("Choice").click();
                    h.run();
                    assert!(
                        h.query_by_role(egui::Role::ScrollBar).is_none(),
                        "{os:?} at {scale}, above {above}, editable {editable}"
                    );
                    let field = h.get_by_label("Choice").rect();
                    let row = h.get_by_label("FLOOR").rect();
                    let (shadow, frame) = h
                        .output()
                        .shapes
                        .iter()
                        .find_map(|s| {
                            if let egui::Shape::Vec(parts) = &s.shape
                                && let [egui::Shape::Rect(shadow), egui::Shape::Rect(frame)] =
                                    &parts[..]
                                && frame.rect.contains(row.center())
                                && shadow.blur_width > 0.0
                            {
                                Some((shadow, frame.rect))
                            } else {
                                None
                            }
                        })
                        .expect("visible popup frame with shadow");
                    let painted = shadow.rect.expand(shadow.blur_width * 0.5);
                    if above {
                        assert!(
                            painted.bottom() <= field.top() && painted.left() < frame.left(),
                            "{painted:?} {field:?}"
                        );
                    } else {
                        assert!(
                            painted.top() >= field.bottom() && painted.right() > frame.right(),
                            "{painted:?} {field:?}"
                        );
                    }
                }
            }
        }
    }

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

    fn choices(
        ui: &mut egui::Ui,
        selected: &mut usize,
        name: &str,
        size: egui::Vec2,
        count: usize,
    ) {
        combo(ui, name, name, size.x, Some(size.y), |ui| {
            for i in 0..count {
                value(ui, selected, i, format!("Item {i}"));
            }
        })
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, name));
    }

    #[test]
    fn complete_rows_do_not_need_a_scrollbar_at_fractional_scales() {
        use crate::editor::{fonts, widgets};
        use egui::os::OperatingSystem::{Mac, Windows};
        for os in [Mac, Windows] {
            for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
                for count in [2, 3, 5] {
                    let mut h = Harness::builder()
                        .with_os(os)
                        .with_size(egui::vec2(320.0, 260.0))
                        .with_pixels_per_point(scale)
                        .with_context_setup(move |ctx| {
                            widgets::configure(ctx);
                            fonts::test_text(ctx, fonts::for_os(os));
                        })
                        .build_ui_state(
                            move |ui, selected: &mut usize| {
                                choices(ui, selected, "Roof", egui::vec2(70., 158.), count);
                            },
                            0_usize,
                        );
                    h.get_by_label("Roof").click();
                    h.run();
                    assert!(
                        h.query_by_role(egui::Role::ScrollBar).is_none(),
                        "{os:?} at {scale} with {count} choices"
                    );
                    let last = format!("Item {}", count - 1);
                    h.get_by_label(&last).click();
                    h.run();
                    assert_eq!(*h.state(), count - 1);
                    assert!(!h.ctx.any_popup_open());
                }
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
                                choices(ui, selected, name, egui::vec2(205., 134.), count);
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
                // Rows align to pixels. At fractional scale, the track can start halfway
                // between two physical pixels.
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
                // A quick return drag can fit in one frame, even inside the popup.
                let start = track.center_bottom() - egui::vec2(0.0, 4.0);
                let end = track.center_top();
                let button = |pos, pressed| egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                };
                h.input_mut().events.extend([
                    egui::Event::PointerMoved(start),
                    button(start, true),
                    egui::Event::PointerMoved(end),
                    button(end, false),
                ]);
                h.run();
                assert_eq!(h.get_by_label("Item 0").rect(), first);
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
