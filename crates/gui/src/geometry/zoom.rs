//! Map magnification is independent of window DPI and UI scale.

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum MapZoom {
    #[default]
    Normal,
    Double,
    Triple,
    Quadruple,
}

impl From<bool> for MapZoom {
    fn from(enlarged: bool) -> Self {
        if enlarged { Self::Double } else { Self::Normal }
    }
}

impl MapZoom {
    pub const ALL: [Self; 4] = [Self::Normal, Self::Double, Self::Triple, Self::Quadruple];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Normal => "100%",
            Self::Double => "200%",
            Self::Triple => "300%",
            Self::Quadruple => "400%",
        }
    }

    pub fn enlarged(self) -> bool {
        self != Self::Normal
    }

    /// View → Zoom switches from 1× to 2× and from any enlarged scale back to 1×.
    pub fn toggled(self) -> Self {
        (!self.enlarged()).into()
    }

    pub fn larger(self) -> Option<Self> {
        Self::ALL.get(self as usize + 1).copied()
    }

    pub fn smaller(self) -> Option<Self> {
        Self::ALL.get((self as usize).checked_sub(1)?).copied()
    }

    pub fn block_size(self) -> f32 {
        32.0 * (self as u8 + 1) as f32
    }

    /// Keep all four columns usable in a small window, even with 4× map cells.
    pub fn sidebar_size(self) -> f32 {
        self.block_size().min(Self::Double.block_size())
    }

    pub fn sidebar_width(self) -> f32 {
        4.0 * self.sidebar_size()
    }
}
