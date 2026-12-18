//! Popup layout from master widgets.h/Main_Window::initialize and FLTK 1.4.5
//! Fl_Menu.cxx. Based in part on the work of the FLTK project, Copyright
//! 1998-2024 Bill Spitzak and others. See NOTICE.md and LICENSES/FLTK.txt.
//! Rust adaptation: LGPL-3.0-only. Native fonts and theme glyphs remain separate.
use super::*;
use std::sync::Arc;

mod marks;
mod presenter;
pub(super) use presenter::Menu;
mod mnemonics;
mod specs;
#[cfg(test)]
mod tests;

const TAG: &str = "polished-map-popup";
const LEADING: f32 = 4.0;
const SEPARATOR_HEIGHT: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Mark {
    Blank,
    Check,
    Radio,
    Submenu,
}

#[derive(Clone, Copy)]
pub(super) struct Spec<'a> {
    pub name: &'a str,
    mark: Mark,
    shortcut: &'a str,
    divider: bool,
    verbatim: bool,
    mnemonic: Option<mnemonics::Mnemonic>,
}

impl<'a> Spec<'a> {
    const fn new(name: &'a str, mark: Mark, shortcut: &'a str, divider: bool) -> Self {
        Self {
            name,
            mark,
            shortcut,
            divider,
            verbatim: false,
            mnemonic: None,
        }
    }

    const fn command(command: commands::Command, mark: Mark, divider: bool) -> Self {
        Self::new(command.name, mark, command.shortcut, divider)
    }

    const fn mnemonic(mut self, key: egui::Key) -> Self {
        self.mnemonic = Some(mnemonics::Mnemonic::Key(key));
        self
    }

    pub(super) fn recent(name: &'a str, shortcut: &'a str, divider: bool) -> Self {
        Self {
            verbatim: true,
            mnemonic: if name == "Clear Recent" {
                Some(mnemonics::Mnemonic::Key(egui::Key::R))
            } else {
                mnemonics::label_key(name)
            },
            ..Self::new(name, Mark::Blank, shortcut, divider)
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Metrics {
    width: f32,
    row: f32,
    key_width: f32,
    count: usize,
    separators: usize,
}

impl Metrics {
    /// Input widths already include the source label/check/image measurement.
    /// Popup border inset is one point (OS_PANEL_THIN_UP_BOX, both themes).
    fn measured(items: &[(Vec2, bool, Vec2)], title: f32) -> Self {
        let mut width: f32 = 0.0;
        let mut row: f32 = 1.0;
        let mut modifiers: f32 = 0.0;
        let mut keys: f32 = 0.0;
        for &(label, submenu, shortcut) in items {
            width = width.max(label.x + if submenu { 14.0 } else { 0.0 });
            row = row.max(label.y + LEADING);
            modifiers = modifiers.max(shortcut.x);
            keys = keys.max(shortcut.y);
        }
        Self {
            width: (width + modifiers + keys + 9.0).max(title + 12.0),
            row,
            key_width: keys,
            count: items.len(),
            separators: 0,
        }
    }

    fn height(self) -> f32 {
        if self.count == 0 {
            5.0
        } else {
            self.count as f32 * self.row + self.separators as f32 * SEPARATOR_HEIGHT + 1.0
        }
    }
}

fn command_icon(name: &str) -> Option<icons::Icon> {
    use icons::Icon::*;
    Some(match name {
        "Help" => Help,
        "Switch Mode" => SwitchMode,
        "Close" => Close,
        "Exit" => Exit,
        "Palettes" => PaletteSets,
        "New…" => New,
        "Open…" => Open,
        "Save" => Save,
        "Print…" => Print,
        "Load Event Script…" => LoadEvents,
        "Reload Event Script" => Reload,
        "Load Palettes…" => LoadPalettes,
        "Edit Current Palettes…" => Palettes,
        "Undo" => Undo,
        "Redo" => Redo,
        "Copy Block" => Copy,
        "Paste Block" => Paste,
        "Resize Blockset…" => ResizeBlockset,
        "Resize Map…" => Resize,
        "Change Tileset…" => ChangeTileset,
        "Edit Tileset…" => Tileset,
        "Change Roof…" => ChangeRoof,
        "Edit Roof…" => Roof,
        _ => return None,
    })
}

struct Item {
    icon: Option<icons::Icon>,
    name: String,
    mark: Mark,
    divider: bool,
    label: Arc<egui::Galley>,
    shortcut: Shortcut,
    mnemonic: Option<mnemonics::Mnemonic>,
}

struct Prepared {
    items: Vec<Item>,
    metrics: Metrics,
    popup_size: Vec2,
}

fn font_size(_ctx: &egui::Context) -> f32 {
    #[cfg(test)]
    if let Some(size) = _ctx.data(|d| d.get_temp::<f32>(egui::Id::unique("menu-test-font-size"))) {
        return size;
    }
    crate::editor::fonts::ui_size(cfg!(windows))
}

#[cfg(test)]
pub(super) fn test_font_size(ctx: &egui::Context, size: f32) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("menu-test-font-size"), size));
}

