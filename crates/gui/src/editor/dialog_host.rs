//! Native dialogs and editor windows. See `Modal_Dialog` and `Option_Dialog` in the classic
//! reference source.
//! Measure the client area independently of the native window frame. LGPL-3.0-only.
use super::*;
mod fit;

#[derive(Clone, Default)]
struct State {
    size: Option<Vec2>,
    positioned: bool,
    title: String,
    client: Option<egui::Id>,
}
fn state_key(id: egui::ViewportId) -> egui::Id {
    egui::Id::unique(("native-dialog-state", id))
}
fn native(ctx: &egui::Context) -> bool {
    let id = ctx.viewport_id();
    !ctx.embed_viewports()
        && ctx.data(|d| {
            d.get_temp::<bool>(egui::Id::unique(("native-dialog-client", id)))
                .unwrap_or(false)
        })
}
pub(super) fn main_id(kind: &str) -> egui::ViewportId {
    egui::ViewportId::from_hash_of(("polished-map-dialog", kind))
}
fn error_id() -> egui::ViewportId {
    main_id("nested-error")
}

/// Release the previous native owner before you open another primary dialog.
pub(super) fn active(ctx: &egui::Context, kind: Option<&str>) {
    let key = egui::Id::unique("active-native-dialog");
    let next = kind.map(main_id);
    let previous = ctx.data_mut(|d| {
        let old = d.get_temp::<Option<egui::ViewportId>>(key).flatten();
        d.insert_temp(key, next);
        old
    });
    if previous != next
        && let Some(id) = previous
    {
        egui_winit::modal_windows::detach(ctx, id);
        ctx.data_mut(|d| {
            d.remove::<State>(state_key(id));
        });
        if next.is_none() {
            ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Focus);
        }
    }
}

pub(super) fn block_input(ctx: &egui::Context) {
    ctx.input_mut(|i| {
        i.events.clear();
        i.keys_down.clear();
        i.pointer = Default::default();
        i.modifiers = egui::Modifiers::NONE;
    });
    ctx.stop_dragging();
}

fn centered(parent: Rect, size: Vec2, decoration_offset: Vec2) -> Pos2 {
    parent.center() - size * 0.5 - decoration_offset
}

/// Create the window for Help or a modal form. On Windows, set caption colors before the first
/// frame.
/// Only modal forms request X11 dialog hints.
pub(super) fn secondary_window(title: &str) -> egui::ViewportBuilder {
    let builder = egui::ViewportBuilder::default()
        .with_title(title)
        .with_icon(artwork::viewport_icon());
    #[cfg(windows)]
    let builder = builder.with_window_type(egui::X11WindowType::Dialog);
    builder
}

pub(super) enum Placement {
    Offset,
    Center,
}

/// Create a window that the user can resize.
/// Set size and position only when the window opens. A later frame must keep the size that the
/// user chose.
pub(super) struct Companion {
    pub title: &'static str,
    pub viewport: egui::ViewportId,
    pub embedded_id: egui::Id,
    pub size: Vec2,
    pub minimum: Vec2,
    pub opening: bool,
    pub placement: Placement,
}

impl Companion {
    fn origin(&self, parent: Rect, frame_size: Vec2) -> Pos2 {
        match self.placement {
            Placement::Offset => parent.min + Vec2::splat(48.0),
            Placement::Center => centered(parent, frame_size, Vec2::ZERO),
        }
    }

    pub fn builder(&self, parent: Rect, decorations: Vec2) -> egui::ViewportBuilder {
        let builder = secondary_window(self.title)
            .with_resizable(true)
            .with_min_inner_size(self.minimum);
        if self.opening {
            builder
                .with_inner_size(self.size)
                .with_position(self.origin(parent, self.size + decorations))
                .with_active(true)
        } else {
            builder
        }
    }

