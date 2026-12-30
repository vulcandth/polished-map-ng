//! Pointer input for maps, pixel editors and asset transfers.
//! For the order of gestures, see `map-buttons.cpp` in the reference sources.
use super::egui;
use egui::{Event, Modifiers, PointerButton};
use std::collections::HashSet;

/// Use Command on macOS and Control on other systems. Outside macOS, also accept a physical
/// Control key without the command flag.
pub(super) fn command(ctx: &egui::Context, modifiers: Modifiers) -> bool {
    modifiers.command || (modifiers.ctrl && !ctx.os().is_mac())
}

/// Compare the event position with the visible area and window layers. The pointer can move
/// before the frame ends.
pub(super) fn on_layer(ui: &egui::Ui, pos: egui::Pos2) -> bool {
    pos.is_finite()
        && ui.clip_rect().contains(pos)
        && ui.ctx().layer_id_at(pos) == Some(ui.layer_id())
}

/// The secondary button selects a value. The primary button can start a stroke.
/// Release outside the target to finish. Loss of focus cancels the stroke.
pub(super) enum Input<T> {
    Press(T, Modifiers),
    Pick(T, Modifiers),
    Move(Option<T>),
    Release,
    Cancel,
}

pub(super) fn enabled(ui: &egui::Ui) -> bool {
    ui.is_enabled() && !ui.ctx().any_popup_open() && ui.input(|i| i.focused)
}

pub(super) fn gesture<T>(
    ui: &egui::Ui,
    event: &Event,
    hit: impl Fn(egui::Pos2) -> Option<T>,
) -> Option<Input<T>> {
    let hit = |pos| on_layer(ui, pos).then(|| hit(pos)).flatten();
    match *event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers,
        } => hit(pos).map(|cell| Input::Press(cell, modifiers)),
        Event::PointerButton {
            pos,
            button: PointerButton::Secondary,
            pressed: true,
            modifiers,
        } => hit(pos).map(|cell| Input::Pick(cell, modifiers)),
        Event::PointerButton {
            button: PointerButton::Primary,
            pressed: false,
            ..
        } => Some(Input::Release),
        Event::PointerMoved(pos) => Some(Input::Move(hit(pos))),
        Event::PointerGone => Some(Input::Move(None)),
        Event::WindowFocused(false) => Some(Input::Cancel),
        _ => None,
    }
}

/// Apply edits only to the block cells and pixels that receive events. Map strokes also fill
/// intermediate cells.
/// A modifier change cannot repeat a single action.
#[derive(Default)]
pub(super) struct GridStroke {
    modifiers: Option<Modifiers>,
    previous: Option<usize>,
}

pub(super) enum CellAction {
    Paint(usize, Modifiers),
    Pick(usize),
}

impl GridStroke {
    pub fn modifiers(&self, ui: &egui::Ui) -> Modifiers {
        self.modifiers.unwrap_or_else(|| ui.input(|i| i.modifiers))
    }

    pub fn actions(
        &mut self,
        ui: &egui::Ui,
        grid: super::grid::Grid,
        continuous: impl Fn(Modifiers) -> bool,
    ) -> Vec<CellAction> {
        let mut actions = Vec::new();
        if !enabled(ui) {
            *self = Self::default();
            return actions;
        }
        let events = ui.input(|i| i.events.clone());
        for event in events
            .iter()
            .filter_map(|event| gesture(ui, event, |pos| grid.index_at(pos)))
        {
            match event {
                Input::Press(cell, modifiers) => {
                    self.modifiers = continuous(modifiers).then_some(modifiers);
                    self.previous = Some(cell);
                    actions.push(CellAction::Paint(cell, modifiers));
                }
                Input::Pick(cell, _) => actions.push(CellAction::Pick(cell)),
                Input::Move(cell) => {
                    if cell != self.previous
                        && let (Some(id), Some(modifiers)) = (cell, self.modifiers)
                    {
                        actions.push(CellAction::Paint(id, modifiers));
                    }
                    self.previous = cell;
                }
                Input::Release | Input::Cancel => *self = Self::default(),
            }
        }
        if !ui.input(|i| i.pointer.primary_down()) {
            *self = Self::default();
        }
        actions
    }
}

/// Modified primary presses perform one operation. Only Paint starts a stroke.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PaintAction {
    Paint,
    Fill,
    Replace,
    Swap,
}

impl PaintAction {
    pub fn new(ctx: &egui::Context, modifiers: Modifiers) -> Self {
        if modifiers.shift {
            Self::Fill
        } else if command(ctx, modifiers) {
            Self::Replace
        } else if modifiers.alt {
            Self::Swap
        } else {
            Self::Paint
        }
    }
}

/// AppKit can send Control+click as a left button event. Convert it before egui processes
/// clicks and drags.
/// Send the same secondary button on release even if the user releases Control first.
#[derive(Default)]
pub(super) struct ControlClick {
    secondary: HashSet<egui::ViewportId>,
}

impl egui::Plugin for ControlClick {
    fn debug_name(&self) -> &'static str {
        "Control-click"
    }

    fn input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        if !ctx.os().is_mac() {
            return;
        }
        let id = input.viewport_id;
        for event in &mut input.events {
            match event {
                Event::PointerButton {
                    button,
                    pressed,
                    modifiers,
                    ..
                } if *button == PointerButton::Primary => {
                    let secondary = if *pressed {
                        self.secondary.remove(&id);
                        if modifiers.ctrl {
                            self.secondary.insert(id);
                        }
                        modifiers.ctrl
                    } else {
                        self.secondary.remove(&id)
                    };
                    if secondary {
                        *button = PointerButton::Secondary;
                    }
                }
                Event::WindowFocused(false) => {
                    self.secondary.remove(&id);
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
pub(super) const MAC_COMMAND: Modifiers = Modifiers {
    mac_cmd: true,
    command: true,
    ..Modifiers::NONE
};

/// Read Shift from the release event. It can be up by the end of the frame.
pub(super) fn shift_click(ui: &egui::Ui, response: &egui::Response) -> bool {
    response.clicked() &&ui.input(|i|i.events.iter().any(|event|matches!(event,
        egui::Event::PointerButton{button:egui::PointerButton::Primary,pressed:false,modifiers,pos} if modifiers.shift&&response.rect.contains(*pos))))
}
