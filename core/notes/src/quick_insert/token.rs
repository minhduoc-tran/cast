//! Finding the "/word" the caret is at the end of.

use std::ops::Range;

/// What opens the menu, as in Notion: `/` then a word.
pub const TRIGGER: u8 = b'/';

/// The longest query that can still match something.
const MAX_QUERY: usize = 16;

/// A "/query" being typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    /// From the `/` to the caret: what choosing an entry replaces.
    pub range: Range<usize>,
    /// The word after the `/` (may be empty).
    pub query: String,
}

/// The token ending at byte offset `caret`. The `/` must start the text or
/// follow whitespace (so `and/or` and `https://` are not one), only letters
/// and digits may follow it, and the caret must sit at its end.
pub fn find_token(text: &str, caret: usize) -> Option<Token> {
    if !text.is_char_boundary(caret) {
        return None;
    }
    let is_word = |byte: &u8| byte.is_ascii_alphanumeric();
    // Typing in the middle of a word is not typing a token.
    if text.as_bytes().get(caret).is_some_and(is_word) {
        return None;
    }
    let before = &text.as_bytes()[..caret];
    let len = before.iter().rev().take(MAX_QUERY).take_while(|byte| is_word(byte)).count();
    let at = caret - len;
    if at == 0 || before[at - 1] != TRIGGER {
        return None;
    }
    let at = at - 1;
    let starts_word = text[..at].chars().next_back().is_none_or(char::is_whitespace);
    starts_word.then(|| Token { range: at..caret, query: text[at + 1..caret].to_owned() })
}

/// The longest note title search after `[[`, in characters.
const MAX_NOTE_QUERY: usize = 40;

/// The "[[query" the caret ends, a link to another note being typed: `[[` on the caret's line, then
/// no `]` up to the caret. The query (maybe empty) is what to look for in the notes' titles.
pub fn find_note_link_token(text: &str, caret: usize) -> Option<Token> {
    if !text.is_char_boundary(caret) {
        return None;
    }
    let line_start = text[..caret].rfind('\n').map_or(0, |newline| newline + 1);
    let open = line_start + text[line_start..caret].rfind("[[")?;
    let query = &text[open + 2..caret];
    if query.contains(']') || query.contains('[') || query.chars().count() > MAX_NOTE_QUERY {
        return None;
    }
    Some(Token { range: open..caret, query: query.to_owned() })
}

/// A Markdown link to note `id`, the title's brackets escaped.
pub fn note_link(id: i64, title: &str) -> String {
    let title = title.replace('[', "\\[").replace(']', "\\]");
    format!("[{title}]({NOTE_LINK_PREFIX}{id})")
}

/// Where a link to a note points: `cast://note/<id>`.
pub const NOTE_LINK_PREFIX: &str = "cast://note/";

/// The note a link points at, if it is a note link.
pub fn note_link_target(url: &str) -> Option<i64> {
    url.trim().strip_prefix(NOTE_LINK_PREFIX)?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token(text: &str, caret: usize) -> Option<(Range<usize>, String)> {
        find_token(text, caret).map(|t| (t.range, t.query))
    }

    #[test]
    fn a_token_at_the_start_or_after_whitespace() {
        assert_eq!(token("/h", 2), Some((0..2, "h".into())));
        assert_eq!(token("abc /todo", 9), Some((4..9, "todo".into())));
        assert_eq!(token("a\n/h1", 5), Some((2..5, "h1".into())));
        assert_eq!(token("a\t/x", 4), Some((2..4, "x".into())));
    }

    #[test]
    fn a_lone_slash_has_an_empty_query() {
        assert_eq!(token("/", 1), Some((0..1, String::new())));
        assert_eq!(token("hi /", 4), Some((3..4, String::new())));
    }

    #[test]
    fn a_slash_inside_a_word_is_not_a_token() {
        assert_eq!(token("a/b", 3), None);
        assert_eq!(token("and/or", 6), None);
        assert_eq!(token("https://x", 9), None);
        assert_eq!(token("//h", 3), None);
        // A path typed after a space opens the menu until a second `/` ends the word.
        assert_eq!(token("cd /usr", 7), Some((3..7, "usr".into())));
        assert_eq!(token("cd /usr/bin", 11), None);
    }

    #[test]
    fn the_caret_must_be_at_the_token_end() {
        assert_eq!(token("/todo", 3), None);
        assert_eq!(token("/todo rest", 5), Some((0..5, "todo".into())));
        assert_eq!(token("/todo", 0), None);
        assert_eq!(token("", 0), None);
    }

    #[test]
    fn long_queries_and_other_characters_end_it() {
        assert_eq!(token("/abcdefghijklmnop", 17).map(|t| t.1.len()), Some(16));
        assert_eq!(token("/abcdefghijklmnopq", 18), None);
        assert_eq!(token("/h-1", 4), None);
        assert_eq!(token("/đi", "/đi".len()), None);
    }

    #[test]
    fn multibyte_text_before_the_token_keeps_offsets_in_bytes() {
        let text = "Đi chợ /todo";
        let caret = text.len();
        assert_eq!(token(text, caret), Some((text.find('/').unwrap()..caret, "todo".into())));
        // A caret inside "Đ" is not a char boundary.
        assert_eq!(token(text, 1), None);
        assert_eq!(token("/x", 99), None);
    }

    #[test]
    fn note_link_tokens_run_from_the_double_bracket_to_the_caret() {
        let text = "xem [[Đi chợ";
        let found = find_note_link_token(text, text.len()).expect("token");
        assert_eq!((found.range, found.query.as_str()), ("xem ".len()..text.len(), "Đi chợ"));
        assert_eq!(find_note_link_token("[[", 2).map(|t| t.query), Some(String::new()));
        assert!(find_note_link_token("[[done]] after", 14).is_none());
        assert!(find_note_link_token("[[a\nb", 5).is_none());
        assert!(find_note_link_token("plain", 5).is_none());
    }

    #[test]
    fn note_links_round_trip() {
        assert_eq!(note_link(42, "Plan [v2]"), "[Plan \\[v2\\]](cast://note/42)");
        assert_eq!(note_link_target("cast://note/42"), Some(42));
        assert_eq!(note_link_target("https://a.b"), None);
        assert_eq!(note_link_target("cast://note/x"), None);
    }
}
