//! Tile and LZ decoders with size limits, and parsers for assembly data.
//! See `tiled-image.cpp`, `parse-asm.cpp` and `palette-map.cpp` in the reference sources.
//! These functions operate on memory without file access.
use crate::AttributeStorage;
use polished_map_core::Tile;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
/// Incorrect tile, compression or assembly data.
pub enum CodecError {
    #[error("2bpp data must contain 0..=256 complete 16-byte tiles")]
    /// The input exceeds 256 tiles or ends with an incomplete 16-byte tile.
    TileLength,
    #[error("2bpp data must contain 0..=512 complete 16-byte tiles")]
    /// The input exceeds 512 tiles or ends with an incomplete 16-byte tile.
    ExpandedTileLength,
    #[error("truncated compressed data at byte {0}")]
    /// Compressed input ended at the given zero-based byte offset.
    Truncated(usize),
    #[error("invalid compressed command at byte {0}")]
    /// An unsupported compressed command begins at this byte offset.
    LzCommand(usize),
    #[error("compressed data exceeds the {0}-byte output limit")]
    /// The next command exceeds the specified output byte limit.
    Limit(usize),
    #[error("invalid compressed back-reference at byte {0}")]
    /// The command at this byte offset refers to data outside the initialized output.
    BackReference(usize),
    #[error("invalid assembly number on line {line}: {value}")]
    /// An assembly operand is not a supported numeric literal.
    Assembly {
        /// One-based assembly source line.
        line: usize,
        /// Rejected operand text.
        value: String,
    },
    #[error("invalid palette name on line {line}: {value}")]
    /// The assembly source specifies an unknown palette or too many palettes.
    Palette {
        /// One-based assembly source line.
        line: usize,
        /// Rejected operand text.
        value: String,
    },
}

/// Decode complete tiles. The first bitplane has a weight of two. Empty input gives an empty
/// list.
///
/// # Errors
/// Rejects partial tiles and data above 256 complete tiles.
pub fn decode_2bpp(bytes: &[u8]) -> Result<Vec<Tile>, CodecError> {
    decode_tiles(bytes, AttributeStorage::TilePaletteMap)
}

/// Decode up to two banks with the bitplane order of [`decode_2bpp`].
///
/// # Errors
/// Rejects partial tiles and data above 512 complete tiles.
pub fn decode_attributed_2bpp(bytes: &[u8]) -> Result<Vec<Tile>, CodecError> {
    decode_tiles(bytes, AttributeStorage::BlockOccurrences)
}

/// Compatibility alias for [`decode_attributed_2bpp`].
pub use decode_attributed_2bpp as decode_plusplus_2bpp;

pub(crate) fn decode_tiles(
    bytes: &[u8],
    storage: AttributeStorage,
) -> Result<Vec<Tile>, CodecError> {
    if bytes.len() > storage.tile_capacity() * 16 || !bytes.len().is_multiple_of(16) {
        return Err(match storage {
            AttributeStorage::TilePaletteMap => CodecError::TileLength,
            AttributeStorage::BlockOccurrences => CodecError::ExpandedTileLength,
        });
    }
    bytes
        .as_chunks::<16>()
        .0
        .iter()
        .map(|chunk| {
            let hues = std::array::from_fn(|i| {
                let shift = 7 - i % 8;
                ((chunk[(i / 8) * 2] >> shift) & 1) * 2 + ((chunk[(i / 8) * 2 + 1] >> shift) & 1)
            });
            Tile::new(hues).map_err(|_| CodecError::TileLength)
        })
        .collect()
}

/// Encode each tile in 16 bytes. The first bitplane has a weight of two.
///
/// The output contains exactly `tiles.len() * 16` bytes without bank padding.
pub fn encode_2bpp(tiles: &[Tile]) -> Vec<u8> {
    let mut out = Vec::with_capacity(tiles.len() * 16);
    for tile in tiles {
        for row in tile.hues().as_chunks::<8>().0 {
            let mut planes = [0u8; 2];
            for (x, hue) in row.iter().enumerate() {
                planes[0] |= ((hue >> 1) & 1) << (7 - x);
                planes[1] |= (hue & 1) << (7 - x);
            }
            out.extend_from_slice(&planes);
        }
    }
    out
}

