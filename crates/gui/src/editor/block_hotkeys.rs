//! Pinned master Main_Window::{handle_hotkey,select_metatile} and
//! Metatile_Button::draw. LGPL-3.0-only. Bindings belong to the open map session,
//! not the document, undo history, or saved preferences.
use super::*;

use shortcuts::DIGITS as KEYS;

/// FLTK shortcuts use the unshifted digit. Winit may instead report `!` or
/// another layout's punctuation as the logical key. Only normalize editor
/// shortcuts, after the text-focus/modal guard; never rewrite text entry.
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
        // One digit per block and one block per digit, as in the two upstream maps.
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

/// Pointer hit testing needs the scrolled rectangles, which are known only
/// when each panel is laid out. Keep later digit presses in the same sequence.
pub(super) enum BlockInput {
    Pointer(egui::Event),
    Digit(usize, egui::Modifiers),
    Sidebar(u8, egui::PointerButton),
    Transfer(asset_drag::Transfer<u8>),
    Map(pointer::Input<Point>),
}

impl Editor {
    /// Return whether the digit selected a block and consumed the shortcut.
    fn apply_digit(&mut self, digit: usize, modifiers: egui::Modifiers) -> bool {
        if modifiers.ctrl {
            if modifiers.shift {
                self.block_hotkeys.0[digit] = None;
            } else if usize::from(self.selected) < self.textures.len() {
                self.block_hotkeys.assign(digit, self.selected);
            }
            // Source returns 0 here: e.g. Ctrl+Shift+3/4 also toggles View.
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
        let mut pending_binding = false;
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
                // Resolve keyboard-only selection before calculating sidebar scroll.
                if !after_button {
                    return !self.apply_digit(digit, modifiers);
                }
                // Leave unbound Alt+digits for Open Recent unless a queued
                // assignment or clear could change which command owns the key.
                if !modifiers.ctrl && !pending_binding && self.block_hotkeys.0[digit].is_none() {
                    return true;
                }
                pending_binding |= modifiers.ctrl;
                batch.push(BlockInput::Digit(digit, modifiers));
                modifiers.ctrl
            });
        });
        batch
    }
}

/// Source half-block thresholds are inclusive. ScrollArea clamps to its content.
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
    // update_layout gives the source button width ms+1; draw offsets x by -z-2.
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
