//! ⌘B, ⌘I and friends: put a Markdown mark around the selection or the word at the caret, or take it
//! off. ⌘K and a pasted address make links.

use std::ops::Range;

use super::line_format::marks_len;
use super::table_edit::word_cells;
use super::{TextEdit, in_fence, is_valid, line_start};
use crate::code_syntax::{block_at, fenced_blocks};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InlineFormat {
    Bold,
    Italic,
    Strike,
    Code,
}

impl InlineFormat {
    fn mark(self) -> &'static str {
        match self {
            Self::Bold => "**",
            Self::Italic => "*",
            Self::Strike => "~~",
            Self::Code => "`",
        }
    }

    /// Whether a run of `count` of the mark's characters holds this mark: `***` is bold and italic,
    /// `**` is not italic.
    fn is_in_run(self, count: usize) -> bool {
        match self {
            Self::Italic => count % 2 == 1,
            Self::Code => count == 1,
            Self::Bold | Self::Strike => count >= 2,
        }
    }

    fn ends(self, text: &str) -> bool {
        let mark = self.mark().as_bytes()[0];
        self.is_in_run(text.bytes().rev().take_while(|&byte| byte == mark).count())
    }

    fn starts(self, text: &str) -> bool {
        let mark = self.mark().as_bytes()[0];
        self.is_in_run(text.bytes().take_while(|&byte| byte == mark).count())
    }

    /// `part` with its marks inside it: `**a**`.
    fn wraps(self, part: &str) -> bool {
        part.len() > 2 * self.mark().len() && self.starts(part) && self.ends(part)
    }
}

/// The edit that turns `format` on or off, or `None` in a code block (where marks are just text).
pub fn toggle_format(text: &str, selection: Range<usize>, format: InlineFormat) -> Option<TextEdit> {
    if !is_valid(text, &selection) || block_at(text, selection.start).is_some() {
        return None;
    }
    if selection.is_empty() {
        return Some(toggle_at_caret(text, selection.start, format));
    }
    let mark = format.mark();
    let inner = trimmed(text, selection);
    if inner.is_empty() {
        return None;
    }
    if format.ends(&text[..inner.start]) && format.starts(&text[inner.end..]) {
        return Some(unwrap(text, inner.clone(), inner, mark));
    }
    // Each line takes its own marks, after its list, quote or heading marker; in a table, each cell.
    let blocks = fenced_blocks(text);
    let mut parts = Vec::new();
    let mut start = inner.start;
    for line in text[inner.clone()].split('\n') {
        let end = start + line.len();
        if !in_fence(&blocks, start) {
            let skip = if line_start(text, start) == start { marks_len(line) } else { 0 };
            let whole = vec![start + skip..end];
            for cell in word_cells(text, start).unwrap_or(whole) {
                let (from, to) = (cell.start.max(start), cell.end.min(end));
                let part = if from < to { trimmed(text, from..to) } else { from..from };
                if !part.is_empty() {
                    parts.push(part);
                }
            }
        }
        start = end + 1;
    }
    if parts.is_empty() {
        return None;
    }
    let remove = parts.iter().all(|part| format.wraps(&text[part.clone()]));
    let mut new = String::new();
    let mut done = inner.start;
    for part in &parts {
        let body = &text[part.clone()];
        new.push_str(&text[done..part.start]);
        if remove {
            new.push_str(&body[mark.len()..body.len() - mark.len()]);
        } else if format.wraps(body) {
            new.push_str(body);
        } else {
            new.push_str(&format!("{mark}{body}{mark}"));
        }
        done = part.end;
    }
    new.push_str(&text[done..inner.end]);
    // One part: its words stay selected, so another format can follow; else everything.
    let selection = match parts.as_slice() {
        [part] if !remove && *part == inner => inner.start + mark.len()..inner.end + mark.len(),
        _ => inner.start..inner.start + new.len(),
    };
    Some(TextEdit { range: inner, text: new, selection })
}

