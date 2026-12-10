//! Splits a code block's text into coloured tokens: keywords, strings, comments, numbers… Fast and
//! forgiving: it reads one pass with no parser, never fails, and leaves what it does not know plain.

use std::ops::Range;

use super::code_grammar::{Grammar, Scanner, grammar};
use super::code_tokenizer_formats as formats;
use super::CodeLanguage;

/// What a [`CodeToken`] is, for its colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CodeTokenKind {
    Keyword,
    /// A type, class or (in CSS) a class or id selector.
    Type,
    /// A called function, macro or annotation.
    Function,
    String,
    Number,
    Comment,
    /// `true`, `null`, a symbol, an `ALL_CAPS` name.
    Constant,
    /// A field after `.`, a variable with a sigil, a key, an attribute.
    Property,
    /// A markup tag or a CSS element selector.
    Tag,
    /// A diff's added line.
    Inserted,
    /// A diff's removed line.
    Deleted,
}

/// A coloured byte range of the code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeToken {
    pub range: Range<usize>,
    pub kind: CodeTokenKind,
}

/// The tokens of `code` written in `language`, in order and not overlapping. Byte offsets into `code`,
/// on char boundaries.
pub fn code_tokens(language: CodeLanguage, code: &str) -> Vec<CodeToken> {
    let grammar = grammar(language);
    let mut out = Tokens(Vec::new());
    match grammar.scanner {
        Scanner::Code => scan_code(&grammar, code, 0, &mut out),
        Scanner::Markup => formats::scan_markup(code, &mut out),
        Scanner::Css => formats::scan_css(code, &mut out),
        Scanner::Json => formats::scan_json(code, &mut out),
        Scanner::Yaml => formats::scan_yaml(code, &mut out),
        Scanner::KeyValue => formats::scan_key_value(code, &mut out),
        Scanner::Diff => formats::scan_diff(code, &mut out),
        Scanner::Plain => {}
    }
    out.0
}

/// Collected tokens; empty ranges are dropped.
pub(super) struct Tokens(pub(super) Vec<CodeToken>);

impl Tokens {
    pub(super) fn push(&mut self, range: Range<usize>, kind: CodeTokenKind) {
        if range.start < range.end {
            self.0.push(CodeToken { range, kind });
        }
    }
}

/// The byte length of the char starting with `byte`.
pub(super) fn char_len(byte: u8) -> usize {
    match byte {
        0xF0.. => 4,
        0xE0.. => 3,
        0xC0.. => 2,
        _ => 1,
    }
}

/// The offset of the end of the line holding `at` (its `\n`, or the text's end).
pub(super) fn line_end(code: &str, at: usize) -> usize {
    code[at..].find('\n').map_or(code.len(), |newline| at + newline)
}

/// Where the string opened by the quote at `at` ends (after its closing quote; at the line's end when
/// it does not close and cannot span lines).
pub(super) fn string_end(bytes: &[u8], at: usize, quote: u8, multiline: bool) -> usize {
    let mut i = at + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            byte if byte == quote => return i + 1,
            b'\n' if !multiline => return i,
            byte => i += char_len(byte),
        }
    }
    bytes.len()
}

/// Where the number starting at `at` ends: digits, letters (hex, exponents, suffixes), `_` and a `.`
/// followed by a digit.
pub(super) fn number_end(bytes: &[u8], at: usize) -> usize {
    let mut i = at;
    while let Some(&byte) = bytes.get(i) {
        let decimal_point = byte == b'.' && bytes.get(i + 1).is_some_and(u8::is_ascii_digit);
        if !(byte.is_ascii_alphanumeric() || byte == b'_' || decimal_point) {
            break;
        }
        i += 1;
    }
    i
}

/// The last byte before `at` that is not a space or tab.
pub(super) fn previous_visible(bytes: &[u8], at: usize) -> Option<u8> {
    bytes[..at].iter().rev().copied().find(|byte| *byte != b' ' && *byte != b'\t')
}

/// The first byte from `at` on that is not a space or tab.
pub(super) fn next_visible(bytes: &[u8], at: usize) -> Option<u8> {
    bytes[at.min(bytes.len())..].iter().copied().find(|byte| *byte != b' ' && *byte != b'\t')
}

