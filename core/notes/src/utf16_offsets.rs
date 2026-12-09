//! UTF-16 (the editor's offsets) to UTF-8 byte offsets (Rust's) and back.
//! A position inside a character rounds down to the character's start.

/// The byte offset of the character holding UTF-16 unit `utf16`; the text's
/// length if `utf16` is past the end.
pub fn utf16_to_byte(text: &str, utf16: usize) -> usize {
    let mut units = 0;
    for (byte, ch) in text.char_indices() {
        let next = units + ch.len_utf16();
        if utf16 < next {
            return byte;
        }
        units = next;
    }
    text.len()
}

/// The UTF-16 offset of byte `byte`; a byte inside a character counts as its
/// start, one past the end as the end.
pub fn byte_to_utf16(text: &str, byte: usize) -> usize {
    text.char_indices().take_while(|(index, ch)| index + ch.len_utf8() <= byte).map(|(_, ch)| ch.len_utf16()).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_offsets_are_equal() {
        assert_eq!(utf16_to_byte("hello", 3), 3);
        assert_eq!(byte_to_utf16("hello", 3), 3);
    }

    #[test]
    fn vietnamese_letters_are_one_unit_but_several_bytes() {
        let text = "Đi chợ";
        // "Đ" 2 bytes, "ợ" 3 bytes.
        assert_eq!(utf16_to_byte(text, 1), 2);
        assert_eq!(byte_to_utf16(text, 2), 1);
        assert_eq!(utf16_to_byte(text, 6), text.len());
        assert_eq!(byte_to_utf16(text, text.len()), 6);
    }

    #[test]
    fn emoji_are_two_units_and_round_trip() {
        let text = "a😀b";
        assert_eq!(utf16_to_byte(text, 1), 1);
        assert_eq!(utf16_to_byte(text, 3), 5);
        assert_eq!(byte_to_utf16(text, 5), 3);
        for (byte, _) in text.char_indices() {
            assert_eq!(utf16_to_byte(text, byte_to_utf16(text, byte)), byte);
        }
    }

    #[test]
    fn positions_inside_a_character_round_down_and_past_the_end_clamps() {
        let text = "a😀b";
        assert_eq!(utf16_to_byte(text, 2), 1);
        assert_eq!(byte_to_utf16(text, 3), 1);
        assert_eq!(utf16_to_byte(text, 99), text.len());
        assert_eq!(byte_to_utf16(text, 99), 4);
        assert_eq!(utf16_to_byte("", 0), 0);
    }
}
