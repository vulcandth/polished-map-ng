//! Map edits and history from `map.cpp` in Polished Map. LGPL-3.0-only.
use std::collections::VecDeque;

use serde::{Deserialize, Serialize};
use thiserror::Error;

const HISTORY_LIMIT: usize = 100;

/// Integer coordinates. Map commands use blocks. Block commands use tile cells. Pixel commands
/// use pixels in an 8 × 8 tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Point {
    /// Horizontal coordinate. Values increase to the right.
    pub x: u16,
    /// Vertical coordinate. Values increase downwards.
    pub y: u16,
}

/// Position of the original map after a resize, as in `Resize_Dialog`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResizeAnchor {
    /// Keep the old top-left corner fixed.
    TopLeft,
    /// Keep the top edge fixed and center horizontally.
    TopCenter,
    /// Keep the old top-right corner fixed.
    TopRight,
    /// Keep the left edge fixed and center vertically.
    MiddleLeft,
    #[default]
    /// Center the initial contents on the two axes. Odd differences round toward zero.
    Center,
    /// Keep the right edge fixed and center vertically.
    MiddleRight,
    /// Keep the old bottom-left corner fixed.
    BottomLeft,
    /// Keep the bottom edge fixed and center horizontally.
    BottomCenter,
    /// Keep the old bottom-right corner fixed.
    BottomRight,
}

impl ResizeAnchor {
    /// Anchors in top-to-bottom, left-to-right UI order.
    pub const ALL: [Self; 9] = [
        Self::TopLeft,
        Self::TopCenter,
        Self::TopRight,
        Self::MiddleLeft,
        Self::Center,
        Self::MiddleRight,
        Self::BottomLeft,
        Self::BottomCenter,
        Self::BottomRight,
    ];

    /// Displacement in blocks. Event coordinates change by twice this amount.
    pub fn offset(self, old: (u8, u8), new: (u8, u8)) -> (i16, i16) {
        use ResizeAnchor::*;
        let dx = i16::from(new.0) - i16::from(old.0);
        let dy = i16::from(new.1) - i16::from(old.1);
        let x = match self {
            TopLeft | MiddleLeft | BottomLeft => 0,
            TopRight | MiddleRight | BottomRight => dx,
            _ => dx / 2,
        };
        let y = match self {
            TopLeft | TopCenter | TopRight => 0,
            BottomLeft | BottomCenter | BottomRight => dy,
            _ => dy / 2,
        };
        (x, y)
    }
}

/// A change to the map. The core model records a stroke as one step and clears its history on
/// resize. The editor keeps its own resize history.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    /// Paint a complete stroke as one step, even if the block IDs stay the same.
    Paint {
        /// Block coordinates to paint. The operation checks all coordinates before it changes
        /// a cell.
        points: Vec<Point>,
        /// Replacement block ID. The renderer checks the available graphics.
        block: u8,
    },
    /// Fill connected cells that have the same block ID as the first cell.
    Fill {
        /// Flood-fill seed in map-block coordinates.
        at: Point,
        /// Replacement block ID. The renderer checks the available graphics.
        block: u8,
    },
    /// Replace one block ID everywhere in the map.
    Replace {
        /// Block ID to replace.
        from: u8,
        /// Replacement block ID.
        to: u8,
    },
    /// Exchange two block IDs everywhere in the map.
    Swap {
        /// First block ID.
        a: u8,
        /// Second block ID.
        b: u8,
    },
    /// Resize the map. A size change clears the two core history stacks, as in
    /// `Main_Window::resize_map`.
    Resize {
        /// New width in 1–255 map blocks.
        width: u16,
        /// New height in 1–255 map blocks.
        height: u16,
        #[serde(default)]
        /// Placement of old contents within the resized map.
        anchor: ResizeAnchor,
    },
}

#[derive(Debug, Error, PartialEq, Eq)]
/// Invalid map size, byte count or block coordinates. Checks occur before a change.
pub enum MapError {
    #[error("map dimensions must be between 1 and 255; got {width}×{height}")]
    /// At least one axis is outside the supported 1–255 block range.
    Dimensions {
        /// Requested width in blocks.
        width: u16,
        /// Requested height in blocks.
        height: u16,
    },
    #[error("expected {expected} map bytes, found {actual}")]
    /// The supplied byte count does not equal width × height.
    Length {
        /// Width × height bytes required by the dimensions.
        expected: usize,
        /// Supplied block-byte count.
        actual: usize,
    },
    #[error("block coordinate ({0}, {1}) is outside the map")]
    /// The requested (column, row) lies outside the map.
    Coordinate(u16, u16),
}

