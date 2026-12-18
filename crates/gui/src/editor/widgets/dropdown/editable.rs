//! Free text with optional choices. Tab moves between fields, never through
//! every suggestion. The input keeps keyboard focus while the list is open.
use crate::editor::{shortcuts, widgets};
use eframe::egui::{self, Key, Modifiers, Popup, Rect, RectAlign, Ui};

#[derive(Default)]
pub(crate) struct Suggestions {
    prefix: &'static str,
    filtered: bool,
    cursor: Option<usize>,
}

impl Suggestions {
    /// The prefix is accepted when searching but never added to the chosen value.
    pub(crate) fn with_prefix(prefix: &'static str) -> Self {
        Self {
            prefix,
            ..Default::default()
        }
    }

    /// Show all choices on click and narrow them after typing. Only an explicit
    /// pointer or keyboard choice replaces text. The caller owns validation.
    pub(crate) fn field(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        bounds: Rect,
        label: &str,
        value: &mut String,
        choices: &[String],
    ) {
        let id = ui.scope_id().with(label);
        let popup = id.with("choices");
        let open = Popup::is_id_open(ui.ctx(), popup);
        let focused = ui.memory(|m| m.has_focus(id));
        let (up, down, accept, escape, tab) = ui.input_mut(|input| {
            let mut take = |key| shortcuts::consume_exact(input, Modifiers::NONE, key);
            (
                focused && take(Key::ArrowUp),
                focused && take(Key::ArrowDown),
                focused && open && take(Key::Enter),
                open && take(Key::Escape),
                open && input.key_pressed(Key::Tab),
            )
        });
        let response = input_field(ui, rect, id, label, value);
        if tab || escape {
            Popup::close_id(ui.ctx(), popup);
            if escape {
                response.request_focus();
            }
            return;
        }

        let edited = response.changed();
        let opened = !open && (response.clicked() || edited || up || down);
        if opened {
            Popup::open_id(ui.ctx(), popup);
            self.filtered = false;
            self.cursor = choices.iter().position(|item| item == value);
        } else if !open {
            return;
        }
        if edited {
            self.filtered = true;
            self.cursor = None;
        }
        let query = if self.filtered { value.trim() } else { "" };
        let query = match query.split_at_checked(self.prefix.len()) {
            Some((prefix, suffix)) if prefix.eq_ignore_ascii_case(self.prefix) => suffix,
            _ => query,
        };
        let items = matches(choices, query);
        if items.is_empty() {
            self.cursor = None;
        } else if up || down {
            self.cursor = Some(match self.cursor {
                Some(i) if up => i.saturating_sub(1),
                Some(i) => (i + 1).min(items.len() - 1),
                None if up => items.len() - 1,
                None => 0,
            });
        }

        let selected = if accept {
            self.cursor.and_then(|i| items.get(i).copied())
        } else {
            let (align, height) = placement(rect, bounds.intersect(ui.ctx().content_rect()), ui);
            let display = Popup::from_response(&response)
                .id(popup)
                .open_memory(None)
                .align(align)
                .align_alternatives(&[])
                .width(rect.width())
                .style(super::full_width_rows)
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                .accessible_name(format!("{label} choices"))
                .show(|ui| self.list(ui, &items, height, opened || edited || up || down));
            if let Some(display) = &display
                && ui.input(|input| {
                    (input.pointer.any_pressed() || input.pointer.any_released())
                        && input
                            .pointer
                            .interact_pos()
                            .is_some_and(|pos| display.response.rect.contains(pos))
                })
            {
                // Clicking an arrow or dragging the thumb keeps typing and
                // keyboard selection attached to this field.
                response.request_focus();
            }
            display.and_then(|shown| shown.inner)
        };
        if accept || selected.is_some() {
            if let Some(text) = selected {
                value.clear();
                value.push_str(text);
            }
            Popup::close_id(ui.ctx(), popup);
            response.request_focus();
            ui.ctx().request_repaint();
        }
    }

    fn list<'a>(
        &self,
        ui: &mut Ui,
        items: &[&'a str],
        height: f32,
        reveal: bool,
    ) -> Option<&'a str> {
        ui.set_width(ui.available_width());
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
        if items.is_empty() {
            ui.add_enabled(false, super::row(ui, false, "No matches", 0.0));
            return None;
        }
        let row = ui.spacing().interact_size.y.max(
            ui.text_style_height(&egui::TextStyle::Body) + 2.0 * ui.spacing().button_padding.y,
        );
        let mut scroll = egui::ScrollArea::vertical()
            .max_height(height)
            .min_scrolled_height(0.0)
            .auto_shrink([false, true]);
        if reveal {
            let step = row + ui.spacing().item_spacing.y;
            let center = (self.cursor.unwrap_or_default() as f32 + 0.5) * step;
            scroll = scroll.vertical_scroll_offset((center - height / 2.0).max(0.0));
        }
        widgets::scrollbar::show_rows(ui, scroll, "suggestions", row, items.len(), |ui, rows| {
            let mut selected = None;
            for index in rows {
                let text = items[index];
                let entry = ui.add(
                    super::row(ui, self.cursor == Some(index), text, row)
                        .sense(egui::Sense::CLICK)
                        .truncate(),
                );
                if entry.clicked() {
                    selected = Some(text);
                }
            }
            selected
        })
        .inner
    }
}

fn input_field(
    ui: &mut Ui,
    rect: Rect,
    id: egui::Id,
    label: &str,
    value: &mut String,
) -> egui::Response {
    let icon = ui.spacing().icon_width;
    let mut margin = egui::Margin::from(ui.spacing().button_padding);
    margin.right += icon.ceil() as i8;
    let response = ui.put(rect, widgets::singleline(value).id(id).margin(margin));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, label));
    let arrow = Rect::from_center_size(
        egui::pos2(
            rect.right() - ui.spacing().button_padding.x - icon / 2.0,
            rect.center().y,
        ),
        egui::vec2(icon * 0.7, icon * 0.45),
    );
    ui.painter().add(egui::Shape::rotated_triangle(
        arrow,
        0.0,
        ui.visuals().widgets.inactive.fg_stroke.color,
    ));
    response
}

fn placement(rect: Rect, bounds: Rect, ui: &Ui) -> (RectAlign, f32) {
    let above = rect.top() - bounds.top();
    let below = bounds.bottom() - rect.bottom();
    let frame = egui::Frame::popup(ui.style()).total_margin().sum().y;
    let height = (above.max(below) - frame - 2.0).clamp(1.0, ui.spacing().combo_height);
    (
        if above >= below {
            RectAlign::TOP_START
        } else {
            RectAlign::BOTTOM_START
        },
        height,
    )
}

fn matches<'a>(choices: &'a [String], query: &str) -> Vec<&'a str> {
    let query = query.trim();
    let (mut prefix, mut partial) = (Vec::new(), Vec::new());
    for name in choices {
        if name
            .as_bytes()
            .get(..query.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(query.as_bytes()))
        {
            prefix.push(name.as_str());
        } else if !query.is_empty()
            && name
                .as_bytes()
                .windows(query.len())
                .any(|part| part.eq_ignore_ascii_case(query.as_bytes()))
        {
            partial.push(name.as_str());
        }
    }
    prefix.extend(partial);
    prefix
}
