//! Brackets and quotes that close themselves: typing an opener adds its closer, typing the closer steps
//! over it, ⌫ between the two takes both, and typing one over a selection wraps it. In a code block a
//! closer typed first on its line also lines up with the line that opened it.

use std::ops::Range;

use super::typed_tags::close_tag;
use super::{TextEdit, is_valid, line_start};
use crate::code_syntax::{CodeLanguage, CodeTokenKind, FencedBlock, block_at, code_indent_at, code_quotes, code_tokens};

const BRACKETS: [(char, char); 3] = [('(', ')'), ('[', ']'), ('{', '}')];
/// Marks that wrap a selection outside code (`*` twice makes bold).
const PROSE_WRAPS: [char; 5] = ['*', '_', '~', '`', '"'];

fn closer_of(opener: char) -> Option<char> {
    BRACKETS.iter().find(|(open, _)| *open == opener).map(|(_, close)| *close)
}

fn opener_of(closer: char) -> Option<char> {
    BRACKETS.iter().find(|(_, close)| *close == closer).map(|(open, _)| *open)
}

/// The edit for typing `typed` over `selection`, or `None` when it should just be typed.
pub fn typed_edit(text: &str, selection: Range<usize>, typed: char) -> Option<TextEdit> {
    // Most keys are letters: they must cost nothing.
    if !typed.is_ascii_punctuation() || !is_valid(text, &selection) {
        return None;
    }
    let block = block_at(text, selection.start);
    let is_quote = match &block {
        Some(block) => block.language.map_or(b"\"'".as_slice(), code_quotes).contains(&(typed as u8)),
        None => matches!(typed, '"' | '`'),
    };
    if !selection.is_empty() {
        return wrap(text, selection, typed, block.is_some(), is_quote);
    }
    let caret = selection.start;
    let next = text[caret..].chars().next();
    if is_quote {
        if next == Some(typed) {
            return Some(TextEdit::caret(caret..caret, "", caret + 1));
        }
        return quote_opens(text, caret, typed, block.as_ref())
            .then(|| TextEdit::caret(caret..caret, format!("{typed}{typed}"), caret + 1));
    }
    if let Some(opener) = opener_of(typed) {
        if next == Some(typed) && closes_line_pair(text, caret, opener, typed) {
            return Some(TextEdit::caret(caret..caret, "", caret + 1));
        }
        return block.and_then(|block| line_up_closer(text, &block, caret, opener, typed));
    }
    if let Some(closer) = closer_of(typed) {
        // `[` starts to-dos and note links outside code, which write their own ending.
        let pairs = (block.is_some() || typed != '[') && next.is_none_or(ends_a_pair);
        return pairs.then(|| TextEdit::caret(caret..caret, format!("{typed}{closer}"), caret + 1));
    }
    let block = block.filter(|_| typed == '>')?;
    close_tag(&text[block.body.start..caret], block.language?)
        .map(|tag| TextEdit::caret(caret..caret, format!(">{tag}"), caret + 1))
}

/// What may follow the caret for an opener to be closed: `foo|bar` is left alone.
fn ends_a_pair(next: char) -> bool {
    next.is_whitespace() || matches!(next, ')' | ']' | '}' | ',' | ';' | ':' | '.' | '<' | '"' | '\'' | '`')
}

fn wrap(text: &str, selection: Range<usize>, typed: char, in_code: bool, is_quote: bool) -> Option<TextEdit> {
    let inner = &text[selection.clone()];
    let closer = match closer_of(typed) {
        Some(closer) => closer,
        None if is_quote || (!in_code && PROSE_WRAPS.contains(&typed)) => typed,
        None => return None,
    };
    // A Markdown mark does not reach over a line break.
    if closer == typed && inner.contains('\n') {
        return None;
    }
    let text = format!("{typed}{inner}{closer}");
    Some(TextEdit { selection: selection.start + 1..selection.end + 1, range: selection, text })
}

