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
            .get_or_init(artwork)
            .get(&(self, dark && self == Self::Grid))
            .map(Box::as_ref)
    }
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
        (Icon::New, fugue!("document")),
        (Icon::Save, fugue!("disk-black")),
        (Icon::Print, fugue!("image-export")),
        (Icon::Rulers, fugue!("ruler")),
        (Icon::Zoom, fugue!("magnifier-zoom-in")),
        (Icon::Palettes, fugue!("light-bulb")),
        (Icon::Tileset, fugue!("puzzle")),
        (Icon::Reload, fugue!("arrow-circle")),
        (Icon::Resize, fugue!("arrow-in-out")),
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
    let id = egui::Id::unique(("fugue-2x", icon, dark, enabled));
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
        format!("fugue-{icon:?}"),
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
