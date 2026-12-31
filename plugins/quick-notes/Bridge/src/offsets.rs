//! UTF-8 byte offsets to UTF-16 ones and back, many at a time.

use std::ops::Range;

use serde_json::{Value, json};

/// For every byte of a text, the UTF-16 offset of the character it belongs to.
pub struct Offsets(Vec<u32>);

impl Offsets {
    pub fn new(text: &str) -> Self {
        let mut table = Vec::with_capacity(text.len() + 1);
        let mut units = 0;
        for c in text.chars() {
            table.extend(std::iter::repeat_n(units, c.len_utf8()));
            units += c.len_utf16() as u32;
        }
        table.push(units);
        Self(table)
    }

    pub fn utf16(&self, byte: usize) -> usize {
        self.0[byte.min(self.0.len() - 1)] as usize
    }

    /// `range` as `[location, length]`.
    pub fn span(&self, range: &Range<usize>) -> [usize; 2] {
        let start = self.utf16(range.start);
        [start, self.utf16(range.end).saturating_sub(start)]
    }

    /// The byte offset of the character holding UTF-16 unit `utf16`, or the text's length past the end.
    pub fn byte(&self, utf16: usize) -> usize {
        let after = self.0.partition_point(|&units| (units as usize) <= utf16);
        if after == self.0.len() {
            return self.0.len() - 1;
        }
        let units = self.0[after - 1];
        self.0.partition_point(|&other| other < units)
    }

    /// A `[location, length]` request field as a byte range.
    pub fn byte_range(&self, span: &Value) -> Range<usize> {
        let part = |index: usize| span[index].as_u64().unwrap_or(0) as usize;
        self.byte(part(0))..self.byte(part(0) + part(1))
    }

    pub fn spans(&self, ranges: &[Range<usize>]) -> Value {
        json!(ranges.iter().map(|range| self.span(range)).collect::<Vec<_>>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agrees_with_the_one_at_a_time_conversions() {
        for text in ["", "abc", "Đồng 👋 a\u{301}\nñ"] {
            let offsets = Offsets::new(text);
            for byte in 0..=text.len() + 1 {
                if text.is_char_boundary(byte) {
                    assert_eq!(offsets.utf16(byte), cast_notes::byte_to_utf16(text, byte), "{text} {byte}");
                }
            }
            for unit in 0..=text.encode_utf16().count() + 2 {
                assert_eq!(offsets.byte(unit), cast_notes::utf16_to_byte(text, unit), "{text} {unit}");
            }
        }
    }
}
