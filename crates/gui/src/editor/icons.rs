//! Command icons and control dimensions.
//!
//! Artwork by Rangi and Polished Map contributors (LGPL-3.0-only), including Fugue Icons by
//! Yusuke Kamiyamane (CC BY 3.0).
//! See `assets/icons/NOTICE.md`.
//! For layout, see `main-window.cpp` and `widgets.cpp`. For disabled colors, see
//! `Image::make_deimage` and FLTK 1.4.5 `Fl_Pixmap::{desaturate,color_average}`.
use super::*;

mod high_dpi;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Icon {
    New,
    Reload,
    Save,
    Print,
    Grid,
    Rulers,
    ZoomIn,
    ZoomOut,
    Ids,
    Hex,
    Priority,
    Palettes,
    Resize,
    Tileset,
    Copy,
    Paste,
    CollisionTopLeft,
    CollisionTopRight,
    CollisionBottomLeft,
    CollisionBottomRight,
    ResizeBlockset,
    Open,
    LoadEvents,
    LoadPalettes,
    Undo,
    Redo,
    GameBoy,
    ShowEvents,
    WarpIds,
    Blocks,
    Events,
    ChangeTileset,
    Help,
    SwitchMode,
    Close,
    Exit,
    PaletteSets,
    ChangeRoof,
    Roof,
}

impl Icon {
    pub(super) fn pixels(self, dark: bool) -> &'static [u8; 1024] {
        match (self, dark) {
            (Self::GameBoy, _) => include_bytes!("../../assets/icons/gameboy.rgba"),
            (Self::ShowEvents, _) => include_bytes!("../../assets/icons/show.rgba"),
            (Self::WarpIds, _) => include_bytes!("../../assets/icons/warp.rgba"),
            (Self::Blocks, true) => include_bytes!("../../assets/icons/blocks-dark.rgba"),
            (Self::Blocks, _) => include_bytes!("../../assets/icons/blocks.rgba"),
            (Self::Events, _) => include_bytes!("../../assets/icons/events.rgba"),
            (Self::ChangeTileset, _) => include_bytes!("../../assets/icons/change.rgba"),
            (Self::ChangeRoof, _) => include_bytes!("../../assets/icons/change-roof.rgba"),
            (Self::Roof, _) => include_bytes!("../../assets/icons/roof.rgba"),

            (
                Self::New
                | Self::Open
                | Self::LoadEvents
                | Self::LoadPalettes
                | Self::Undo
                | Self::Redo
                | Self::Reload
                | Self::Save
                | Self::Print
                | Self::Rulers
                | Self::ZoomIn
                | Self::ZoomOut
                | Self::Palettes
                | Self::Resize
                | Self::Help
                | Self::SwitchMode
                | Self::Close
                | Self::Exit
                | Self::PaletteSets
                | Self::ResizeBlockset
                | Self::Tileset
                | Self::Copy
                | Self::Paste,
                _,
            ) => high_dpi::standard(self),
            (Self::Grid, false) => include_bytes!("../../assets/icons/grid.rgba"),
            (Self::Grid, true) => include_bytes!("../../assets/icons/grid-dark.rgba"),
            (Self::Ids, false) => include_bytes!("../../assets/icons/ids.rgba"),
            (Self::Ids, true) => include_bytes!("../../assets/icons/ids-dark.rgba"),
            (Self::Hex, false) => include_bytes!("../../assets/icons/hex.rgba"),
            (Self::Hex, true) => include_bytes!("../../assets/icons/hex-dark.rgba"),
            (Self::Priority, _) => include_bytes!("../../assets/icons/priority.rgba"),
            (Self::CollisionTopLeft, false) => {
                include_bytes!("../../assets/icons/coll-top-left.rgba")
            }
            (Self::CollisionTopLeft, true) => {
                include_bytes!("../../assets/icons/coll-top-left-dark.rgba")
            }
            (Self::CollisionTopRight, false) => {
                include_bytes!("../../assets/icons/coll-top-right.rgba")
            }
            (Self::CollisionTopRight, true) => {
                include_bytes!("../../assets/icons/coll-top-right-dark.rgba")
            }
            (Self::CollisionBottomLeft, false) => {
                include_bytes!("../../assets/icons/coll-bottom-left.rgba")
            }
            (Self::CollisionBottomLeft, true) => {
                include_bytes!("../../assets/icons/coll-bottom-left-dark.rgba")
            }
            (Self::CollisionBottomRight, false) => {
                include_bytes!("../../assets/icons/coll-bottom-right.rgba")
            }
            (Self::CollisionBottomRight, true) => {
                include_bytes!("../../assets/icons/coll-bottom-right-dark.rgba")
            }
        }
    }
}

