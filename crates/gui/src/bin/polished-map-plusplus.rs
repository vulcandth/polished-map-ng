//! Native application entry point; session setup lives in the GUI library.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

fn main() -> eframe::Result {
    polished_map_gui::NativeStartup::discover_plusplus().run()
}
