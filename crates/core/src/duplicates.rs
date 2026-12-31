//! Exact matches in one blockset or tileset. A match does not imply that a script can use another ID.
use crate::{
    Blockset, Tileset,
    attributed::{AttributeBlockset, RawTileset},
};
use std::collections::{HashMap, hash_map::Entry};

/// Keep the first ID for each key. Empty positions still have IDs.
fn first_matches<I: Copy, K: Eq + std::hash::Hash>(
    entries: impl Iterator<Item = (I, Option<K>)>,
) -> Vec<Option<I>> {
    let mut originals = HashMap::with_capacity(entries.size_hint().0);
    entries
        .map(|(id, key)| match originals.entry(key?) {
            Entry::Occupied(first) => Some(*first.get()),
            Entry::Vacant(slot) => {
                slot.insert(id);
                None
            }
        })
        .collect()
}

impl Blockset {
    /// Return the first matching ID for each repeated block. Compare all tile IDs and available collision values.
    /// Return `None` at the first occurrence of each block.
    pub fn duplicate_blocks(&self) -> Vec<Option<u8>> {
        self.duplicate_rows(None)
    }

    fn duplicate_rows(&self, attributes: Option<&[[u8; 16]]>) -> Vec<Option<u8>> {
        first_matches(
            (0u8..=u8::MAX).zip(self.blocks().iter().enumerate().map(|(i, block)| {
                Some((
                    block,
                    attributes.map(|rows| &rows[i]),
                    self.collisions().map(|rows| &rows[i]),
                ))
            })),
        )
    }
}

impl AttributeBlockset {
    /// Return the first matching ID for each repeated block, or `None` for its first occurrence.
    /// Compare tile IDs, all attribute bits and available collision values.
    pub fn duplicate_blocks(&self) -> Vec<Option<u8>> {
        self.offsets().duplicate_rows(Some(self.attributes()))
    }
}

impl Tileset {
    /// Return the first earlier tile with the same pixels, palette and priority for each ID.
    /// The filter selects tile slots with data. Excluded slots and first occurrences have the value `None`.
    pub fn duplicate_tiles(&self, include: impl Fn(u16) -> bool) -> Vec<Option<u16>> {
        first_matches(
            (0u16..)
                .zip(self.tiles().iter().zip(self.attributes()))
                .map(|(id, (tile, attr))| (id, include(id).then_some((tile.hues(), attr)))),
        )
    }
}

impl RawTileset {
    /// Return the first earlier tile with the same pixels in sheet order across both banks.
    /// Excluded and undefined slots and first occurrences have the value `None`.
    /// Blocks specify attributes at each tile position.
    pub fn duplicate_tiles(&self, include: impl Fn(u16) -> bool) -> Vec<Option<u16>> {
        first_matches(
            (0u16..)
                .zip(self.tiles().iter().zip(self.defined()))
                .map(|(id, (tile, defined))| {
                    (id, (*defined && include(id)).then_some(tile.hues()))
                }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CollisionRow, Tile};

    #[test]
    fn duplicate_blocks_require_matching_tiles_attributes_and_collision_rows() {
        let mut blocks = [1u8; 16 * 6];
        blocks[15] = 2;
        let mut rows = vec![CollisionRow::Binary([1; 4]); 6];
        rows[2] = CollisionRow::Binary([1, 1, 1, 2]);
        let classic = Blockset::from_bytes(&blocks)
            .unwrap()
            .with_collisions(rows.clone())
            .unwrap();
        assert_eq!(
            classic.duplicate_blocks(),
            [None, None, None, Some(1), Some(1), Some(1)]
        );
        for bit in [1, 8, 32, 64, 128] {
            let mut attributes = [0u8; 16 * 6];
            attributes[3 * 16 + 15] = bit;
            let attributed = AttributeBlockset::from_bytes(&blocks, &attributes)
                .unwrap()
                .with_collisions(rows.clone())
                .unwrap();
            assert_eq!(
                attributed.duplicate_blocks(),
                [None, None, None, None, Some(1), Some(1)]
            );
        }
        let make = |value: &str| CollisionRow::Asm(std::array::from_fn(|_| value.to_owned()));
        let blocks = Blockset::from_bytes(&[0; 48])
            .unwrap()
            .with_collisions(vec![make("FLOOR"), make("WALL"), make("FLOOR")])
            .unwrap();
        assert_eq!(blocks.duplicate_blocks(), [None, None, Some(0)]);
    }

    #[test]
    fn duplicate_tiles_skip_empty_slots_and_compare_all_hues_and_attributes() {
        let blank = Tile::new([0; 64]).unwrap();
        let mut last = [0; 64];
        last[63] = 1;
        let mut tiles = vec![blank.clone(); 7];
        tiles[3] = Tile::new(last).unwrap();
        let classic = Tileset::new(tiles, vec![0, 0, 1, 0, 0x80, 0, 0]).unwrap();
        assert_eq!(
            classic.duplicate_tiles(|id| id != 0),
            [None, None, None, None, None, Some(1), Some(1)]
        );

        let mut defined = vec![false; 512];
        for i in [4, 255, 256, 511] {
            defined[i] = true;
        }
        let raw = RawTileset::new(vec![blank; 512], defined).unwrap();
        let matches = raw.duplicate_tiles(|id| id != 4);
        assert!(matches[..256].iter().all(Option::is_none));
        assert_eq!(matches[256], Some(255));
        assert_eq!(matches[257], None);
        assert_eq!(matches[511], Some(255));
    }
}