/// A map with one byte per block ID and a limit on undo and redo.
#[derive(Clone, Debug)]
pub struct Map {
    width: u8,
    height: u8,
    blocks: Vec<u8>,
    saved: Vec<u8>,
    saved_size: Option<(u8, u8)>,
    modified: bool,
    past: VecDeque<Vec<u8>>,
    future: VecDeque<Vec<u8>>,
}

impl Map {
    /// Create an unsaved map of block zero with empty history.
    ///
    /// # Errors
    /// Returns [`MapError::Dimensions`] unless the width and height are from 1 to 255 blocks.
    pub fn blank(width: u16, height: u16) -> Result<Self, MapError> {
        if !(1..=255).contains(&width) || !(1..=255).contains(&height) {
            return Err(MapError::Dimensions { width, height });
        }
        let mut map = Self::from_bytes(
            width,
            height,
            vec![0; usize::from(width) * usize::from(height)],
        )?;
        map.modified = true;
        map.saved_size = None;
        Ok(map)
    }

    /// Load block IDs in row order with empty history and no unsaved changes.
    ///
    /// # Errors
    /// Rejects dimensions outside 1 to 255 or a byte count that differs from width × height.
    pub fn from_bytes(width: u16, height: u16, blocks: Vec<u8>) -> Result<Self, MapError> {
        if !(1..=255).contains(&width) || !(1..=255).contains(&height) {
            return Err(MapError::Dimensions { width, height });
        }
        let expected = usize::from(width) * usize::from(height);
        if blocks.len() != expected {
            return Err(MapError::Length {
                expected,
                actual: blocks.len(),
            });
        }
        Ok(Self {
            width: width as u8,
            height: height as u8,
            saved: blocks.clone(),
            saved_size: Some((width as u8, height as u8)),
            modified: false,
            blocks,
            past: VecDeque::new(),
            future: VecDeque::new(),
        })
    }

    /// Width in map blocks.
    pub fn width(&self) -> u8 {
        self.width
    }
    /// Height in map blocks.
    pub fn height(&self) -> u8 {
        self.height
    }
    /// WRAM size in bytes with the three-block border on each side from
    /// `Main_Window::save_map`. The largest valid map uses 68,121 bytes.
    pub fn overworld_buffer_bytes(&self) -> u32 {
        (u32::from(self.width) + 6) * (u32::from(self.height) + 6)
    }
    /// Block IDs in row order. Read-only access protects history and the change indicator.
    pub fn blocks(&self) -> &[u8] {
        &self.blocks
    }
    /// True if the change indicator is set. A command that keeps all block IDs can also set
    /// it. Use [`Self::differs_from_saved`] to compare the contents.
    pub fn is_modified(&self) -> bool {
        self.modified
    }
    /// True if the dimensions or block IDs differ from the last successful save or open. A new
    /// map has no saved state, even if all IDs are zero.
    pub fn differs_from_saved(&self) -> bool {
        self.modified
            && (self.saved_size != Some((self.width, self.height)) || self.blocks != self.saved)
    }

    /// Record the current dimensions and block IDs after a successful save.
    pub fn mark_saved(&mut self) {
        self.saved.clone_from(&self.blocks);
        self.saved_size = Some((self.width, self.height));
        self.modified = false;
    }
    /// Exchange edits and history with a resize checkpoint. Each map keeps its own saved
    /// dimensions and block IDs.
    pub fn swap_edits(&mut self, checkpoint: &mut Self) {
        use std::mem::swap;
        swap(&mut self.width, &mut checkpoint.width);
        swap(&mut self.height, &mut checkpoint.height);
        swap(&mut self.blocks, &mut checkpoint.blocks);
        swap(&mut self.past, &mut checkpoint.past);
        swap(&mut self.future, &mut checkpoint.future);
        for map in [self, checkpoint] {
            map.modified =
                map.saved_size != Some((map.width, map.height)) || map.saved != map.blocks;
        }
    }

