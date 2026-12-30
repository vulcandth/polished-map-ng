//! Tile attributes and bank addresses for each position in a block.
//!
//! The code adapts `tile.cpp`, `block-window.cpp` and `metatileset.cpp` from the Polished
//! Map++ revision in `upstream.lock.toml`. Copyright Rangi42 and Polished Map NG contributors.
//! LGPL-3.0-only.
//!
//! [`AttributeBlockset`] pairs 16 offsets with 16 attribute bytes per block. [`TileReference`]
//! interprets those bytes. [`RawTileset`] edits pixels independently of the attributes.
//! [`Graphics`] combines the two for CPU rendering. Classic palettes belong to
//! [`crate::Tileset`].
//!
//! ```
//! use polished_map_core::attributed::{BankOrder, TileReference};
//! let tile = TileReference::from_index(0x100, BankOrder::Bank1First)?;
//! assert!(tile.bank1());
//! assert_eq!(tile.index(BankOrder::Bank1First), 0x100);
//! # Ok::<(), polished_map_core::attributed::Error>(())
//! ```

#![deny(missing_docs)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{BlockBrush, BlockCommand, Blockset, BlocksetError, CollisionRow, Point};

mod graphics;
// Keep the existing import path. Event syntax is independent of attribute storage.
#[doc(hidden)]
pub use crate::event_catalog::{EVENT_KINDS, event_kind_from_macro};
pub use graphics::{Graphics, RawTileCommand, RawTileSnapshot, RawTileset};

/// Sequence of four 128-tile groups in a graphics sheet.
/// A and B are the two halves of bank 0. C and D are the two halves of bank 1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BankOrder {
    #[default]
    /// The default order gives positions `0x100–0x17f` to bank 1.
    Bank1First,
    /// This order gives positions `0x100–0x17f` to bank 0.
    Bank0First,
    /// Store bank 0 first, then all of bank 1.
    Contiguous,
}