/// Whether only spaces and tabs come before `at` on its line.
pub(super) fn starts_line(bytes: &[u8], at: usize) -> bool {
    bytes[..at].iter().rev().take_while(|byte| **byte != b'\n').all(|byte| *byte == b' ' || *byte == b'\t')
}

/// Rust: whether the `'` at `at` opens a char literal (`'a'`, `'\n'`) rather than a lifetime.
fn is_char_literal(bytes: &[u8], at: usize) -> bool {
    match bytes.get(at + 1) {
        Some(b'\\') => true,
        Some(&byte) => bytes.get(at + 1 + char_len(byte)) == Some(&b'\''),
        None => false,
    }
}

/// The colour of identifier `word` that ends at `end`, or `None` to leave it plain.
fn classify(grammar: &Grammar, word: &str, bytes: &[u8], start: usize, end: usize) -> Option<CodeTokenKind> {
    use CodeTokenKind as K;
    if grammar.is_keyword(word) {
        return Some(K::Keyword);
    }
    if grammar.is_constant(word) {
        return Some(K::Constant);
    }
    if grammar.is_type(word) {
        return Some(K::Type);
    }
    if next_visible(bytes, end) == Some(b'(') {
        return Some(K::Function);
    }
    if previous_visible(bytes, start) == Some(b'.') && bytes.get(start.wrapping_sub(2)) != Some(&b'.') {
        return Some(K::Property);
    }
    let mut letters = word.bytes().filter(u8::is_ascii_alphabetic);
    let first_upper = word.as_bytes()[0].is_ascii_uppercase();
    if first_upper && word.len() > 1 && letters.all(|byte| byte.is_ascii_uppercase()) {
        return Some(K::Constant);
    }
    (grammar.capitalized_types && first_upper).then_some(K::Type)
}

/// Whether the `<` at `at` opens a JSX tag: a letter, `/` or `>` follows, and no name or bracket comes
/// right before it (that would be a comparison or a generic: `a<b`, `Array<T>`).
fn opens_jsx(grammar: &Grammar, bytes: &[u8], at: usize) -> bool {
    let next = bytes.get(at + 1).copied();
    let opens = next.is_some_and(|byte| byte.is_ascii_alphabetic() || byte == b'/' || byte == b'>');
    if !opens {
        return false;
    }
    if next == Some(b'/') {
        return true; // a closing tag
    }
    let end = at - bytes[..at].iter().rev().take_while(|byte| matches!(byte, b' ' | b'\t')).count();
    match end.checked_sub(1).map(|last| bytes[last]) {
        Some(b')' | b']') => false,
        // After a name only when it is a keyword: `return <div>`, not `a<b` or `Array<T>`.
        Some(byte) if grammar.is_ident(byte) => {
            let start = end - bytes[..end].iter().rev().take_while(|byte| grammar.is_ident(**byte)).count();
            std::str::from_utf8(&bytes[start..end]).is_ok_and(|word| grammar.is_keyword(word))
        }
        _ => true,
    }
}

/// A JSX tag at `at`: its name, attribute names and values, and `{…}` expressions read as code.
/// Returns where the tag ends.
fn scan_jsx_tag(grammar: &Grammar, code: &str, at: usize, out: &mut Tokens) -> usize {
    use CodeTokenKind as K;
    let bytes = code.as_bytes();
    let is_name = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_' | b':');
    let name = at + 1 + usize::from(bytes.get(at + 1) == Some(&b'/'));
    let mut i = name + bytes[name..].iter().take_while(|byte| is_name(**byte)).count();
    out.push(name..i, K::Tag);
    while i < bytes.len() && bytes[i] != b'>' {
        match bytes[i] {
            b'"' | b'\'' => {
                let end = string_end(bytes, i, bytes[i], true);
                out.push(i..end, K::String);
                i = end;
            }
            b'{' => {
                let mut depth = 0usize;
                let close = (i..bytes.len()).find(|&j| {
                    match bytes[j] {
                        b'{' => depth += 1,
                        b'}' => depth -= 1,
                        _ => {}
                    }
                    depth == 0
                });
                let close = close.unwrap_or(bytes.len());
                scan_code(grammar, &code[..close], i + 1, out);
                i = close + 1;
            }
            byte if is_name(byte) && !byte.is_ascii_digit() => {
                let end = i + bytes[i..].iter().take_while(|byte| is_name(**byte)).count();
                out.push(i..end, K::Property);
                i = end;
            }
            byte => i += char_len(byte),
        }
    }
    (i + 1).min(bytes.len())
}