    /// Return true for a close request on an enabled window. The caller can also close it with
    /// a button or shortcut.
    pub fn show(
        self,
        ctx: &egui::Context,
        enabled: bool,
        mut content: impl FnMut(&mut egui::Ui),
    ) -> bool {
        let mut open = true;
        let mut draw = |ui: &mut egui::Ui| {
            if !enabled {
                ui.disable();
            }
            content(ui);
        };
        if ctx.embed_viewports() {
            let mut window = egui::Window::new(self.title)
                .id(self.embedded_id)
                .open(&mut open)
                .collapsible(false)
                .resizable(true)
                .min_size(self.minimum)
                .default_size(self.size);
            if self.opening {
                window = window.current_pos(self.origin(ctx.content_rect(), self.size));
            }
            window.show(ctx, draw);
        } else {
            // Center the outer frame. The parent frame usually gives the child border size,
            // except in full screen mode.
            let (parent, decorations) = ctx.input(|i| {
                let v = i.viewport();
                let extra = v
                    .outer_rect
                    .zip(v.inner_rect)
                    .map_or(Vec2::ZERO, |(frame, client)| {
                        (frame.size() - client.size()).max(Vec2::ZERO)
                    });
                (v.outer_rect, extra)
            });
            let builder = self.builder(parent.unwrap_or_else(|| ctx.content_rect()), decorations);
            ctx.show_viewport_immediate(self.viewport, builder, |ui, _| {
                if self.opening
                    && matches!(self.placement, Placement::Center)
                    && let Some(parent) = parent
                    && let Some(frame) = ui.input(|i| i.viewport().outer_rect)
                    && frame.size() != self.size + decorations
                {
                    let origin = self.origin(parent, frame.size());
                    ui.ctx()
                        .send_viewport_cmd(egui::ViewportCommand::OuterPosition(origin));
                }
                draw(ui);
                if ui.input(|i| i.viewport().close_requested()) {
                    if enabled {
                        open = false;
                    } else {
                        ui.ctx()
                            .send_viewport_cmd(egui::ViewportCommand::CancelClose);
                    }
                }
            });
        }
        enabled && !open
    }
}

