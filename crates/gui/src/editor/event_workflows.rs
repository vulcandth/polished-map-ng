//! Event input. See `event.cpp`, `main-window.cpp` and `Event_Options_Dialog` in the classic
//! reference source. LGPL-3.0-only.
//! An event cell spans half a map block. The margin is six cells wide.
mod canvas;
mod dialog;
mod swap_bounds;
#[cfg(all(test, feature = "visual-tests"))]
pub(super) use canvas::draw_warp_label;
pub(super) use canvas::{Marker, canvas_events, draw_event_cursor};
#[cfg(test)]
pub(super) use canvas::{drag_coordinate, marker_cell};
#[cfg(test)]
pub(super) use dialog::measured_field_lines;

use super::documents::EventDocument;
use super::*;
use polished_map_core::{
    EventCommand, EventDefinition, EventKind, Events, palette_swaps::SwapBounds,
};
use polished_map_platform::{ScriptOpenError, ScriptOpenRequest};

pub(super) struct EventUi {
    pub mode: bool,
    pub show: bool,
    pub warp_ids: bool,
    pub auto_load: bool,
    pub drag: Option<usize>,
    swap_drag: Option<swap_bounds::Drag>,
    swap_form: Option<swap_bounds::Form>,
    drag_offset: Vec2,
    pub form: Option<EventForm>,
    pub change: Option<EventChange>,
    pub script_request: Option<ScriptOpenRequest>,
    pub game_boy: bool,
    pub hovered_event: Option<usize>,
    pub cursor: Option<geometry::EventCursor>,
    pub screen: Option<Rect>,
    script_jobs: Vec<mpsc::Receiver<Result<(), ScriptOpenError>>>,
}
impl Default for EventUi {
    fn default() -> Self {
        Self {
            mode: false,
            show: true,
            warp_ids: true,
            auto_load: true,
            drag: None,
            swap_drag: None,
            swap_form: None,
            drag_offset: Vec2::ZERO,
            form: None,
            change: None,
            script_request: None,
            game_boy: false,
            hovered_event: None,
            cursor: None,
            screen: None,
            script_jobs: Vec::new(),
        }
    }
}
impl EventUi {
    pub(super) fn cancel_drag(&mut self) {
        self.drag = None;
        self.swap_drag = None;
    }

    pub(super) fn dragging(&self) -> bool {
        self.drag.is_some() || self.swap_drag.is_some()
    }

    pub(super) fn has_dialog(&self) -> bool {
        self.change.is_some() || self.form.is_some() || self.swap_form.is_some()
    }

    pub(super) fn clear_document_state(&mut self) {
        self.cancel_drag();
        self.swap_form = None;
        self.form = None;
        self.change = None;
        self.script_request = None;
        self.hovered_event = None;
        self.cursor = None;
        self.screen = None;
    }
}
pub(super) enum EventChange {
    Load(PathBuf),
    Reload,
    Unload,
}
pub(super) enum EventAction {
    Move(usize, i16, i16),
    SwapOptions(usize),
    SetBounds(usize, SwapBounds),
    Options(usize),
    Warp(usize),
    ViewScript(usize),
}
pub(super) struct EventForm {
    index: usize,
    definition: EventDefinition,
    defaults: [default_value::DefaultValue<i16>; 2],
    field_heights: Option<[f32; 2]>,
    title: String,
    pub windows_buttons: bool,
    #[cfg(test)]
    pub bounds: Rect,
}

pub(super) fn auto_load_events(
    map: &documents::MapDocument,
    enabled: bool,
) -> (Option<EventDocument>, Option<String>) {
    if !enabled || !map.has_backing_file() {
        return (None, None);
    }
    match map.auto_load_events() {
        Ok(doc) => (doc, None),
        Err(error) => (
            None,
            Some(format!(
                "The map opened, but its event script could not be loaded:\n{error}"
            )),
        ),
    }
}

pub(super) fn resize_with_events(loaded: &mut Loaded, command: &Command) -> Result<bool, String> {
    let mut map = loaded.document.map().clone();
    let old = (map.width(), map.height());
    let changed = map.apply(command).map_err(|e| e.to_string())?;
    if !changed {
        return Ok(false);
    }
    let mut events = loaded.events.clone();
    if let Command::Resize { anchor, .. } = command
        && let Some(events) = &mut events
    {
        let (block_dx, block_dy) = anchor.offset(old, (map.width(), map.height()));
        events
            .apply(&[EventCommand::Translate { block_dx, block_dy }])
            .map_err(|e| e.to_string())?;
    }
    *loaded.document.map_mut() = map;
    loaded.events = events;
    Ok(true)
}

