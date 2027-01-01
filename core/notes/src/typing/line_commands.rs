//! Keys that act on whole lines: move them (⌥↑ ⌥↓), double them (⌘⇧D), comment code (⌘/), and ⌘Enter,
//! which ticks to-dos, or in code starts a line below.

use std::ops::Range;

use super::{TextEdit, is_valid, lines_of};
use crate::code_syntax::{block_at, code_comment, continue_code_indent};
use crate::list_continuation::{prefix_len, task_box};
use crate::toggle_task;

/// Swaps the selected lines with the one below (`down`) or above. `None` at the note's edge.
pub fn move_lines(text: &str, selection: Range<usize>, down: bool) -> Option<TextEdit> {
    if !is_valid(text, &selection) {
        return None;
    }
    let lines = lines_of(text, &selection);
    let moved = &text[lines.clone()];
    if down {
        let below = lines.end + 1;
        let end = text.get(below..)?.find('\n').map_or(text.len(), |newline| below + newline);
        let other = &text[below..end];
        let shift = other.len() + 1;
        Some(TextEdit {
            range: lines.start..end,
            text: format!("{other}\n{moved}"),
            // A selection that ran to the next line's start must not run past the moved text.
            selection: selection.start + shift..(selection.end + shift).min(lines.end + shift),
        })
    } else {
        let above = text[..lines.start.checked_sub(1)?].rfind('\n').map_or(0, |newline| newline + 1);
        let other = &text[above..lines.start - 1];
        let shift = other.len() + 1;
        Some(TextEdit {
            range: above..lines.end,
            text: format!("{moved}\n{other}"),
            selection: selection.start - shift..selection.end - shift,
        })
    }
}

/// Copies the selected lines below themselves; the copy takes the caret.
pub fn duplicate_lines(text: &str, selection: Range<usize>) -> Option<TextEdit> {
    if !is_valid(text, &selection) {
        return None;
    }
    let lines = lines_of(text, &selection);
    let copy = format!("\n{}", &text[lines.clone()]);
    let shift = copy.len();
    Some(TextEdit {
        range: lines.end..lines.end,
        text: copy,
        selection: selection.start + shift..(selection.end + shift).min(lines.end + shift),
    })
}

/// Comments the selected lines of a code block out, or back in when they all are. `None` outside code
/// and in languages without comments (JSON).
pub fn toggle_comment(text: &str, selection: Range<usize>) -> Option<TextEdit> {
    if !is_valid(text, &selection) {
        return None;
    }
    let (open, close) = code_comment(block_at(text, selection.start)?.language?)?;
    let lines: Vec<&str> = text[lines_of(text, &selection)].split('\n').collect();
    let code = |line: &&str| !line.trim().is_empty();
    let commented = |line: &str| line.trim().starts_with(open) && line.trim_end().ends_with(close);
    let remove = lines.iter().filter(|line| code(line)).all(|line| commented(line));
    // Every mark in one column, the leftmost line's.
    let column = lines.iter().filter(|line| code(line)).map(|line| indent(line)).min()?;
    map_lines(text, selection, |line| {
        if line.trim().is_empty() {
            return None;
        }
        if remove {
            let at = indent(line);
            let after = at + open.len();
            let space = usize::from(line[after..].starts_with(' '));
            let mut body = &line[after + space..];
            if !close.is_empty() {
                body = body.trim_end().strip_suffix(close)?;
                body = body.strip_suffix(' ').unwrap_or(body);
            }
            return Some(LineChange { at, removed: open.len() + space, inserted: 0, line: format!("{}{body}", &line[..at]) });
        }
        let end = if close.is_empty() { String::new() } else { format!(" {close}") };
        let new = format!("{}{open} {}{end}", &line[..column], &line[column..]);
        Some(LineChange { at: column, removed: 0, inserted: open.len() + 1, line: new })
    })
}

/// Ticks or unticks the selected to-dos (all alike: the first says which way). Other lines become one.
pub fn toggle_tasks(text: &str, selection: Range<usize>) -> Option<TextEdit> {
    if !is_valid(text, &selection) || block_at(text, selection.start).is_some() {
        return None;
    }
    let lines = &text[lines_of(text, &selection)];
    let is_done = |line: &str, at: usize| !line[at..].starts_with("[ ]");
    let first = lines.split('\n').find_map(|line| task_box(line).map(|at| is_done(line, at)));
    let single = !lines.contains('\n');
    map_lines(text, selection, |line| {
        if let Some(at) = task_box(line) {
            let (range, mark) = toggle_task(line, at).filter(|_| first == Some(is_done(line, at)))?;
            let mut new = line.to_owned();
            new.replace_range(range, mark);
            return Some(LineChange { at, removed: 0, inserted: 0, line: new });
        }
        if first.is_some() || (line.trim().is_empty() && !single) {
            return None;
        }
        // A list item gets a box, a plain line the whole marker.
        let at = prefix_len(line).max(indent(line));
        let is_item = line[..at].trim_end().ends_with(|c: char| c != '>');
        let marker = if is_item { "[ ] " } else { "- [ ] " };
        let new = format!("{}{marker}{}", &line[..at], &line[at..]);
        Some(LineChange { at, removed: 0, inserted: marker.len(), line: new })
    })
}

/// ⌘Enter in code: a new line under this one, wherever the caret is on it.
pub fn open_code_line_below(text: &str, caret: usize) -> Option<TextEdit> {
    if !text.is_char_boundary(caret) {
        return None;
    }
    block_at(text, caret)?;
    let end = lines_of(text, &(caret..caret)).end;
    Some(match continue_code_indent(text, end) {
        Some(edit) => TextEdit::caret(edit.range, edit.text, edit.caret),
        None => TextEdit::caret(end..end, "\n", end + 1),
    })
}

fn indent(line: &str) -> usize {
    line.bytes().take_while(|byte| matches!(byte, b' ' | b'\t')).count()
}

/// A rewritten line: `removed` bytes at `at` gave way to `inserted` ones.
pub(super) struct LineChange {
    pub at: usize,
    pub removed: usize,
    pub inserted: usize,
    pub line: String,
}

/// Rewrites each selected line (`None`: it stays); the selection keeps to the same letters.
pub(super) fn map_lines(
    text: &str, selection: Range<usize>, mut edit: impl FnMut(&str) -> Option<LineChange>,
) -> Option<TextEdit> {
    let lines = lines_of(text, &selection);
    let mut new = String::new();
    let (mut start, mut end) = (selection.start, selection.end);
    let mut old_start = lines.start;
    for (index, line) in text[lines.clone()].split('\n').enumerate() {
        if index > 0 {
            new.push('\n');
        }
        let new_start = lines.start + new.len();
        let change = edit(line).unwrap_or_else(|| LineChange { at: 0, removed: 0, inserted: 0, line: line.to_owned() });
        for (old, placed) in [(selection.start, &mut start), (selection.end, &mut end)] {
            if (old_start..=old_start + line.len()).contains(&old) {
                let offset = old - old_start;
                let moved = if offset < change.at {
                    offset
                } else {
                    offset.saturating_sub(change.removed).max(change.at) + change.inserted
                };
                *placed = new_start + moved.min(change.line.len());
            }
        }
        new.push_str(&change.line);
        old_start += line.len() + 1;
    }
    if new == text[lines.clone()] {
        return None;
    }
    // It ended at the start of the line after.
    if selection.end > lines.end {
        end = lines.start + new.len();
    }
    Some(TextEdit { range: lines, text: new, selection: start.min(end)..end })
}

#[cfg(test)]
#[path = "line_commands_tests.rs"]
mod tests;
