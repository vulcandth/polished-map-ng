//! Map output from `Main_Window::print_map`, `Block::print` and `Event::print` in Polished
//! Map. LGPL-3.0-only. The pixels and geometry are independent of the window, GPU and font
//! API.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{Events, Graphics, Map, PriorityPattern, RasterError, RgbImage, WarpIdLabel};

/// Options for Print. All options are off by default. To show warp IDs, enable events.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PrintOptions {
    /// Draw block boundaries.
    pub grid: bool,
    /// Draw each block ID.
    pub ids: bool,
    /// Overlay tile priority patterns.
    pub priority: bool,
    /// Draw event markers and symbols.
    pub events: bool,
    /// Draw warp IDs if the image includes events.
    pub warp_ids: bool,
}

/// Print uses the number base and grid color from the editor. The map scale, view options,
/// rulers, selection, scroll positions and Game Boy guide have no effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PrintStyle {
    /// Use uppercase hexadecimal instead of decimal block IDs.
    pub hexadecimal_ids: bool,
    /// RGB8 color for block boundaries.
    pub grid_rgb: [u8; 3],
}
impl Default for PrintStyle {
    fn default() -> Self {
        Self {
            hexadecimal_ids: false,
            grid_rgb: [85; 3],
        }
    }
}

/// Native font requests from Polished Map. The two requests use logical size 14.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PrintFont {
    /// Monospaced bold block labels at logical size 14.
    CourierBold14,
    /// Sans-serif bold event symbols at logical size 14.
    HelveticaBold14,
}

/// Text coverage in eight bits and its position in the line. The line includes space for
/// ascent and descent. Glyph pixels can extend outside this rectangle. The font adapter
/// selects the typeface, advance widths and baseline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrintTextMask {
    width: u16,
    height: u16,
    coverage: Vec<u8>,
    layout: [u16; 2],
    offset: [i16; 2],
}
impl PrintTextMask {
    /// Create a text mask with the same size as its layout and zero offset.
    ///
    /// # Errors
    /// Returns [`PrintError::TextMask`] for invalid dimensions or a byte count that differs
    /// from width × height. See [`Self::with_layout`] for the limits.
    pub fn new(width: u16, height: u16, coverage: Vec<u8>) -> Result<Self, PrintError> {
        Self::with_layout(width, height, coverage, [width, height], [0, 0])
    }