impl Editor {
    fn request_event_script(&mut self, index: Option<usize>) {
        let Some(doc) = self.loaded.as_ref().and_then(|l| l.events.as_ref()) else {
            return;
        };
        let line = match index {
            Some(index) => {
                let Some(event) = doc.script().events().entries().get(index) else {
                    return;
                };
                Some(event.definition().line)
            }
            None => None,
        };
        match ScriptOpenRequest::new(doc.source().path().to_owned(), line) {
            Ok(request) => self.event_ui.script_request = Some(request),
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    /// The native application supplies the launcher. Headless tests keep the request unless
    /// they supply a test launcher.
    pub(super) fn dispatch_event_script(
        &mut self,
        ctx: &egui::Context,
        launch: fn(&ScriptOpenRequest) -> Result<(), ScriptOpenError>,
    ) {
        let Some(request) = self.event_ui.script_request.take() else {
            return;
        };
        let (send, receive) = mpsc::channel();
        let ctx = ctx.clone();
        match std::thread::Builder::new()
            .name("event-script-opener".into())
            .spawn(move || {
                let result = launch(&request);
                let _ = send.send(result);
                ctx.request_repaint();
            }) {
            Ok(_) => {
                self.event_ui.script_jobs.push(receive);
                self.status = "Opening saved event script in external editor…".into();
            }
            Err(e) => self.error = Some(format!("Cannot start the event script opener: {e}")),
        }
    }

    pub(super) fn poll_event_scripts(&mut self) {
        self.event_ui
            .script_jobs
            .retain(|receive| match receive.try_recv() {
                Ok(Ok(())) => {
                    self.status = "Event script opener completed".into();
                    false
                }
                Ok(Err(e)) => {
                    self.error = Some(e.to_string());
                    false
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.error = Some("The event script opener stopped unexpectedly".into());
                    false
                }
                Err(mpsc::TryRecvError::Empty) => true,
            });
    }

    // An event and a palette declaration share the same undo history and file.
    fn edit_script(
        &mut self,
        status: String,
        edit: impl FnOnce(&mut EventDocument) -> Result<bool, polished_map_project::ProjectError>,
    ) -> bool {
        let Some(doc) = self.loaded.as_mut().and_then(|l| l.events.as_mut()) else {
            return false;
        };
        let before = Box::new(doc.clone());
        match edit(doc) {
            Ok(changed) => {
                if changed {
                    self.history.record(history::Step::Events(before));
                    self.status = status;
                }
                true
            }
            Err(e) => {
                self.error = Some(e.to_string());
                false
            }
        }
    }

    pub(super) fn event_action(&mut self, action: EventAction, ctx: &egui::Context) {
        match action {
            EventAction::Move(index, x, y) => {
                self.edit_script(format!("Event {index}    X: {x}    Y: {y}"), |doc| {
                    if doc
                        .script()
                        .events()
                        .entries()
                        .get(index)
                        .is_some_and(|e| (e.definition().x, e.definition().y) == (x, y))
                    {
                        return Ok(false);
                    }
                    doc.apply(&[EventCommand::Move { index, x, y }])?;
                    Ok(true)
                });
            }
            EventAction::SwapOptions(index) => self.open_swap_bounds(Some(index)),
            EventAction::SetBounds(index, bounds) => self.change_swap_bounds(index, bounds),
            EventAction::Options(index) => {
                if let Some(event) = self
                    .loaded
                    .as_ref()
                    .and_then(|l| l.events.as_ref())
                    .and_then(|d| d.script().events().entries().get(index))
                {
                    let d = event.definition().clone();
                    let suffix = event
                        .warp_id()
                        .map(|id| {
                            if d.hex_coordinates {
                                format!(" ${id:X}")
                            } else {
                                format!(" #{id}")
                            }
                        })
                        .unwrap_or_default();
                    self.event_ui.form = Some(EventForm {
                        index,
                        title: format!("{}{suffix}:", d.kind.macro_name()),
                        defaults: [d.x, d.y].map(default_value::DefaultValue::new),
                        field_heights: None,
                        definition: d,
                        windows_buttons: cfg!(windows),
                        #[cfg(test)]
                        bounds: Rect::NOTHING,
                    });
                }
            }
            EventAction::Warp(index) => self.request_warp(index, ctx),
            EventAction::ViewScript(index) => self.request_event_script(Some(index)),
        }
    }
    pub(super) fn request_event_change(&mut self, change: EventChange) {
        if self.loaded.is_none() {
            return;
        }
        if self
            .loaded
            .as_ref()
            .and_then(|l| l.events.as_ref())
            .is_some_and(|d| d.script().is_modified())
        {
            self.event_ui.change = Some(change);
        } else {
            self.perform_event_change(change);
        }
    }
    fn perform_event_change(&mut self, change: EventChange) {
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        let result = match change {
            EventChange::Load(path) => EventDocument::open(&path).map(Some),
            EventChange::Reload => {
                let Some(doc) = &loaded.events else { return };
                doc.reload().map(Some)
            }
            EventChange::Unload => Ok(None),
        };
        match result {
            Ok(doc) => {
                self.history.events_changed();
                self.status = doc.as_ref().map_or_else(
                    || "Event script unloaded".into(),
                    |d| format!("Events: {}", d.source().path().display()),
                );
                loaded.events = doc;
                self.event_ui.clear_document_state();
                if let Err(e) = self.layers.script_changed(loaded) {
                    self.error = Some(e);
                }
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }
    pub(super) fn choose_events(&mut self) {
        if self.loaded.is_none() {
            return;
        }
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Event script", &["asm"])
            .pick_file()
        {
            self.request_event_change(EventChange::Load(path));
        }
    }
    pub(super) fn save_events(&mut self) {
        if let Some(doc) = self.loaded.as_mut().and_then(|l| l.events.as_mut()) {
            let name = save_feedback::basename(doc.source().path());
            let result = if doc.script().is_modified() {
                doc.save()
            } else {
                Ok(())
            };
            match result {
                Ok(()) => {
                    self.history.events_changed();
                    self.status = "Event script saved".into();
                    self.saved_message(name);
                }
                Err(e) => self.error = Some(e.to_string()),
            }
        }
    }
    pub(super) fn event_data_menu(&mut self, ui: &mut crate::editor::menu_popup::Menu<'_>) {
        if ui.action(self.loaded.is_some(), "Load Event Script…") {
            self.choose_events();
        }
        let enabled = self.loaded.as_ref().is_some_and(|l| l.events.is_some());
        if ui.action(enabled, "Save Event Script") {
            self.save_events();
        }
        if ui.action(enabled, "View Event Script") {
            self.request_event_script(None);
        }
        if ui.action(enabled, "Reload Event Script") {
            self.request_event_change(EventChange::Reload);
        }
        if ui.action(enabled, "Unload Event Script") {
            self.request_event_change(EventChange::Unload);
        }
    }
    pub(super) fn set_event_mode(&mut self, mode: bool) {
        self.event_ui.mode = mode;
        self.event_ui.cancel_drag();
        self.stroke.clear();
    }
    pub(super) fn event_shortcuts(&mut self, ctx: &egui::Context) {
        let shift = egui::Modifiers::COMMAND | egui::Modifiers::SHIFT;
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Tab)) {
            // egui prepares focus changes before the controls get input. Cancel the change
            // when Tab switches modes.
            ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
            self.set_event_mode(!self.event_ui.mode);
        }
        if commands::EVENTS.pressed(ctx) {
            self.set_event_mode(true);
        }
        if commands::BLOCKS.pressed(ctx) {
            self.set_event_mode(false);
        }
        if commands::EVENTS_VISIBLE.pressed(ctx) {
            self.event_ui.show = !self.event_ui.show;
        }
        if commands::WARPS.pressed_exact(ctx) {
            self.event_ui.warp_ids = !self.event_ui.warp_ids;
        }
        if commands::SCREEN.pressed(ctx) {
            self.event_ui.game_boy = !self.event_ui.game_boy;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::U)) {
            self.request_event_script(None);
        }
        if ctx.input_mut(|i| i.consume_key(shift, egui::Key::A)) {
            self.save_events();
        } else if commands::LOAD_EVENTS.pressed(ctx) {
            self.choose_events();
        }
        if commands::RULERS.pressed(ctx) {
            self.rulers = !self.rulers;
        } else if commands::RELOAD_EVENTS.pressed(ctx) {
            self.request_event_change(EventChange::Reload);
        }
        if ctx.input_mut(|i| i.consume_key(shift, egui::Key::W)) {
            self.request_event_change(EventChange::Unload);
        }
    }
    fn request_warp(&mut self, index: usize, ctx: &egui::Context) {
        let Some(loaded) = &self.loaded else {
            return;
        };
        let Some(event) = loaded
            .events
            .as_ref()
            .and_then(|d| d.script().events().entries().get(index))
        else {
            return;
        };
        let Some(name) = event.warp_constant().filter(|n| !n.is_empty()) else {
            return;
        };
        let target = match polished_map_project::warp_target(&loaded.document, event)
            .map_err(|e| e.to_string())
        {
            Ok(path) => path,
            Err(error) => {
                self.error = Some(error);
                return;
            }
        };
        let path = target.path();
        if path == loaded.document.path()
            && target
                .constant()
                .is_none_or(|id| id == loaded.document.as_ref().metadata().constant)
        {
            self.error = Some(format!("{name} is already open"));
            return;
        }
        if !path.is_file() {
            self.error = Some(format!("Could not warp to {}", path.display()));
            return;
        }
        self.request_document(ctx, DocumentAction::Warp(target));
    }

    pub(super) fn open_warp(
        &mut self,
        target: impl Into<polished_map_project::MapDestination>,
        ctx: &egui::Context,
    ) {
        let target = target.into();
        let path = target.path().to_owned();
        if let Some(root) = self
            .loaded
            .as_ref()
            .and_then(|l| l.document.as_ref().metadata().root.clone())
            && target.constant().is_some()
        {
            self.prepare_map_options(root, Some(path), Some(target));
        } else {
            self.prepare_open(path);
        }
        if self.open_form.as_ref().is_some_and(|f| {
            f.recovery.is_none() && f.width > 0 && f.height > 0 && !f.tileset.is_empty()
        }) {
            let form = self.open_form.take().expect("checked open form");
            self.start_load(form, ctx);
        }
    }
}