fn disabled(rgb: [u8; 3], background: u8) -> Color32 {
    let [r, g, b] = rgb.map(u32::from);
    let gray = (r * 31 + g * 61 + b * 8) / 100;
    Color32::from_gray(((gray + u32::from(background)) / 2) as u8)
}

/// Draw the icon at 16 logical points. Use the original mesh at 1× or when no larger image
/// exists.
pub(super) fn paint(ui: &egui::Ui, bounds: Rect, icon: Icon, enabled: bool) {
    if !ui.is_rect_visible(bounds) {
        return;
    }
    let dark = ui.visuals().dark_mode;
    // Use the Greybird and Dark background colors from themes.cpp for the icon calculation.
    let background = if dark { 0x53 } else { 0xCE };
    let origin = bounds.center() - Vec2::splat(8.0);
    let scale = ui.ctx().pixels_per_point();
    let origin = Pos2::new(
        geometry::snap_to_pixel(origin.x, scale),
        geometry::snap_to_pixel(origin.y, scale),
    );
    // The icon already has disabled colors. Prevent a second change by the UI.
    let painter = egui::Painter::new(ui.ctx().clone(), ui.layer_id(), ui.clip_rect());
    if scale > 1.0
        && let Some(texture) = high_dpi::texture(ui.ctx(), icon, dark, enabled)
    {
        painter.image(
            texture.id(),
            Rect::from_min_size(origin, Vec2::splat(16.0)),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        return;
    }
    let mut mesh = egui::Mesh::default();
    for (index, pixel) in icon.pixels(dark).as_chunks::<4>().0.iter().enumerate() {
        if pixel[3] == 0 {
            continue;
        }
        let [r, g, b, a] = *pixel;
        let rgb = if enabled {
            [r, g, b]
        } else {
            [disabled([r, g, b], background).r(); 3]
        };
        mesh.add_colored_rect(
            Rect::from_min_size(
                origin + Vec2::new((index % 16) as f32, (index / 16) as f32),
                Vec2::splat(1.0),
            ),
            Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], a),
        );
    }
    painter.add(egui::Shape::mesh(mesh));
}

pub(super) struct Button<'a> {
    icon: Icon,
    label: &'a str,
    selected: Option<bool>,
    size: f32,
}

pub(super) fn separator(ui: &mut egui::Ui) {
    // Main_Window::initialize places two points on each side of a two-point spacer.
    let (rect, _) = ui.allocate_exact_size(Vec2::new(6.0, 24.0), Sense::hover());
    ui.painter().vline(
        rect.left() + 2.5,
        rect.y_range(),
        ui.visuals().widgets.noninteractive.bg_stroke,
    );
}

impl<'a> Button<'a> {
    pub(super) fn new(icon: Icon, label: &'a str) -> Self {
        Self {
            icon,
            label,
            selected: None,
            size: 24.0,
        }
    }