    /// Set the bounds of the glyph pixels and the line independently. The offset starts at the
    /// top left of the line. Negative offsets permit pixels outside the layout.
    ///
    /// # Errors
    /// Each rectangle must have a width of 1 to 128 and a height of 1 to 64 pixels. The
    /// absolute offset limits are 128 horizontally and 64 vertically. The mask must have one
    /// byte per pixel.
    pub fn with_layout(
        width: u16,
        height: u16,
        coverage: Vec<u8>,
        layout: [u16; 2],
        offset: [i16; 2],
    ) -> Result<Self, PrintError> {
        if !(1..=128).contains(&width)
            || !(1..=64).contains(&height)
            || coverage.len() != usize::from(width) * usize::from(height)
            || !(1..=128).contains(&layout[0])
            || !(1..=64).contains(&layout[1])
            || !(-128..=128).contains(&offset[0])
            || !(-64..=64).contains(&offset[1])
        {
            return Err(PrintError::TextMask);
        }
        Ok(Self {
            width,
            height,
            coverage,
            layout,
            offset,
        })
    }
    /// Width of the ink bitmap in pixels.
    pub fn width(&self) -> u16 {
        self.width
    }
    /// Height of the ink bitmap in pixels.
    pub fn height(&self) -> u16 {
        self.height
    }
    /// Alpha in row order. Zero is transparent and 255 is opaque.
    pub fn coverage(&self) -> &[u8] {
        &self.coverage
    }
    /// Line width and height in pixels with space for ascent and descent.
    pub fn layout_size(&self) -> [u16; 2] {
        self.layout
    }
    /// Signed pixel offset of the ink from the top left of the layout.
    pub fn offset(&self) -> [i16; 2] {
        self.offset
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
/// Failure to render map pixels or obtain bounded text coverage.
pub enum PrintError {
    #[error(transparent)]
    /// The graphics renderer rejected the source data.
    Raster(#[from] RasterError),
    #[error(
        "invalid print text mask: ink/layout must be 1..=128 by 1..=64, offsets within +/-128 by +/-64, with one coverage byte per ink pixel"
    )]
    /// Font coverage dimensions, byte count, or bearing exceed their bounds.
    TextMask,
    #[error("could not rasterize print text: {0}")]
    /// The caller’s font rasterizer failed.
    Text(String),
}

impl Graphics {
    /// Render the map at 32 pixels per block and 16 pixels per event cell. The map boundary
    /// clips the image. The output excludes the editor margins.
    ///
    /// The callback supplies coverage once for each different combination of font and text.
    /// Disabled text options do not use a callback. The alpha calculation uses the integer
    /// rule from the FLTK 1.4.5 Xlib software renderer. Native drivers and fonts can give
    /// different pixels.
    ///
    /// # Errors
    /// A failed font callback or invalid mask stops the operation. The input map, events and
    /// graphics stay unchanged.
    pub fn render_print<F>(
        &self,
        map: &Map,
        events: Option<&Events>,
        options: PrintOptions,
        style: PrintStyle,
        rasterize: F,
    ) -> Result<RgbImage, PrintError>
    where
        F: FnMut(PrintFont, &str) -> Result<PrintTextMask, PrintError>,
    {
        render_print(self, map, events, options, style, rasterize)
    }
}

impl Graphics {
    /// Print every block once. Only the grid and ID flags apply. Unused
    /// cells in the final row or column group remain black.
    ///
    /// # Errors
    /// Returns a raster error for invalid block data or propagates an ID font error.
    pub fn print_blockset(
        &self,
        layout: BlocksetLayout,
        options: PrintOptions,
        style: PrintStyle,
        rasterize: impl FnMut(PrintFont, &str) -> Result<PrintTextMask, PrintError>,
    ) -> Result<RgbImage, PrintError> {
        render_blockset(self, self.block_count(), layout, options, style, rasterize)
    }
}

impl crate::attributed::Graphics {
    /// Print every block once. Only the grid and ID flags apply. Unused
    /// cells in the final row or column group remain black.
    ///
    /// # Errors
    /// Returns a raster error for invalid block data or propagates an ID font error.
    pub fn print_blockset(
        &self,
        layout: BlocksetLayout,
        options: PrintOptions,
        style: PrintStyle,
        rasterize: impl FnMut(PrintFont, &str) -> Result<PrintTextMask, PrintError>,
    ) -> Result<RgbImage, PrintError> {
        render_blockset(self, self.block_count(), layout, options, style, rasterize)
    }
}

fn render_blockset(
    source: &impl crate::raster::BlockRaster,
    count: usize,
    layout: BlocksetLayout,
    options: PrintOptions,
    style: PrintStyle,
    rasterize: impl FnMut(PrintFont, &str) -> Result<PrintTextMask, PrintError>,
) -> Result<RgbImage, PrintError> {
    render_page(
        source,
        Page::Blockset(layout, count),
        None,
        PrintOptions {
            grid: options.grid,
            ids: options.ids,
            ..Default::default()
        },
        style,
        rasterize,
    )
}

/// Arrangement of 32-pixel blocks on a printed reference sheet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlocksetLayout {
    /// 16 blocks per row, as in the original image export.
    #[default]
    Wide,
    /// Four blocks per row, in the same order as the sidebar.
    Sidebar,
    /// Start each new group of 64 blocks to the right of the previous group.
    Wrapped,
}

impl BlocksetLayout {
    fn dimensions(self, count: usize) -> [usize; 2] {
        match self {
            Self::Wide => [16, count.div_ceil(16)],
            Self::Sidebar => [4, count.div_ceil(4)],
            Self::Wrapped => [4 * count.div_ceil(64), count.div_ceil(4).min(16)],
        }
    }

    fn cell(self, index: usize) -> [usize; 2] {
        match self {
            Self::Wide => [index % 16, index / 16],
            Self::Sidebar => [index % 4, index / 4],
            Self::Wrapped => [index / 64 * 4 + index % 4, index % 64 / 4],
        }
    }
}