#[derive(Debug, Error, PartialEq, Eq)]
/// Validation failures for occurrence attributes and raw graphics.
pub enum Error {
    #[error(transparent)]
    /// Pixel dimensions, hue values or image payload are invalid.
    Pixels(#[from] crate::TilesetError),
    #[error("expected 1..=512 raw tiles and one defined flag per tile")]
    /// Tile count is outside 1–512 or the definition flags have a different length.
    GraphicsLength,
    #[error(transparent)]
    /// The block data and collisions do not meet the common requirements.
    Blockset(#[from] BlocksetError),
    #[error("attribute data must contain complete 16-byte rows, at most one per block")]
    /// Attribute bytes contain a partial row or more rows than the offsets.
    AttributeLength,
    #[error("tile {0} is outside the 512-entry graphics sheet")]
    /// The requested raw tile index is outside the supported or loaded sheet.
    TileIndex(u16),
    #[error("palette {0} is outside 0..=7")]
    /// An occurrence palette is outside 0–7.
    Palette(u8),
}

/// A tile reference at one position in a block. Custom bit 4 has no effect on graphics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TileReference {
    offset: u8,
    attribute: u8,
}

impl TileReference {
    /// Decode the offset and attribute bytes. The result has bit 4 clear.
    pub fn from_bytes(offset: u8, attribute: u8) -> Self {
        Self {
            offset,
            attribute: attribute & 0xef,
        }
    }
    /// Make a reference to a tile in the sheet with palette zero, no flips and no priority.
    ///
    /// # Errors
    /// Returns [`Error::TileIndex`] for an index of 512 or more.
    pub fn from_index(index: u16, order: BankOrder) -> Result<Self, Error> {
        if index >= 512 {
            return Err(Error::TileIndex(index));
        }
        Ok(Self::from_brush_index(i32::from(index), order))
    }
    // The original brush can step outside 0–511. Use the signed `Tile::bank_offset`
    // calculation. A remainder modulo 512 gives different results.
    fn from_brush_index(index: i32, order: BankOrder) -> Self {
        let upper = (index & 0x7f) as u8 | if index >= 0x100 { 0x80 } else { 0 };
        let (offset, bank1) = match order {
            BankOrder::Contiguous => (index as u8, index >= 256),
            BankOrder::Bank0First => (upper, index & 0xff >= 0x80),
            BankOrder::Bank1First => (upper, (0x80..0x180).contains(&index)),
        };
        Self::from_bytes(offset, if bank1 { 8 } else { 0 })
    }
    /// Stored byte offset within the selected VRAM bank.
    pub fn offset(self) -> u8 {
        self.offset
    }
    /// True if the project uses bit 4 and this occurrence has the bit set.
    pub fn custom_bit4(self) -> bool {
        self.attribute & 0x10 != 0
    }
    /// Stored attribute byte.
    pub fn attribute(self) -> u8 {
        self.attribute
    }
    /// Palette index encoded in bits 0–2.
    pub fn palette(self) -> u8 {
        self.attribute & 7
    }
    /// True if bit 3 selects VRAM bank 1.
    pub fn bank1(self) -> bool {
        self.attribute & 8 != 0
    }
    /// True if bit 5 mirrors the occurrence horizontally.
    pub fn x_flip(self) -> bool {
        self.attribute & 0x20 != 0
    }
    /// True if bit 6 mirrors the occurrence vertically.
    pub fn y_flip(self) -> bool {
        self.attribute & 0x40 != 0
    }
    /// True if bit 7 marks the occurrence as priority.
    pub fn priority(self) -> bool {
        self.attribute & 0x80 != 0
    }
    /// Convert the stored offset and bank to a tile index from 0 to 511.
    pub fn index(self, order: BankOrder) -> u16 {
        let offset = u16::from(self.offset);
        match order {
            BankOrder::Contiguous => offset + if self.bank1() { 256 } else { 0 },
            BankOrder::Bank0First => {
                offset + if self.bank1() { 0x80 } else { 0 } + if offset >= 0x80 { 0x80 } else { 0 }
            }
            BankOrder::Bank1First => {
                offset
                    + if self.bank1() {
                        0x80
                    } else if offset >= 0x80 {
                        0x100
                    } else {
                        0
                    }
            }
        }
    }
}

/// A blockset with one byte per block ID and 16 attribute bytes per block. The public
/// operations keep offsets, collisions and attributes together.
#[derive(Clone, Debug)]
pub struct AttributeBlockset {
    offsets: Blockset,
    attributes: Vec<[u8; 16]>,
    custom_bit4: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
/// Block operations that keep offsets, attributes and collisions in the same order. Use
/// [`AttributeBlockset::apply`] or [`AttributeBlockset::apply_batch`].
pub enum AttributeCommand {
    /// Replace all 16 tile references. Only configured projects keep bit 4.
    Set {
        /// Destination block ID.
        block: u8,
        /// Row-major offsets for the 4×4 block.
        offsets: [u8; 16],
        /// Row-major occurrence attribute bytes.
        attributes: [u8; 16],
    },
    /// Paint a tile pattern and its attributes at a cell in the block.
    Paint {
        /// Destination block ID.
        block: u8,
        /// Initial cell in the 4 × 4 block.
        at: Point,
        /// Index of the selected tile in the sheet (0 to 511).
        tile: u16,
        /// Occurrence palette index in 0–7.
        palette: u8,
        #[serde(default)]
        /// Mirror the brush footprint and tile pixels horizontally.
        x_flip: bool,
        #[serde(default)]
        /// Mirror the brush footprint and tile pixels vertically.
        y_flip: bool,
        #[serde(default)]
        /// Set the occurrence priority bit.
        priority: bool,
        #[serde(default)]
        /// Brush pattern. The default is one cell.
        brush: BlockBrush,
        #[serde(default)]
        /// Order of tiles in the sheet. This setting does not change the stored bytes.
        order: BankOrder,
    },
    /// Copy offsets, attributes and optional collisions to another block.
    Copy {
        /// Source block ID.
        from: u8,
        /// Destination block ID.
        to: u8,
    },
    /// Exchange two complete block definitions and optional collisions.
    Swap {
        /// First block ID.
        a: u8,
        /// Second block ID.
        b: u8,
    },
    /// Resize all companion rows together. New blocks have zero offsets and attributes.
    Resize {
        /// New block count in 1–256.
        count: u16,
    },
    /// Replace one collision row. The tile references stay the same.
    SetCollisions {
        /// Destination block ID.
        block: u8,
        /// Replacement fields in the current collision format.
        collision: CollisionRow,
    },
}

impl AttributeBlockset {
    /// Read complete rows of attributes. Missing rows at the end get zero attributes. A
    /// partial row or a row beyond the block count causes an error.
    pub fn from_bytes(offsets: &[u8], attributes: &[u8]) -> Result<Self, Error> {
        Self::from_project_bytes(offsets, attributes, false)
    }
    /// Decode complete attribute rows. Enable custom bit 4 only for projects that use it.
    ///
    /// # Errors
    /// Invalid offsets, partial rows and extra rows cause an error.
    pub fn from_project_bytes(
        offsets: &[u8],
        attributes: &[u8],
        custom_bit4: bool,
    ) -> Result<Self, Error> {
        let offsets = Blockset::from_bytes(offsets)?;
        if !attributes.len().is_multiple_of(16) || attributes.len() > offsets.blocks().len() * 16 {
            return Err(Error::AttributeLength);
        }
        let mut rows = vec![[0; 16]; offsets.blocks().len()];
        for (row, source) in rows.iter_mut().zip(attributes.as_chunks::<16>().0) {
            *row = Self::normalize(*source, custom_bit4);
        }
        Ok(Self {
            offsets,
            attributes: rows,
            custom_bit4,
        })
    }
    fn normalize(attributes: [u8; 16], custom_bit4: bool) -> [u8; 16] {
        if custom_bit4 {
            attributes
        } else {
            attributes.map(|a| a & 0xef)
        }
    }
    /// True if the blockset keeps and permits changes to bit 4.
    pub fn supports_bit4(&self) -> bool {
        self.custom_bit4
    }
    /// Read-only block offsets and collisions. Changes must keep the attribute rows in order.
    pub fn offsets(&self) -> &Blockset {
        &self.offsets
    }
    /// One canonical 16-byte attribute row for each block.
    pub fn attributes(&self) -> &[[u8; 16]] {
        &self.attributes
    }
    /// Write complete rows in block order. Keep custom bits only for configured projects.
    pub fn attribute_bytes(&self) -> Vec<u8> {
        self.attributes.iter().flatten().copied().collect()
    }
    /// True if this blockset has unsaved edits.
    pub fn is_modified(&self) -> bool {
        self.offsets.is_modified()
    }
    /// After a successful save of all companion files, clear the change indicator.
    pub fn mark_saved(&mut self) {
        self.offsets.mark_saved();
    }
    /// Attach one collision row per block.
    ///
    /// # Errors
    /// Returns a blockset error if row count, field content or layout is invalid.
    pub fn with_collisions(mut self, rows: Vec<CollisionRow>) -> Result<Self, Error> {
        self.offsets = self.offsets.with_collisions(rows)?;
        Ok(self)
    }
    /// Decode a block into 16 row-major tile references.
    ///
    /// # Errors
    /// Returns a blockset index error if `id` is not loaded.
    pub fn block(&self, id: u8) -> Result<[TileReference; 16], Error> {
        let offsets = self.offsets.block(id)?;
        Ok(std::array::from_fn(|i| TileReference {
            offset: offsets[i],
            attribute: self.attributes[usize::from(id)][i],
        }))
    }
    /// Test for an index above `0x100`. An index of `0x100` does not enable 512 tiles. The
    /// graphics count can enable this option independently.
    pub fn enables_512_tiles(&self, order: BankOrder) -> bool {
        self.offsets
            .blocks()
            .iter()
            .zip(&self.attributes)
            .any(|(offsets, attrs)| {
                offsets
                    .iter()
                    .zip(attrs)
                    .any(|(&o, &a)| TileReference::from_bytes(o, a).index(order) > 0x100)
            })
    }
    /// Apply a batch to a draft. Accept it only if all commands succeed.
    ///
    /// # Errors
    /// An invalid command leaves the original blockset unchanged.
    pub fn apply_batch(&mut self, commands: &[AttributeCommand]) -> Result<(), Error> {
        let mut draft = self.clone();
        for command in commands {
            draft.apply(command)?;
        }
        *self = draft;
        Ok(())
    }
    /// Validate the full command before a change to the blockset.
    pub fn apply(&mut self, command: &AttributeCommand) -> Result<(), Error> {
        self.apply_with_brush_bit(command, None)
    }
    /// Apply one command. For a paint command, an explicit brush value changes custom bit 4.
    /// An omitted value keeps each destination bit. Other commands use the normal codec.
    ///
    /// # Errors
    /// The validation rules of [`Self::apply`] apply to this operation.
    pub fn apply_with_brush_bit(
        &mut self,
        command: &AttributeCommand,
        bit4: Option<bool>,
    ) -> Result<(), Error> {
        match command {
            AttributeCommand::Set {
                block,
                offsets,
                attributes,
            } => {
                self.offsets.apply(&BlockCommand::Set {
                    block: *block,
                    tiles: *offsets,
                })?;
                self.attributes[usize::from(*block)] =
                    Self::normalize(*attributes, self.custom_bit4);
            }
            AttributeCommand::Copy { from, to } => {
                self.offsets.apply(&BlockCommand::Copy {
                    from: *from,
                    to: *to,
                })?;
                self.attributes[usize::from(*to)] = self.attributes[usize::from(*from)];
            }
            AttributeCommand::Swap { a, b } => {
                self.offsets.apply(&BlockCommand::Swap { a: *a, b: *b })?;
                self.attributes.swap(usize::from(*a), usize::from(*b));
            }
            AttributeCommand::Resize { count } => {
                self.offsets
                    .apply(&BlockCommand::Resize { count: *count })?;
                self.attributes.resize(usize::from(*count), [0; 16]);
            }
            AttributeCommand::SetCollisions { block, collision } => {
                self.offsets.apply(&BlockCommand::SetCollisions {
                    block: *block,
                    collision: collision.clone(),
                })?;
            }
            AttributeCommand::Paint {
                block,
                at,
                tile,
                palette,
                x_flip,
                y_flip,
                priority,
                brush,
                order,
            } => {
                let mut offsets = *self.offsets.block(*block)?;
                let mut attributes = self.attributes[usize::from(*block)];
                TileReference::from_index(*tile, *order)?;
                if *palette > 7 {
                    return Err(Error::Palette(*palette));
                }
                if at.x >= 4 || at.y >= 4 {
                    return Err(BlocksetError::Coordinate(at.x, at.y).into());
                }
                let n = brush.side();
                for (dx, dy, delta) in brush.placements() {
                    let x = at.x + if *x_flip { n - dx - 1 } else { dx };
                    let y = at.y + if *y_flip { n - dy - 1 } else { dy };
                    if x < 4 && y < 4 {
                        let reference = TileReference::from_brush_index(
                            i32::from(*tile) + i32::from(delta),
                            *order,
                        );
                        let slot = usize::from(y * 4 + x);
                        offsets[slot] = reference.offset();
                        let custom =
                            self.custom_bit4 && bit4.unwrap_or(attributes[slot] & 0x10 != 0);
                        attributes[slot] = reference.attribute()
                            | if custom { 0x10 } else { 0 }
                            | palette
                            | if *x_flip { 0x20 } else { 0 }
                            | if *y_flip { 0x40 } else { 0 }
                            | if *priority { 0x80 } else { 0 };
                    }
                }
                self.offsets.apply(&BlockCommand::Set {
                    block: *block,
                    tiles: offsets,
                })?;
                self.attributes[usize::from(*block)] = attributes;
            }
        }
        Ok(())
    }
}
