//! Tab and Shift+Tab in the note's text. On a list item they nest it under the item above (or move it
//! out to its parent's level), so the Markdown stays a valid nested list; elsewhere Tab inserts spaces
//! to the next tab stop and Shift+Tab takes them away. A selection indents every line it touches.

use std::ops::Range;

use crate::code_syntax::{block_at, code_indent_at};
use crate::list_continuation::list_marker;

/// Spaces per level outside code blocks (code blocks use their language's).
const INDENT: usize = 4;

/// What Tab does: replace `range` with `text`, then select `selection` (a caret when empty), in byte
/// offsets of the new text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndentEdit {
    pub range: Range<usize>,
    pub text: String,
    pub selection: Range<usize>,
}

/// Leading spaces and tabs of `line`, in bytes.
fn lead(line: &str) -> usize {
    line.bytes().take_while(|byte| matches!(byte, b' ' | b'\t')).count()
}

/// The width of `line`'s list marker with its space (`- ` is 2, `10. ` is 4), if it is a list item.
fn marker_width(line: &str) -> Option<usize> {
    list_marker(&line[lead(line)..]).map(|len| len + 1)
}

/// The indent Tab (or Shift+Tab with `out`) gives the list item at `index` of `lines`: one level under
/// the item above at its level, or its parent's level. `None` when it cannot move.
fn list_target(lines: &[&str], index: usize, out: bool) -> Option<usize> {
    let line = lines[index];
    marker_width(line)?;
    let indent = lead(line);
    for above in lines[..index].iter().rev().filter(|above| !above.trim().is_empty()) {
        let above_indent = lead(above);
        match marker_width(above) {
            Some(above_width) if !out && above_indent == indent => return Some(indent + above_width),
            Some(_) if out && above_indent < indent => return Some(above_indent),
            Some(_) if above_indent < indent => break,
            // A paragraph at or left of the item: the list starts below it.
            None if above_indent <= indent => break,
            _ => {}
        }
    }
    // No item above at its level: the first item cannot nest (more indent would make it a paragraph's
    // continuation or code); Shift+Tab takes it to the margin.
    (out && indent > 0).then_some(0)
}

/// The edit for Tab (`out`: Shift+Tab) with `selection` in `text`, or `None` when nothing changes.
pub fn indent_lines(text: &str, selection: Range<usize>, out: bool) -> Option<IndentEdit> {
    let valid = selection.start <= selection.end && selection.end <= text.len();
    if !valid || !text.is_char_boundary(selection.start) || !text.is_char_boundary(selection.end) {
        return None;
    }
    let first = text[..selection.start].rfind('\n').map_or(0, |newline| newline + 1);
    // A selection ending at a line's start does not take that line.
    let end = if selection.end > first && text[..selection.end].ends_with('\n') { selection.end - 1 } else { selection.end };
    let last = text[end..].find('\n').map_or(text.len(), |newline| end + newline);
    let in_code = block_at(text, selection.start).is_some();
    let unit = code_indent_at(text, selection.start).unwrap_or(INDENT);

    // A caret off a list item: spaces to the next tab stop.
    let is_list = !in_code && marker_width(&text[first..last]).is_some();
    if selection.is_empty() && !out && !is_list {
        let column = text[first..selection.start].chars().count();
        let spaces = " ".repeat(unit - column % unit);
        let caret = selection.start + spaces.len();
        return Some(IndentEdit { range: selection.clone(), text: spaces, selection: caret..caret });
    }

    let all: Vec<&str> = text[..last].split('\n').collect();
    let first_index = text[..first].matches('\n').count();
    let delta: isize = if is_list {
        let target = list_target(&all, first_index, out)?;
        target as isize - lead(all[first_index]) as isize
    } else if out {
        -(unit as isize)
    } else {
        unit as isize
    };

    // Each line's new text, and its old and new leading whitespace.
    let mut new_text = String::with_capacity(last - first + 16);
    let mut leads = Vec::new();
    for (i, line) in all[first_index..].iter().enumerate() {
        if i > 0 {
            new_text.push('\n');
        }
        let old = lead(line);
        let new = if line.trim().is_empty() { old } else { old.saturating_add_signed(delta.max(-(old as isize))) };
        if new >= old {
            new_text.push_str(&" ".repeat(new - old));
            new_text.push_str(line);
        } else {
            new_text.push_str(&line[old - new..]);
        }
        leads.push((line.len(), old, new));
    }
    if new_text == text[first..last] {
        return None;
    }

    // Where an old offset lands in the new text.
    let map = |at: usize| {
        let (mut old_start, mut new_start) = (first, first);
        for &(len, old, new) in &leads {
            if at <= old_start + len {
                let offset = at - old_start;
                return new_start + if offset >= old { offset - old + new } else { offset.min(new) };
            }
            old_start += len + 1;
            new_start += len - old + new + 1;
        }
        new_start
    };
    Some(IndentEdit { range: first..last, text: new_text, selection: map(selection.start)..map(selection.end) })
}

#[cfg(test)]
#[path = "line_indent_tests.rs"]
mod tests;