fn shortcut_parts(shortcut: &str, mac: bool) -> (String, String) {
    let Some((mods, key)) = shortcut.rsplit_once('+') else {
        return (String::new(), shortcut.into());
    };
    let mut prefix = String::new();
    if mac {
        if mods.contains('S') {
            prefix.push('⇧');
        }
        if mods.contains('A') {
            prefix.push('⌥');
        }
        if mods.contains('C') {
            prefix.push('⌘');
        }
    } else {
        if mods.contains('C') {
            prefix.push_str("Ctrl+");
        }
        if mods.contains('A') {
            prefix.push_str("Alt+");
        }
        if mods.contains('S') {
            prefix.push_str("Shift+");
        }
    }
    (prefix, key.into())
}

/// Match the modifier text and symbol font used by the corresponding menu entry.
pub(in crate::editor) trait ShortcutHint {
    fn shortcut_hint(self, title: &str, shortcut: &str) -> egui::Response;
    fn command_hint(self, command: commands::Command) -> egui::Response;
}

impl ShortcutHint for egui::Response {
    fn command_hint(self, command: commands::Command) -> egui::Response {
        self.shortcut_hint(command.hint(), command.shortcut)
    }
    fn shortcut_hint(self, title: &str, shortcut: &str) -> egui::Response {
        self.on_hover_ui(|ui| shortcut_tooltip(ui, title, shortcut))
    }
}

/// Menu rows and hints both join the UI font to a separate Mac symbol face.
/// Align visible pixels with the adjacent key, independent of line metrics.
struct Shortcut {
    modifiers: Arc<egui::Galley>,
    key: Arc<egui::Galley>,
    modifier_offset: f32,
}

impl Shortcut {
    fn layout(ui: &egui::Ui, font: &egui::FontId, shortcut: &str) -> Self {
        let mac = ui.ctx().os() == egui::os::OperatingSystem::Mac;
        let (mods, key) = shortcut_parts(shortcut, mac);
        let symbols = mac && !mods.is_empty();
        let modifier_font = if symbols {
            fonts::symbol_font(font.size)
        } else {
            font.clone()
        };
        let modifiers = ui
            .painter()
            .layout_no_wrap(mods, modifier_font, Color32::WHITE);
        let key = ui
            .painter()
            .layout_no_wrap(key, font.clone(), Color32::WHITE);
        let modifier_offset =
            if symbols && modifiers.mesh_bounds.is_finite() && key.mesh_bounds.is_finite() {
                key.mesh_bounds.center().y - modifiers.mesh_bounds.center().y
            } else {
                0.0
            };
        Self {
            modifiers,
            key,
            modifier_offset,
        }
    }