/// Keep the form in the viewport callback. Clipboard shortcuts use the child input before
/// display. Enter and Escape use it after display.
pub(super) fn show(
    ctx: &egui::Context,
    id: egui::ViewportId,
    mut content: impl FnMut(&egui::Context),
) {
    // eframe maps the parent after the first frame. Before that, Wayland can center a dialog
    // on a parent of zero size.
    // Part of the dialog can then fall outside the screen.
    if !ctx.embed_viewports() && ctx.cumulative_frame_nr() == 0 {
        ctx.request_repaint();
        return;
    }
    let parent = ctx.viewport_id();
    let parent_rect = ctx.input(|i| i.viewport().inner_rect.or(i.viewport().outer_rect));
    let state = ctx
        .data(|d| d.get_temp::<State>(state_key(id)))
        .unwrap_or_default();
    let size = state.size.unwrap_or(Vec2::new(360.0, 200.0));
    let mut builder = secondary_window(if state.title.is_empty() {
        "Polished Map NG"
    } else {
        &state.title
    })
    .with_inner_size(size)
    .with_resizable(false)
    .with_minimize_button(false)
    .with_maximize_button(false)
    .with_taskbar(false)
    .with_visible(state.size.is_some());
    #[cfg(not(windows))]
    {
        builder = builder.with_window_type(egui::X11WindowType::Dialog);
    }
    if !state.positioned
        && let Some(parent_rect) = parent_rect
    {
        builder = builder.with_position(centered(parent_rect, size, Vec2::ZERO));
    }
    if let Err(reason) = egui_winit::modal_windows::set_parent(ctx, id, parent) {
        // Report window ownership errors and keep the draft.
        log_native_error(ctx, reason);
    }
    ctx.show_viewport_immediate(id, builder, |ui, _| {
        let child_ctx = ui.ctx();
        artwork::install_window_icons(child_ctx);
        child_ctx.data_mut(|d| d.insert_temp(egui::Id::unique(("native-dialog-client", id)), true));
        let blocked = egui_winit::modal_windows::is_blocked(child_ctx, id);
        if blocked {
            block_input(child_ctx);
        }
        if child_ctx.input(|i| i.viewport().close_requested()) {
            child_ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if !blocked {
                // Escape cancels the form if no control takes the key. A window close request
                // always cancels the form.
                egui::Popup::close_all(child_ctx);
                child_ctx.input_mut(|i| {
                    i.events.push(egui::Event::Key {
                        key: egui::Key::Escape,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: egui::Modifiers::NONE,
                    })
                });
            }
        }
        content(child_ctx);
        let measured = child_ctx
            .data(|d| d.get_temp::<State>(state_key(id)))
            .unwrap_or_default();
        if let Some(size) = measured.size {
            // At a fractional scale, a whole number of physical pixels can give a fractional client size.
            if (child_ctx.content_rect().size() - size).abs().max_elem()
                * child_ctx.pixels_per_point()
                > 0.75
            {
                child_ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
            }
            if !measured.positioned {
                if let Some(parent_rect) = parent_rect {
                    let offset = child_ctx.input(|i| {
                        let v = i.viewport();
                        v.inner_rect
                            .zip(v.outer_rect)
                            .map_or(Vec2::ZERO, |(inner, outer)| inner.min - outer.min)
                    });
                    child_ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(centered(
                        parent_rect,
                        size,
                        offset,
                    )));
                }
                child_ctx.data_mut(|d| {
                    d.get_temp_mut_or_default::<State>(state_key(id)).positioned = true
                });
                child_ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                child_ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
        }
    });
}
fn log_native_error(ctx: &egui::Context, reason: &'static str) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("native-dialog-error"), reason));
}
pub(super) fn take_error(ctx: &egui::Context) -> Option<&'static str> {
    ctx.data_mut(|d| d.remove_temp::<&'static str>(egui::Id::unique("native-dialog-error")))
        .or_else(|| egui_winit::modal_windows::take_error(ctx))
}

pub(super) fn error_parent(ctx: &egui::Context) {
    if let Err(reason) = egui_winit::modal_windows::set_parent(ctx, error_id(), ctx.viewport_id()) {
        log_native_error(ctx, reason);
    }
    block_input(ctx);
}
pub(super) fn error(ctx: &egui::Context, message: &str) -> bool {
    let mut done = false;
    show(ctx, error_id(), |ctx| {
        done = message_dialog::show(ctx, "error", message_dialog::Kind::Error, message);
    });
    if done {
        clear_error(ctx);
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }
    done
}
pub(super) fn clear_error(ctx: &egui::Context) {
    egui_winit::modal_windows::detach(ctx, error_id());
    ctx.data_mut(|d| {
        d.remove::<State>(state_key(error_id()));
    });
}

pub(super) struct ClientResponse {
    #[cfg(test)]
    pub response: egui::Response,
    any_popup_open: bool,
}

impl ClientResponse {
    /// Look for popups before and after the frame. A key that opens or closes a popup must
    /// leave the form open.
    pub fn decision(
        &self,
        ctx: &egui::Context,
        clicked: actions::Decision,
        allow_enter: bool,
    ) -> actions::Decision {
        use actions::Decision;
        let command_cancel = ctx.os().is_mac()
            && ctx.input_mut(|i| {
                shortcuts::consume_exact(i, egui::Modifiers::COMMAND, egui::Key::Period)
            });
        if self.any_popup_open || egui::Popup::is_any_open(ctx) {
            if command_cancel {
                egui::Popup::close_all(ctx);
            }
            return clicked;
        }
        ctx.input_mut(|i| {
            if command_cancel || i.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
                Decision::Cancel
            } else if allow_enter
                && i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                && clicked == Decision::Pending
            {
                Decision::Accept
            } else {
                clicked
            }
        })
    }
}

