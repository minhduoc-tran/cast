//! What keys do to a note's text beyond putting letters in it: pairs that close themselves, bold and
//! links, moving and doubling lines, comments in code, ticking to-dos. Pure: text and selection in, a
//! [`TextEdit`] out.

mod inline_format;
mod line_commands;
mod line_format;
mod table_edit;
mod typed_pairs;
mod typed_tags;

use std::ops::Range;

use crate::code_syntax::FencedBlock;

pub use inline_format::{InlineFormat, paste_link, toggle_format, wrap_link};
pub use line_commands::{duplicate_lines, move_lines, open_code_line_below, toggle_comment, toggle_tasks};
pub use line_format::{LineFormat, has_line_format, toggle_line_format};
pub use table_edit::{TableEdit, TableState, edit_table, table_state};
pub use typed_pairs::{backspace_edit, typed_edit};

/// What a key does: replace `range` with `text`, then select `selection` (a caret when empty), in byte
/// offsets of the new text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEdit {
    pub range: Range<usize>,
    pub text: String,
    pub selection: Range<usize>,
}

impl TextEdit {
    fn caret(range: Range<usize>, text: impl Into<String>, caret: usize) -> Self {
        Self { range, text: text.into(), selection: caret..caret }
    }
}

/// Whether `selection` can be used to slice `text`.
fn is_valid(text: &str, selection: &Range<usize>) -> bool {
    selection.start <= selection.end && text.is_char_boundary(selection.start) && text.is_char_boundary(selection.end)
}

/// Whether the line at `at` is code or one of its fences.
fn in_fence(blocks: &[FencedBlock], at: usize) -> bool {
    blocks.iter().any(|block| block.start <= at && at <= block.body.end)
}

/// The whole lines `selection` touches, without the last one's newline. A selection ending at a
/// line's start does not take that line.
fn lines_of(text: &str, selection: &Range<usize>) -> Range<usize> {
    let start = line_start(text, selection.start);
    let end = if selection.end > start && !selection.is_empty() && text[..selection.end].ends_with('\n') {
        selection.end - 1
    } else {
        selection.end
    };
    start..text[end..].find('\n').map_or(text.len(), |newline| end + newline)
}

fn line_start(text: &str, at: usize) -> usize {
    text[..at].rfind('\n').map_or(0, |newline| newline + 1)
}

/// Runs `edit` on text with the selection marked by `|` (one: a caret; two: its ends) and marks the
/// result the same way.
#[cfg(test)]
fn apply_marked(marked: &str, edit: impl FnOnce(&str, Range<usize>) -> Option<TextEdit>) -> Option<String> {
    let start = marked.find('|').unwrap();
    let rest = marked.replacen('|', "", 1);
    let (text, end) = match rest.find('|') {
        Some(end) => (rest.replacen('|', "", 1), end),
        None => (rest, start),
    };
    let edit = edit(&text, start..end)?;
    let mut new = text;
    new.replace_range(edit.range, &edit.text);
    new.insert(edit.selection.end, '|');
    if !edit.selection.is_empty() {
        new.insert(edit.selection.start, '|');
    }
    Some(new)
}
