//! Visit one set of commands for egui popups or the native application menu.
//! Native selection is revalidated against the active editor on the next frame.
use super::*;
use polished_map_platform::MenuItem;

pub(in crate::editor) enum Menu<'a> {
    Window(&'a mut egui::Ui),
    System {
        ctx: &'a egui::Context,
        group: &'a str,
        specs: &'a [Spec<'a>],
        items: &'a mut Vec<MenuItem>,
        selection: Option<&'a str>,
        enabled: bool,
    },
}

impl Menu<'_> {
    pub fn ctx(&self) -> &egui::Context {
        match self {
            Self::Window(ui) => ui.ctx(),
            Self::System { ctx, .. } => ctx,
        }
    }

    pub fn close(&mut self) {
        if let Self::Window(ui) = self {
            ui.close();
        }
    }

    pub fn group(&mut self, name: &str, contents: impl FnOnce(&mut Menu<'_>)) {
        if let Self::Window(ui) = self {
            menu(ui, name, |ui| contents(&mut Menu::Window(ui)));
        } else {
            self.collect(name, specs::group(name), contents);
        }
    }

    pub fn options(
        &mut self,
        ng: bool,
        storage: documents::Storage,
        contents: impl FnOnce(&mut Menu<'_>),
    ) {
        if let Self::Window(ui) = self {
            options_menu(ui, ng, storage, |ui| contents(&mut Menu::Window(ui)));
        } else {
            self.collect("Options", &combined_options(), contents);
        }
    }

    pub fn child(&mut self, name: &str, contents: impl FnOnce(&mut Menu<'_>)) {
        if let Self::Window(ui) = self {
            submenu(ui, name, |ui| contents(&mut Menu::Window(ui)));
        } else {
            self.collect(name, specs::group(name), contents);
        }
    }

    fn collect(&mut self, name: &str, rows: &[Spec<'_>], contents: impl FnOnce(&mut Menu<'_>)) {
        let Self::System {
            ctx,
            items,
            selection,
            enabled,
            specs,
            ..
        } = self
        else {
            return;
        };
        let mut branch = MenuItem {
            title: name.into(),
            enabled: *enabled,
            divider: specs.iter().any(|s| s.name == name && s.divider),
            ..Default::default()
        };
        contents(&mut Menu::System {
            ctx,
            group: name,
            specs: rows,
            items: &mut branch.children,
            selection: *selection,
            enabled: *enabled,
        });
        items.push(branch);
    }

    fn record(&mut self, name: &str, available: bool, checked: bool) -> bool {
        let Self::System {
            ctx,
            group,
            specs,
            items,
            selection,
            enabled,
            ..
        } = self
        else {
            return false;
        };
        // Index distinguishes duplicate recent basenames, even "Clear Recent".
        let index = items.len();
        let id = if *group == "Open Recent" {
            format!("{group}/{index}/{name}")
        } else {
            format!("{group}/{name}")
        };
        let spec = &specs[index];
        debug_assert_eq!(spec.name, name);
        let (mods, key) = shortcut_parts(spec.shortcut, true);
        let enabled = *enabled && available;
        let selected = enabled && *selection == Some(id.as_str());
        let icon = (*group != "Open Recent")
            .then(|| command_icon(name))
            .flatten();
        let dark = ctx.theme() == egui::Theme::Dark;
        items.push(MenuItem {
            id,
            title: name.into(),
            shortcut: mods + &key,
            icon: icon.map(|icon| icon.pixels(dark)),
            icon_2x: icon.and_then(|icon| icon.pixels_2x(dark)),
            enabled,
            checked,
            divider: spec.divider,
            children: vec![],
        });
        selected
    }

    pub fn action(&mut self, enabled: bool, name: &str) -> bool {
        match self {
            Self::Window(ui) => action(ui, enabled, name),
            Self::System { .. } => self.record(name, enabled, false),
        }
    }

    pub fn checkbox(&mut self, enabled: bool, value: &mut bool, name: &str) -> bool {
        if let Self::Window(ui) = self {
            let response = checkbox(ui, enabled, value, name);
            return match name {
                "Full Screen"=>response.on_hover_text("Full Screen (F11)"),
                "Transparent"=>response.on_hover_text("Whole-window opacity: 75% (F10). Requires native desktop support."),
                "Unused Blocks in Map"|"Unused Tiles in Blockset"=>response.on_hover_text("Orange marks exclude script references and other maps. An unused ID may still be needed."),
                _=>response,
            }.changed();
        }
        let selected = self.record(name, enabled, *value);
        if selected {
            *value = !*value;
        }
        selected
    }

    pub fn radio(&mut self, checked: bool, name: &str) -> bool {
        match self {
            Self::Window(ui) => radio(ui, checked, name).clicked(),
            Self::System { .. } => self.record(name, true, checked),
        }
    }

    pub fn recent(&mut self, rows: &[Spec<'_>], paths: &[PathBuf]) -> Option<usize> {
        let mut chosen = None;
        if let Self::Window(ui) = self {
            submenu_with(ui, "Open Recent", rows, |ui| {
                for (index, path) in paths.iter().enumerate() {
                    let response = ui.push_id(index, |ui| row_at(ui, true, index, None)).inner;
                    if response.on_hover_text(path.to_string_lossy()).clicked() {
                        chosen = Some(index);
                        ui.close();
                    }
                }
                if row_at(ui, true, paths.len(), None).clicked() {
                    chosen = Some(paths.len());
                    ui.close();
                }
            });
        } else {
            self.collect("Open Recent", rows, |menu| {
                for (index, row) in rows.iter().enumerate() {
                    if menu.record(row.name, true, false) {
                        chosen = Some(index);
                    }
                }
            });
        }
        chosen
    }
}
