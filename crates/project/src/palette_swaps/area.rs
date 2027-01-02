//! Source positions and values of the four editable operands of a static palette swap.
use super::{SLOTS, SwapBounds};
use std::ops::Range;

/// A supported palette declaration in script order.
/// Only the four rectangle coordinates can change.
#[derive(Clone, Debug)]
pub struct PaletteArea {
    pub(super) slot: u8,
    pub(super) outside: String,
    pub(super) inside: String,
    line: usize,
    spans: [Range<usize>; 4],
    original: SwapBounds,
    saved: SwapBounds,
    bounds: SwapBounds,
}

impl PaletteArea {
    // The parser passes slices of the same script. Keep byte positions through all saves.
    pub(super) fn parse(source: &str, args: &[&str]) -> Result<Self, String> {
        for name in &args[5..] {
            if !super::symbol(name) {
                return Err(format!("Unsupported palette expression {name}"));
            }
        }
        let mut coords = [0; 4];
        for (out, v) in coords.iter_mut().zip(args) {
            *out = if let Some(hex) = v.strip_prefix('$') {
                u8::from_str_radix(hex, 16)
            } else {
                v.parse()
            }
            .map_err(|_| format!("Unsupported palette coordinate {v}"))?;
        }
        let bounds = SwapBounds::new(coords).ok_or("Invalid palette swap bounds")?;
        let spans = std::array::from_fn(|i| {
            let start = args[i].as_ptr().addr() - source.as_ptr().addr();
            start..start + args[i].len()
        });
        Ok(Self {
            slot: super::slot(args[4])
                .ok_or_else(|| format!("Unsupported background slot {}", args[4]))?,
            outside: args[5].to_owned(),
            inside: args[6].to_owned(),
            line: source[..spans[0].start]
                .bytes()
                .filter(|&c| c == b'\n')
                .count()
                + 1,
            spans,
            original: bounds,
            saved: bounds,
            bounds,
        })
    }

    /// Get the current limits in event cells.
    pub fn bounds(&self) -> SwapBounds {
        self.bounds
    }

    /// Get the one-based line number of the declaration.
    pub fn line(&self) -> usize {
        self.line
    }

    /// Get the name of the background palette slot.
    pub fn slot_name(&self) -> &'static str {
        SLOTS[usize::from(self.slot)]
    }

    /// Get the outside and inside palette operands in script order.
    pub fn operands(&self) -> [&str; 2] {
        [&self.outside, &self.inside]
    }

    pub(crate) fn set_bounds(&mut self, bounds: SwapBounds) {
        self.bounds = bounds;
    }

    pub(crate) fn is_modified(&self) -> bool {
        self.bounds != self.saved
    }

    pub(crate) fn mark_saved(&mut self) {
        self.saved = self.bounds;
    }

    pub(crate) fn replacements<'a>(
        &'a self,
        source: &'a str,
    ) -> impl Iterator<Item = (Range<usize>, String)> + 'a {
        self.spans
            .iter()
            .zip(self.original.values())
            .zip(self.bounds.values())
            .filter(|((_, original), value)| original != value)
            .map(|((span, _), value)| {
                (
                    span.clone(),
                    format_coordinate(&source[span.clone()], value),
                )
            })
    }
}

// Retain the radix, the case of hexadecimal digits and explicit zero padding.
fn format_coordinate(token: &str, value: u8) -> String {
    let (prefix, digits) = token.split_at(usize::from(token.starts_with(['$', '+'])));
    let next = match prefix {
        "$" if digits.bytes().any(|b| b.is_ascii_lowercase()) => format!("{value:x}"),
        "$" => format!("{value:X}"),
        _ => value.to_string(),
    };
    // The script can contain more leading zeros than a Rust format width permits.
    let mut text = String::with_capacity(token.len().max(next.len()));
    text.push_str(prefix);
    if prefix == "$" || digits.starts_with('0') {
        text.extend(std::iter::repeat_n(
            '0',
            digits.len().saturating_sub(next.len()),
        ));
    }
    text.push_str(&next);
    text
}
