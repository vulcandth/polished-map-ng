//! Shared editor command names and accelerators from Main_Window::initialize.
//! The two Change commands avoid the macOS Hide shortcut. Keep the canonical
//! accelerator in the menu spec so popups and native items share the mapping.
use super::{egui, shortcuts};

#[derive(Clone, Copy)]
pub(super) struct Command {
    pub name: &'static str,
    pub shortcut: &'static str,
}

impl Command {
    const fn new(name: &'static str, shortcut: &'static str) -> Self {
        Self { name, shortcut }
    }

    pub fn hint(self) -> &'static str {
        match self.name {
            "Blocks" => "Blocks Mode",
            "Events" => "Events Mode",
            "Print…" => "Print",
            name => name,
        }
    }

    /// Match the normal egui shortcut, including its permitted extra modifiers.
    /// Test shifted commands first when the same key is shared.
    pub fn pressed(self, ctx: &egui::Context) -> bool {
        let Some((mods, key)) = self.binding(ctx.os() == egui::os::OperatingSystem::Mac) else {
            return false;
        };
        ctx.input_mut(|i| i.consume_key(mods, key))
    }

    /// Commands that would intercept another shifted command must match exactly.
    pub fn pressed_exact(self, ctx: &egui::Context) -> bool {
        let Some((modifiers, key)) = self.binding(ctx.os() == egui::os::OperatingSystem::Mac)
        else {
            return false;
        };
        ctx.input_mut(|i| shortcuts::consume_exact(i, modifiers, key))
    }

    fn binding(self, mac: bool) -> Option<(egui::Modifiers, egui::Key)> {
        let source = platform_shortcut(self.shortcut, mac);
        let (mods, name) = source.split_once('+')?;
        let key = egui::Key::from_name(name)?;
        let modifiers = match mods {
            "C" => egui::Modifiers::COMMAND,
            "CS" => egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            _ => return None,
        };
        Some((modifiers, key))
    }
}

pub(super) fn platform_shortcut(shortcut: &str, mac: bool) -> &str {
    if mac && shortcut == CHANGE_TILESET.shortcut {
        "CS+T"
    } else if mac && shortcut == CHANGE_ROOF.shortcut {
        "CS+F"
    } else {
        shortcut
    }
}

pub(super) const NEW: Command = Command::new("New…", "C+N");
pub(super) const OPEN: Command = Command::new("Open…", "C+O");
pub(super) const SAVE: Command = Command::new("Save", "C+S");
pub(super) const PRINT: Command = Command::new("Print…", "C+P");
pub(super) const LOAD_EVENTS: Command = Command::new("Load Event Script…", "C+A");
pub(super) const RELOAD_EVENTS: Command = Command::new("Reload Event Script", "C+R");
pub(super) const UNDO: Command = Command::new("Undo", "C+Z");
pub(super) const REDO: Command = Command::new("Redo", "C+Y");
pub(super) const GRID: Command = Command::new("Grid", "C+G");
pub(super) const RULERS: Command = Command::new("Rulers", "CS+R");
pub(super) const ZOOM: Command = Command::new("Zoom", "C+=");
pub(super) const IDS: Command = Command::new("Block IDs", "C+I");
pub(super) const HEX: Command = Command::new("Hexadecimal", "CS+4");
pub(super) const PRIORITY: Command = Command::new("Show Priority", "CS+P");
pub(super) const SCREEN: Command = Command::new("Game Boy Screen", "CS+M");
pub(super) const EVENTS_VISIBLE: Command = Command::new("Show Events", "CS+V");
pub(super) const WARPS: Command = Command::new("Show Warp IDs", "CS+3");
pub(super) const BLOCKS: Command = Command::new("Blocks", "CS+B");
pub(super) const EVENTS: Command = Command::new("Events", "CS+E");
pub(super) const LOAD_PALETTES: Command = Command::new("Load Palettes…", "C+L");
pub(super) const EDIT_PALETTES: Command = Command::new("Edit Current Palettes…", "CS+L");
pub(super) const RESIZE_BLOCKSET: Command = Command::new("Resize Blockset…", "C+B");
pub(super) const RESIZE_MAP: Command = Command::new("Resize Map…", "C+E");
pub(super) const CHANGE_TILESET: Command = Command::new("Change Tileset…", "C+H");
pub(super) const CHANGE_ROOF: Command = Command::new("Change Roof…", "CS+H");
pub(super) const EDIT_TILESET: Command = Command::new("Edit Tileset…", "C+T");
pub(super) const EDIT_ROOF: Command = Command::new("Edit Roof…", "C+F");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_shortcuts_decode_to_distinct_commands_for_each_host() {
        let commands = [
            NEW,
            OPEN,
            SAVE,
            PRINT,
            LOAD_EVENTS,
            RELOAD_EVENTS,
            UNDO,
            REDO,
            GRID,
            RULERS,
            ZOOM,
            IDS,
            HEX,
            PRIORITY,
            SCREEN,
            EVENTS_VISIBLE,
            WARPS,
            BLOCKS,
            EVENTS,
            LOAD_PALETTES,
            EDIT_PALETTES,
            RESIZE_BLOCKSET,
            RESIZE_MAP,
            CHANGE_TILESET,
            CHANGE_ROOF,
            EDIT_TILESET,
            EDIT_ROOF,
        ];
        for mac in [false, true] {
            let mut assigned = Vec::new();
            for command in commands {
                let binding = command.binding(mac).expect(command.name);
                assert!(
                    !assigned.contains(&binding),
                    "duplicate binding for {}",
                    command.name
                );
                assigned.push(binding);
            }
            let primary = egui::Modifiers::COMMAND;
            let shifted = primary | egui::Modifiers::SHIFT;
            assert_eq!(
                CHANGE_TILESET.binding(mac),
                Some(if mac {
                    (shifted, egui::Key::T)
                } else {
                    (primary, egui::Key::H)
                })
            );
            assert_eq!(
                CHANGE_ROOF.binding(mac),
                Some((shifted, if mac { egui::Key::F } else { egui::Key::H }))
            );
        }
    }
}
