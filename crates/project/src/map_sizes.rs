//! Map sizes from `add_valid_sizes`, `add_map_size` and `guess_map_size` in
//! `option-dialogs.cpp`.
//! LGPL-3.0-only. Dialogs can offer a size. Headless clients use explicit dimensions or
//! metadata.
use std::path::Path;

use polished_map_core::MapError;

use crate::{
    ProjectError,
    map_document::{MAX_MAP_BYTES, decode_map_blocks},
    read_bounded,
};

#[derive(Clone, Debug)]
/// Possible dimensions in blocks and the preferred selection for a map.
pub struct MapSizeOptions {
    block_count: usize,
    choices: Vec<(u16, u16)>,
    selected: Option<usize>,
}

impl MapSizeOptions {
    /// List factor pairs from the largest width to the smallest.
    /// In the wider half of the list, prefer widths divisible by 10 and heights divisible by
    /// 9.
    pub fn from_block_count(block_count: usize) -> Self {
        let choices: Vec<_> = (1_u16..=255)
            .rev()
            .filter_map(|width| {
                let w = usize::from(width);
                let height = block_count / w;
                (block_count.is_multiple_of(w) && (1..=255).contains(&height))
                    .then_some((width, height as u16))
            })
            .collect();
        let selected = choices.len().checked_sub(1).map(|last| {
            let middle = last / 2;
            (0..=middle)
                .rev()
                .find(|&i| choices[i].0.is_multiple_of(10) && choices[i].1.is_multiple_of(9))
                .unwrap_or(middle)
        });
        Self {
            block_count,
            choices,
            selected,
        }
    }

    /// Select the specified pair. Add it if necessary, even if the area differs from the block
    /// count.
    /// The loader handles size warnings and errors.
    ///
    /// # Errors
    /// Rejects a width or height outside 1 to 255 blocks.
    pub fn with_preferred(mut self, width: u16, height: u16) -> Result<Self, MapError> {
        if !(1..=255).contains(&width) || !(1..=255).contains(&height) {
            return Err(MapError::Dimensions { width, height });
        }
        let pair = (width, height);
        self.selected = Some(
            self.choices
                .iter()
                .position(|&p| p == pair)
                .unwrap_or_else(|| {
                    self.choices.push(pair);
                    self.choices.len() - 1
                }),
        );
        Ok(self)
    }

    /// Number of decoded block IDs used to generate factor pairs.
    pub fn block_count(&self) -> usize {
        self.block_count
    }

    /// Candidate `(width, height)` pairs in map blocks.
    pub fn choices(&self) -> &[(u16, u16)] {
        &self.choices
    }

    /// Zero-based index of the selected pair or `None` if the list is empty.
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// Selected dimensions in blocks. The default for an empty list is 10 × 9.
    pub fn dimensions(&self) -> (u16, u16) {
        self.selected.map_or((10, 9), |i| self.choices[i])
    }
}

/// Read the map with the same size limit as the loader. For assembly input, count decoded
/// bytes.
///
/// # Errors
/// Rejects invalid paths, read or decode errors and invalid preferred dimensions.
pub fn inspect_map_sizes(
    path: &Path,
    preferred: Option<(u16, u16)>,
) -> Result<MapSizeOptions, ProjectError> {
    let source = crate::map_document::resolve_source(path)?;
    let bytes = read_bounded(&source, MAX_MAP_BYTES)?;
    let blocks = decode_map_blocks(&source, bytes)?;
    let options = MapSizeOptions::from_block_count(blocks.len());
    Ok(match preferred {
        Some((width, height)) => options.with_preferred(width, height)?,
        None => options,
    })
}
