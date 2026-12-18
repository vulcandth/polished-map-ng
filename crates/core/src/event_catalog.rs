//! Compatibility names for the event macros adapted from the pinned
//! map-events.cpp catalogs. LGPL-3.0-only.
use crate::EventKind;

/// Compatibility alias for [`EventKind::ALL`].
pub const EVENT_KINDS: [EventKind; 30] = EventKind::ALL;

/// Compatibility alias for [`EventKind::from_macro`].
pub fn event_kind_from_macro(name: &str) -> Option<EventKind> {
    EventKind::from_macro(name)
}
