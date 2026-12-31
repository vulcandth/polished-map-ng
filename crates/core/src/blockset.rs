//! Block edits from `metatileset.cpp` and `block-window.cpp` in Polished Map. LGPL-3.0-only.
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::Point;

#[derive(Debug, Error, PartialEq, Eq)]
/// Invalid block geometry, IDs or collision rows.
pub enum BlocksetError {
    #[error("expected 1..=256 complete 16-byte blocks")]
    /// Offsets must contain 1–256 complete 16-byte blocks.
    Length,
    #[error("block {0} is outside the blockset")]
    /// The requested block ID is not loaded.
    Block(u8),
    #[error("tile coordinate ({0}, {1}) is outside the 4×4 block")]
    /// The cell is outside the 4 × 4 block.
    Coordinate(u16, u16),
    #[error("collision rows must match the block count and use one format")]
    /// The collision rows must use one format. Each block must have one row.
    CollisionLayout,
    #[error("collision field contains a delimiter, NUL or line break")]
    /// An assembly field contains a delimiter, line break or NUL.
    CollisionText,
    #[error("collision fields are limited to 4096 bytes each")]
    /// An assembly collision field exceeds 4096 UTF-8 bytes.
    CollisionTextLength,
}

/// The quadrants start at the top left and continue in row order.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(
    tag = "format",
    content = "values",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum CollisionRow {
    /// Assembly collision expressions. The code checks delimiters when you attach or edit a
    /// row.
    Asm([String; 4]),
    /// Four binary collision codes in quadrant order.
    Binary([u8; 4]),
}

impl CollisionRow {
    /// True if the row uses binary collision codes.
    pub fn is_binary(&self) -> bool {
        matches!(self, Self::Binary(_))
    }
    fn empty(&self) -> Self {
        if self.is_binary() {
            Self::Binary([0; 4])
        } else {
            Self::Asm(std::array::from_fn(|_| String::new()))
        }
    }
    fn validate(&self) -> Result<(), BlocksetError> {
        if let Self::Asm(values) = self
            && values.iter().any(|v| v.len() > 4096)
        {
            return Err(BlocksetError::CollisionTextLength);
        }
        if let Self::Asm(values) = self
            && values
                .iter()
                .any(|v| v.contains([',', ';', '\r', '\n', '\0']))
        {
            return Err(BlocksetError::CollisionText);
        }
        Ok(())
    }
}

