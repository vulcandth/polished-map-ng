//! Editor state and feature modules. LGPL-3.0-only.
//!
//! `startup` creates sessions. `frame` checks for results and processes input and display
//! requests.
//! `documents` connects the editor to each file format. Workflow modules prepare changes and
//! apply them.
//!
//! Forms keep drafts. `dialog_host` controls the life of each native window.
//! The core library validates the models. The project library writes the files.
mod about;
mod application;
mod artwork;
mod asset_drag;
mod attributed_assets;
mod block_editor;
mod block_hotkeys;
mod block_workflows;
mod canvas;
mod choice_preview;
mod commands;
mod dialog_host;
mod documents;
mod editor_dialogs;
mod event_workflows;
mod external_drop;
mod file_workflows;
mod fonts;
mod frame;
mod fullscreen;
mod graphics_setup;
mod help;
mod history;
mod icons;
mod identity;
mod interface;
mod map_buttons;
mod map_labels;
mod map_layers;
mod map_loading;
mod map_open;
mod map_options;
mod map_save;
mod menu_popup;
mod menus;
mod message_dialog;
mod overworld;
mod palette_editor;
mod palette_session;
#[cfg(feature = "native-tests")]
mod performance;
mod pointer;
mod preferences;
mod printing;
mod priority;
mod recent_maps;
mod recovery;
mod resize_dialog;
mod roof_colors;
mod roof_workflows;
mod rulers;
mod save_feedback;
mod shortcuts;
mod sidebar;
mod startup;
mod startup_theme;
mod status_bar;
mod tileset_editor;
mod tileset_workflows;
mod toolbar;
mod transparency;
mod updates;
mod usage;
mod widgets;
mod window_title;
mod workspace_pan;

// Feature-specific interaction and regression tests.
#[cfg(test)]
mod block_workflow_tests;
#[cfg(test)]
mod drag_tests;
#[cfg(all(test, feature = "visual-tests"))]
mod event_label_tests;
#[cfg(test)]
mod event_workflow_tests;
#[cfg(test)]
mod map_open_tests;
#[cfg(test)]
mod open_scroll_tests;
#[cfg(test)]
mod palette_editor_tests;
#[cfg(test)]
mod palette_session_tests;
#[cfg(test)]
mod project_tests;
#[cfg(test)]
mod roof_editor_tests;
#[cfg(test)]
mod roof_workflow_tests;
#[cfg(all(test, feature = "visual-tests"))]
mod snapshot;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tileset_editor_tests;
#[cfg(test)]
mod tileset_workflow_tests;
#[cfg(test)]
mod toolbar_tests;
#[cfg(test)]
mod zoom_tests;

use crate::geometry::{self, MapZoom};
pub use artwork::application_icon;
use block_editor::BlockForm;
#[cfg(test)]
use canvas::append_line;
use file_workflows::DocumentAction;
pub use preferences::native_startup::NativeStartup;
#[cfg(feature = "native-tests")]
pub use preferences::native_startup::native_probe::run as run_native_preferences_probe;
use widgets::actions;
use widgets::default_value;
use widgets::grid;
use widgets::nice_slider;
use widgets::numeric_input;

use std::{path::PathBuf, sync::mpsc};

use documents::MapGraphics;
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Vec2};
#[cfg(test)]
use polished_map_core::Graphics;
use polished_map_core::{Command, Point, ResizeAnchor};
use polished_map_project::{
    BlocksetDocument, ClassicGraphicsOptions, ClassicTilesetDocument, MapDocument, OpenOptions,
    prepare_blockset_save_as, prepare_collision_save_as,
};

pub use identity::WINDOW_TITLE;

/// Map and graphics data for the current document or a proposed replacement.
/// Attributed maps use `attributed_assets`. Classic maps use `blockset` and `tileset`.
/// Open and Change Tileset replace the document and graphics together.
struct Loaded {
    layers: map_layers::Data,
    collision_catalog: polished_map_project::CollisionCatalog,
    roof_layout: Option<polished_map_project::RoofPaletteLayout>,
    // Keep the path that the user chose for the title and history. File operations can use a
    // different path.
    recent_path: Option<PathBuf>,
    trailing_blocks: usize,
    events: Option<documents::EventDocument>,
    event_warning: Option<String>,
    palette_plan: Option<documents::PalettePlan>,
    attributed_assets: Option<attributed_assets::AttributedAssets>,
    document: documents::MapDocument,
    graphics: MapGraphics,
    blockset: Option<BlocksetDocument>,
    tileset: Option<ClassicTilesetDocument>,
    allow_256: bool,
}
type LoadResult = Result<Loaded, String>;