enum Page<'a> {
    Map(&'a Map),
    Blockset(BlocksetLayout, usize),
}

pub(crate) fn render_print<F>(
    source: &impl crate::raster::BlockRaster,
    map: &Map,
    events: Option<&Events>,
    options: PrintOptions,
    style: PrintStyle,
    rasterize: F,
) -> Result<RgbImage, PrintError>
where
    F: FnMut(PrintFont, &str) -> Result<PrintTextMask, PrintError>,
{
    render_page(source, Page::Map(map), events, options, style, rasterize)
}

fn render_page<F>(
    source: &impl crate::raster::BlockRaster,
    page: Page<'_>,
    events: Option<&Events>,
    options: PrintOptions,
    style: PrintStyle,
    mut rasterize: F,
) -> Result<RgbImage, PrintError>
where
    F: FnMut(PrintFont, &str) -> Result<PrintTextMask, PrintError>,
{
    let ([columns, rows], count) = match page {
        Page::Map(map) => (
            [usize::from(map.width()), usize::from(map.height())],
            map.blocks().len(),
        ),
        Page::Blockset(layout, count) => {
            if !(1..=256).contains(&count) {
                return Err(RasterError::MetatileCount.into());
            }
            (layout.dimensions(count), count)
        }
    };
    let width = columns * 32;
    let height = rows * 32;
    let mut image = RgbImage {
        width: width as u32,
        height: height as u32,
        pixels: vec![0; width * height * 3],
    };
    let mut blocks = crate::raster::BlockCache::default();
    let mut masks = BTreeMap::new();
    let priority = options.priority.then(|| PriorityPattern::Small.rgba());
    for index in 0..count {
        let (id, [column, row]) = match page {
            Page::Map(map) => (map.blocks()[index], [index % columns, index / columns]),
            Page::Blockset(layout, _) => (index as u8, layout.cell(index)),
        };
        let x = (column * 32) as i32;
        let y = (row * 32) as i32;
        let block = if matches!(page, Page::Map(_)) {
            blocks.get(source, id, column, row)?
        } else {
            &source.render_block(id)?
        };
        // A glyph can extend into the adjacent block. Finish one block at a time to keep the
        // order of `Block::print`.
        for row in 0..32 {
            let target = ((y as usize + row) * width + x as usize) * 3;
            image.pixels[target..target + 96]
                .copy_from_slice(&block.pixels[row * 96..row * 96 + 96]);
        }
        if let Some(pattern) = &priority
            && let Some(flags) = source.block_priorities(id)
        {
            for (slot, enabled) in flags.into_iter().enumerate() {
                if enabled {
                    let ox = x + (slot % 4 * 8) as i32;
                    let oy = y + (slot / 4 * 8) as i32;
                    for (i, rgba) in pattern.as_chunks::<4>().0.iter().enumerate() {
                        pixel(
                            &mut image,
                            ox + (i % 8) as i32,
                            oy + (i / 8) as i32,
                            [rgba[0], rgba[1], rgba[2]],
                            rgba[3],
                        );
                    }
                }
            }
        }
        if options.grid {
            for offset in 0..32 {
                pixel(&mut image, x + offset, y + 31, style.grid_rgb, 255);
                pixel(&mut image, x + 31, y + offset, style.grid_rgb, 255);
            }
        }
        if options.ids {
            let text = if style.hexadecimal_ids {
                format!("{id:02X}")
            } else {
                id.to_string()
            };
            let key = (PrintFont::CourierBold14, text);
            if let std::collections::btree_map::Entry::Vacant(entry) = masks.entry(key.clone()) {
                entry.insert(rasterize(key.0, &key.1)?);
            }
            let mask = &masks[&key];
            for (dx, dy) in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
                text_mask(&mut image, mask, x + 3 + dx, y + 1 + dy, [0; 3]);
            }
            text_mask(&mut image, mask, x + 3, y + 1, [255; 3]);
        }
    }
    if options.events
        && let Some(events) = events
    {
        for event in events.entries() {
            let definition = event.definition();
            if !definition.has_editable_position() {
                continue;
            }
            let x = i32::from(definition.x) * 16;
            let y = i32::from(definition.y) * 16;
            // A glyph for an event outside the map can extend into it. Clip the pixels at the
            // map edge.
            let (inside, border) = definition.kind.marker_rgb();
            for dy in 0..16 {
                for dx in 0..16 {
                    let color = if dx == 0 || dy == 0 || dx == 15 || dy == 15 {
                        border
                    } else {
                        inside
                    };
                    pixel(&mut image, x + dx, y + dy, color, 128);
                }
            }
            let key = (
                PrintFont::HelveticaBold14,
                definition.kind.symbol().to_string(),
            );
            if let std::collections::btree_map::Entry::Vacant(entry) = masks.entry(key.clone()) {
                entry.insert(rasterize(key.0, &key.1)?);
            }
            let mask = &masks[&key];
            text_mask(
                &mut image,
                mask,
                x + (16 - i32::from(mask.layout[0])) / 2,
                y + (16 - i32::from(mask.layout[1])) / 2,
                [255; 3],
            );
            if options.warp_ids
                && let Some(label) = event
                    .warp_id()
                    .and_then(|id| WarpIdLabel::new(id, definition.hex_coordinates))
            {
                for digit in label.digits() {
                    for (dy, row) in digit.rows().iter().enumerate() {
                        for dx in 0..5 {
                            let color = if row & (1 << (4 - dx)) != 0 {
                                [0; 3]
                            } else {
                                [255; 3]
                            };
                            pixel(
                                &mut image,
                                x + i32::from(digit.x()) + dx,
                                y + i32::from(digit.y()) + dy as i32,
                                color,
                                255,
                            );
                        }
                    }
                }
            }
        }
    }
    Ok(image)
}

