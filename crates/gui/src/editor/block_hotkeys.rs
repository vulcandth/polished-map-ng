//! Block shortcuts and labels. See `Main_Window::{handle_hotkey,select_metatile}` and
//! `Metatile_Button::draw`.
//! LGPL-3.0-only. Shortcuts last for one map session. The document, undo history and
//! preferences exclude them.
use super::*;

use shortcuts::DIGITS as KEYS;

/// The editor uses the digit without Shift. Winit can report a symbol such as `!` for that
/// key.
/// Convert only editor shortcuts after the focus and dialog checks. Keep text input unchanged.
fn normalize_shifted_digits(ctx: &egui::Context) {
    ctx.input_mut(|input| {
        for event in &mut input.events {
            if let egui::Event::Key {
                key,
                physical_key: Some(physical),
                modifiers,
                ..
            } = event
                && modifiers.shift
                && !KEYS.contains(key)
                && KEYS.contains(physical)
            {
                *key = *physical;
            }
        }
    });
}

#[derive(Default)]
pub(super) struct BlockHotkeys([Option<u8>; 10]);

impl BlockHotkeys {
    fn assign(&mut self, digit: usize, block: u8) {
        // Each digit selects one block. A block can have only one digit.
        for value in &mut self.0 {
            if *value == Some(block) {
                *value = None;
            }
        }
        self.0[digit] = Some(block);
    }

    pub(super) fn prune(&mut self, count: usize) {
        for value in &mut self.0 {
            if value.is_some_and(|id| usize::from(id) >= count) {
                *value = None;
            }
        }
    }

    pub(super) fn digit(&self, block: u8) -> Option<usize> {
        self.0.iter().position(|&value| value == Some(block))
    }
}

/// The pointer test uses the panel bounds after layout and scroll.
/// Process later digit keys in the same order as the pointer events.
pub(super) enum BlockInput {
    Pointer(egui::Event),
    Digit(usize, egui::Modifiers),
    Sidebar(u8, egui::PointerButton),
    Transfer(asset_drag::Transfer<u8>),
    Map(pointer::Input<Point>),
}

impl Editor {
    /// Return `true` if the digit selected a block and consumed the shortcut.
    fn apply_digit(&mut self, digit: usize, modifiers: egui::Modifiers) -> bool {
        if modifiers.ctrl {
            if modifiers.shift {
                self.block_hotkeys.0[digit] = None;
            } else if usize::from(self.selected) < self.textures.len() {
                self.block_hotkeys.assign(digit, self.selected);
            }
            // Leave Ctrl+Shift+3 and Ctrl+Shift+4 available for the View menu.
            false
        } else if let Some(id) = self.block_hotkeys.0[digit]
            && usize::from(id) < self.textures.len()
        {
            self.selected = id;
            self.sidebar_reveal = Some(id);
            true
        } else {
            false
        }
    }

    pub(super) fn deferred_digit(
        &mut self,
        digit: usize,
        modifiers: egui::Modifiers,
    ) -> Option<DocumentAction> {
        if !self.apply_digit(digit, modifiers) && modifiers.matches_exact(egui::Modifiers::ALT) {
            return self.recent_for_key(KEYS[digit]);
        }
        None
    }

    pub(super) fn block_input(&mut self, ctx: &egui::Context, keyboard: bool) -> Vec<BlockInput> {
        if keyboard {
            normalize_shifted_digits(ctx);
        }
        let mut batch = Vec::new();
        if self.loaded.is_none() {
            return batch;
        }
        let mac = ctx.os().is_mac();
        let mut after_button = false;
        ctx.input_mut(|input| {
            input.events.retain(|event| {
                let (key, modifiers) = match *event {
                    egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } => (key, modifiers),
                    egui::Event::PointerButton { .. }
                    | egui::Event::PointerMoved(_)
                    | egui::Event::PointerGone
                    | egui::Event::WindowFocused(false) => {
                        after_button |= matches!(event, egui::Event::PointerButton { .. });
                        batch.push(BlockInput::Pointer(event.clone()));
                        return true;
                    }
                    _ => return true,
                };
                // On Mac, Command+digits belong to View or the OS, never block hotkeys.
                if !keyboard || (mac && modifiers.command) {
                    return true;
                }
                let Some(digit) = KEYS.iter().position(|candidate| *candidate == key) else {
                    return true;
                };
                // Process keyboard selection before you calculate the sidebar offset.
                if !after_button {
                    return !self.apply_digit(digit, modifiers);
                }
                // An Alt+digit with no assignment can open a recent map. Process earlier edits
                // and dialogs first.
                batch.push(BlockInput::Digit(digit, modifiers));
                modifiers.ctrl
            });
        });
        batch
    }
}

/// The half-block limits include the two end points. `ScrollArea` limits the offset to the
/// content.
pub(super) fn reveal_offset(id: u8, size: f32, height: f32, offset: f32) -> f32 {
    let top = f32::from(id / 4) * size;
    if top >= offset + height - size / 2.0 {
        top + size - height
    } else if top + size <= offset + size / 2.0 {
        top
    } else {
        offset
    }
}

fn label_position(area: Rect, id: u8, zoom: bool, ids: bool, hex: bool) -> Pos2 {
    let z = if zoom { 2.0 } else { 1.0 };
    // The original button width is ms+1. The x offset for the label is -z-2.
    let lower = if !zoom && ids && !hex && id >= 100 {
        14.0
    } else {
        0.0
    };
    Pos2::new(area.right() - z - 1.0, area.top() + z + lower)
}

pub(super) fn draw(painter: &egui::Painter, area: Rect, digit: usize, id: u8, editor: &Editor) {
    let position = label_position(area, id, editor.zoom.enlarged(), editor.ids, editor.hex);
    map_labels::outlined_number(
        painter,
        position,
        egui::Align2::RIGHT_TOP,
        &digit.to_string(),
        Color32::WHITE,
        Color32::RED,
    );
}

#[cfg(test)]
mod tests;
