//! Pinned plusplus map-events.cpp and Main_Window::{open_map,warp_to_map}.
//! LGPL-3.0-only. Reuses the shared parser, edits, source spans and guarded save;
//! the default warp extension is specific to attributed binary maps.
pub use crate::{EventDocument, event_script_for_map, event_script_path};
use crate::{EventScript, EventScriptError, ProjectError};
use std::path::{Path, PathBuf};

/// Compatibility alias for [`EventScript::parse`].
pub fn parse_event_script(source: &str) -> Result<EventScript, EventScriptError> {
    EventScript::parse(source)
}

/// Resolve an external warp in the same map directory and with the current
/// extension. Callers own existence/same-map checks and dirty-document consent.
pub fn warp_map_path(current: &Path, destination: &str) -> Result<PathBuf, ProjectError> {
    if current.extension().is_none() {
        crate::resolve_warp_path(&current.with_extension("ablk"), destination)
    } else {
        crate::resolve_warp_path(current, destination)
    }
}
