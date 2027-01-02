//! Palette swap bounds and color selection for map cells. The Polished Crystal reference is
//! `home/palette_swap.asm` at the palette test revision in `upstream.lock.toml`.
//! One event cell is 16 × 16 pixels. Each 32 × 32 block contains four cells.
use crate::Palette;
use std::sync::Arc;

/// The effect of one operand on the selected background slot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SwapColor {
    /// Retain the result of the previous entry for this slot.
    Keep,
    /// Replace all four colors.
    Full(Palette),
    /// Replace only the light and dark colors, in that order.
    Roof([u8; 3], [u8; 3]),
}

/// A nonempty rectangle in event cells. The right and bottom limits are exclusive.
/// A limit can extend beyond the map.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SwapBounds([u8; 4]);

impl SwapBounds {
    /// Check the left, right, top and bottom coordinates, in that order.
    /// Return `None` for an empty rectangle or reversed limits.
    pub fn new([left, right, top, bottom]: [u8; 4]) -> Option<Self> {
        (left < right && top < bottom).then_some(Self([left, right, top, bottom]))
    }

    /// Get the left, right, top and bottom limits in declaration order.
    pub fn values(self) -> [u8; 4] {
        self.0
    }

    /// Return true for a cell inside the rectangle.
    pub fn contains(self, [x, y]: [u16; 2]) -> bool {
        let [left, right, top, bottom] = self.0.map(u16::from);
        (left..right).contains(&x) && (top..bottom).contains(&y)
    }
}

#[derive(Clone, Debug)]
struct Rule {
    bounds: SwapBounds,
    slot: u8,
    colors: [SwapColor; 2],
}

/// Palette rules for one time of day and weather condition.
/// A preview does not change the editable palette bank or block data.
#[derive(Clone, Debug, Default)]
pub struct PalettePreview {
    entries: Arc<Vec<Rule>>,
    base: Option<Arc<[Palette; 8]>>,
    player: Option<[u16; 2]>,
}

impl PalettePreview {
    /// Set the background colors for a different weather condition.
    pub fn with_background(mut self, colors: [Palette; 8]) -> Self {
        self.base = Some(Arc::new(colors));
        self
    }

    /// Choose a single player position in event cells. With no position, show each cell's local result.
    pub fn at_player(mut self, position: Option<[u16; 2]>) -> Self {
        self.player = position;
        self
    }

    /// Add a rectangle in declaration order. The limits are minimum X, maximum X,
    /// minimum Y and maximum Y. The upper limits are exclusive.
    ///
    /// # Errors
    /// Rejects empty ranges, invalid palette slots and more than eight rules.
    pub fn push(
        &mut self,
        bounds: [u8; 4],
        slot: u8,
        outside: SwapColor,
        inside: SwapColor,
    ) -> Result<(), &'static str> {
        let bounds = SwapBounds::new(bounds).ok_or("invalid palette rectangle")?;
        if slot >= 8 || self.entries.len() >= 8 {
            return Err("invalid palette slot or rule count");
        }
        Arc::make_mut(&mut self.entries).push(Rule {
            bounds,
            slot,
            colors: [outside, inside],
        });
        Ok(())
    }

    /// Change the bounds of an existing rule. Return false for an unknown rule.
    pub fn set_bounds(&mut self, index: usize, bounds: SwapBounds) -> bool {
        let Some(rule) = self.entries.get(index) else {
            return false;
        };
        if rule.bounds != bounds {
            Arc::make_mut(&mut self.entries)[index].bounds = bounds;
        }
        true
    }

    /// Get the active rectangle bits at an event coordinate.
    pub fn state(&self, [x, y]: [u16; 2]) -> u8 {
        self.entries.iter().enumerate().fold(0, |bits, (i, entry)| {
            if entry.bounds.contains([x, y]) {
                bits | (1 << i)
            } else {
                bits
            }
        })
    }

    /// Get the four cell states in row order at a block position.
    pub fn block_states(&self, x: usize, y: usize) -> [u8; 4] {
        if let Some(pos) = self.player {
            return [self.state(pos); 4];
        }
        let axis = |index: usize, half: usize| {
            u16::try_from(index)
                .unwrap_or(u16::MAX)
                .saturating_mul(2)
                .saturating_add(half as u16)
        };
        std::array::from_fn(|i| self.state([axis(x, i % 2), axis(y, i / 2)]))
    }

    /// Apply the active entries to a palette slot. An outside operand can also change its color.
    pub fn resolve(&self, slot: u8, mut base: Palette, state: u8) -> Palette {
        if let Some(colors) = self
            .base
            .as_ref()
            .and_then(|table| table.get(usize::from(slot)))
        {
            base = *colors;
        }
        for (i, entry) in self.entries.iter().enumerate() {
            if slot != entry.slot {
                continue;
            }
            match entry.colors[usize::from((state >> i) & 1)] {
                SwapColor::Keep => (),
                SwapColor::Full(p) => base = p,
                SwapColor::Roof(light, dark) => {
                    base[2] = light;
                    base[1] = dark;
                }
            }
        }
        base
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edited_limits_are_exclusive_and_independent_of_the_compiled_colors() {
        for invalid in [[0, 0, 0, 1], [1, 0, 0, 1], [0, 1, 1, 1], [0, 1, 255, 254]] {
            assert!(SwapBounds::new(invalid).is_none());
        }
        let mut preview = PalettePreview::default();
        preview
            .push([0, 1, 0, 1], 0, SwapColor::Keep, SwapColor::Keep)
            .unwrap();
        let original = preview.clone();
        let limits = SwapBounds::new([1, 255, 2, 4]).unwrap();
        assert!(!preview.set_bounds(1, limits));
        assert!(preview.set_bounds(0, limits));
        assert_eq!(preview.state([0, 0]), 0);
        assert_eq!(original.state([0, 0]), 1);
        assert_eq!(preview.state([1, 2]), 1);
        assert_eq!(preview.state([254, 3]), 1);
        assert_eq!(preview.state([255, 3]), 0);
        assert_eq!(preview.state([1, 4]), 0);
    }

    #[test]
    fn a_boundary_can_cut_a_block_and_null_preserves_an_earlier_swap() {
        let mut p = PalettePreview::default();
        let base = [[3; 3]; 4];
        let red = [[4; 3]; 4];
        p.push([1, 3, 1, 3], 3, SwapColor::Keep, SwapColor::Full(red))
            .unwrap();
        p.push(
            [2, 4, 1, 3],
            3,
            SwapColor::Keep,
            SwapColor::Roof([8; 3], [9; 3]),
        )
        .unwrap();
        assert_eq!(p.block_states(0, 0), [0, 0, 0, 1]);
        assert_eq!(p.block_states(1, 1), [3, 2, 0, 0]);
        assert_eq!(p.resolve(3, base, 1), red);
        assert_eq!(p.resolve(3, base, 3), [[4; 3], [9; 3], [8; 3], [4; 3]]);
        assert_eq!(p.resolve(2, base, 3), base);
        assert_eq!(p.at_player(Some([2, 1])).block_states(0, 3), [3; 4]);
    }
}