fn toggle_at_caret(text: &str, caret: usize, format: InlineFormat) -> TextEdit {
    let mark = format.mark();
    let (before, after) = (&text[..caret], &text[caret..]);
    let letter = |c: &char| c.is_alphanumeric() || *c == '_';
    let start = caret - before.chars().rev().take_while(letter).map(char::len_utf8).sum::<usize>();
    let end = caret + after.chars().take_while(letter).map(char::len_utf8).sum::<usize>();
    if start == end {
        // An empty pair, one key press ago.
        if before.ends_with(mark) && after.starts_with(mark) && format.ends(before) && format.starts(after) {
            return TextEdit::caret(caret - mark.len()..caret + mark.len(), "", caret - mark.len());
        }
        if !after.starts_with(mark) {
            return TextEdit::caret(caret..caret, format!("{mark}{mark}"), caret + mark.len());
        }
    }
    // Done typing inside the marks: the same key again leaves them.
    if caret == end && format.starts(after) {
        return TextEdit::caret(caret..caret, "", caret + mark.len());
    }
    if format.ends(&text[..start]) && format.starts(&text[end..]) {
        return unwrap(text, start..end, caret..caret, mark);
    }
    let word = &text[start..end];
    TextEdit::caret(start..end, format!("{mark}{word}{mark}"), caret + mark.len())
}

/// Takes the marks around `inner` away.
fn unwrap(text: &str, inner: Range<usize>, selection: Range<usize>, mark: &str) -> TextEdit {
    TextEdit {
        range: inner.start - mark.len()..inner.end + mark.len(),
        text: text[inner].to_owned(),
        selection: selection.start - mark.len()..selection.end - mark.len(),
    }
}

/// `range` without the spaces at its ends (a mark next to a space is not one).
fn trimmed(text: &str, range: Range<usize>) -> Range<usize> {
    let part = &text[range.clone()];
    let start = range.start + (part.len() - part.trim_start().len());
    start..(start + part.trim().len())
}

/// ⌘K: a link of the selection, the caret where the missing half goes.
pub fn wrap_link(text: &str, selection: Range<usize>) -> Option<TextEdit> {
    if !is_valid(text, &selection) || block_at(text, selection.start).is_some() || text[selection.clone()].contains('\n') {
        return None;
    }
    let inner = trimmed(text, selection);
    // Not over the line between two cells.
    if word_cells(text, inner.start).is_some_and(|cells| !cells.iter().any(|cell| cell.start <= inner.start && inner.end <= cell.end)) {
        return None;
    }
    let chosen = &text[inner.clone()];
    let (link, caret) = if chosen.is_empty() || is_address(chosen) {
        (format!("[]({chosen})"), 1)
    } else {
        (format!("[{chosen}]()"), chosen.len() + 3)
    };
    let caret = inner.start + caret;
    Some(TextEdit::caret(inner, link, caret))
}

/// An address pasted over selected words links them, instead of replacing them.
pub fn paste_link(text: &str, selection: Range<usize>, pasted: &str) -> Option<TextEdit> {
    let address = pasted.trim();
    if !is_valid(text, &selection) || !is_address(address) || block_at(text, selection.start).is_some() {
        return None;
    }
    let inner = trimmed(text, selection);
    let chosen = &text[inner.clone()];
    // Selected inside a link's `(…)`, it is the address being replaced.
    let replaces = text[..inner.start].ends_with("](") || is_address(chosen);
    if chosen.is_empty() || chosen.contains(['\n', '[', ']']) || replaces {
        return None;
    }
    let link = format!("[{chosen}]({address})");
    let caret = inner.start + link.len();
    Some(TextEdit::caret(inner, link, caret))
}

fn is_address(text: &str) -> bool {
    let known = ["https://", "http://", "mailto:"].iter().any(|scheme| {
        text.get(..scheme.len()).is_some_and(|start| start.eq_ignore_ascii_case(scheme)) && text.len() > scheme.len()
    });
    known && !text.contains(|c: char| c.is_whitespace() || matches!(c, '<' | '>'))
}

#[cfg(test)]
#[path = "inline_format_tests.rs"]
mod tests;
