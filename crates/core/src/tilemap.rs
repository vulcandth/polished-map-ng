//! Headerless Tilemap Studio data from validated map and block models.
use crate::{Blockset, BlocksetError, Map, attributed::AttributeBlockset};

impl Map {
    /// Expand each block to four rows of four tile IDs, left to right across the map.
    ///
    /// # Errors
    /// Returns the first missing block reference.
    pub fn tilemap(&self, blocks: &Blockset) -> Result<Vec<u8>, BlocksetError> {
        self.expand_tiles(blocks, None)
    }

    /// Export each GBC tile ID and its attribute byte in row order. Each position supplies its
    /// bank, flips, priority and palette independently of the display order.
    ///
    /// # Errors
    /// Returns the first missing block reference.
    pub fn gbc_tilemap(&self, blocks: &AttributeBlockset) -> Result<Vec<u8>, BlocksetError> {
        self.expand_tiles(blocks.offsets(), Some(blocks.attributes()))
    }

    fn expand_tiles(
        &self,
        blocks: &Blockset,
        attrs: Option<&[[u8; 16]]>,
    ) -> Result<Vec<u8>, BlocksetError> {
        // The map has width × height cells. Each axis has a limit of 255 blocks.
        let len = self.blocks().len() * if attrs.is_some() { 32 } else { 16 };
        let mut bytes = Vec::with_capacity(len);
        for row in self.blocks().chunks_exact(usize::from(self.width())) {
            for start in [0, 4, 8, 12] {
                for &id in row {
                    let tiles = blocks.block(id)?;
                    for i in start..start + 4 {
                        bytes.push(tiles[i]);
                        if let Some(attrs) = attrs {
                            bytes.push(attrs[usize::from(id)][i]);
                        }
                    }
                }
            }
        }
        debug_assert_eq!(bytes.len(), len);
        Ok(bytes)
    }
}

#[test]
fn interleaves_rows_and_preserves_occurrence_attributes() {
    let map = Map::from_bytes(2, 2, vec![0, 1, 1, 0]).unwrap();
    let ids: Vec<_> = (0..32).collect();
    let blocks = AttributeBlockset::from_bytes(&ids, &[[0xef; 16], [8; 16]].concat()).unwrap();
    let expected = [
        0, 1, 2, 3, 16, 17, 18, 19, 4, 5, 6, 7, 20, 21, 22, 23, 8, 9, 10, 11, 24, 25, 26, 27, 12,
        13, 14, 15, 28, 29, 30, 31, 16, 17, 18, 19, 0, 1, 2, 3, 20, 21, 22, 23, 4, 5, 6, 7, 24, 25,
        26, 27, 8, 9, 10, 11, 28, 29, 30, 31, 12, 13, 14, 15,
    ];
    assert_eq!(map.tilemap(blocks.offsets()).unwrap(), expected);
    assert_eq!(
        map.gbc_tilemap(&blocks).unwrap(),
        expected
            .into_iter()
            .flat_map(|id| [id, if id < 16 { 0xef } else { 8 }])
            .collect::<Vec<_>>()
    );
    assert!(
        map.tilemap(&Blockset::from_bytes(&[0; 16]).unwrap())
            .is_err()
    );
    assert_eq!(
        Map::from_bytes(255, 255, vec![0; 255 * 255])
            .unwrap()
            .gbc_tilemap(&blocks)
            .unwrap()
            .len(),
        255 * 255 * 32
    );
}
