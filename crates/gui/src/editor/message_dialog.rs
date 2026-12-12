//! master Modal_Dialog::{initialize,refresh,show} with an empty subject and one
//! or more actions. LGPL-3.0-only. Original artwork: assets/artwork/NOTICE.md.
use super::*;

#[derive(Clone, Copy, Debug)]
struct Layout {
    size: Vec2,
    icon: Rect,
    body: Rect,
    ok: Rect,
}

impl Layout {
    fn measured(body: Vec2, font_size: f32, button_row_width: f32) -> Self {
        // Main_Window gives all three message dialogs width_range(280, 700).
        // Modal_Dialog measures at 700 - 80, then adds OS_FONT_SIZE to width.
        let width = (body.x.ceil() + 80.0 + font_size)
            .max(button_row_width + 20.0)
            .max(280.0);
        let button_y = (body.y.ceil() + 20.0).max(70.0);
        Self {
            size: Vec2::new(width, button_y + 32.0),
            icon: Rect::from_min_size(Pos2::new(10.0, 10.0), Vec2::splat(50.0)),
            body: Rect::from_min_size(
                Pos2::new(70.0, 10.0),
                Vec2::new(width - 80.0, body.y.ceil()),
            ),
            ok: Rect::from_min_size(Pos2::new(width - 90.0, button_y), Vec2::new(80.0, 22.0)),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Accept,
    Discard,
    Cancel,
}

struct Button<'a> {
    label: &'a str,
    name: &'a str,
    action: Action,
    tooltip: &'a str,
}

impl<'a> Button<'a> {
    fn ok(name: &'a str) -> Self {
        Self {
            label: "OK",
            name,
            action: Action::Accept,
            tooltip: "OK (Enter)",
        }
    }

    fn cancel(name: &'a str) -> Self {
        Self {
            label: "Cancel",
            name,
            action: Action::Cancel,
            tooltip: if name == "Skip" {
                "Keep these colors and continue opening the map (Esc)"
            } else {
                "Cancel (Esc)"
            },
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Kind {
    Error,
    Warning,
    Success,
}
impl Kind {
    fn title(self) -> &'static str {
        match self {
            Self::Error => "Error",
            Self::Warning => "Warning",
            Self::Success => "Success",
        }
    }
    fn image(self) -> artwork::Image {
        match self {
            Self::Error => artwork::Image::Error,
            Self::Warning => artwork::Image::Warning,
            Self::Success => artwork::Image::Success,
        }
    }
}

pub(super) fn show(ctx: &egui::Context, id: &'static str, kind: Kind, message: &str) -> bool {
    show_with_font(ctx, id, kind, message, font_size(ctx)).0
}

/// Source OK/Cancel artwork, measurement and platform order. Descriptive
/// accessibility names identify what OK does without widening the source buttons.
pub(super) fn confirm(
    ctx: &egui::Context,
    id: &'static str,
    message: &str,
    windows: bool,
    actions: [&str; 2],
) -> (bool, bool) {
    let mut buttons = [Button::ok(actions[0]), Button::cancel(actions[1])];
    if !windows {
        buttons.reverse();
    }
    let (action, _) = render(
        ctx,
        id,
        Kind::Warning,
        message,
        if windows { 12.0 } else { 13.0 },
        &buttons,
    );
    (
        action == Some(Action::Accept),
        action == Some(Action::Cancel),
    )
}

/// Palette export and discard are explicit choices. Only Escape has a global shortcut.
pub(super) fn confirm_exit(
    palette: bool,
    ctx: &egui::Context,
    message: &str,
    windows: bool,
) -> Option<Action> {
    let mut buttons = [
        Button {
            label: if palette {
                "Export…"
            } else {
                "Save and Exit"
            },
            name: if palette {
                "Export palettes"
            } else {
                "Save and Exit"
            },
            action: Action::Accept,
            tooltip: if palette {
                "Choose a palette file"
            } else {
                "Save all modified files and exit"
            },
        },
        Button {
            label: "Discard and Exit",
            name: "Discard and Exit",
            action: Action::Discard,
            tooltip: "Discard all unsaved changes and exit",
        },
        Button::cancel("Cancel"),
    ];
    if !windows {
        buttons.reverse();
    }
    render(
        ctx,
        if palette { "palette-exit" } else { "save-exit" },
        Kind::Warning,
        message,
        if windows { 12.0 } else { 13.0 },
        &buttons,
    )
    .0
}

fn font_size(_ctx: &egui::Context) -> f32 {
    #[cfg(test)]
    if let Some(size) = _ctx.data(|d| d.get_temp::<f32>(egui::Id::unique("test-message-font-size")))
    {
        return size;
    }
    if cfg!(windows) { 12.0 } else { 13.0 }
}

#[cfg(test)]
pub(super) fn test_font_size(ctx: &egui::Context, size: f32) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("test-message-font-size"), size));
}

