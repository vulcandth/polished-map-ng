//! Command images for standard and high-density displays.
//!
//! Shadowless Fugue 1× and 2× artwork by Yusuke Kamiyamane and Chris Billington,
//! CC BY 3.0. See assets/icons/NOTICE.md for the pinned inputs and adaptations.
//! Both egui and AppKit consume these same straight-alpha RGBA pixels.

use super::{Icon, disabled};
use eframe::egui;
use std::{collections::HashMap, sync::OnceLock};

type Pixels = [u8; 32 * 32 * 4];
type Artwork<const N: usize> = HashMap<(Icon, bool), Box<[u8; N]>>;

impl Icon {
    pub(in crate::editor) fn pixels_2x(self, dark: bool) -> Option<&'static Pixels> {
        static ICONS: OnceLock<Artwork<4096>> = OnceLock::new();
        ICONS
            .get_or_init(|| {
                let mut icons = artwork();
                // Keep bitmap lettering, collision quadrants and straight-edged
                // symbols on the exact pixel path. Only smooth illustrated icons.
                for icon in [
                    Self::GameBoy,
                    Self::Blocks,
                    Self::Events,
                    Self::ChangeTileset,
                    Self::ChangeRoof,
                    Self::Roof,
                ] {
                    icons.insert((icon, false), double_sprite(icon.pixels(false)));
                }
                icons.insert(
                    (Self::Blocks, true),
                    double_sprite(Self::Blocks.pixels(true)),
                );
                icons
            })
            .get(&(self, dark && matches!(self, Self::Grid | Self::Blocks)))
            .map(Box::as_ref)
    }
}

/// Double sprite art using the Scale2x neighbor rule. Follow diagonals when
/// adjacent neighbors agree, without blending the original palette or alpha.
fn double_sprite(source: &[u8; 1024]) -> Box<Pixels> {
    let input = source.as_chunks::<4>().0;
    let mut output = Box::new([0; 4096]);
    for (i, dest) in output.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = (i % 32, i / 32);
        let (sx, sy) = (x / 2, y / 2);
        let left = input[sy * 16 + sx.saturating_sub(1)];
        let right = input[sy * 16 + (sx + 1).min(15)];
        let top = input[sy.saturating_sub(1) * 16 + sx];
        let bottom = input[(sy + 1).min(15) * 16 + sx];
        let horizontal = if x % 2 == 0 { left } else { right };
        let vertical = if y % 2 == 0 { top } else { bottom };
        *dest = if left != right && top != bottom && horizontal == vertical {
            horizontal
        } else {
            input[sy * 16 + sx]
        };
    }
    output
}

pub(super) fn standard(icon: Icon) -> &'static [u8; 1024] {
    static ICONS: OnceLock<Artwork<1024>> = OnceLock::new();
    &ICONS.get_or_init(artwork)[&(icon, false)]
}

fn decode<const N: usize>(bytes: &[u8]) -> Box<[u8; N]> {
    let image = eframe::icon_data::from_png_bytes(bytes).expect("bundled Fugue PNG");
    assert_eq!(image.width, image.height);
    image
        .rgba
        .into_boxed_slice()
        .try_into()
        .expect("square RGBA at the selected scale")
}

fn artwork<const N: usize>() -> Artwork<N> {
    let scale = match N {
        1024 => 1,
        4096 => 2,
        _ => unreachable!("only 16 and 32 pixel icons are bundled"),
    };
    macro_rules! fugue {
        ($name:literal) => {
            if scale == 1 {
                decode::<N>(include_bytes!(concat!(
                    "../../../assets/icons/fugue-1x/",
                    $name,
                    ".png"
                )))
            } else {
                decode::<N>(include_bytes!(concat!(
                    "../../../assets/icons/fugue-2x/",
                    $name,
                    ".png"
                )))
            }
        };
    }
    let mut icons = Artwork::new();
    for (icon, pixels) in [
        (Icon::Help, fugue!("question")),
        (Icon::SwitchMode, fugue!("arrow-switch")),
        (Icon::Close, fugue!("cross")),
        (Icon::Exit, fugue!("door-open-out")),
        (Icon::PaletteSets, fugue!("color")),
        (Icon::New, fugue!("document")),
        (Icon::Save, fugue!("disk-black")),
        (Icon::Print, fugue!("image-export")),
        (Icon::Rulers, fugue!("ruler")),
        (Icon::ZoomIn, fugue!("magnifier-zoom-in")),
        (Icon::ZoomOut, fugue!("magnifier-zoom-out")),
        (Icon::Palettes, fugue!("color-swatch")),
        (Icon::Tileset, fugue!("puzzle")),
        (Icon::Reload, fugue!("arrow-circle")),
        (Icon::Undo, fugue!("arrow-return-180-left")),
        (Icon::Redo, fugue!("arrow-return-000-left")),
        (Icon::Resize, fugue!("arrow-in-out")),
        (Icon::ResizeBlockset, fugue!("resize-blockset")),
        (Icon::Copy, fugue!("document-copy")),
        (Icon::Paste, fugue!("clipboard-paste")),
    ] {
        icons.insert((icon, false), pixels);
    }
    // The stock lines are translucent black, even on dark backgrounds.
    // Keep the original opaque line and intersection colors in each theme.
    if scale == 2 {
        let grid = decode::<N>(include_bytes!("../../../assets/icons/fugue-2x/grid.png"));
        for dark in [false, true] {
            let mut lines = grid.clone();
            let original = Icon::Grid.pixels(dark);
            for (i, pixel) in lines.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let source = ((i / 64) * 16 + (i % 32) / 2) * 4;
                if pixel[3] != 0 {
                    pixel.copy_from_slice(&original[source..source + 4]);
                }
            }
            icons.insert((Icon::Grid, dark), lines);
        }
    }
    // Scale the source offsets audited by tools/icon_components.py.
    let mut open = fugue!("folder-open-document");
    let mut palettes = open.clone();
    let mut events = fugue!("blue-folder-open-document");
    let arrow = fugue!("arrow-000-small");
    overlay(&mut open[..], &arrow[..], [4, 3], scale, false);
    overlay(
        &mut palettes[..],
        &fugue!("light-bulb-small")[..],
        [3, 1],
        scale,
        false,
    );
    // Load Events uses two arrowheads instead of Open's single arrow.
    for x in [0, 3] {
        overlay(&mut events[..], &arrow[..], [x, 3], scale, true);
    }
    icons.insert((Icon::Open, false), open);
    icons.insert((Icon::LoadEvents, false), events);
    icons.insert((Icon::LoadPalettes, false), palettes);
    icons
}

