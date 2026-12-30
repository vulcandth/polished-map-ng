//! Measure native editor startup, repeated map changes and a return to the initial map.
//! Give two or more paths to maps with complete project metadata.
fn main() -> eframe::Result {
    let maps = std::env::args_os()
        .skip(1)
        .map(std::path::PathBuf::from)
        .collect();
    polished_map_gui::NativeStartup::discover_ng().measure(maps)
}