#[derive(Default)]
struct OpenForm {
    recovery: Option<recovery::Review>,
    destination: Option<polished_map_project::MapDestination>,
    roof_layout: Option<polished_map_project::RoofPaletteLayout>,
    detected_context: String,
    roof_layout_note: String,
    detection_error: Option<String>,
    storage: documents::Storage,
    allow_512: bool,
    new_map: bool,
    path: PathBuf,
    root: String,
    tileset: String,
    roof: String,
    width: u16,
    height: u16,
    allow_256: bool,
    sizes: Option<polished_map_project::MapSizeOptions>,
    tilesets: Vec<polished_map_project::TilesetChoice>,
    roofs: Vec<String>,
    choices_root: String,
    #[cfg(test)]
    client_bounds: Option<Rect>,
    #[cfg(test)]
    client_layout: Option<map_options::Layout>,
}

struct ResizeForm {
    width: u16,
    height: u16,
    defaults: [default_value::DefaultValue<u16>; 2],
    anchor: ResizeAnchor,
    windows_buttons: bool,
    opened: bool,
    #[cfg(test)]
    bounds: Rect,
}

/// An editor session holds the document, drafts, view state and work in progress.
///
/// [`Self::new`] and [`Self::new_native`] detect the format of each map.
/// The native constructor also installs platform fonts.
/// The core and project libraries apply edits. Private fields keep the draft and save checks
/// in effect.
pub struct Editor {
    layers: map_layers::View,
    inactive_palettes: Option<documents::PaletteDocument>,
    allow_512: bool,
    bank_order: polished_map_core::attributed::BankOrder,
    last_window_title: Option<String>,
    #[cfg(target_os = "macos")]
    app_menu: Option<polished_map_platform::AppMenu>,
    native_fonts: Option<std::sync::Arc<polished_map_project::NativeFonts>>,
    updates: updates::Updates,
    about: Option<about::AboutDialog>,
    help_window: help::HelpWindow,
    event_ui: event_workflows::EventUi,
    loaded: Option<Loaded>,
    pending_open: Option<Loaded>,
    pending_map_warning: Option<String>,
    pending_palette_warnings: Vec<String>,
    open_palette_warning: Option<String>,
    textures: Vec<egui::TextureHandle>,
    loading: Option<mpsc::Receiver<LoadResult>>,
    print_worker: Option<mpsc::Receiver<Result<printing::PrintOutput, String>>>,
    print_clipboard: Option<u64>,
    print_form: Option<printing::PrintForm>,
    print_options: polished_map_core::PrintOptions,
    blockset_print: printing::BlocksetPrint,
    print_request: Option<printing::PrintJob>,
    print_success: Option<String>,
    open_form: Option<OpenForm>,
    resize_form: Option<ResizeForm>,
    overworld_form: Option<overworld::OverworldForm>,
    overworld_map_size: u16,
    overworld_warning: Option<String>,
    history: history::History,
    save_ui: save_feedback::SaveUi,
    meta128: bool,
    block_form: Option<BlockForm>,
    tileset_form: Option<tileset_editor::TilesetForm>,
    palette_form: Option<palette_editor::PaletteForm>,
    roof_choice_form: Option<choice_preview::Form>,
    confirm_roof_change: bool,
    tileset_choice_form: Option<choice_preview::Form>,
    confirm_tileset_change: bool,
    pending_tileset_reload: bool,
    unloaded_palettes: documents::PaletteDocument,
    monochrome: bool,
    allow_256: bool,
    pending_palette_load: Option<PathBuf>,
    drag_and_drop: bool,
    pending_roof_colors: Option<polished_map_project::RoofColorImport>,
    roof_color_success: Option<String>,
    roof_palette_layout: polished_map_project::RoofPaletteLayout,
    auto_special_palettes: bool,
    auto_roof_colors: bool,
    allow_priority: bool,
    show_priority: bool,
    preferences_writable: bool,
    recent_maps: recent_maps::RecentMaps,

