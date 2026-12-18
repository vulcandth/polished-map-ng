//! Bounded tile/LZ decoding and recognized assembly-data parsers.
//! Adapted from pinned tiled-image.cpp, parse-asm.cpp and palette-map.cpp.
//! Decoding preserves file conventions; these functions never access the filesystem.
use crate::AttributeStorage;
use polished_map_core::Tile;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
/// Malformed encoded tiles, compressed data, or assembly literals.
pub enum CodecError {
    #[error("2bpp data must contain 0..=256 complete 16-byte tiles")]
    /// Input is not 0..=256 complete 16-byte tiles.
    TileLength,
    #[error("2bpp data must contain 0..=512 complete 16-byte tiles")]
    /// Input is not 0..=512 complete 16-byte tiles.
    ExpandedTileLength,
    #[error("truncated compressed data at byte {0}")]
    /// Compressed input ended at the given zero-based byte offset.
    Truncated(usize),
    #[error("invalid compressed command at byte {0}")]
    /// An unsupported compressed command begins at this byte offset.
    LzCommand(usize),
    #[error("compressed data exceeds the {0}-byte output limit")]
    /// Decompression would exceed the given output byte limit.
    Limit(usize),
    #[error("invalid compressed back-reference at byte {0}")]
    /// A command refers outside initialized output at this input byte offset.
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
    /// An assembly palette name is unrecognized.
    Palette {
        /// One-based assembly source line.
        line: usize,
        /// Rejected operand text.
        value: String,
    },
}

/// Preserve Polished Map's internal bit-plane weighting (first byte * 2).
/// The source accepts an empty image; the project compositor supplies blank slots.
pub fn decode_2bpp(bytes: &[u8]) -> Result<Vec<Tile>, CodecError> {
    decode_tiles(bytes, AttributeStorage::TilePaletteMap)
}

/// Decode up to two banks using the same plane weighting as [`decode_2bpp`].
///
/// # Errors
/// Rejects partial tiles and data exceeding 512 complete tiles.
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

/// Encode each tile into 16 bytes, with the first bitplane weighted by two.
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

/// Crystal LZ decompression. Returns the initialized bytes, without loader padding.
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

/// Decode the upstream zero-initialized buffer, including blank tiles up to 256.
pub fn decode_lz_tiles(input: &[u8]) -> Result<Vec<Tile>, CodecError> {
    decode_padded_lz(input, AttributeStorage::TilePaletteMap)
}

/// Decode a zero-initialized, two-bank buffer, including blank tiles up to 512.
///
/// # Errors
/// Rejects malformed LZ streams and output beyond 8192 bytes.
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

/// The original data parser recognizes only indented db/dw statements.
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
        // getline accepts a final comma, but interior empty operands are not
        // numbers. Reject them instead of silently shifting subsequent bytes.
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

/// Palette IDs retain the upstream priority bit. Bank arguments are ignored upstream.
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