fn overlay(base: &mut [u8], layer: &[u8], offset: [usize; 2], scale: usize, arrowhead: bool) {
    let [dx, dy] = offset.map(|v| v * scale);
    let side = 16 * scale;
    for y in 0..side - dy {
        for x in 0..side - dx {
            let i = (y * side + x) * 4;
            let alpha = u32::from(layer[i + 3]);
            if alpha == 0
                || (arrowhead
                    && x < 8 * scale + (2 * scale).saturating_sub(y.abs_diff(8 * scale - 1)))
            {
                continue;
            }
            let j = ((y + dy) * side + x + dx) * 4;
            // Source over, keeping the antialiased edges in straight RGBA.
            let front = alpha * 255;
            let back = u32::from(base[j + 3]) * (255 - alpha);
            let weight = front + back;
            for c in 0..3 {
                base[j + c] =
                    ((u32::from(layer[i + c]) * front + u32::from(base[j + c]) * back + weight / 2)
                        / weight) as u8;
            }
            base[j + 3] = ((weight + 127) / 255) as u8;
        }
    }
}

/// Store one texture per context and appearance, reused across scale changes.
pub(super) fn texture(
    ctx: &egui::Context,
    icon: Icon,
    dark: bool,
    enabled: bool,
) -> Option<egui::TextureHandle> {
    let pixels = icon.pixels_2x(dark)?;
    let id = egui::Id::unique(("command-icon-2x", icon, dark, enabled));
    if let Some(texture) = ctx.data(|data| data.get_temp::<egui::TextureHandle>(id)) {
        return Some(texture);
    }
    let mut rgba = *pixels;
    if !enabled {
        for pixel in rgba.as_chunks_mut::<4>().0 {
            let gray = disabled([pixel[0], pixel[1], pixel[2]], if dark { 83 } else { 206 }).r();
            pixel[..3].fill(gray);
        }
    }
    let image = egui::ColorImage::from_rgba_unmultiplied([32, 32], &rgba);
    let texture = ctx.load_texture(
        format!("command-icon-{icon:?}"),
        image,
        if icon == Icon::Grid {
            // Keep one-point strokes opaque even at fractional scale.
            egui::TextureOptions::NEAREST
        } else {
            egui::TextureOptions::LINEAR
        },
    );
    ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
    Some(texture)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_and_blockset_commands_use_their_own_art_at_both_sizes() {
        for (icon, small, large) in [
            (
                Icon::Undo,
                include_bytes!("../../../assets/icons/fugue-1x/arrow-return-180-left.png")
                    .as_slice(),
                include_bytes!("../../../assets/icons/fugue-2x/arrow-return-180-left.png")
                    .as_slice(),
            ),
            (
                Icon::Redo,
                include_bytes!("../../../assets/icons/fugue-1x/arrow-return-000-left.png")
                    .as_slice(),
                include_bytes!("../../../assets/icons/fugue-2x/arrow-return-000-left.png")
                    .as_slice(),
            ),
            (
                Icon::ResizeBlockset,
                include_bytes!("../../../assets/icons/fugue-1x/resize-blockset.png").as_slice(),
                include_bytes!("../../../assets/icons/fugue-2x/resize-blockset.png").as_slice(),
            ),
        ] {
            for dark in [false, true] {
                assert_eq!(icon.pixels(dark), decode::<1024>(small).as_ref());
                assert_eq!(
                    icon.pixels_2x(dark).unwrap(),
                    decode::<4096>(large).as_ref()
                );
            }
        }
    }

    #[test]
    fn illustrated_icons_retain_their_palette_and_smooth_diagonals() {
        for icon in [Icon::Blocks, Icon::Events] {
            for dark in [false, true] {
                let source = icon.pixels(dark).as_chunks::<4>().0;
                let large = icon.pixels_2x(dark).unwrap().as_chunks::<4>().0;
                assert!(large.iter().all(|color| source.contains(color)));
                assert!(
                    large
                        .iter()
                        .enumerate()
                        .any(|(i, color)| *color != source[i / 64 * 16 + i % 32 / 2])
                );
            }
        }
        for icon in [Icon::Ids, Icon::Hex, Icon::WarpIds, Icon::CollisionTopLeft] {
            assert!(icon.pixels_2x(false).is_none());
        }
    }

    #[test]
    fn high_dpi_grid_retains_every_opaque_line_and_theme_color() {
        for dark in [false, true] {
            let original = Icon::Grid.pixels(dark);
            let large = Icon::Grid.pixels_2x(dark).unwrap();
            for (i, pixel) in large.as_chunks::<4>().0.iter().enumerate() {
                let x = i % 32;
                let y = i / 32;
                let j = (y / 2 * 16 + x / 2) * 4;
                assert_eq!(pixel, &original[j..j + 4], "dark={dark} ({x},{y})");
            }
        }
    }
}