    startup_theme: Option<mpsc::Receiver<Option<bool>>>,
    block_count_form: Option<u16>,
    block_count_default: default_value::DefaultValue<u16>,
    block_count_windows_buttons: bool,
    block_clipboard: Option<block_workflows::BlockSnapshot>,
    occurrence_brush_attributes: [bool; 3],
    paste_shortcut_handled: bool,
    sidebar_drag: Option<u8>,
    sidebar_drag_press: Option<(u8, Pos2)>,
    sidebar_press: Option<(egui::PointerButton, u8)>,
    block_hotkeys: block_hotkeys::BlockHotkeys,
    sidebar_reveal: Option<u8>,
    reset_sidebar_scroll: bool,
    resize_anchor: ResizeAnchor,
    reset_canvas_scroll: bool,
    initial_canvas_scroll: bool,
    canvas_zoom: MapZoom,
    wheel_zoom: workspace_pan::WheelZoom,
    canvas_scroll: Vec2,
    sidebar_scroll: f32,
    canvas_pan: workspace_pan::WorkspacePan,
    sidebar_pan: workspace_pan::WorkspacePan,
    roof_choices_available: bool,
    error: Option<String>,
    selected: u8,
    stroke: Vec<Point>,
    zoom: MapZoom,
    rulers: bool,
    sidebar_right: bool,
    unused_blocks: bool,
    unused_tiles: bool,
    duplicate_tiles: bool,
    duplicate_blocks: bool,
    signed_marker: Option<(i16, i16)>,
    preferred_palette: Option<polished_map_core::PaletteSet>,
    ids: bool,
    hex: bool,
    ruler_scroll: Vec2,
    ruler_cursor: Option<geometry::EventCursor>,
    grid: bool,
    dark: bool,
    interface_scale: interface::Scale,
    appearance: interface::Appearance,
    canvas_scale: f32,
    scale_changed: bool,
    transparency: transparency::Transparency,
    pending_document: Option<DocumentAction>,
    discard_windows_buttons: bool,
    exit_approved: bool,
    status: String,
}

impl Editor {
    fn is_modified(&self) -> bool {
        self.loaded.as_ref().is_some_and(|l| {
            l.attributed_assets
                .as_ref()
                .is_some_and(|a| a.is_modified())
                || l.document.map().differs_from_saved()
                || l.events
                    .as_ref()
                    .is_some_and(|e| e.script().events().is_modified())
                || l.blockset
                    .as_ref()
                    .is_some_and(|b| b.blockset().is_modified())
                || l.tileset
                    .as_ref()
                    .is_some_and(|t| t.tileset().is_modified())
                || l.tileset
                    .as_ref()
                    .and_then(|t| t.roof())
                    .is_some_and(|r| r.roof().tileset().is_modified())
        })
    }

    fn apply(&mut self, command: Command) {
        if let Some(loaded) = &mut self.loaded {
            if matches!(command, Command::Resize { .. }) {
                let before = {
                    history::Step::Resize(
                        Box::new(loaded.document.map().clone()),
                        loaded.events.clone().map(Box::new),
                    )
                };
                match event_workflows::resize_with_events(loaded, &command) {
                    Err(error) => self.error = Some(error),
                    Ok(true) => {
                        self.history.record(before);
                        self.reset_canvas_scroll = true;
                        self.initial_canvas_scroll = false;
                    }
                    Ok(false) => {}
                }
                return;
            }
            match loaded.document.map_mut().apply(&command) {
                Ok(_) => self.history.record(history::Step::Paint),
                Err(error) => self.error = Some(error.to_string()),
            }
        }
    }

    fn prepare_resize(&mut self) {
        if let Some(loaded) = &self.loaded {
            self.resize_form = Some(ResizeForm {
                width: u16::from(loaded.document.map().width()),
                height: u16::from(loaded.document.map().height()),
                defaults: [
                    loaded.document.map().width(),
                    loaded.document.map().height(),
                ]
                .map(|n| default_value::DefaultValue::new(u16::from(n))),
                anchor: self.resize_anchor,
                windows_buttons: cfg!(windows),
                opened: false,
                #[cfg(test)]
                bounds: Rect::NOTHING,
            });
        }
    }

    fn interaction_blocked(&self) -> bool {
        self.save_ui.busy()
            || self.about.is_some()
            || self.print_form.is_some()
            || self.print_success.is_some()
            || self.print_worker.is_some()
            || self.print_clipboard.is_some()
            || self.print_request.is_some()
            || self.open_form.is_some()
            || self.overworld_form.is_some()
            || self.overworld_warning.is_some()
            || self.event_ui.change.is_some()
            || self.event_ui.form.is_some()
            || self.resize_form.is_some()
            || self.block_form.is_some()
            || self.tileset_form.is_some()
            || self.palette_form.is_some()
            || self.roof_choice_form.is_some()
            || self.confirm_roof_change
            || self.tileset_choice_form.is_some()
            || self.confirm_tileset_change
            || self.pending_palette_load.is_some()
            || self.pending_roof_colors.is_some()
            || self.roof_color_success.is_some()
            || self.block_count_form.is_some()
            || self.pending_document.is_some()
            || self.error.is_some()
            || self.loading.is_some()
            || self.pending_open.is_some()
            || self.open_palette_warning.is_some()
            || self.pending_map_warning.is_some()
    }
}
