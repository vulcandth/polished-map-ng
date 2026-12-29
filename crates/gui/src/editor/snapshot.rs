//! Limits for differences between Linux and Windows reference images.
//! Limit the pixel count and the size of each difference. This detects missing pixels and
//! changes to large areas.
//! Use the default comparison for all other images.
use super::Editor;
use egui_kittest::{
    Harness, SnapshotError, SnapshotOptions, SnapshotResult, try_image_snapshot_options,
};

fn limits(name: &str) -> Option<(usize, f32)> {
    Some(match name {
        // These limits apply only to text, curved edges and shadows in the listed images.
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