    fn paint(&self, painter: &egui::Painter, origin: Pos2, color: Color32) {
        if !self.modifiers.text().is_empty() {
            painter.galley_with_override_text_color(
                origin + Vec2::new(-self.modifiers.size().x, self.modifier_offset),
                self.modifiers.clone(),
                color,
            );
        }
        painter.galley_with_override_text_color(origin, self.key.clone(), color);
    }
}

fn shortcut_tooltip(ui: &mut egui::Ui, title: &str, source: &str) {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let shortcut = Shortcut::layout(ui, &font, source);
    let label = format!(
        "{title} ({}{})",
        shortcut.modifiers.text(),
        shortcut.key.text()
    );
    if ui.ctx().os() != egui::os::OperatingSystem::Mac {
        ui.label(label);
        return;
    }
    let color = ui.visuals().text_color();
    let prefix = ui
        .painter()
        .layout_no_wrap(format!("{title} ("), font.clone(), color);
    let end = ui.painter().layout_no_wrap(")".into(), font, color);
    let split = prefix.size().x + shortcut.modifiers.size().x;
    let size = Vec2::new(
        split + shortcut.key.size().x + end.size().x,
        prefix.size().y,
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &label));
    let key_pos = rect.min + Vec2::new(split, 0.0);
    ui.painter().galley(rect.min, prefix, color);
    shortcut.paint(ui.painter(), key_pos, color);
    ui.painter()
        .galley(key_pos + Vec2::new(shortcut.key.size().x, 0.), end, color);
}

