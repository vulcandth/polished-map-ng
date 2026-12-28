//! Keyboard traversal and selection for replaceable form values.
use super::egui;
use egui::{Event, Key};

/// egui delivers a whole pass of text to a focused field before moving focus.
/// When typing straddles Tab, give the old edit, navigation, and new edit
/// separate passes. Let egui choose the destination, including on Shift+Tab.
/// Ordinary key presses and Tab alone need no buffering.
#[derive(Default)]
pub(super) struct TabEdits {
    editing: egui::ViewportIdSet,
    pending: egui::ViewportIdMap<Vec<Event>>,
}

impl egui::Plugin for TabEdits {
    fn debug_name(&self) -> &'static str {
        "Tab between form edits"
    }

    fn input_hook(&mut self, _ctx: &egui::Context, input: &mut egui::RawInput) {
        let id = input.viewport_id;
        let pending = self.pending.remove(&id);
        // Workspace Tab switches modes. Only separate edits when a text
        // control in this particular window is receiving keyboard input.
        if !self.editing.remove(&id) && pending.is_none() {
            return;
        }
        if !input.focused
            || input.viewport().close_requested()
            || input.events.contains(&Event::WindowFocused(false))
        {
            return;
        }
        if let Some(mut pending) = pending {
            pending.append(&mut input.events);
            input.events = pending;
        }

        let events = &mut input.events;
        let Some(tab) = events.iter().position(|e| {
            matches!(e,
                Event::Key { key: Key::Tab, pressed: true, modifiers, .. }
                    if !modifiers.any() || modifiers.shift_only()
            )
        }) else {
            return;
        };
        let edits = |e: &Event| matches!(e, Event::Text(_) | Event::Paste(_) | Event::Cut);
        let split = if events[..tab].iter().any(edits) {
            tab
        } else if events[tab + 1..].iter().any(edits) {
            tab + 1
        } else {
            return;
        };
        self.pending.insert(id, events.split_off(split));
    }

    fn on_end_pass(&mut self, ui: &mut egui::Ui) {
        let id = ui.ctx().viewport_id();
        // egui advertises a caret for any active editable field, including
        // plain keyboard input with no IME composition in progress.
        if ui.ctx().output(|o| o.ime.is_some()) {
            self.editing.insert(id);
        }
        if self.pending.contains_key(&id) {
            ui.ctx().request_repaint();
        }
    }
}

/// Select before TextEdit consumes input so typing immediately after Tab
/// replaces the old value. Shift+Tab grants focus on the following pass.
pub(in crate::editor) fn select_on_tab(ui: &egui::Ui, id: egui::Id, text: &str) {
    if !ui.is_enabled() {
        return;
    }
    let tab = ui.input(|i| i.key_pressed(egui::Key::Tab));
    let layer = ui.layer_id();
    let gained = ui.memory_mut(|m| {
        if tab && !m.has_focus(id) {
            m.interested_in_focus(id, layer);
        }
        m.has_focus(id) && !m.had_focus_last_frame(id)
    });
    if gained && !ui.input(|i| i.pointer.any_down() || i.pointer.any_click()) {
        let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
        state
            .cursor
            .set_char_range(Some(egui::text::CCursorRange::select_all_str(text)));
        state.store(ui.ctx(), id);
    }
}

#[test]
fn queued_text_is_local_to_the_focused_window_and_expires_on_blur() {
    use egui::{Plugin as _, RawInput, ViewportId};

    let ctx = egui::Context::default();
    let mut edits = TabEdits::default();
    let [down, up] = super::tab_events(egui::Modifiers::NONE);
    let mut input = RawInput {
        events: vec![down, up, Event::Text("24".into())],
        ..Default::default()
    };
    // Tab on the canvas has its own meaning. Preserve the entire batch.
    let original = input.events.clone();
    edits.input_hook(&ctx, &mut input);
    assert_eq!(input.events, original);
    edits.editing.insert(ViewportId::ROOT);
    edits.input_hook(&ctx, &mut input);
    assert_eq!(input.events, original[..1]);

    let mut other = RawInput {
        viewport_id: ViewportId::from_hash_of("other dialog"),
        ..Default::default()
    };
    edits.input_hook(&ctx, &mut other);
    assert!(other.events.is_empty());

    input.events.clear();
    input.focused = false;
    edits.input_hook(&ctx, &mut input);
    assert!(input.events.is_empty());
    input.focused = true;
    edits.input_hook(&ctx, &mut input);
    assert!(input.events.is_empty());
}