/// The scanner of programming languages, from byte `start` of `code` to its end.
fn scan_code(grammar: &Grammar, code: &str, start: usize, out: &mut Tokens) {
    use CodeTokenKind as K;
    let bytes = code.as_bytes();
    let mut i = start;
    while i < bytes.len() {
        let byte = bytes[i];
        let rest = &code[i..];
        if byte.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if grammar.jsx && byte == b'<' && opens_jsx(grammar, bytes, i) {
            i = scan_jsx_tag(grammar, code, i, out);
            continue;
        }
        if let Some((open, close)) = grammar.block_comment.filter(|(open, _)| rest.starts_with(open)) {
            let end = rest[open.len()..].find(close).map_or(code.len(), |at| i + open.len() + at + close.len());
            out.push(i..end, K::Comment);
            i = end;
            continue;
        }
        let comment = grammar.line_comments.iter().any(|marker| rest.starts_with(marker));
        // `#` opens a comment only after a space ("$#", "a#b" and "${#x}" are not comments).
        let glued = i > 0 && byte == b'#' && !bytes[i - 1].is_ascii_whitespace();
        if comment && !glued {
            let end = line_end(code, i);
            out.push(i..end, K::Comment);
            i = end;
            continue;
        }
        if grammar.hash_directives && byte == b'#' && starts_line(bytes, i) {
            let end = i + 1 + bytes[i + 1..].iter().take_while(|byte| byte.is_ascii_alphabetic()).count();
            out.push(i..end, K::Keyword);
            i = end;
            continue;
        }
        if grammar.quotes.contains(&byte) {
            let triple = grammar.triple_quotes && rest.len() >= 3 && rest.as_bytes()[..3].iter().all(|b| *b == byte);
            let end = if triple {
                rest[3..].find(&rest[..3]).map_or(code.len(), |at| i + 3 + at + 3)
            } else if byte == b'\'' && grammar.rust_quirks && !is_char_literal(bytes, i) {
                // A lifetime: 'a, 'static.
                let end = i + 1 + grammar.ident_len(bytes, i + 1);
                out.push(i..end, K::Type);
                i = end.max(i + 1);
                continue;
            } else {
                string_end(bytes, i, byte, grammar.multiline_quotes.contains(&byte))
            };
            out.push(i..end, K::String);
            i = end;
            continue;
        }
        let after_word = i > 0 && grammar.is_ident(bytes[i - 1]);
        if !after_word && (byte.is_ascii_digit() || (byte == b'.' && bytes.get(i + 1).is_some_and(u8::is_ascii_digit)))
        {
            let end = number_end(bytes, i);
            out.push(i..end, K::Number);
            i = end;
            continue;
        }
        let sigil = grammar.sigils.iter().find(|(sigil, _)| *sigil == byte).map(|(_, kind)| *kind);
        if let Some(kind) = sigil.filter(|_| !after_word && (i == 0 || bytes[i - 1] != byte)) {
            let len = grammar.ident_len(bytes, i + 1);
            if len > 0 {
                out.push(i..i + 1 + len, kind);
                i += 1 + len;
                continue;
            }
        }
        let len = grammar.ident_len(bytes, i);
        if len > 0 {
            let end = i + len;
            let macro_call = grammar.rust_quirks
                && bytes.get(end) == Some(&b'!')
                && matches!(bytes.get(end + 1), Some(b'(' | b'[' | b'{'));
            if macro_call {
                out.push(i..end + 1, K::Function);
            } else if let Some(kind) = classify(grammar, &code[i..end], bytes, i, end) {
                out.push(i..end, kind);
            }
            i = end;
            continue;
        }
        i += char_len(byte);
    }
}

#[cfg(test)]
#[path = "code_tokenizer_tests.rs"]
mod tests;