impl Prepared {
    fn new(ui: &egui::Ui, title: &str, specs: &[Spec<'_>]) -> Self {
        let font = egui::FontId::proportional(font_size(ui.ctx()));
        let text = |s: String| ui.painter().layout_no_wrap(s, font.clone(), Color32::WHITE);
        let mut measured = Vec::new();
        let items = specs
            .iter()
            .map(|spec| {
                // OS_MENU_ITEM adds one leading and nine trailing spaces. Public
                // accessible labels retain the app's existing Unicode ellipsis.
                let display = if spec.verbatim {
                    spec.name.into()
                } else {
                    spec.name.replace('…', "...")
                };
                let label = text(format!(" {display}         "));
                let shortcut = Shortcut::layout(ui, &font, spec.shortcut);
                let mut size = label.size().ceil();
                size.x += match spec.mark {
                    Mark::Blank | Mark::Submenu => {
                        size.y = size.y.max(16.0);
                        16.0
                    }
                    Mark::Check | Mark::Radio => 18.0,
                };
                measured.push((
                    size,
                    spec.mark == Mark::Submenu,
                    Vec2::new(
                        shortcut.modifiers.size().x.floor(),
                        if spec.shortcut.is_empty() {
                            0.0
                        } else {
                            shortcut.key.size().x.floor() + 4.0
                        },
                    ),
                ));
                Item {
                    icon: if spec.verbatim {
                        None
                    } else {
                        command_icon(spec.name)
                    },
                    name: spec.name.into(),
                    mark: spec.mark,
                    divider: spec.divider,
                    label,
                    shortcut,
                    mnemonic: spec.mnemonic,
                }
            })
            .collect();
        let mut metrics = Metrics::measured(&measured, text(title.into()).size().x.ceil());
        metrics.separators = specs.iter().filter(|item| item.divider).count();
        // Leave the title bar reachable on short screens. A popup taller
        // than the space below it is otherwise moved up over adjacent titles.
        let available = ui.ctx().content_rect().height() - geometry::MENU_HEIGHT;
        if metrics.count > 0 && metrics.height() > available {
            let reduction = ((metrics.height() - available) / metrics.count as f32).ceil();
            // Compact only if every command can fit. Once scrolling is needed,
            // keep normal hit targets and the measured text padding.
            if reduction <= LEADING && metrics.row - reduction >= 17.0 {
                metrics.row -= reduction;
            }
        }
        // Reducing leading alone cannot fit every command in a short window.
        // Reserve the bar outside the item column, including for submenus.
        let height = metrics.height().min(available.max(2.0));
        let width = metrics.width
            + if height < metrics.height() {
                ui.spacing().scroll.allocated_width()
            } else {
                0.0
            };
        Self {
            items,
            metrics,
            popup_size: Vec2::new(width, height),
        }
    }
}

fn scope<R>(
    ui: &mut egui::Ui,
    title: &str,
    specs: &[Spec<'_>],
    contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let prepared = Arc::new(Prepared::new(ui, title, specs));
    let size = prepared.popup_size - Vec2::splat(2.0);
    ui.scope_builder(
        egui::UiBuilder::new()
            .ui_stack_info(egui::UiStackInfo::default().with_tag_value(TAG, prepared)),
        |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.set_width(size.x);
            ui.set_min_height(size.y);
            contents(ui)
        },
    )
    .inner
}

fn prepared(ui: &egui::Ui) -> Arc<Prepared> {
    ui.stack()
        .iter()
        .find_map(|s| s.info.tags.get_downcast::<Arc<Prepared>>(TAG).cloned())
        .expect("menu rows must be inside their measured popup")
}

fn popup_scope<R>(
    ui: &mut egui::Ui,
    title: &str,
    specs: &[Spec<'_>],
    contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    scope(ui, title, specs, |ui| {
        // egui fades the Area, but command glyphs use their own painter.
        // Give the background the same opacity from the first visible frame.
        ui.set_opacity(1.0);
        let menu = prepared(ui);
        let bounds = Rect::from_min_size(
            ui.next_widget_position() - Vec2::splat(1.0),
            menu.popup_size,
        );
        // Keep source-derived menu geometry, using the application's popup
        // surface instead of the unrelated FLTK theme's gray background.
        ui.painter().rect(
            bounds,
            0.0,
            ui.visuals().window_fill,
            ui.visuals().widgets.noninteractive.bg_stroke,
            egui::StrokeKind::Inside,
        );
        if menu.metrics.height() <= menu.popup_size.y {
            return contents(ui);
        }
        // An area keeps its offset between openings by default. Start at the
        // first command each time, without resetting a live menu during a repaint.
        let last_seen = ui.make_persistent_id("last-scrollable-menu-frame");
        let frame = ui.ctx().cumulative_frame_nr();
        let reopened = ui.data_mut(|data| {
            let last = data.get_temp::<u64>(last_seen);
            data.insert_temp(last_seen, frame);
            last.is_none_or(|last| frame.saturating_sub(last) > 1)
        });
        let mut scroll = egui::ScrollArea::vertical()
            .max_height(menu.popup_size.y - 2.0)
            .min_scrolled_height(0.0)
            .animated(false)
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible);
        if reopened {
            scroll = scroll.vertical_scroll_offset(0.0);
        }
        widgets::scrollbar::show(ui, scroll, "commands", menu.metrics.row, |ui, _| {
            contents(ui)
        })
        .inner
    })
}

pub(super) fn config() -> egui::containers::menu::MenuConfig {
    egui::containers::menu::MenuConfig::new()
        // Command rows close explicitly. A scrollbar press is not a command.
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .submenu_gap(0.0)
        .style(|style: &mut egui::Style| {
            egui::containers::menu::menu_style(style);
            style.spacing.menu_margin = egui::Margin::ZERO;
            style.visuals.menu_corner_radius = egui::CornerRadius::ZERO;
            style.visuals.window_stroke = egui::Stroke::new(1.0, Color32::TRANSPARENT);
        })
}

pub(super) fn menu<R>(ui: &mut egui::Ui, name: &str, contents: impl FnOnce(&mut egui::Ui) -> R) {
    menu_with_specs(ui, name, specs::group(name), contents);
}

pub(super) fn bar_padding(ui: &egui::Ui) -> f32 {
    let labels = [
        "File", "Data", "Edit", "View", "Mode", "Tools", "Options", "Help",
    ];
    let font = egui::TextStyle::Button.resolve(ui.style());
    let text_width: f32 = labels
        .iter()
        .map(|name| {
            ui.painter()
                .layout_no_wrap((*name).into(), font.clone(), ui.visuals().text_color())
                .size()
                .x
        })
        .sum();
    // Six points per side at normal widths, uniformly reduced only when
    // necessary to keep every menu reachable in the minimum-width window.
    ((ui.available_width() - text_width - 7.0 * ui.spacing().item_spacing.x) / 16.0).clamp(2.0, 6.0)
}

fn menu_with_specs<R>(
    ui: &mut egui::Ui,
    name: &str,
    specs: &[Spec<'_>],
    contents: impl FnOnce(&mut egui::Ui) -> R,
) {
    let response = ui
        .scope(|ui| {
            let open = mnemonics::is_open(ui.ctx(), name);
            let widgets = &mut ui.visuals_mut().widgets;
            if open {
                widgets.inactive = widgets.hovered;
            }
            widgets.inactive.corner_radius = egui::CornerRadius::ZERO;
            widgets.hovered.corner_radius = egui::CornerRadius::ZERO;
            widgets.active.corner_radius = egui::CornerRadius::ZERO;
            ui.menu_button(name, |ui| {
                mnemonics::within(ui, name, |ui| popup_scope(ui, name, specs, contents))
            })
        })
        .inner;
    mnemonics::remember(
        ui.ctx(),
        name,
        egui::Popup::menu(&response.response).get_id(),
    );
}

pub(super) use mnemonics::begin;

pub(super) fn submenu<R>(ui: &mut egui::Ui, name: &str, contents: impl FnOnce(&mut egui::Ui) -> R) {
    submenu_with(ui, name, specs::group(name), contents);
}

pub(super) fn submenu_with<R>(
    ui: &mut egui::Ui,
    name: &str,
    specs: &[Spec<'_>],
    contents: impl FnOnce(&mut egui::Ui) -> R,
) {
    let response = row(ui, true, name, None);
    egui::containers::menu::SubMenu::new()
        .show(ui, &response, |ui| popup_scope(ui, "", specs, contents));
}

pub(super) fn action(ui: &mut egui::Ui, enabled: bool, name: &str) -> bool {
    let response = row(ui, enabled, name, None);
    if response.clicked() {
        ui.close();
        true
    } else {
        false
    }
}

pub(super) fn checkbox(
    ui: &mut egui::Ui,
    enabled: bool,
    value: &mut bool,
    name: &str,
) -> egui::Response {
    let mut response = row(ui, enabled, name, Some(*value));
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
        ui.close();
    }
    response
}

pub(super) fn radio(ui: &mut egui::Ui, value: bool, name: &str) -> egui::Response {
    row(ui, true, name, Some(value))
}

pub(super) fn row(
    ui: &mut egui::Ui,
    enabled: bool,
    name: &str,
    selected: Option<bool>,
) -> egui::Response {
    let prepared = prepared(ui);
    let index = prepared
        .items
        .iter()
        .position(|i| i.name == name)
        .expect("unmeasured menu item");
    row_at(ui, enabled, index, selected)
}

pub(super) fn row_at(
    ui: &mut egui::Ui,
    enabled: bool,
    index: usize,
    selected: Option<bool>,
) -> egui::Response {
    let prepared = prepared(ui);
    let item = &prepared.items[index];
    let name = item.name.as_str();
    let m = prepared.metrics;
    ui.add_enabled_ui(enabled, |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        let height = m.row - if index + 1 == m.count { 1.0 } else { 0.0 };
        let (rect, mut response) =
            ui.allocate_exact_size(Vec2::new(m.width - 2.0, height), Sense::click());
        if mnemonics::row(ui, &response, item.mnemonic) {
            response.request_focus();
            response
                .flags
                .insert(egui::response::Flags::FAKE_PRIMARY_CLICKED);
        }
        if response.gained_focus() && prepared.popup_size.y < m.height() {
            response.scroll_to_me(None);
        }
        let role = match item.mark {
            Mark::Check => egui::Role::CheckBox,
            Mark::Radio => egui::Role::RadioButton,
            _ => egui::Role::MenuItem,
        };
        response.widget_info(|| match selected {
            Some(value) => egui::WidgetInfo::selected(role, ui.is_enabled(), value, name),
            None => egui::WidgetInfo::labeled(role, ui.is_enabled(), name),
        });
        if !item.shortcut.key.text().is_empty() {
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_keyboard_shortcut(format!(
                    "{}{}",
                    item.shortcut.modifiers.text(),
                    item.shortcut.key.text()
                ));
            });
        }
        let dark = ui.visuals().dark_mode;
        use egui::containers::menu::{MenuState, SubMenu};
        let submenu_open = item.mark == Mark::Submenu
            && MenuState::from_ui(ui, |state, _| {
                state.open_item == Some(SubMenu::id_from_widget_id(response.id))
            });
        let hovered =
            ui.is_enabled() && (response.hovered() || response.has_focus() || submenu_open);
        let fg = marks::foreground(dark, ui.is_enabled(), hovered);
        // FLTK dims label/shortcut/arrow colors, but not the indicator boxes.
        // Paint through a fresh painter so egui does not apply a second tint.
        let painter = egui::Painter::new(ui.ctx().clone(), ui.layer_id(), ui.clip_rect());
        if hovered {
            ui.painter().rect_filled(
                Rect::from_min_size(
                    rect.min + Vec2::new(1.0, 0.0),
                    Vec2::new(m.width - 5.0, m.row - 2.0),
                ),
                0.0,
                if dark {
                    Color32::from_gray(214)
                } else {
                    Color32::from_rgb(61, 123, 187)
                },
            );
        }
        if let Some(icon) = item.icon {
            icons::paint(
                ui,
                Rect::from_center_size(
                    Pos2::new(rect.left() + 10.0, rect.center().y),
                    Vec2::splat(16.0),
                ),
                icon,
                ui.is_enabled(),
            );
        }
        let h = m.row - LEADING;
        // Align all labels to the same column, independent of mark or font height.
        let text_x = 19.0;
        let text_y = rect.top() + 1.0 + (h - item.label.size().y) / 2.0;
        painter.galley_with_override_text_color(
            Pos2::new(rect.left() + text_x, text_y),
            item.label.clone(),
            fg,
        );
        let split = rect.right() - 1.0 - m.key_width;
        if !item.shortcut.key.text().is_empty() {
            item.shortcut.paint(&painter, Pos2::new(split, text_y), fg);
        }
        if let Some(selected) = selected {
            marks::paint(ui, rect, item.mark == Mark::Radio, selected);
        }
        if item.mark == Mark::Submenu {
            let sz = (((h as i32 - 2) & -2) + 1).min(13) as f32;
            let r = Rect::from_min_size(
                Pos2::new(rect.right() - sz - 3.0, rect.top() + 2.0 + (h - sz) / 2.0),
                Vec2::splat(sz),
            );
            painter.add(egui::containers::menu::SubMenuButton::arrow_shape(r, fg));
        }
        if item.divider {
            let (gap, _) =
                ui.allocate_exact_size(Vec2::new(m.width - 2.0, SEPARATOR_HEIGHT), Sense::hover());
            let y = gap.center().y - 2.0;
            for (dy, gray) in [
                (0.0, if dark { 56 } else { 186 }),
                (1.0, if dark { 116 } else { 218 }),
            ] {
                painter.rect_filled(
                    Rect::from_min_size(
                        Pos2::new(gap.left() + 3.0, y + dy),
                        Vec2::new(gap.width() - 6.0, 1.0),
                    ),
                    0.0,
                    Color32::from_gray(gray),
                );
            }
        }
        if response.clicked() && response.has_focus() {
            // A command can open a modal later in this same frame. Do not let
            // its activating Enter also accept/dismiss that newly opened dialog.
            ui.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Enter);
                i.consume_key(egui::Modifiers::NONE, egui::Key::Space);
            });
        }
        response
    })
    .inner
}
