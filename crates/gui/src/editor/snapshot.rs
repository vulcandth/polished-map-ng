//! Reviewed Linux rasterization differences in shared Windows reference images.
//! Keep the default everywhere else. Count small differences and independently
//! cap their magnitude so a missing pixel or a widespread tint still fails.
use super::Editor;
use egui_kittest::{
    Harness, SnapshotError, SnapshotOptions, SnapshotResult, try_image_snapshot_options,
};

fn limits(name: &str) -> Option<(usize, f32)> {
    Some(match name {
        // UI glyph, rounded-control and shadow edges. See the comparison notes
        // in docs/compatibility.md. Never extend these to an entire menu family.
        "main-menu-file" | "main-menu-data" | "main-menu-view" | "main-menu-mode"
        | "main-menu-tools" | "main-menu-options" => (6, 3.0),
        "open-recent-ten" => (3, 3.0),
        "roof-palette-layouts" | "map-scale-menu" | "collision-dropdown-classic" => (1, 3.0),
        "event-options-warp" | "collision-dropdown-modern" => (1, 1.0),
        _ => return None,
    })
}

pub(super) fn check(h: &mut Harness<'_, Editor>, name: &str) -> SnapshotResult {
    let Some((count, threshold)) = limits(name).filter(|_| cfg!(target_os = "linux")) else {
        return h.try_snapshot(name);
    };
    let image = h
        .render()
        .map_err(|err| SnapshotError::RenderError { err })?;
    try_image_snapshot_options(
        &image,
        name,
        &SnapshotOptions::default().max_failed_pixels(count),
    )?;
    try_image_snapshot_options(
        &image,
        name,
        &SnapshotOptions::default().threshold(threshold),
    )
}
