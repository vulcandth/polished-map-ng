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
        // AppKit reserves a column for images in addition to the state
        // column. Keep all native titles aligned, including submenu rows.
        let row = specs.iter().find(|s| s.name == name);
        let mut branch = MenuItem {
            title: name.into(),
            enabled: *enabled,
            divider: row.is_some_and(|s| s.divider),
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
        let (mods, key) = shortcut_parts(spec.shortcut.for_host(true), true);
        let enabled = *enabled && available;
        let selected = enabled && *selection == Some(id.as_str());
        items.push(MenuItem {
            id,
            title: name.into(),
            shortcut: mods + &key,
            enabled,
            checked,
            divider: spec.divider,
            ..Default::default()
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
            return checkbox(ui, enabled, value, name).changed();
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