/// Whether a quote typed at `caret` starts a string (and is not an apostrophe, an escape, a closing
/// quote or part of a longer run such as ``` or """).
fn quote_opens(text: &str, caret: usize, quote: char, block: Option<&FencedBlock>) -> bool {
    let previous = text[line_start(text, caret)..caret].chars().next_back();
    let glued = previous.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '\\' || c == quote);
    if glued || !text[caret..].chars().next().is_none_or(ends_a_pair) {
        return false;
    }
    let Some(block) = block else {
        return true;
    };
    let Some(language) = block.language else {
        return true;
    };
    // `'a` is a lifetime.
    if language == CodeLanguage::Rust && quote == '\'' {
        return false;
    }
    let code = &text[block.body.start..caret];
    !code_tokens(language, code).last().is_some_and(|token| {
        matches!(token.kind, CodeTokenKind::Comment | CodeTokenKind::String) && token.range.end == code.len()
    })
}

/// Whether the closer after the caret already ends what the line opened: `(a|)` is stepped over,
/// `((a|)` still needs one.
fn closes_line_pair(text: &str, caret: usize, opener: char, closer: char) -> bool {
    let mut open = 0usize;
    for c in text[line_start(text, caret)..caret].chars() {
        if c == opener {
            open += 1;
        } else if c == closer {
            open = open.saturating_sub(1);
        }
    }
    open <= text[caret..].chars().take_while(|&c| c == closer).count()
}

/// A closer typed on a line of spaces: it goes to the indent of the line with its opener.
fn line_up_closer(text: &str, block: &FencedBlock, caret: usize, opener: char, closer: char) -> Option<TextEdit> {
    let start = line_start(text, caret).max(block.body.start);
    let typed_indent = &text[start..caret];
    if typed_indent.is_empty() || !typed_indent.chars().all(|c| c == ' ' || c == '\t') {
        return None;
    }
    let mut depth = 0usize;
    let above = &text[block.body.start..start];
    let opened_at = above.char_indices().rev().find_map(|(at, c)| {
        if c == closer {
            depth += 1;
        } else if c == opener {
            if depth == 0 {
                return Some(at);
            }
            depth -= 1;
        }
        None
    })?;
    let line = &above[line_start(above, opened_at)..];
    let indent: String = line.chars().take_while(|c| *c == ' ' || *c == '\t').collect();
    (indent != typed_indent).then(|| {
        let caret = start + indent.len() + 1;
        TextEdit::caret(start..start + typed_indent.len(), format!("{indent}{closer}"), caret)
    })
}

/// The edit for ⌫ at `caret`, or `None` when it should just delete a letter: an empty pair goes whole,
/// and in code the spaces before the first word go one indent at a time.
pub fn backspace_edit(text: &str, caret: usize) -> Option<TextEdit> {
    if !text.is_char_boundary(caret) {
        return None;
    }
    let (previous, next) = (text[..caret].chars().next_back()?, text[caret..].chars().next());
    let in_code = block_at(text, caret).is_some();
    let is_pair = match closer_of(previous) {
        Some(closer) => next == Some(closer),
        // Not one half of a ``` fence.
        None => {
            matches!(previous, '"' | '`' | '\'')
                && next == Some(previous)
                && !text[..caret - 1].ends_with(previous)
                && !text[caret + 1..].starts_with(previous)
        }
    };
    if is_pair {
        return Some(TextEdit::caret(caret - 1..caret + 1, "", caret - 1));
    }
    let start = line_start(text, caret);
    let spaces = caret - start;
    if !in_code || spaces < 2 || !text[start..caret].bytes().all(|byte| byte == b' ') {
        return None;
    }
    let unit = code_indent_at(text, caret).unwrap_or(4);
    let keep = start + (spaces - 1) / unit * unit;
    Some(TextEdit::caret(keep..caret, "", keep))
}

#[cfg(test)]
#[path = "typed_pairs_tests.rs"]
mod tests;
