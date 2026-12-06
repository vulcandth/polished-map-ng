//! Main toolbar controls and command dispatch; upstream Main_Window. LGPL-3.0-only.
use super::*;

impl Editor {
    pub(super) fn toolbar(&mut self, ui: &mut egui::Ui) {
        use icons::{Button, Icon};
        use menu_popup::ShortcutHint;
        ui.spacing_mut().item_spacing.x = 0.0;
        if ui
            .add(Button::new(Icon::New, "New"))
            .shortcut_hint("New…", "C+N")
            .clicked()
        {
            self.choose_new();
        }
        if ui
            .add(Button::new(Icon::Open, "Open…"))
            .shortcut_hint("Open…", "C+O")
            .clicked()
        {
            self.choose_open();
        }
        if ui
            .add_enabled(
                self.loaded.is_some(),
                Button::new(Icon::LoadEvents, "Load events"),
            )
            .shortcut_hint("Load Event Script…", "C+A")
            .clicked()
        {
            self.choose_events();
        }
        if ui
            .add_enabled(
                self.loaded.as_ref().is_some_and(|l| l.events.is_some()),
                Button::new(Icon::Reload, "Reload events"),
            )
            .shortcut_hint("Reload Event Script", "C+R")
            .clicked()
        {
            self.request_event_change(event_workflows::EventChange::Reload);
        }
        if ui
            .add_enabled(self.loaded.is_some(), Button::new(Icon::Save, "Save"))
            .shortcut_hint("Save", "C+S")
            .clicked()
        {
            self.save();
        }
        icons::separator(ui);
        if ui
            .add_enabled(
                self.loaded.is_some()
                    && self.print_worker.is_none()
                    && self.print_clipboard.is_none()
                    && self.print_request.is_none(),
                Button::new(Icon::Print, "Print…"),
            )
            .shortcut_hint("Print", "C+P")
            .clicked()
        {
            self.prepare_print();
        }
        icons::separator(ui);
        let undo = self
            .loaded
            .as_ref()
            .is_some_and(|l| l.document.map().can_undo());
        if ui
            .add_enabled(undo, Button::new(Icon::Undo, "Undo"))
            .shortcut_hint("Undo", "C+Z")
            .clicked()
            && let Some(loaded) = &mut self.loaded
        {
            loaded.document.map_mut().undo();
        }
        let redo = self
            .loaded
            .as_ref()
            .is_some_and(|l| l.document.map().can_redo());
        if ui
            .add_enabled(redo, Button::new(Icon::Redo, "Redo"))
            .shortcut_hint("Redo", "C+Y")
            .clicked()
            && let Some(loaded) = &mut self.loaded
        {
            loaded.document.map_mut().redo();
        }
        icons::separator(ui);
        for (icon, label, (title, shortcut), value) in [
            (Icon::Grid, "Grid", ("Grid", "C+G"), &mut self.grid),
            (Icon::Rulers, "Rulers", ("Rulers", "CS+R"), &mut self.rulers),
            (Icon::Zoom, "Zoom", ("Zoom", "C+="), &mut self.zoom),
            (Icon::Ids, "IDs", ("Block IDs", "C+I"), &mut self.ids),
            (Icon::Hex, "Hex", ("Hexadecimal", "CS+4"), &mut self.hex),
        ] {
            if ui
                .add(Button::new(icon, label).selected(*value))
                .shortcut_hint(title, shortcut)
                .clicked()
            {
                *value = !*value;
            }
        }
        if ui
            .add_enabled(
                self.can_show_priority(),
                Button::new(Icon::Priority, "Show Priority").selected(self.priority_visible()),
            )
            .shortcut_hint("Show Priority", "CS+P")
            .clicked()
        {
            self.show_priority = !self.show_priority;
        }
        for (icon, label, (title, shortcut), value) in [
            (
                Icon::GameBoy,
                "Game Boy screen",
                ("Game Boy Screen", "CS+M"),
                &mut self.event_ui.game_boy,
            ),
            (
                Icon::ShowEvents,
                "Show events",
                ("Show Events", "CS+V"),
                &mut self.event_ui.show,
            ),
            (
                Icon::WarpIds,
                "Show warp IDs",
                ("Show Warp IDs", "CS+3"),
                &mut self.event_ui.warp_ids,
            ),
        ] {
            if ui
                .add(Button::new(icon, label).selected(*value))
                .shortcut_hint(title, shortcut)
                .clicked()
            {
                *value = !*value;
            }
        }
        icons::separator(ui);
        if ui
            .add(Button::new(Icon::Blocks, "Blocks mode").selected(!self.event_ui.mode))
            .shortcut_hint("Blocks Mode", "CS+B")
            .clicked()
        {
            self.set_event_mode(false);
        }
        if ui
            .add(Button::new(Icon::Events, "Events mode").selected(self.event_ui.mode))
            .shortcut_hint("Events Mode", "CS+E")
            .clicked()
        {
            self.set_event_mode(true);
        }
        icons::separator(ui);
        self.palette_set_toolbar(ui);
        if ui
            .add(Button::new(Icon::LoadPalettes, "Load palettes"))
            .shortcut_hint("Load Palettes…", "C+L")
            .clicked()
        {
            self.choose_palettes(ui.ctx());
        }
        if ui
            .add(Button::new(Icon::Palettes, "Edit current palettes"))
            .shortcut_hint("Edit Current Palettes…", "CS+L")
            .clicked()
        {
            self.prepare_palettes();
        }
        icons::separator(ui);
        if ui
            .add_enabled(
                self.loaded
                    .as_ref()
                    .is_some_and(|l| l.blockset.is_some() || l.attributed_assets.is_some()),
                Button::new(Icon::ResizeBlockset, "Resize blockset"),
            )
            .shortcut_hint("Resize Blockset…", "C+B")
            .clicked()
        {
            self.prepare_block_count();
        }
        if ui
            .add_enabled(
                self.loaded.is_some(),
                Button::new(Icon::Resize, "Resize map"),
            )
            .shortcut_hint("Resize Map…", "C+E")
            .clicked()
        {
            self.prepare_resize();
        }
        icons::separator(ui);
        let change = self.has_tileset_assets();
        if ui
            .add_enabled(change, Button::new(Icon::ChangeTileset, "Change tileset"))
            .shortcut_hint("Change Tileset…", "C+H")
            .clicked()
        {
            self.request_tileset_change();
        }
        if ui
            .add_enabled(self.can_edit_tiles(), Button::new(Icon::Tileset, "Tileset"))
            .shortcut_hint("Edit Tileset…", "C+T")
            .clicked()
        {
            self.prepare_tileset();
        }
        icons::separator(ui);
        if ui
            .add_enabled(
                self.can_change_roof(),
                Button::new(Icon::ChangeRoof, "Change roof"),
            )
            .shortcut_hint("Change Roof…", "CS+H")
            .clicked()
        {
            self.request_roof_change();
        }
        let roof = self.can_edit_roof();
        if ui
            .add_enabled(roof, Button::new(Icon::Roof, "Roof"))
            .shortcut_hint("Edit Roof…", "C+F")
            .clicked()
        {
            self.prepare_roof();
        }
    }
}