/// Share the layout and shortcuts for simple OK and Cancel forms.
pub(super) fn confirm(
    ctx: &egui::Context,
    id: egui::Id,
    content: impl FnOnce(&mut egui::Ui) -> actions::Decision,
) -> actions::Decision {
    let mut clicked = actions::Decision::Pending;
    let modal = client(ctx, id, |ui| clicked = content(ui));
    modal.decision(ctx, clicked, true)
}

pub(super) fn client(
    ctx: &egui::Context,
    id: egui::Id,
    content: impl FnOnce(&mut egui::Ui),
) -> ClientResponse {
    if !native(ctx) {
        let response = egui::Modal::new(id).show(ctx, |ui| fit::show(ui, id, content));
        return ClientResponse {
            #[cfg(test)]
            response: response.response,
            any_popup_open: response.any_popup_open,
        };
    }
    let any_popup_open = egui::Popup::is_any_open(ctx);
    let layer = egui::LayerId::new(egui::Order::Middle, id);
    let bounds = ctx.content_rect();
    // A bare Ui does not register an Area. Register the native client for input such as
    // sliders and drag operations.
    // Popups above the client must get input first.
    ctx.memory_mut(|memory| {
        memory.areas_mut().set_state(
            layer,
            egui::AreaState {
                pivot_pos: Some(bounds.min),
                size: Some(bounds.size()),
                ..Default::default()
            },
        );
    });
    let mut ui = egui::Ui::new(
        ctx.clone(),
        id,
        egui::UiBuilder::new().layer_id(layer).max_rect(bounds),
    );
    // egui limits a list to its native viewport. Allow space for the list in the Open dialog.
    if id == egui::Id::unique("open-options") {
        ui.set_min_height(300.0_f32.min(fit::limit(ctx).y));
    }
    ui.painter()
        .rect_filled(ui.max_rect(), 0.0, ui.visuals().panel_fill);
    if egui_winit::modal_windows::is_blocked(ctx, ctx.viewport_id()) {
        ui.disable();
    }
    let key = state_key(ctx.viewport_id());
    ctx.data_mut(|d| {
        let state = d.get_temp_mut_or_default::<State>(key);
        if state.client != Some(id) {
            state.positioned = false;
            state.client = Some(id);
        }
    });
    fit::show(&mut ui, id, content);
    let size = ui
        .min_rect()
        .size()
        .ceil()
        .max(Vec2::splat(1.0))
        .min(fit::limit(ctx));
    ctx.data_mut(|d| d.get_temp_mut_or_default::<State>(key).size = Some(size));
    ClientResponse {
        #[cfg(test)]
        response: ui.response(),
        any_popup_open,
    }
}
/// Set the native window title or draw the heading in an embedded form.
pub(super) fn heading(ui: &mut egui::Ui, title: &str) {
    if native(ui.ctx()) {
        let key = state_key(ui.ctx().viewport_id());
        // Each title command requests a repaint. Update the title only when it changes.
        let changed = ui.ctx().data_mut(|d| {
            let state = d.get_temp_mut_or_default::<State>(key);
            if state.title == title {
                return false;
            }
            title.clone_into(&mut state.title);
            true
        });
        if changed {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Title(title.to_owned()));
        }
    } else {
        ui.heading(title);
    }
}

#[cfg(test)]
pub(super) const CANCEL_KEYS: [(egui::os::OperatingSystem, egui::Modifiers, egui::Key); 2] = [
    (
        egui::os::OperatingSystem::Nix,
        egui::Modifiers::NONE,
        egui::Key::Escape,
    ),
    (
        egui::os::OperatingSystem::Mac,
        super::pointer::MAC_COMMAND,
        egui::Key::Period,
    ),
];

#[cfg(test)]
mod tests;
