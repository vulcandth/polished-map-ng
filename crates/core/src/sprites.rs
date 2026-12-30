//! Static event sprites. The event position is the top left cell.
//! The tile order follows the standing frames in the test projects in `upstream.lock.toml`.

use crate::{Palette, Tile};

/// A supported pose. Moving objects use one frame.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum Pose {
    /// First group of four tiles.
    Down,
    /// Second group of four tiles.
    Up,
    /// Third group of four tiles.
    Left,
    /// Mirror the left frame.
    Right,
    /// Mirror the front frame.
    DownFlipped,
    /// Mirror the back frame.
    UpFlipped,
    /// Mirror the first 16 × 32 pixels about the right edge.
    Symmetric,
    /// Display the unpicked berry.
    Berry,
    /// Display the unpicked apricorn.
    Apricorn,
}

/// One frame of a project sprite. Hue zero is transparent.
pub struct Frame {
    size: [usize; 2],
    hues: Vec<u8>,
}

impl Frame {
    /// Read tiles from a sheet with two tiles per row.
    /// Return `None` for an incomplete or blank pose.
    pub fn from_tiles(tiles: &[Tile], pose: Pose) -> Option<Self> {
        use Pose::*;
        let (size, first, nx, ny, dx, dy) = match pose {
            Down | DownFlipped => ([16, 16], 0, 2, 2, 0, 0),
            Up | UpFlipped => ([16, 16], 4, 2, 2, 0, 0),
            Left | Right => ([16, 16], 8, 2, 2, 0, 0),
            Symmetric => ([32, 32], 0, 2, 4, 0, 0),
            Berry => ([16, 18], 4, 1, 1, 3, 10),
            Apricorn => ([16, 16], 5, 1, 1, 4, 0),
        };
        let [width, height] = size;
        let mut hues = vec![0; width * height];
        for (i, tile) in tiles.get(first..first + nx * ny)?.iter().enumerate() {
            for (j, &hue) in tile.hues().iter().enumerate() {
                let x = dx + i % nx * 8 + j % 8;
                let y = dy + i / nx * 8 + j / 8;
                let row = &mut hues[y * width..][..width];
                if !matches!(pose, Right | UpFlipped | DownFlipped) {
                    row[x] = hue;
                }
                if matches!(pose, Right | UpFlipped | DownFlipped | Symmetric) {
                    row[width - 1 - x] = hue;
                }
            }
        }
        hues.iter().any(|&v| v != 0).then_some(Self { size, hues })
    }

    /// Width and height in pixels.
    pub fn size(&self) -> [usize; 2] {
        self.size
    }

    /// Return RGBA8 pixels in row order. Transparent pixels have no color.
    pub fn rgba(&self, colors: &Palette) -> Vec<u8> {
        self.hues
            .iter()
            .flat_map(|&hue| {
                if hue == 0 {
                    [0; 4]
                } else {
                    let [r, g, b] = colors[usize::from(hue)];
                    [r, g, b, 255]
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn standing_frames_and_mirrors_use_the_requested_tiles() {
        let tiles: Vec<_> = (0..12)
            .map(|i| Tile::new([1 + (i / 4 + i % 2) % 3; 64]).unwrap())
            .collect();
        for (pose, expected) in [
            (Pose::Down, [1, 2]),
            (Pose::Up, [2, 3]),
            (Pose::Left, [3, 1]),
            (Pose::Right, [1, 3]),
            (Pose::UpFlipped, [3, 2]),
            (Pose::DownFlipped, [2, 1]),
        ] {
            let frame = Frame::from_tiles(&tiles, pose).unwrap();
            assert_eq!([frame.hues[0], frame.hues[15]], expected);
        }
        let large = Frame::from_tiles(&tiles[..8], Pose::Symmetric).unwrap();
        assert_eq!(large.size(), [32, 32]);
        for row in large.hues.as_chunks::<32>().0.iter() {
            assert!(row.iter().eq(row.iter().rev()));
        }
        assert!(Frame::from_tiles(&tiles[..7], Pose::Symmetric).is_none());
        assert!(Frame::from_tiles(&vec![Tile::new([0; 64]).unwrap(); 4], Pose::Down).is_none());
    }
    #[test]
    fn fruit_keeps_the_map_below_transparent_pixels() {
        let tiles: Vec<_> = (0..6)
            .map(|i| Tile::new([i % 2 + 1; 64]).unwrap())
            .collect();
        let colors = [[255; 3], [32; 3], [96; 3], [0; 3]];
        for (pose, offset, color) in [(Pose::Apricorn, 4, 96), (Pose::Berry, 163, 32)] {
            let frame = Frame::from_tiles(&tiles, pose).unwrap();
            let image = frame.rgba(&colors);
            assert_eq!(image[..4], [0; 4]);
            assert_eq!(image[offset * 4..][..4], [color, color, color, 255]);
            assert_eq!(
                image
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .filter(|p| p[3] != 0)
                    .count(),
                64
            );
        }
    }
}
