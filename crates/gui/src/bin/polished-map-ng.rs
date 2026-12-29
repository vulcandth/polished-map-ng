//! Start the native editor. The GUI library prepares the session.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

fn main() -> eframe::Result {
    polished_map_gui::NativeStartup::discover_ng().run()
}
