//! Shared editor command names and accelerators from Main_Window::initialize.
//! Menus, hints and dispatch use the same primary binding. Compatibility
//! aliases work only on hosts where they do not reserve a system shortcut.
use super::{egui, shortcuts};

#[derive(Clone, Copy)]
pub(super) struct Command {
    pub name: &'static str,
    pub shortcut: &'static str,
    non_mac_alias: Option<&'static str>,
}

impl Command {
    const fn new(name: &'static str, shortcut: &'static str) -> Self {
        Self {
            name,
            shortcut,
            non_mac_alias: None,
        }
    }

    const fn with_non_mac_alias(mut self, shortcut: &'static str) -> Self {
        self.non_mac_alias = Some(shortcut);
        self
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
        self.consume(ctx, egui::InputState::consume_key)
    }

    /// Commands that would intercept another shifted command must match exactly.
    pub fn pressed_exact(self, ctx: &egui::Context) -> bool {
        self.consume(ctx, shortcuts::consume_exact)
    }

    fn consume(
        self,
        ctx: &egui::Context,
        consume: fn(&mut egui::InputState, egui::Modifiers, egui::Key) -> bool,
    ) -> bool {
        let mut bindings = self.bindings(ctx.os().is_mac());
        ctx.input_mut(|input| bindings.any(|(mods, key)| consume(input, mods, key)))
    }

    /// Match a particular event without reordering a batch of document commands.
    pub fn matches(self, mac: bool, modifiers: egui::Modifiers, key: egui::Key) -> bool {
        self.bindings(mac)
            .any(|(mods, bound)| key == bound && modifiers.matches_exact(mods))
    }

    fn bindings(self, mac: bool) -> impl Iterator<Item = (egui::Modifiers, egui::Key)> {
        std::iter::once(self.shortcut)
            .chain(self.non_mac_alias.filter(|_| !mac))
            .filter_map(Self::decode)
    }

    fn decode(shortcut: &str) -> Option<(egui::Modifiers, egui::Key)> {
        let (mods, name) = shortcut.split_once('+')?;
        let key = egui::Key::from_name(name)?;
        let modifiers = match mods {
            "A" => egui::Modifiers::ALT,
            "C" => egui::Modifiers::COMMAND,
            "CS" => egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            _ => return None,
        };
        Some((modifiers, key))
    }
}

pub(super) const NEW: Command = Command::new("New…", "C+N");
pub(super) const OPEN: Command = Command::new("Open…", "C+O");
pub(super) const CLOSE: Command = Command::new("Close", "C+W");
pub(super) const EXIT: Command = Command::new("Exit", "A+F4");
pub(super) const SAVE: Command = Command::new("Save", "C+S");
pub(super) const PRINT: Command = Command::new("Print…", "C+P");
pub(super) const LOAD_EVENTS: Command = Command::new("Load Event Script…", "C+A");
pub(super) const RELOAD_EVENTS: Command = Command::new("Reload Event Script", "C+R");
pub(super) const UNDO: Command = Command::new("Undo", "C+Z");
pub(super) const REDO: Command = Command::new("Redo", "C+Y");
pub(super) const GRID: Command = Command::new("Grid", "C+G");
pub(super) const RULERS: Command = Command::new("Rulers", "CS+R");
pub(super) const ZOOM: Command = Command::new("Zoom", "C+=");
pub(super) const ZOOM_IN: Command = Command::new("Zoom In", "C+]");
pub(super) const ZOOM_OUT: Command = Command::new("Zoom Out", "C+[");

/// Share enabled states between the menu model and keyboard dispatch.
impl super::MapZoom {
    pub(super) fn steps(self) -> [(Command, Option<Self>); 2] {
        [(ZOOM_IN, self.larger()), (ZOOM_OUT, self.smaller())]
    }
}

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
pub(super) const CHANGE_TILESET: Command =
    Command::new("Change Tileset…", "CS+T").with_non_mac_alias("C+H");
pub(super) const CHANGE_ROOF: Command =
    Command::new("Change Roof…", "CS+F").with_non_mac_alias("CS+H");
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
            CLOSE,
            EXIT,
            SAVE,
            PRINT,
            LOAD_EVENTS,
            RELOAD_EVENTS,
            UNDO,
            REDO,
            GRID,
            RULERS,
            ZOOM,
            ZOOM_IN,
            ZOOM_OUT,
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
                let bindings = command.bindings(mac).collect::<Vec<_>>();
                assert!(
                    !bindings.is_empty(),
                    "unknown shortcut for {}",
                    command.name
                );
                for binding in bindings {
                    assert!(
                        !assigned.contains(&binding),
                        "duplicate binding for {}",
                        command.name
                    );
                    assigned.push(binding);
                }
            }
            let primary = egui::Modifiers::COMMAND;
            let shifted = primary | egui::Modifiers::SHIFT;
            assert_eq!(
                CHANGE_TILESET.bindings(mac).next(),
                Some((shifted, egui::Key::T))
            );
            assert_eq!(
                CHANGE_ROOF.bindings(mac).next(),
                Some((shifted, egui::Key::F))
            );
            assert_eq!(assigned.contains(&(primary, egui::Key::H)), !mac);
            assert_eq!(assigned.contains(&(shifted, egui::Key::H)), !mac);
        }
    }
}
