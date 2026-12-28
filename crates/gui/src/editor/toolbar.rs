//! Main toolbar controls and command dispatch; upstream Main_Window. LGPL-3.0-only.
use super::*;

fn toggle(
    ui: &mut egui::Ui,
    icon: icons::Icon,
    label: &'static str,
    command: commands::Command,
    value: &mut bool,
) {
    use menu_popup::ShortcutHint;
    if ui
        .add(icons::Button::new(icon, label).selected(*value))
        .command_hint(command)
        .clicked()
    {
        *value = !*value;
    }
}

impl Editor {
    pub(super) fn toolbar(&mut self, ui: &mut egui::Ui) {
        use icons::{Button, Icon};
        use menu_popup::ShortcutHint;
        ui.spacing_mut().item_spacing.x = 0.0;
        if ui
            .add(Button::new(Icon::New, "New"))
            .command_hint(commands::NEW)
            .clicked()
        {
            self.request_document(ui.ctx(), DocumentAction::New);
        }
        if ui
            .add(Button::new(Icon::Open, "Open…"))
            .command_hint(commands::OPEN)
            .clicked()
        {
            self.request_document(ui.ctx(), DocumentAction::Open);
        }
        if ui
            .add_enabled(
                self.loaded.is_some(),
                Button::new(Icon::LoadEvents, "Load events"),
            )
            .command_hint(commands::LOAD_EVENTS)
            .clicked()
        {
            self.choose_events();
        }
        if ui
            .add_enabled(
                self.loaded.as_ref().is_some_and(|l| l.events.is_some()),
                Button::new(Icon::Reload, "Reload events"),
            )
            .command_hint(commands::RELOAD_EVENTS)
            .clicked()
        {
            self.request_event_change(event_workflows::EventChange::Reload);
        }
        if ui
            .add_enabled(self.loaded.is_some(), Button::new(Icon::Save, "Save"))
            .command_hint(commands::SAVE)
            .clicked()
        {
            self.save();
        }
        icons::separator(ui);
        if ui
            .add_enabled(
                self.loaded.is_some() && self.print_available(),
                Button::new(Icon::Print, "Print…"),
            )
            .command_hint(commands::PRINT)
            .clicked()
        {
            self.prepare_print();
        }
        icons::separator(ui);
        for (icon, label, command, redo) in [
            (Icon::Undo, "Undo", commands::UNDO, false),
            (Icon::Redo, "Redo", commands::REDO, true),
        ] {
            if ui
                .add_enabled(self.can_history(redo), Button::new(icon, label))
                .command_hint(command)
                .clicked()
            {
                self.navigate_history(ui.ctx(), redo);
            }
        }
        icons::separator(ui);
        toggle(ui, Icon::Grid, "Grid", commands::GRID, &mut self.grid);
        toggle(
            ui,
            Icon::Rulers,
            "Rulers",
            commands::RULERS,
            &mut self.rulers,
        );
        for (command, icon, level) in self.zoom.steps().into_iter().rev() {
            if ui
                .add_enabled(level.is_some(), Button::new(icon, command.name))
                .command_hint(command)
                .clicked()
                && let Some(level) = level
            {
                self.zoom = level;
            }
        }
        toggle(ui, Icon::Ids, "IDs", commands::IDS, &mut self.ids);
        toggle(ui, Icon::Hex, "Hex", commands::HEX, &mut self.hex);
        if ui
            .add_enabled(
                self.can_show_priority(),
                Button::new(Icon::Priority, "Show Priority").selected(self.priority_visible()),
            )
            .command_hint(commands::PRIORITY)
            .clicked()
        {
            self.show_priority = !self.show_priority;
        }
        toggle(
            ui,
            Icon::GameBoy,
            "Game Boy screen",
            commands::SCREEN,
            &mut self.event_ui.game_boy,
        );
        toggle(
            ui,
            Icon::ShowEvents,
            "Show events",
            commands::EVENTS_VISIBLE,
            &mut self.event_ui.show,
        );
        toggle(
            ui,
            Icon::WarpIds,
            "Show warp IDs",
            commands::WARPS,
            &mut self.event_ui.warp_ids,
        );
        icons::separator(ui);
        if ui
            .add(Button::new(Icon::Blocks, "Blocks mode").selected(!self.event_ui.mode))
            .command_hint(commands::BLOCKS)
            .clicked()
        {
            self.set_event_mode(false);
        }
        if ui
            .add(Button::new(Icon::Events, "Events mode").selected(self.event_ui.mode))
            .command_hint(commands::EVENTS)
            .clicked()
        {
            self.set_event_mode(true);
        }
        icons::separator(ui);
        self.palette_set_toolbar(ui);
        if ui
            .add(Button::new(Icon::LoadPalettes, "Load palettes"))
            .command_hint(commands::LOAD_PALETTES)
            .clicked()
        {
            self.choose_palettes(ui.ctx());
        }
        if ui
            .add(Button::new(Icon::Palettes, "Edit current palettes"))
            .command_hint(commands::EDIT_PALETTES)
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
            .command_hint(commands::RESIZE_BLOCKSET)
            .clicked()
        {
            self.prepare_block_count();
        }
        if ui
            .add_enabled(
                self.loaded.is_some(),
                Button::new(Icon::Resize, "Resize map"),
            )
            .command_hint(commands::RESIZE_MAP)
            .clicked()
        {
            self.prepare_resize();
        }
        icons::separator(ui);
        let change = self.has_tileset_assets();
        if ui
            .add_enabled(change, Button::new(Icon::ChangeTileset, "Change tileset"))
            .command_hint(commands::CHANGE_TILESET)
            .clicked()
        {
            self.request_tileset_change();
        }
        if ui
            .add_enabled(self.can_edit_tiles(), Button::new(Icon::Tileset, "Tileset"))
            .command_hint(commands::EDIT_TILESET)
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
            .command_hint(commands::CHANGE_ROOF)
            .clicked()
        {
            self.request_roof_change();
        }
        let roof = self.can_edit_roof();
        if ui
            .add_enabled(roof, Button::new(Icon::Roof, "Roof"))
            .command_hint(commands::EDIT_ROOF)
            .clicked()
        {
            self.prepare_roof();
        }
    }
}
