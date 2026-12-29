//! Drag operations within the editor. See `Metatile_Button`, `Deep_Tile_Button` and
//! `Color_Button` in `map-buttons.cpp`.
//! LGPL-3.0-only. Process events in order. A frame can contain a complete drag.
use crate::editor::egui::{Event, PointerButton, Pos2, Ui};

pub(super) struct Transfer<T> {
    pub from: T,
    pub to: T,
    pub copy: bool,
}

pub(super) fn transfers<T: Copy>(
    ui: &Ui,
    enabled: bool,
    press: &mut Option<(T, Pos2)>,
    dragging: &mut Option<T>,
    hit: impl Fn(Pos2) -> Option<T>,
) -> Vec<Transfer<T>> {
    let mut output = Vec::new();
    if !enabled || !super::pointer::enabled(ui) {
        *press = None;
        *dragging = None;
        return output;
    }
    for event in ui.input(|i| i.events.clone()) {
        if let Some(drop) = transfer(ui, &event, press, dragging, &hit) {
            output.push(drop);
        }
    }
    if !ui.input(|i| i.pointer.primary_down()) {
        *press = None;
        *dragging = None;
    }
    output
}

/// Process drops and digit shortcuts in order. Select the target when the user releases the
/// button.
pub(super) fn transfer<T: Copy>(
    ui: &Ui,
    event: &Event,
    press: &mut Option<(T, Pos2)>,
    dragging: &mut Option<T>,
    hit: impl Fn(Pos2) -> Option<T>,
) -> Option<Transfer<T>> {
    let hit = |pos| {
        super::pointer::on_layer(ui, pos)
            .then(|| hit(pos))
            .flatten()
    };
    match *event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: true,
            ..
        } => {
            *press = hit(pos).map(|id| (id, pos));
            *dragging = None;
        }
        Event::PointerMoved(pos) if pos.is_finite() => {
            if let Some((id, origin)) = *press
                && pos != origin
            {
                *dragging = Some(id);
            }
        }
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers,
        } => {
            *press = None;
            return Some(Transfer {
                from: dragging.take()?,
                to: hit(pos)?,
                copy: super::pointer::command(ui.ctx(), modifiers),
            });
        }
        Event::PointerGone | Event::WindowFocused(false) => {
            *press = None;
            *dragging = None;
        }
        _ => {}
    }
    None
}
