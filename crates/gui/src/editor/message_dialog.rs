//! Messages with one or more actions. See `Modal_Dialog::{initialize,refresh,show}` in the
//! classic reference source.
//! LGPL-3.0-only. For artwork, see `assets/artwork/NOTICE.md`.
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
        // Main_Window sets a width range of 280 to 700 points.
        // Modal_Dialog measures text at 700 - 80 and adds OS_FONT_SIZE to the width.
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
            ok: Rect::from_min_size(
                Pos2::new(width - actions::MARGIN - actions::SIZE.x, button_y),
                actions::SIZE,
            ),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Accept,
    Discard,
    Cancel,
}

struct Button<'a, T = Action> {
    label: &'a str,
    name: &'a str,
    action: T,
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
                "Keep these colors and continue opening the map"
            } else {
                "Cancel"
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
    show_with_font(ctx, id, kind, message, fonts::control_size(ctx)).0
}

/// Use the original OK and Cancel icons, dimensions and platform order.
/// The accessible name explains the action without a change to the visible button width.
pub(super) fn confirm(
    ctx: &egui::Context,
    id: &'static str,
    message: &str,
    windows: bool,
    actions: [&str; 2],
) -> (bool, bool) {
    let buttons = [Button::ok(actions[0]), Button::cancel(actions[1])];
    let buttons = actions::ordered(windows, buttons);
    let (action, _) = render(
        ctx,
        id,
        Kind::Warning,
        message,
        crate::editor::fonts::ui_size(windows),
        &buttons,
        Keys::confirm(),
    );
    (
        action == Some(Action::Accept),
        action == Some(Action::Cancel),
    )
}

/// Palette export and discard are explicit choices. Only Cancel has a global shortcut.
pub(super) fn confirm_exit(
    palette: bool,
    ctx: &egui::Context,
    message: &str,
    windows: bool,
) -> Option<Action> {
    let buttons = [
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
    let buttons = actions::ordered(windows, buttons);
    render(
        ctx,
        if palette { "palette-exit" } else { "save-exit" },
        Kind::Warning,
        message,
        crate::editor::fonts::ui_size(windows),
        &buttons,
        Keys {
            enter: None,
            cancel: Action::Cancel,
        },
    )
    .0
}

fn show_with_font(
    ctx: &egui::Context,
    id: &'static str,
    kind: Kind,
    message: &str,
    font_size: f32,
) -> (bool, Rect) {
    let (action, bounds) = render(
        ctx,
        id,
        kind,
        message,
        font_size,
        &[Button::ok("OK")],
        Keys::confirm(),
    );
    (action.is_some(), bounds)
}

struct Keys<T> {
    enter: Option<T>,
    cancel: T,
}

impl Keys<Action> {
    fn confirm() -> Self {
        Self {
            enter: Some(Action::Accept),
            cancel: Action::Cancel,
        }
    }
}

/// Each file change requires a selection. Enter alone must not start recovery.
pub(super) fn recovery(
    ctx: &egui::Context,
    message: &str,
    blocked: bool,
) -> Option<super::recovery::Choice> {
    use super::recovery::Choice;
    use polished_map_project::recovery::Action::{Finish, Rollback};
    let button = |label, action, tooltip| Button {
        label,
        name: label,
        action,
        tooltip,
    };
    let cancel = button("Cancel", Choice::Cancel, "Cancel opening the map");
    let skip = button(
        "Skip",
        Choice::Skip,
        "Continue without changing these files",
    );
    let finish = button(
        "Finish Save",
        Choice::Apply(Finish),
        "Write the remaining saved files",
    );
    let restore = button(
        "Roll Back",
        Choice::Apply(Rollback),
        "Restore the files from before this save",
    );
    let show = |buttons: &[Button<'_, Choice>]| {
        render(
            ctx,
            "interrupted-save",
            Kind::Warning,
            message,
            fonts::control_size(ctx),
            buttons,
            Keys {
                enter: None,
                cancel: Choice::Cancel,
            },
        )
        .0
    };
    if blocked {
        show(&actions::ordered(cfg!(windows), [skip, cancel]))
    } else {
        show(&actions::ordered(
            cfg!(windows),
            [finish, restore, skip, cancel],
        ))
    }
}

fn render<T: Copy + Eq>(
    ctx: &egui::Context,
    id: &'static str,
    kind: Kind,
    message: &str,
    font_size: f32,
    buttons: &[Button<'_, T>],
    keys: Keys<T>,
) -> (Option<T>, Rect) {
    let mut action = None;
    let mut bounds = Rect::NOTHING;
    let modal = dialog_host::client(ctx, egui::Id::unique(id), |ui| {
        // The caption represents the native title bar. Calculate the client area below it
        // independently.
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
            .map(|button| actions::width(fonts::width(ui, &font, button.label)))
            .collect();
        let row_width = widths.iter().sum::<f32>() + actions::GAP * (buttons.len() - 1) as f32;
        let layout = Layout::measured(body.size(), font_size, row_width);
        bounds = ui.allocate_exact_size(layout.size, Sense::hover()).0;
        let rect = |r: Rect| r.translate(bounds.min.to_vec2());
        ui.allocate_rect(rect(layout.icon), Sense::hover());
        kind.image().paint(ui, rect(layout.icon));
        // Ui::put centers a short label. Use the text origin to match FL_ALIGN_TOP_LEFT.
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
            let response = ui.put(
                rect(area),
                actions::button(egui::RichText::new(button.label).size(font_size)),
            );
            let response = if button.action == keys.cancel {
                response.on_hover_text(actions::cancel_hint(ctx, button.tooltip))
            } else {
                response.on_hover_text(button.tooltip)
            };
            response
                .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, button.name));
            if response.clicked() {
                action = Some(button.action);
            }
            x += width + actions::GAP;
        }
    });
    let allow_enter = keys.enter.is_some() && action.is_none();
    match modal.decision(ctx, actions::Decision::Pending, allow_enter) {
        actions::Decision::Accept => action = keys.enter,
        actions::Decision::Cancel => action = Some(keys.cancel),
        actions::Decision::Pending => {}
    }
    (action, bounds)
}

#[cfg(test)]
mod tests;