/// A blockset with its own change indicator. The editor manages undo independently.
#[derive(Clone, Debug)]
pub struct Blockset {
    blocks: Vec<[u8; 16]>,
    modified: bool,
    collisions: Option<Vec<CollisionRow>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
/// Block commands. Use [`Blockset::apply_batch`] to apply a group as one operation.
pub enum BlockCommand {
    /// Replace one existing collision row.
    SetCollisions {
        /// Destination block ID.
        block: u8,
        /// Replacement row in the current collision format.
        collision: CollisionRow,
    },
    /// Paint the selected brush into one block.
    Paint {
        /// Destination block ID.
        block: u8,
        /// Initial tile position in the 4 × 4 block.
        at: Point,
        /// Selected raw tile ID.
        tile: u8,
        #[serde(default)]
        /// Modifier-controlled footprint and source stride.
        brush: BlockBrush,
        #[serde(default)]
        /// Permit all tile slots without the skips for classic 192-tile graphics.
        allow_256: bool,
    },
    /// Replace all 16 raw tile IDs in one block.
    Set {
        /// Destination block ID.
        block: u8,
        /// Replacement row-major 4×4 tile IDs.
        tiles: [u8; 16],
    },
    /// Copy a complete block and its optional collision row.
    Copy {
        /// Source block ID.
        from: u8,
        /// Destination block ID.
        to: u8,
    },
    /// Exchange two blocks and their optional collision rows.
    Swap {
        /// First block ID.
        a: u8,
        /// Second block ID.
        b: u8,
    },
    /// Add empty block and collision rows or remove rows from the end.
    Resize {
        /// New block count in 1–256.
        count: u16,
    },
}

impl Blockset {
    /// Load 4 × 4 blocks in row order with no unsaved changes.
    ///
    /// # Errors
    /// Rejects empty input, incomplete rows of 16 bytes or more than 256 blocks.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, BlocksetError> {
        if bytes.is_empty() || bytes.len() > 4096 || !bytes.len().is_multiple_of(16) {
            return Err(BlocksetError::Length);
        }
        Ok(Self {
            blocks: bytes.as_chunks::<16>().0.to_vec(),
            modified: false,
            collisions: None,
        })
    }
    /// All 16-byte block definitions in block-ID order.
    pub fn blocks(&self) -> &[[u8; 16]] {
        &self.blocks
    }
    /// Attach collision rows to the block definitions.
    ///
    /// # Errors
    /// Returns an error for a row count mismatch, mixed formats or invalid assembly fields.
    pub fn with_collisions(mut self, rows: Vec<CollisionRow>) -> Result<Self, BlocksetError> {
        if rows.len() != self.blocks.len()
            || rows.iter().any(|r| r.is_binary() != rows[0].is_binary())
        {
            return Err(BlocksetError::CollisionLayout);
        }
        for row in &rows {
            row.validate()?;
        }
        self.collisions = Some(rows);
        Ok(self)
    }
    /// Collision rows, or `None` if the blockset has no collision source.
    pub fn collisions(&self) -> Option<&[CollisionRow]> {
        self.collisions.as_deref()
    }
    /// Validate a full draft before a change to the active blockset.
    ///
    /// # Errors
    /// An invalid command leaves the blocks, collisions and change indicator unchanged.
    pub fn apply_batch(&mut self, commands: &[BlockCommand]) -> Result<(), BlocksetError> {
        let mut draft = self.clone();
        for command in commands {
            draft.apply(command)?;
        }
        *self = draft;
        Ok(())
    }
    /// Write block offsets in row order. Collision bytes have their own file.
    pub fn bytes(&self) -> Vec<u8> {
        self.blocks.iter().flatten().copied().collect()
    }
    /// True if a successful command set the change indicator.
    pub fn is_modified(&self) -> bool {
        self.modified
    }
    /// Clear the change indicator only after a successful save of the offsets and any
    /// collision data.
    pub fn mark_saved(&mut self) {
        self.modified = false;
    }
    /// Get the 16 tile IDs of one block.
    ///
    /// # Errors
    /// Returns [`BlocksetError::Block`] for an ID outside the blockset.
    pub fn block(&self, id: u8) -> Result<&[u8; 16], BlocksetError> {
        self.blocks
            .get(usize::from(id))
            .ok_or(BlocksetError::Block(id))
    }
    /// Validate and apply one command. Success sets the change indicator even if the data
    /// stays the same.
    ///
    /// # Errors
    /// Invalid block or cell indices, resize counts or collision fields leave the blockset
    /// unchanged.
    pub fn apply(&mut self, command: &BlockCommand) -> Result<(), BlocksetError> {
        match command {
            BlockCommand::SetCollisions { block, collision } => {
                self.block(*block)?;
                collision.validate()?;
                let rows = self
                    .collisions
                    .as_mut()
                    .ok_or(BlocksetError::CollisionLayout)?;
                if rows[0].is_binary() != collision.is_binary() {
                    return Err(BlocksetError::CollisionLayout);
                }
                rows[usize::from(*block)] = collision.clone();
            }
            BlockCommand::Paint {
                block,
                at,
                tile,
                brush,
                allow_256,
            } => {
                let mut draft = *self.block(*block)?;
                brush.paint(&mut draft, *at, *tile, *allow_256)?;
                self.blocks[usize::from(*block)] = draft;
            }
            BlockCommand::Set { block, tiles } => {
                self.block(*block)?;
                self.blocks[usize::from(*block)] = *tiles;
            }
            BlockCommand::Copy { from, to } => {
                let source = *self.block(*from)?;
                self.block(*to)?;
                self.blocks[usize::from(*to)] = source;
                if let Some(rows) = &mut self.collisions {
                    rows[usize::from(*to)] = rows[usize::from(*from)].clone();
                }
            }
            BlockCommand::Swap { a, b } => {
                self.block(*a)?;
                self.block(*b)?;
                self.blocks.swap(usize::from(*a), usize::from(*b));
                if let Some(rows) = &mut self.collisions {
                    rows.swap(usize::from(*a), usize::from(*b));
                }
            }
            BlockCommand::Resize { count } => {
                if !(1..=256).contains(count) {
                    return Err(BlocksetError::Length);
                }
                self.blocks.resize(usize::from(*count), [0; 16]);
                if let Some(rows) = &mut self.collisions {
                    let empty = rows[0].empty();
                    rows.resize(usize::from(*count), empty);
                }
            }
        }
        self.modified = true;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
/// The eight brush patterns for combinations of Shift, Ctrl and Alt. The default brush paints
/// one cell. Modifiers change the pattern size and the steps between source tiles.
pub struct BlockBrush {
    /// Double the pattern size. Shift alone gives the alternating 2 × 2 pattern.
    pub shift: bool,
    /// Use a step of 16 between rows. With Alt, move back by the pattern width.
    pub ctrl: bool,
    /// Use consecutive tiles. With Ctrl, reverse the order of the source rows.
    pub alt: bool,
}

impl BlockBrush {
    /// Help text for this key combination. The one-cell brush has an empty hint.
    pub fn label(self) -> &'static str {
        [
            "",
            "Place 2/2",
            "Place 2x2",
            "Place 4x4",
            "Place 2+2",
            "Place 4+4+4+4",
            "Place 2-2",
            "Place 4-4-4-4",
        ][usize::from(self.shift) | (usize::from(self.ctrl) << 1) | (usize::from(self.alt) << 2)]
    }
    pub(crate) fn side(self) -> u16 {
        (if self.ctrl || self.alt { 2 } else { 1 }) * if self.shift { 2 } else { 1 }
    }
    /// Common pattern size and steps. Each format converts the tile addresses independently.
    pub(crate) fn placements(self) -> impl Iterator<Item = (u16, u16, i16)> {
        let checkered = self.shift && !self.ctrl && !self.alt;
        let n = self.side() as i16;
        (0..n).flat_map(move |dy| {
            (0..n).map(move |dx| {
                let offset = if checkered {
                    dy ^ dx
                } else {
                    (if self.ctrl {
                        if self.alt { -n } else { 16 }
                    } else {
                        n
                    }) * dy
                        + dx
                };
                (dx as u16, dy as u16, offset)
            })
        })
    }
    /// Paint a draft with the original rules for byte wrap, block edges and the `0x60` tile
    /// gap. The `allow_256` option controls the reserved slots.
    ///
    /// # Errors
    /// Returns [`BlocksetError::Coordinate`] if the first cell is outside the 4 × 4 block.
    pub fn paint(
        self,
        draft: &mut [u8; 16],
        at: Point,
        tile: u8,
        allow_256: bool,
    ) -> Result<(), BlocksetError> {
        if at.x >= 4 || at.y >= 4 {
            return Err(BlocksetError::Coordinate(at.x, at.y));
        }
        for (dx, dy, offset) in self.placements() {
            let x = at.x + dx;
            let y = at.y + dy;
            let mut id = tile.wrapping_add(offset as u8);
            if !allow_256 && tile < 0x60 && id >= 0x60 {
                id = id.wrapping_add(0x20);
            }
            if x < 4 && y < 4 && (allow_256 || id < 0xe0) {
                draft[usize::from(y * 4 + x)] = id;
            }
        }
        Ok(())
    }
}
