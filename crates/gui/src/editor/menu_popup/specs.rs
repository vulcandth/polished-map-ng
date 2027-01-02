//! Menu entries and shortcuts from `Main_Window::initialize` for the current editor.
use super::{Mark::*, Spec};
use crate::editor::interface::Appearance;
use crate::editor::{MapZoom, commands, egui, interface::Scale};

pub(super) fn group(name: &str) -> &'static [Spec<'static>] {
    match name {
        "File" => {
            const {
                &[
                    Spec::command(commands::NEW, Blank, false).mnemonic(egui::Key::N),
                    Spec::command(commands::OPEN, Blank, false).mnemonic(egui::Key::O),
                    Spec::new("Open Recent", Submenu, "", true),
                    Spec::command(commands::CLOSE, Blank, true).mnemonic(egui::Key::C),
                    Spec::command(commands::SAVE, Blank, false).mnemonic(egui::Key::S),
                    Spec::new("Save As…", Blank, "CS+S", false).mnemonic(egui::Key::A),
                    Spec::new("Save Map", Blank, "", false).mnemonic(egui::Key::M),
                    Spec::new("Save Blockset", Blank, "", false).mnemonic(egui::Key::B),
                    Spec::new("Save Tileset", Blank, "", false).mnemonic(egui::Key::T),
                    Spec::new("Save Roof", Blank, "", true).mnemonic(egui::Key::R),
                    Spec::command(commands::PRINT, Blank, false).mnemonic(egui::Key::P),
                    Spec::new("Print Blockset…", Blank, "", false),
                    Spec::new("Export Tilemap…", Blank, "", true),
                    Spec::command(commands::EXIT, Blank, false).mnemonic(egui::Key::X),
                ]
            }
        }
        "Data" => {
            const {
                &[
                    Spec::command(commands::LOAD_EVENTS, Blank, false).mnemonic(egui::Key::E),
                    Spec::new("Save Event Script", Blank, "CS+A", false).mnemonic(egui::Key::V),
                    Spec::new("View Event Script", Blank, "C+U", false).mnemonic(egui::Key::I),
                    Spec::command(commands::RELOAD_EVENTS, Blank, false).mnemonic(egui::Key::D),
                    Spec::new("Unload Event Script", Blank, "CS+W", true).mnemonic(egui::Key::U),
                    Spec::command(commands::LOAD_PALETTES, Blank, false).mnemonic(egui::Key::P),
                    Spec::new("Export Palettes…", Blank, "", true).mnemonic(egui::Key::L),
                    Spec::new("Load Roof Colors", Blank, "", false).mnemonic(egui::Key::F),
                ]
            }
        }
        "Edit" => {
            const {
                &[
                    Spec::command(commands::UNDO, Blank, false).mnemonic(egui::Key::U),
                    Spec::command(commands::REDO, Blank, true).mnemonic(egui::Key::R),
                    Spec::new("Copy Block", Blank, "C+C", false).mnemonic(egui::Key::C),
                    Spec::new("Paste Block", Blank, "C+V", false).mnemonic(egui::Key::P),
                    Spec::new("Swap Block", Blank, "C+X", false).mnemonic(egui::Key::W),
                ]
            }
        }
        "View" => {
            const {
                &[
                    Spec::command(commands::GRID, Check, false).mnemonic(egui::Key::G),
                    Spec::command(commands::RULERS, Check, false).mnemonic(egui::Key::R),
                    Spec::new("Zoom", Check, "", false).mnemonic(egui::Key::Z),
                    Spec::new("Map Scale", Submenu, "", false).mnemonic(egui::Key::C),
                    Spec::new("Interface Scale", Submenu, "", false).mnemonic(egui::Key::F),
                    Spec::command(commands::IDS, Check, false).mnemonic(egui::Key::I),
                    Spec::command(commands::HEX, Check, false).mnemonic(egui::Key::H),
                    Spec::command(commands::PRIORITY, Check, false).mnemonic(egui::Key::P),
                    Spec::command(commands::SCREEN, Check, false).mnemonic(egui::Key::B),
                    Spec::command(commands::EVENTS_VISIBLE, Check, false).mnemonic(egui::Key::E),
                    Spec::command(commands::WARPS, Check, true).mnemonic(egui::Key::W),
                    Spec::new("Object Sprites", Check, "", false),
                    Spec::new("Connections", Check, "", false),
                    Spec::new("Palette Swaps", Check, "", false),
                    Spec::new("Palette Swap Bounds", Check, "", false),
                    Spec::new("Overcast", Check, "", false).mnemonic(egui::Key::O),
                    Spec::new("Palettes", Submenu, "", true).mnemonic(egui::Key::L),
                    Spec::new("Mark Unused Blocks", Check, "", false).mnemonic(egui::Key::M),
                    Spec::new("Mark Unused Tiles", Check, "", false).mnemonic(egui::Key::U),
                    Spec::new("Mark Duplicate Blocks", Check, "", false).mnemonic(egui::Key::D),
                    Spec::new("Mark Duplicate Tiles", Check, "", true).mnemonic(egui::Key::K),
                    Spec::new("Theme Style", Submenu, "", false).mnemonic(egui::Key::Y),
                    Spec::new("Dark Theme", Check, "F9", false).mnemonic(egui::Key::T),
                    Spec::new("Transparent", Check, "F10", false).mnemonic(egui::Key::A),
                    Spec::command(commands::FULL_SCREEN, Check, false).mnemonic(egui::Key::S),
                ]
            }
        }
        "VRAM Bank Order" => {
            const {
                &[
                    Spec::new("A-C-D-B (Polished Crystal)", Radio, "", false)
                        .mnemonic(egui::Key::Num1),
                    Spec::new("A-C-B-D", Radio, "", false).mnemonic(egui::Key::Num2),
                    Spec::new("A-B-C-D (Contiguous)", Radio, "", false).mnemonic(egui::Key::Num3),
                ]
            }
        }
        "Theme Style" => {
            const {
                &[
                    Spec::new(Appearance::Standard.label(), Radio, "", false)
                        .mnemonic(egui::Key::S),
                    Spec::new(Appearance::Cool.label(), Radio, "", false).mnemonic(egui::Key::C),
                    Spec::new(Appearance::HighContrast.label(), Radio, "", false)
                        .mnemonic(egui::Key::H),
                ]
            }
        }
        "Interface Scale" => {
            const {
                &[
                    Spec::new(Scale::Normal.label(), Radio, "", false).mnemonic(egui::Key::Num1),
                    Spec::new(Scale::Large.label(), Radio, "", false).mnemonic(egui::Key::Num2),
                    Spec::new(Scale::Largest.label(), Radio, "", false).mnemonic(egui::Key::Num3),
                ]
            }
        }
        "Map Scale" => {
            const {
                &[
                    Spec::command(commands::ZOOM_IN, Blank, false).mnemonic(egui::Key::I),
                    Spec::command(commands::ZOOM_OUT, Blank, true).mnemonic(egui::Key::O),
                    Spec::new(MapZoom::Normal.label(), Radio, "", false).mnemonic(egui::Key::Num1),
                    Spec::new(MapZoom::Double.label(), Radio, "", false).mnemonic(egui::Key::Num2),
                    Spec::new(MapZoom::Triple.label(), Radio, "", false).mnemonic(egui::Key::Num3),
                    Spec::new(MapZoom::Quadruple.label(), Radio, "", false)
                        .mnemonic(egui::Key::Num4),
                ]
            }
        }
        "Palettes" => {
            const {
                &[
                    Spec::new("Morn", Radio, "", false).mnemonic(egui::Key::M),
                    Spec::new("Day", Radio, "", false).mnemonic(egui::Key::D),
                    Spec::new("Night", Radio, "", false).mnemonic(egui::Key::N),
                    Spec::new("Dark", Radio, "", false).mnemonic(egui::Key::K),
                    Spec::new("Indoor", Radio, "", false).mnemonic(egui::Key::I),
                    Spec::new("Custom", Radio, "", false).mnemonic(egui::Key::C),
                ]
            }
        }
        "Mode" => {
            const {
                &[
                    Spec::command(commands::BLOCKS, Radio, false).mnemonic(egui::Key::B),
                    Spec::command(commands::EVENTS, Radio, true).mnemonic(egui::Key::E),
                    Spec::new("Switch Mode", Blank, "Tab", false).mnemonic(egui::Key::S),
                ]
            }
        }
        "Tools" => {
            const {
                &[
                    Spec::command(commands::RESIZE_BLOCKSET, Blank, false).mnemonic(egui::Key::B),
                    Spec::command(commands::RESIZE_MAP, Blank, true).mnemonic(egui::Key::M),
                    Spec::command(commands::CHANGE_TILESET, Blank, false).mnemonic(egui::Key::G),
                    Spec::command(commands::EDIT_TILESET, Blank, true).mnemonic(egui::Key::T),
                    Spec::command(commands::CHANGE_ROOF, Blank, false).mnemonic(egui::Key::H),
                    Spec::command(commands::EDIT_ROOF, Blank, true).mnemonic(egui::Key::R),
                    Spec::command(commands::EDIT_PALETTES, Blank, false).mnemonic(egui::Key::P),
                    Spec::new("Edit Palette Swap Bounds…", Blank, "", false).mnemonic(egui::Key::S),
                ]
            }
        }
        "Options" => {
            const {
                &[
                    Spec::new("Tile Priority", Check, "", false).mnemonic(egui::Key::P),
                    Spec::new("256 Tiles", Check, "", true).mnemonic(egui::Key::T),
                    Spec::new("512 Tiles", Check, "", false).mnemonic(egui::Key::T),
                    Spec::new("VRAM Bank Order", Submenu, "", true).mnemonic(egui::Key::B),
                    Spec::new("Roof Palettes", Submenu, "", true).mnemonic(egui::Key::F),
                    Spec::new("Auto-Load Events", Check, "", false).mnemonic(egui::Key::E),
                    Spec::new("Auto-Load Special Palettes", Check, "", false)
                        .mnemonic(egui::Key::S),
                    Spec::new("Auto-Load Roof Colors", Check, "", true).mnemonic(egui::Key::R),
                    Spec::new("Blocks on Right", Check, "", false).mnemonic(egui::Key::I),
                    Spec::new("Drag and Drop", Check, "", true).mnemonic(egui::Key::D),
                    Spec::new("Overworld Map Size…", Blank, "", false).mnemonic(egui::Key::O),
                ]
            }
        }
        "Roof Palettes" => {
            const {
                &[
                    Spec::new("Custom", Radio, "", false).mnemonic(egui::Key::C),
                    Spec::new("Morn + Day, Night", Radio, "", false).mnemonic(egui::Key::N),
                    Spec::new("Morn, Day, Night", Radio, "", false).mnemonic(egui::Key::M),
                    Spec::new("Morn + Day, Night, Custom", Radio, "", false).mnemonic(egui::Key::U),
                    Spec::new("Morn, Day, Night, Custom", Radio, "", false).mnemonic(egui::Key::O),
                ]
            }
        }
        "Help" => {
            const {
                &[
                    Spec::new("Help", Blank, "F1", true).mnemonic(egui::Key::H),
                    Spec::new("Check for Updates…", Blank, "", false),
                    Spec::new("About", Blank, "C+/", false).mnemonic(egui::Key::A),
                ]
            }
        }
        _ => panic!("unknown menu group: {name}"),
    }
}
