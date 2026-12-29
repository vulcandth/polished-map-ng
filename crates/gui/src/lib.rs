//! Desktop map editor and egui controls for embedded use.
//!
//! Use [`NativeStartup::discover_ng`] and [`NativeStartup::run`] for the desktop application.
//! Use [`Editor::new`] in an existing eframe application. In each case, the editor detects the
//! format when it opens a map.
//!
//! # Source layout
//!
//! `editor` manages each session. `startup` creates it. `frame` handles input and display.
//! `documents` selects the adapter for each format. `widgets` supplies the common controls.
//!
//! [`geometry`] calculates the layout without a window.
//! `polished_map_core` provides the edit operations. `polished_map_project` reads and writes
//! the files.
//!
//! LGPL-3.0-only. Each module identifies the original source where applicable.

#![deny(missing_docs)]

mod editor;
pub mod geometry;

#[cfg(feature = "native-tests")]
pub use editor::run_native_preferences_probe;
pub use editor::{Editor, NativeStartup, WINDOW_TITLE, application_icon};