fn text_mask(image: &mut RgbImage, mask: &PrintTextMask, x: i32, y: i32, rgb: [u8; 3]) {
    for (index, &alpha) in mask.coverage.iter().enumerate() {
        pixel(
            image,
            x + i32::from(mask.offset[0]) + (index % usize::from(mask.width)) as i32,
            y + i32::from(mask.offset[1]) + (index / usize::from(mask.width)) as i32,
            rgb,
            alpha,
        );
    }
}

fn pixel(image: &mut RgbImage, x: i32, y: i32, rgb: [u8; 3], alpha: u8) {
    if x < 0 || y < 0 || x >= image.width as i32 || y >= image.height as i32 {
        return;
    }
    let offset = (y as usize * image.width as usize + x as usize) * 3;
    // The RGBA calculation in FLTK 1.4.5 `Fl_Xlib_Graphics_Driver_image.cxx` maps alpha to 0
    // through 256. At 255, it copies the source exactly. At zero, it keeps the destination.
    let a = u32::from(alpha) + (u32::from(alpha) >> 7);
    for (dst, src) in image.pixels[offset..offset + 3].iter_mut().zip(rgb) {
        *dst = ((u32::from(src) * a + u32::from(*dst) * (256 - a)) >> 8) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EventDefinition, EventKind, Tile};

    #[test]
    fn blockset_layouts_preserve_id_order_grid_and_unoccupied_cells() {
        for count in [1, 4, 15, 64, 65, 133, 256] {
            let graphics = Graphics::new(
                vec![Tile::new([0; 64]).unwrap()],
                vec![[[20, 40, 60]; 4]],
                vec![[0; 16]; count],
            )
            .unwrap();
            for layout in [
                BlocksetLayout::Wide,
                BlocksetLayout::Sidebar,
                BlocksetLayout::Wrapped,
            ] {
                let mut labels = Vec::new();
                let image = graphics
                    .print_blockset(
                        layout,
                        PrintOptions {
                            grid: true,
                            ids: true,
                            ..Default::default()
                        },
                        PrintStyle {
                            grid_rgb: [9; 3],
                            hexadecimal_ids: true,
                        },
                        |_, id| {
                            labels.push(id.to_owned());
                            PrintTextMask::new(1, 1, vec![255])
                        },
                    )
                    .unwrap();
                let cols = match layout {
                    BlocksetLayout::Wide => 16,
                    BlocksetLayout::Sidebar => 4,
                    BlocksetLayout::Wrapped => count.div_ceil(64) * 4,
                };
                let rows = if layout == BlocksetLayout::Wrapped {
                    count.div_ceil(4).min(16)
                } else {
                    count.div_ceil(cols)
                };
                assert_eq!(
                    (image.width, image.height),
                    ((cols * 32) as u32, (rows * 32) as u32)
                );
                assert_eq!(
                    labels,
                    (0..count).map(|n| format!("{n:02X}")).collect::<Vec<_>>()
                );
                for row in 0..rows {
                    for col in 0..cols {
                        let id = if layout == BlocksetLayout::Wrapped {
                            col / 4 * 64 + row * 4 + col % 4
                        } else {
                            row * cols + col
                        };
                        let pixel = |x: usize, y: usize| {
                            let i = ((row * 32 + y) * cols * 32 + col * 32 + x) * 3;
                            &image.pixels[i..i + 3]
                        };
                        assert_eq!(pixel(31, 16), if id < count { [9; 3] } else { [0; 3] });
                        assert_eq!(pixel(3, 1), if id < count { [255; 3] } else { [0; 3] });
                    }
                }
            }
        }
    }

    fn graphics() -> Graphics {
        Graphics::new(
            vec![Tile::new([0; 64]).unwrap()],
            vec![[[20, 40, 60]; 4]],
            vec![[0; 16]],
        )
        .unwrap()
        .with_tile_priorities(vec![true])
        .unwrap()
    }

    #[test]
    fn default_print_and_warp_ids_alone_equal_plain_export_without_fonts() {
        let graphics = graphics();
        let map = Map::from_bytes(2, 2, vec![0, 255, 255, 0]).unwrap();
        for warp_ids in [false, true] {
            let print = graphics
                .render_print(
                    &map,
                    None,
                    PrintOptions {
                        warp_ids,
                        ..Default::default()
                    },
                    PrintStyle::default(),
                    |_, _| panic!("plain export must not initialize fonts"),
                )
                .unwrap();
            assert_eq!(print, graphics.render_map(&map).unwrap());
        }
    }

    #[test]
    fn font_masks_are_bounded_and_preserve_straight_coverage() {
        for (w, h, length) in [
            (0, 1, 0),
            (1, 0, 0),
            (129, 1, 129),
            (1, 65, 65),
            (2, 2, 3),
            (2, 2, 5),
        ] {
            assert_eq!(
                PrintTextMask::new(w, h, vec![255; length]),
                Err(PrintError::TextMask)
            );
        }
        let mask = PrintTextMask::new(128, 64, vec![128; 8192]).unwrap();
        assert_eq!(
            (mask.width(), mask.height(), mask.coverage().len()),
            (128, 64, 8192)
        );
        let mask = PrintTextMask::new(2, 2, vec![0, 64, 128, 255]).unwrap();
        let mut image = RgbImage {
            width: 2,
            height: 2,
            pixels: vec![100; 12],
        };
        text_mask(&mut image, &mask, 0, 0, [200; 3]);
        assert_eq!(
            image.pixels,
            [100, 100, 100, 125, 125, 125, 150, 150, 150, 200, 200, 200]
        );
        // Use signed coordinates to keep a pixel at the edge in the correct row.
        let mut clipped = RgbImage {
            width: 1,
            height: 1,
            pixels: vec![100; 3],
        };
        text_mask(&mut clipped, &mask, -1, -1, [200; 3]);
        assert_eq!(clipped.pixels, [200; 3]);
    }

    #[test]
    fn text_cache_distinguishes_fonts_and_bases_and_propagates_errors() {
        let graphics = graphics();
        let map = Map::from_bytes(3, 1, vec![255, 0, 255]).unwrap();
        let events = Events::new(
            (0..3)
                .map(|x| EventDefinition {
                    kind: EventKind::WarpEvent,
                    x,
                    y: 0,
                    hex_coordinates: false,
                    prefix: None,
                    suffix: None,
                    line: 1,
                })
                .collect(),
        )
        .unwrap();
        let before = (
            map.blocks().to_vec(),
            events.clone(),
            graphics.render_map(&map).unwrap(),
        );
        let options = PrintOptions {
            ids: true,
            events: true,
            ..Default::default()
        };
        for hexadecimal_ids in [false, true] {
            let mut calls = Vec::new();
            graphics
                .render_print(
                    &map,
                    Some(&events),
                    options,
                    PrintStyle {
                        hexadecimal_ids,
                        ..Default::default()
                    },
                    |font, text| {
                        calls.push((font, text.to_owned()));
                        PrintTextMask::new(1, 1, vec![255])
                    },
                )
                .unwrap();
            assert_eq!(
                calls,
                vec![
                    (
                        PrintFont::CourierBold14,
                        if hexadecimal_ids { "FF" } else { "255" }.into()
                    ),
                    (
                        PrintFont::CourierBold14,
                        if hexadecimal_ids { "00" } else { "0" }.into()
                    ),
                    (PrintFont::HelveticaBold14, "W".into()),
                ]
            );
        }
        let result = graphics.render_print(
            &map,
            Some(&events),
            options,
            PrintStyle::default(),
            |_, _| Err(PrintError::Text("font unavailable".into())),
        );
        assert_eq!(result, Err(PrintError::Text("font unavailable".into())));
        assert_eq!(
            before,
            (
                map.blocks().to_vec(),
                events,
                graphics.render_map(&map).unwrap()
            )
        );
    }

    #[test]
    fn grid_replaces_bottom_and_right_edges_after_priority() {
        let graphics = graphics();
        let map = Map::from_bytes(2, 1, vec![0, 255]).unwrap();
        let image = graphics
            .render_print(
                &map,
                None,
                PrintOptions {
                    grid: true,
                    priority: true,
                    ..Default::default()
                },
                PrintStyle {
                    grid_rgb: [38; 3],
                    ..Default::default()
                },
                |_, _| unreachable!(),
            )
            .unwrap();
        let rgb = |x: usize, y: usize| &image.pixels[(y * 64 + x) * 3..(y * 64 + x) * 3 + 3];
        for x in 0..64 {
            assert_eq!(rgb(x, 31), [38; 3]);
        }
        for y in 0..32 {
            for x in [31, 63] {
                assert_eq!(rgb(x, y), [38; 3]);
            }
        }
        // The first pixel in the small priority PNG has RGBA values (104, 216, 216, 96).
        assert_eq!(rgb(0, 0), [51, 106, 118]);
        assert_eq!(rgb(32, 0), [171, 205, 239]);
    }

    #[test]
    fn glyph_bearing_does_not_change_center_alignment() {
        let events = Events::new(vec![EventDefinition {
            kind: EventKind::WarpEvent,
            x: 0,
            y: 0,
            hex_coordinates: false,
            prefix: None,
            suffix: None,
            line: 1,
        }])
        .unwrap();
        let image = graphics()
            .render_print(
                &Map::blank(1, 1).unwrap(),
                Some(&events),
                PrintOptions {
                    events: true,
                    ..Default::default()
                },
                PrintStyle::default(),
                |_, _| PrintTextMask::with_layout(1, 1, vec![255], [8, 10], [-2, 3]),
            )
            .unwrap();
        // Center the 8 × 10 line at (4, 3). Apply the offset (−2, +3) to the glyph.
        let white: Vec<_> = image
            .pixels
            .as_chunks::<3>()
            .0
            .iter()
            .enumerate()
            .filter(|(_, rgb)| **rgb == [255; 3])
            .map(|(i, _)| (i % 32, i / 32))
            .collect();
        assert_eq!(white, [(2, 6)]);
        for (layout, offset) in [
            ([0, 1], [0, 0]),
            ([1, 65], [0, 0]),
            ([1, 1], [129, 0]),
            ([1, 1], [0, -65]),
        ] {
            assert_eq!(
                PrintTextMask::with_layout(1, 1, vec![255], layout, offset),
                Err(PrintError::TextMask)
            );
        }
    }
}
