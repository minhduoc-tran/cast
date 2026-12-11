//! Suggesting what an opening fence can say after its language: on ```` ```php ```` followed by a space (and maybe
//! the start of a word), the menu offers `title=""` (the file shown in the block's header) and `line=` (the number
//! of its first line), the ones the line doesn't have yet. See `code_block_info` for how they are read.

use super::code_block_info::info_words;
use super::fenced_code_blocks::{fence_line, fenced_blocks};
use crate::quick_insert::Token;

/// An attribute of the opening fence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FenceAttribute {
    /// `title="…"`: the file the code comes from.
    Title,
    /// `line=N`: the number of the first line.
    Line,
}

impl FenceAttribute {
    pub const ALL: [FenceAttribute; 2] = [Self::Title, Self::Line];

    pub fn key(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Line => "line",
        }
    }

    /// What choosing it writes, and where the caret goes in it (inside the quotes, after the `=`).
    pub fn template(self) -> (&'static str, usize) {
        match self {
            Self::Title => ("title=\"\"", "title=\"".len()),
            Self::Line => ("line=", "line=".len()),
        }
    }
}

/// The word the caret ends on an opening fence that already names a language, after a space: ```` ```php ti ````.
/// Nothing may follow the caret on the line. The token is the word (empty right after the space).
pub fn find_fence_attribute_token(text: &str, caret: usize) -> Option<Token> {
    if !text.is_char_boundary(caret) {
        return None;
    }
    let line_start = text[..caret].rfind('\n').map_or(0, |newline| newline + 1);
    let line_end = text[caret..].find('\n').map_or(text.len(), |newline| caret + newline);
    if !text[caret..line_end].trim().is_empty() {
        return None;
    }
    let fence = fence_line(&text[line_start..caret])?;
    // The info as typed (`Fence::info` is trimmed, and the space before the caret matters here).
    let info = &text[line_start + fence.prefix_len + fence.count..caret];
    // The word being typed: letters since the last space, after the language word.
    let word_len = info.bytes().rev().take_while(u8::is_ascii_alphabetic).count();
    let before_word = &info[..info.len() - word_len];
    if !before_word.ends_with(char::is_whitespace) || before_word.trim().is_empty() || open_quote(before_word) {
        return None;
    }
    // A closing fence ends an open block; only an opening one takes attributes.
    if fenced_blocks(&text[..line_start]).last().is_some_and(|block| !block.closed) {
        return None;
    }
    let query = info[before_word.len()..].to_owned();
    Some(Token { range: caret - word_len..caret, query })
}

/// Whether `text` leaves a `"` open (the caret is inside a title).
fn open_quote(text: &str) -> bool {
    text.matches('"').count() % 2 == 1
}

/// The attributes `token` could start, the ones the fence line `text` already has left out.
pub fn fence_attribute_choices(text: &str, token: &Token) -> Vec<FenceAttribute> {
    let line_start = text[..token.range.start].rfind('\n').map_or(0, |newline| newline + 1);
    let written: Vec<String> = info_words(&text[line_start..token.range.start])
        .into_iter()
        .filter_map(|word| word.split_once('=').map(|(key, _)| key.to_ascii_lowercase()))
        .collect();
    let query = token.query.to_ascii_lowercase();
    FenceAttribute::ALL
        .into_iter()
        .filter(|attribute| attribute.key().starts_with(&query) && !written.iter().any(|key| key == attribute.key()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choices(text: &str) -> Vec<FenceAttribute> {
        find_fence_attribute_token(text, text.len()).map(|token| fence_attribute_choices(text, &token)).unwrap_or_default()
    }

    #[test]
    fn offered_after_the_language_and_a_space() {
        assert_eq!(choices("```php "), FenceAttribute::ALL);
        assert_eq!(choices("```php ti"), [FenceAttribute::Title]);
        assert_eq!(choices("> ```ts L"), [FenceAttribute::Line], "any case, in a quote");
        let token = find_fence_attribute_token("```php ti", 9).unwrap();
        assert_eq!((token.range, token.query.as_str()), (7..9, "ti"));
    }

    #[test]
    fn not_without_a_language_or_space_or_inside_a_value() {
        assert!(choices("```php").is_empty(), "the language is still being typed");
        assert!(choices("``` ").is_empty(), "no language yet");
        assert!(choices("```php title=\"a b").is_empty(), "inside the quotes");
        assert!(choices("```php x").is_empty(), "no attribute starts so");
        assert!(choices("hello php ").is_empty(), "not a fence");
    }

    #[test]
    fn written_ones_are_left_out() {
        assert_eq!(choices("```php title=\"a.php\" "), [FenceAttribute::Line]);
        assert!(choices("```php title=\"a.php\" line=3 ").is_empty());
    }

    #[test]
    fn a_closing_fence_takes_none() {
        assert!(choices("```php\ncode\n``` ").is_empty());
    }
}