/// Decompress Crystal LZ data. Return only the bytes from the stream, without padding after
/// the stream.
///
/// # Errors
/// Rejects incomplete or unsupported commands, invalid source offsets and output above `limit`
/// bytes.
pub fn decompress_lz(input: &[u8], limit: usize) -> Result<Vec<u8>, CodecError> {
    let mut pos = 0;
    let mut out = Vec::new();
    fn take(input: &[u8], pos: &mut usize) -> Result<u8, CodecError> {
        let byte = *input.get(*pos).ok_or(CodecError::Truncated(*pos))?;
        *pos += 1;
        Ok(byte)
    }
    loop {
        let command_pos = pos;
        let byte = take(input, &mut pos)?;
        if byte == 255 {
            return Ok(out);
        }
        let mut command = byte >> 5;
        let length = if command == 7 {
            command = (byte >> 2) & 7;
            usize::from(byte & 3) * 256 + usize::from(take(input, &mut pos)?) + 1
        } else {
            usize::from(byte & 31) + 1
        };
        if length > limit.saturating_sub(out.len()) {
            return Err(CodecError::Limit(limit));
        }
        match command {
            0 => {
                for _ in 0..length {
                    out.push(take(input, &mut pos)?);
                }
            }
            1 => {
                let b = take(input, &mut pos)?;
                out.resize(out.len() + length, b);
            }
            2 => {
                let pair = [take(input, &mut pos)?, take(input, &mut pos)?];
                for i in 0..length {
                    out.push(pair[i % 2]);
                }
            }
            3 => out.resize(out.len() + length, 0),
            4..=6 => {
                let b = take(input, &mut pos)?;
                let start = if b >= 128 {
                    out.len().checked_sub(usize::from(b & 127) + 1)
                } else {
                    Some(usize::from(b) * 256 + usize::from(take(input, &mut pos)?))
                }
                .ok_or(CodecError::BackReference(command_pos))?;
                for i in 0..length {
                    let index = if command == 6 {
                        start.checked_sub(i)
                    } else {
                        start.checked_add(i)
                    }
                    .ok_or(CodecError::BackReference(command_pos))?;
                    let b = *out
                        .get(index)
                        .ok_or(CodecError::BackReference(command_pos))?;
                    out.push(if command == 5 { b.reverse_bits() } else { b });
                }
            }
            _ => return Err(CodecError::LzCommand(command_pos)),
        }
    }
}

/// Decode Crystal LZ data into 256 tiles. Fill unused bytes with zeros.
///
/// # Errors
/// Rejects invalid LZ data and output above 4096 bytes.
pub fn decode_lz_tiles(input: &[u8]) -> Result<Vec<Tile>, CodecError> {
    decode_padded_lz(input, AttributeStorage::TilePaletteMap)
}

/// Decode Crystal LZ data into two banks of 256 tiles. Fill unused bytes with zeros.
///
/// # Errors
/// Rejects invalid LZ data and output above 8192 bytes.
pub fn decode_attributed_lz_tiles(input: &[u8]) -> Result<Vec<Tile>, CodecError> {
    decode_padded_lz(input, AttributeStorage::BlockOccurrences)
}

/// Compatibility alias for [`decode_attributed_lz_tiles`].
pub use decode_attributed_lz_tiles as decode_plusplus_lz_tiles;

fn decode_padded_lz(input: &[u8], storage: AttributeStorage) -> Result<Vec<Tile>, CodecError> {
    let limit = storage.tile_capacity() * 16;
    let mut bytes = decompress_lz(input, limit)?;
    bytes.resize(limit, 0);
    decode_tiles(&bytes, storage)
}

/// Read indented `db` and `dw` statements. Store the low byte of each word first.
///
/// # Errors
/// Rejects unsupported literals, empty operands between commas and values outside the byte or
/// word range.
pub fn parse_asm(text: &str) -> Result<Vec<u8>, CodecError> {
    let mut bytes = Vec::new();
    for (line, raw) in text.lines().enumerate() {
        let Some((op, arguments)) = indented_macro(raw) else {
            continue;
        };
        let words = op.eq_ignore_ascii_case("dw");
        if !words && !op.eq_ignore_ascii_case("db") {
            continue;
        }
        // Permit a final comma as in getline. Reject empty operands between commas to keep
        // later bytes in position.
        for value in arguments.split_terminator(',') {
            let value = value.trim();
            let (digits, base) = if let Some(s) = value.strip_prefix('$') {
                (s, 16)
            } else if let Some(s) = value.strip_prefix('%') {
                (s, 2)
            } else if let Some(s) = value.strip_suffix(['h', 'H']) {
                (s, 16)
            } else {
                (value, 10)
            };
            let parsed = u16::from_str_radix(digits, base)
                .ok()
                .filter(|&n| words || n <= 255)
                .ok_or_else(|| CodecError::Assembly {
                    line: line + 1,
                    value: value.into(),
                })?;
            bytes.push(parsed as u8);
            if words {
                bytes.push((parsed >> 8) as u8);
            }
        }
    }
    Ok(bytes)
}

fn indented_macro(line: &str) -> Option<(&str, &str)> {
    if !line.starts_with([' ', '\t']) {
        return None;
    }
    let statement = line.split(';').next()?.trim();
    let offset = statement.find(char::is_whitespace)?;
    Some((&statement[..offset], statement[offset..].trim()))
}

/// Read indented `tilepal` statements. Skip the bank argument and keep the priority bit on
/// each palette ID.
///
/// # Errors
/// Rejects unknown palette names and lists above 256 entries.
pub fn parse_palette_map(text: &str) -> Result<Vec<u8>, CodecError> {
    let names = [
        "GRAY", "RED", "GREEN", "WATER", "YELLOW", "BROWN", "ROOF", "TEXT",
    ];
    let mut palettes = Vec::new();
    for (line, raw) in text.lines().enumerate() {
        let Some(("tilepal", arguments)) = indented_macro(raw) else {
            continue;
        };
        for token in arguments.split(',').skip(1) {
            let token = token.trim();
            let (priority, name) = token
                .strip_prefix("PRIORITY_")
                .map_or((0, token), |s| (128, s));
            let index = names
                .iter()
                .position(|&n| n == name)
                .filter(|_| palettes.len() < 256)
                .ok_or_else(|| CodecError::Palette {
                    line: line + 1,
                    value: token.into(),
                })?;
            palettes.push(index as u8 | priority);
        }
    }
    Ok(palettes)
}