    pub(super) fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    pub(super) fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl egui::Widget for Button<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(self.size), Sense::click());
        response.widget_info(|| match self.selected {
            Some(selected) => egui::WidgetInfo::selected(
                egui::Role::Button,
                ui.is_enabled(),
                selected,
                self.label,
            ),
            None => egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), self.label),
        });
        if ui.is_rect_visible(rect) {
            let selected = self.selected.unwrap_or(false);
            if selected
                || response.hovered()
                || response.has_focus()
                || response.is_pointer_button_down_on()
            {
                let visuals = ui.style().interact_selectable(&response, selected);
                ui.painter().rect(
                    rect,
                    visuals.corner_radius,
                    visuals.weak_bg_fill,
                    visuals.bg_stroke,
                    egui::StrokeKind::Inside,
                );
            }
            if response.has_focus() {
                ui.painter().rect_stroke(
                    rect.shrink(1.0),
                    ui.visuals().widgets.active.corner_radius,
                    ui.visuals().selection.stroke,
                    egui::StrokeKind::Inside,
                );
            }
            paint(ui, rect, self.icon, ui.is_enabled());
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{
        Harness,
        kittest::{NodeT, Queryable},
    };

    #[test]
    fn toolbar_icons_keep_names_bounds_actions_and_disabled_guards() {
        let (_dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
        for name in [
            "New",
            "Open…",
            "Load events",
            "Load palettes",
            "Reload events",
            "Save",
            "Print…",
            "Grid",
            "Rulers",
            "Zoom In",
            "Zoom Out",
            "IDs",
            "Hex",
            "Show Priority",
            "Edit current palettes",
            "Resize map",
            "Resize blockset",
            "Tileset",
        ] {
            let rect = h.get_by_label(name).rect();
            assert_eq!(rect.size(), Vec2::splat(24.0), "{name}");
            assert_eq!((rect.top(), rect.bottom()), (22.0, 46.0), "{name}");
        }
        assert!(
            h.get_by_label("Reload events")
                .accesskit_node()
                .is_disabled()
        );
        h.get_by_label("Rulers").click();
        h.run();
        assert!(h.state().rulers);
        h.get_by_label("Resize map").click();
        h.run();
        assert!(h.state().resize_form.is_some());
        assert!(h.get_by_label("New").accesskit_node().is_disabled());
        h.get_by_label("Cancel").click();
        h.run();
        h.get_by_label("Edit current palettes").click();
        h.run();
        assert!(h.state().palette_form.is_some());
        h.get_by_label("Cancel").click();
        h.run();
        h.get_by_label("Tileset").click();
        h.run();
        assert!(h.state().tileset_form.is_some());
        for name in ["Copy tile image", "Paste tile image"] {
            assert_eq!(h.get_by_label(name).rect().size(), Vec2::splat(22.0));
        }
        h.get_by_label("Cancel").click();
        h.run();
        assert!(!h.state().is_modified());
        // A modified document tests New from the keyboard. The prompt stops the test before
        // the native folder dialog.
        h.state_mut().apply(Command::Paint {
            points: vec![polished_map_core::Point { x: 0, y: 0 }],
            block: 1,
        });
        h.run();
        h.get_by_label("New").focus();
        h.key_press(egui::Key::Space);
        h.run();
        assert!(h.state().pending_document == Some(DocumentAction::New));
        h.get_by_label("Cancel").click();
        h.run();
        assert!(h.state().is_modified());
        let empty = Harness::builder()
            .with_size(Vec2::new(800.0, 600.0))
            .build_eframe(|cc| Editor::new(cc));
        for name in ["Reload events", "Save", "Print…", "Resize map", "Tileset"] {
            assert!(
                empty.get_by_label(name).accesskit_node().is_disabled(),
                "{name}"
            );
        }
    }

    #[cfg(feature = "visual-tests")]
    #[test]
    fn every_icon_pixel_survives_theme_disabled_state_and_dpi() {
        let icons = [
            Icon::New,
            Icon::Reload,
            Icon::Save,
            Icon::Print,
            Icon::Grid,
            Icon::Rulers,
            Icon::ZoomIn,
            Icon::ZoomOut,
            Icon::Ids,
            Icon::Hex,
            Icon::Priority,
            Icon::Palettes,
            Icon::Resize,
            Icon::Tileset,
            Icon::Copy,
            Icon::Paste,
            Icon::CollisionTopLeft,
            Icon::CollisionTopRight,
            Icon::CollisionBottomLeft,
            Icon::CollisionBottomRight,
            Icon::ResizeBlockset,
            Icon::Open,
            Icon::LoadEvents,
            Icon::LoadPalettes,
            Icon::Undo,
            Icon::Redo,
            Icon::GameBoy,
            Icon::ShowEvents,
            Icon::WarpIds,
            Icon::Blocks,
            Icon::Events,
            Icon::ChangeTileset,
            Icon::ChangeRoof,
            Icon::Help,
            Icon::SwitchMode,
            Icon::Close,
            Icon::Exit,
            Icon::PaletteSets,
            Icon::Roof,
        ];
        let mut rows = Vec::new();
        for size in [24_u32, 22] {
            for dark in [false, true] {
                for enabled in [true, false] {
                    rows.push((size, dark, enabled));
                }
            }
        }
        for scale in [1_u32, 2] {
            let mut h = Harness::builder()
                .with_size(Vec2::new(16.0 + icons.len() as f32 * 32.0, 272.0))
                .with_pixels_per_point(scale as f32)
                .build_ui(|ui| {
                    ui.painter()
                        .rect_filled(ui.max_rect(), 0.0, Color32::from_rgb(128, 64, 160));
                    for (row, &(size, dark, enabled)) in rows.iter().enumerate() {
                        for (col, &icon) in icons.iter().enumerate() {
                            let area = Rect::from_min_size(
                                Pos2::new(8.0 + col as f32 * 32.0, 8.0 + row as f32 * 32.0),
                                Vec2::splat(size as f32),
                            );
                            let mut child = ui.new_child(
                                egui::UiBuilder::new().max_rect(area).id_salt((row, col)),
                            );
                            child.visuals_mut().dark_mode = dark;
                            child.add_enabled(enabled, Button::new(icon, "Icon").size(size as f32));
                        }
                    }
                });
            h.run();
            let image = h.render().unwrap();
            for (row, &(size, dark, enabled)) in rows.iter().enumerate() {
                for (col, &icon) in icons.iter().enumerate() {
                    for y in 0..size * scale {
                        for x in 0..size * scale {
                            let (lx, ly, inset) = (x / scale, y / scale, (size - 16) / 2);
                            let mut expected = [128, 64, 160, 255];
                            let mut tolerance = 0;
                            if (inset..inset + 16).contains(&lx)
                                && (inset..inset + 16).contains(&ly)
                            {
                                let pixel = if scale == 2
                                    && let Some(large) = icon.pixels_2x(dark)
                                {
                                    let i = ((y - inset * 2) * 32 + x - inset * 2) as usize * 4;
                                    &large[i..i + 4]
                                } else {
                                    let i = ((ly - inset) * 16 + lx - inset) as usize * 4;
                                    &icon.pixels(dark)[i..i + 4]
                                };
                                if pixel[3] != 0 {
                                    expected.copy_from_slice(pixel);
                                    if !enabled {
                                        // Derive the expected value from the source
                                        // independently of the renderer.
                                        let luminance = (31 * u32::from(pixel[0])
                                            + 61 * u32::from(pixel[1])
                                            + 8 * u32::from(pixel[2]))
                                            / 100;
                                        let v = ((luminance * 128
                                            + if dark { 83 * 128 } else { 206 * 128 })
                                            >> 8)
                                            as u8;
                                        expected = [v, v, v, 255];
                                    }
                                    if pixel[3] < 255 {
                                        // Alpha filtering rounds foreground and background
                                        // independently.
                                        tolerance = 1;
                                        let a = u32::from(pixel[3]);
                                        for (c, bg) in expected.iter_mut().zip([128, 64, 160]) {
                                            *c = ((u32::from(*c) * a + bg * (255 - a) + 127) / 255)
                                                as u8;
                                        }
                                        expected[3] = 255;
                                    }
                                }
                            }
                            let actual = image
                                .get_pixel(
                                    (8 + col as u32 * 32) * scale + x,
                                    (8 + row as u32 * 32) * scale + y,
                                )
                                .0;
                            assert!(
                                actual
                                    .iter()
                                    .zip(expected)
                                    .all(|(a, b)| a.abs_diff(b) <= tolerance),
                                "{icon:?} row {row} scale {scale} pixel ({x},{y}): {actual:?} vs {expected:?}"
                            );
                        }
                    }
                }
            }
            if scale == 1 {
                h.snapshot("licensed-icon-atlas");
            }
        }
    }

    #[cfg(feature = "visual-tests")]
    #[test]
    fn grid_strokes_keep_full_contrast_at_fractional_scales() {
        for scale in [1.25, 1.5, 1.75, 2.0] {
            let mut h = Harness::builder()
                .with_pixels_per_point(scale)
                .with_size(Vec2::new(24., 48.))
                .build_ui(|ui| {
                    for (row, dark) in [false, true].into_iter().enumerate() {
                        ui.visuals_mut().dark_mode = dark;
                        let y = row as f32 * 24.;
                        ui.painter().rect_filled(
                            Rect::from_min_size(Pos2::new(0., y), Vec2::splat(24.)),
                            0.,
                            Color32::from_gray(if dark { 29 } else { 245 }),
                        );
                        let bounds = Rect::from_min_size(Pos2::new(0., y), Vec2::splat(24.));
                        paint(ui, bounds, Icon::Grid, true);
                    }
                });
            h.run();
            let image = h.render().unwrap();
            let size = (24. * scale) as u32;
            for (row, colors) in [
                [[245, 245, 245, 255], [0, 0, 24, 255], [32, 32, 72, 255]],
                [
                    [29, 29, 29, 255],
                    [232, 232, 255, 255],
                    [184, 184, 240, 255],
                ],
            ]
            .into_iter()
            .enumerate()
            {
                let mut lines = 0;
                for y in 0..size {
                    for x in 0..size {
                        let pixel = image.get_pixel(x, y + size * row as u32).0;
                        assert!(colors.contains(&pixel), "scale {scale} pixel {pixel:?}");
                        lines += usize::from(pixel == colors[1]);
                    }
                }
                assert!(lines > (60. * scale * scale) as usize);
            }
        }
    }

    #[test]
    fn disabled_colors_follow_two_integer_truncations() {
        for (rgb, light, dark) in [
            ([0, 0, 0], 103, 41),
            ([255, 255, 255], 230, 169),
            ([255, 0, 0], 142, 81),
            ([0, 255, 0], 180, 119),
            ([0, 0, 255], 113, 51),
            ([1, 1, 1], 103, 42),
            ([17, 93, 201], 142, 80),
        ] {
            assert_eq!(disabled(rgb, 206), Color32::from_gray(light));
            assert_eq!(disabled(rgb, 83), Color32::from_gray(dark));
        }
    }
}