    /// True if the map has an earlier set of block IDs to restore.
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }
    /// True if the map has an edit to redo.
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    fn index(&self, point: Point) -> Result<usize, MapError> {
        if point.x >= u16::from(self.width) || point.y >= u16::from(self.height) {
            return Err(MapError::Coordinate(point.x, point.y));
        }
        Ok(usize::from(point.y) * usize::from(self.width) + usize::from(point.x))
    }

    /// Read a block ID at a map-block coordinate.
    ///
    /// # Errors
    /// Returns [`MapError::Coordinate`] if either coordinate is outside the map.
    pub fn block(&self, point: Point) -> Result<u8, MapError> {
        Ok(self.blocks[self.index(point)?])
    }

    /// Apply a complete command. Returns `true` if the dimensions or block IDs change.
    ///
    /// History holds up to 100 steps. See [`Self::resize`] for the effect of a size change.
    ///
    /// # Errors
    /// An invalid coordinate or size leaves the map and its history unchanged.
    pub fn apply(&mut self, command: &Command) -> Result<bool, MapError> {
        if let Command::Resize {
            width,
            height,
            anchor,
        } = *command
        {
            return self.resize(width, height, anchor);
        }
        let mut next = self.blocks.clone();
        match command {
            Command::Paint { points, block } => {
                for &point in points {
                    next[self.index(point)?] = *block;
                }
            }
            Command::Fill { at, block } => {
                let start = self.index(*at)?;
                let source = next[start];
                if source == *block {
                    return Ok(self.record(next));
                }
                let mut pending = vec![start];
                next[start] = *block;
                let width = usize::from(self.width);
                while let Some(i) = pending.pop() {
                    let mut visit = |j: usize| {
                        if next[j] == source {
                            next[j] = *block;
                            pending.push(j);
                        }
                    };
                    if i % width > 0 {
                        visit(i - 1);
                    }
                    if i % width + 1 < width {
                        visit(i + 1);
                    }
                    if i >= width {
                        visit(i - width);
                    }
                    if i + width < self.blocks.len() {
                        visit(i + width);
                    }
                }
            }
            Command::Replace { from, to } => {
                for id in &mut next {
                    if id == from {
                        *id = *to;
                    }
                }
            }
            Command::Swap { a, b } => {
                for id in &mut next {
                    if id == a {
                        *id = *b;
                    } else if id == b {
                        *id = *a;
                    }
                }
            }
            Command::Resize { .. } => unreachable!("handled before allocating edit snapshot"),
        }
        Ok(self.record(next))
    }

    /// Resize the map. New cells get block zero. A size change clears the history.
    ///
    /// # Errors
    /// Returns [`MapError::Dimensions`] without a change for dimensions outside 1 to 255.
    pub fn resize(
        &mut self,
        width: u16,
        height: u16,
        anchor: ResizeAnchor,
    ) -> Result<bool, MapError> {
        if !(1..=255).contains(&width) || !(1..=255).contains(&height) {
            return Err(MapError::Dimensions { width, height });
        }
        let (width, height) = (width as u8, height as u8);
        if (width, height) == (self.width, self.height) {
            return Ok(false);
        }
        let (dx, dy) = anchor.offset((self.width, self.height), (width, height));
        let mut blocks = vec![0; usize::from(width) * usize::from(height)];
        for y in 0..height {
            for x in 0..width {
                let (ox, oy) = (i16::from(x) - dx, i16::from(y) - dy);
                if ox >= 0 && oy >= 0 && ox < i16::from(self.width) && oy < i16::from(self.height) {
                    blocks[usize::from(y) * usize::from(width) + usize::from(x)] =
                        self.blocks[oy as usize * usize::from(self.width) + ox as usize];
                }
            }
        }
        self.blocks = blocks;
        self.width = width;
        self.height = height;
        self.modified = true;
        self.past.clear();
        self.future.clear();
        Ok(true)
    }

    // The original editor records a click even if it does not change a block ID.
    fn record(&mut self, next: Vec<u8>) -> bool {
        let changed = next != self.blocks;
        self.future.clear();
        push_history(&mut self.past, std::mem::replace(&mut self.blocks, next));
        self.modified = true;
        changed
    }

    /// Restore the previous block IDs. Returns `false` for an empty undo stack. Undo can set
    /// the change indicator but cannot clear it.
    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.past.pop_back() else {
            return false;
        };
        push_history(
            &mut self.future,
            std::mem::replace(&mut self.blocks, previous),
        );
        self.modified |= self.blocks != self.saved;
        true
    }

    /// Apply the next edit again. Returns `false` for an empty redo stack. Redo can set the
    /// change indicator but cannot clear it.
    pub fn redo(&mut self) -> bool {
        let Some(next) = self.future.pop_back() else {
            return false;
        };
        push_history(&mut self.past, std::mem::replace(&mut self.blocks, next));
        self.modified |= self.blocks != self.saved;
        true
    }
}

fn push_history(history: &mut VecDeque<Vec<u8>>, state: Vec<u8>) {
    if history.len() == HISTORY_LIMIT {
        history.pop_front();
    }
    history.push_back(state);
}
