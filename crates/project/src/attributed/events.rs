//! Events and warps from `map-events.cpp` and `Main_Window::{open_map,warp_to_map}` in
//! Polished Map++. LGPL-3.0-only.
//! The two formats share parsing, edits, source positions and file checks. The default warp
//! extension here is `.ablk`.
pub use crate::{EventDocument, event_script_for_map, event_script_path};
use crate::{EventScript, EventScriptError, ProjectError};
use std::path::{Path, PathBuf};

/// Compatibility alias for [`EventScript::parse`].
///
/// # Errors
/// Returns the same errors as [`EventScript::parse`].
pub fn parse_event_script(source: &str) -> Result<EventScript, EventScriptError> {
    EventScript::parse(source)
}

/// Find a warp destination in the current map directory. Use the current extension or `.ablk`
/// if the path has none.
/// The caller checks for a missing file, a warp to the current map and unsaved edits.
///
/// # Errors
/// Rejects invalid names, symbolic links, multiple matches and directory read errors.
pub fn warp_map_path(current: &Path, destination: &str) -> Result<PathBuf, ProjectError> {
    if current.extension().is_none() {
        crate::resolve_warp_path(&current.with_extension("ablk"), destination)
    } else {
        crate::resolve_warp_path(current, destination)
    }
}
