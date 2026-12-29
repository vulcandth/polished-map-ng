//! Test the vendored transfer code without the dependencies of the winit examples.
pub use egui_winit::winit::{dpi, event};

#[path = "../../../vendor/winit-0.30.13/src/file_drop.rs"]
mod file_drop;