fn show_with_font(
    ctx: &egui::Context,
    id: &'static str,
    kind: Kind,
    message: &str,
    font_size: f32,
) -> (bool, Rect) {
    let (action, bounds) = render(ctx, id, kind, message, font_size, &[Button::ok("OK")]);
    (action.is_some(), bounds)
}

fn render(
    ctx: &egui::Context,
    id: &'static str,
    kind: Kind,
    message: &str,
    font_size: f32,
    buttons: &[Button<'_>],
) -> (Option<Action>, Rect) {
    let mut action = None;
    let mut bounds = Rect::NOTHING;
    dialog_host::client(ctx, egui::Id::unique(id), |ui| {
        // Caption stands in for native chrome; the allocated client rectangle
        // below follows the source formula independently of that caption.
        dialog_host::heading(ui, kind.title());
        let font = egui::FontId::proportional(font_size);
        let body = ui.painter().layout(
            message.into(),
            font.clone(),
            ui.visuals().text_color(),
            620.0,
        );
        let widths: Vec<_> = buttons
            .iter()
            .map(|button| {
                let text = ui.painter().layout_no_wrap(
                    button.label.into(),
                    font.clone(),
                    ui.visuals().text_color(),
                );
                (text.size().x.ceil() + 2.0 * ui.spacing().button_padding.x).max(80.0)
            })
            .collect();
        let row_width = widths.iter().sum::<f32>() + 14.0 * (buttons.len() - 1) as f32;
        let layout = Layout::measured(body.size(), font_size, row_width);
        bounds = ui.allocate_exact_size(layout.size, Sense::hover()).0;
        let rect = |r: Rect| r.translate(bounds.min.to_vec2());
        ui.allocate_rect(rect(layout.icon), Sense::hover());
        kind.image().paint(ui, rect(layout.icon));
        // Ui::put centers widgets inside their allocation, including short
        // labels. Source FL_ALIGN_TOP_LEFT needs the actual text origin here.
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(rect(layout.body))
                .layout(egui::Layout::top_down(egui::Align::Min)),
            |ui| {
                ui.add(
                    egui::Label::new(egui::RichText::new(message).font(font))
                        .selectable(true)
                        .wrap()
                        .halign(egui::Align::Min),
                );
            },
        );
        let mut x = layout.ok.right() - row_width;
        for (button, width) in buttons.iter().zip(widths) {
            let area = Rect::from_min_size(
                Pos2::new(x, layout.ok.top()),
                Vec2::new(width, layout.ok.height()),
            );
            let response = ui
                .put(
                    rect(area),
                    crate::editor::widgets::action_button(
                        egui::RichText::new(button.label).size(font_size),
                    ),
                )
                .on_hover_text(button.tooltip);
            response
                .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, button.name));
            if response.clicked() {
                action = Some(button.action);
            }
            x += width + 14.0;
        }
        // Default_Button binds Enter. FLTK routes unhandled Escape to the
        // modal window's cancel callback even when it has no Cancel button.
        if buttons.len() <= 2
            && action.is_none()
            && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter))
        {
            action = Some(Action::Accept);
        }
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            action = Some(Action::Cancel);
        }
    });
    (action, bounds)
}

#[cfg(test)]
mod tests;
