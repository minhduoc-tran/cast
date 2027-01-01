//! What kind of line the selected ones are: headings, lists, to-dos, quotes, switched on and off.

use std::collections::BTreeMap;
use std::ops::Range;

use super::line_commands::{LineChange, map_lines};
use super::table_edit::table_at;
use super::{TextEdit, in_fence, is_valid, lines_of};
use crate::code_syntax::fenced_blocks;
use crate::list_continuation::list_marker;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineFormat {
    /// 1 to 6.
    Heading(u8),
    Bullet,
    Numbered,
    Todo,
    Quote,
}

/// What stands before a line's words.
struct Marks {
    /// Bytes of indent and `>`s.
    lead: usize,
    /// Bytes up to the words.
    len: usize,
    /// A heading or list, if it is one.
    kind: Option<LineFormat>,
}

impl Marks {
    fn read(line: &str) -> Self {
        let spaces = |at: usize| line[at..].bytes().take_while(|byte| matches!(byte, b' ' | b'\t')).count();
        let mut lead = spaces(0);
        while line[lead..].starts_with('>') {
            lead += 1;
            lead += spaces(lead);
        }
        let rest = &line[lead..];
        if let Some(marker) = list_marker(rest) {
            let after = &rest[marker + 1..];
            let has_box = ["[ ] ", "[x] ", "[X] "].iter().any(|task| after.starts_with(task));
            let kind = if has_box {
                LineFormat::Todo
            } else if rest.as_bytes()[0].is_ascii_digit() {
                LineFormat::Numbered
            } else {
                LineFormat::Bullet
            };
            return Self { lead, len: lead + marker + 1 + if has_box { 4 } else { 0 }, kind: Some(kind) };
        }
        let level = rest.bytes().take_while(|byte| *byte == b'#').count();
        if (1..=6).contains(&level) && rest[level..].starts_with(' ') {
            let len = lead + level + spaces(lead + level);
            return Self { lead, len, kind: Some(LineFormat::Heading(level as u8)) };
        }
        Self { lead, len: lead, kind: None }
    }
}

/// Bytes before `line`'s words: its indent, quotes, and list or heading mark.
pub(super) fn marks_len(line: &str) -> usize {
    Marks::read(line).len
}

fn is(line: &str, format: LineFormat) -> bool {
    match format {
        LineFormat::Quote => line.trim_start().starts_with('>'),
        _ => Marks::read(line).kind == Some(format),
    }
}

/// The selected lines that can take a format, with where each starts: not blank ones, unless there is
/// only one, and not code.
fn formattable<'a>(text: &'a str, selection: &Range<usize>) -> Vec<(usize, &'a str)> {
    let lines = lines_of(text, selection);
    let blocks = fenced_blocks(text);
    let is_single = !text[lines.clone()].contains('\n');
    let mut start = lines.start;
    let mut found = Vec::new();
    for line in text[lines].split('\n') {
        if (is_single || !line.trim().is_empty()) && !in_fence(&blocks, start) {
            found.push((start, line));
        }
        start += line.len() + 1;
    }
    found
}

/// Whether every selected line has `format`.
pub fn has_line_format(text: &str, selection: Range<usize>, format: LineFormat) -> bool {
    is_valid(text, &selection) && {
        let lines = formattable(text, &selection);
        !lines.is_empty() && lines.iter().all(|(_, line)| is(line, format))
    }
}

/// Gives the selected lines `format`, or takes it off when they all have it. A heading or list takes
/// the place of another. `None` in a table and in code, which have no such lines.
pub fn toggle_line_format(text: &str, selection: Range<usize>, format: LineFormat) -> Option<TextEdit> {
    if !is_valid(text, &selection) {
        return None;
    }
    let lines = formattable(text, &selection);
    if lines.is_empty() || lines.iter().any(|(start, _)| table_at(text, *start).is_some()) {
        return None;
    }
    let remove = lines.iter().all(|(_, line)| is(line, format));
    let first = lines_of(text, &selection).start;
    let (mut start, mut next) = (first, first);
    // How many numbered lines there are so far at each indent.
    let mut numbers = BTreeMap::<usize, usize>::new();
    map_lines(text, selection, |line| {
        (start, next) = (next, next + line.len() + 1);
        let takes_it = lines.binary_search_by_key(&start, |(at, _)| *at).is_ok();
        if format == LineFormat::Quote {
            let at = line.bytes().take_while(|byte| matches!(byte, b' ' | b'\t')).count();
            if remove {
                let removed = line[at..].strip_prefix('>').map(|rest| 1 + usize::from(rest.starts_with(' ')))?;
                return Some(change(line, at..at + removed, ""));
            }
            // A blank line between two quoted ones would part them.
            let is_gap = line.trim().is_empty() && lines.first()?.0 < start && start < lines.last()?.0;
            return (takes_it || is_gap).then(|| change(line, 0..0, if is_gap { ">" } else { "> " }));
        }
        if !takes_it {
            return None;
        }
        let marks = Marks::read(line);
        if remove {
            return Some(change(line, marks.lead..marks.len, ""));
        }
        let mark = match format {
            LineFormat::Heading(level) => format!("{} ", "#".repeat(usize::from(level.clamp(1, 6)))),
            LineFormat::Bullet => "- ".to_owned(),
            LineFormat::Todo if marks.kind == Some(format) => return None,
            LineFormat::Todo => "- [ ] ".to_owned(),
            LineFormat::Numbered => {
                numbers.retain(|indent, _| *indent <= marks.lead);
                let number = numbers.entry(marks.lead).or_default();
                *number += 1;
                let mark = format!("{number}. ");
                // `1. ` is a space wider than `- `: what is nested under it moves along.
                let is_narrow = matches!(marks.kind, Some(LineFormat::Bullet | LineFormat::Todo));
                " ".repeat(if is_narrow { numbers.len() - 1 } else { 0 }) + &mark
            }
            LineFormat::Quote => return None,
        };
        Some(change(line, marks.lead..marks.len, &mark))
    })
}

fn change(line: &str, range: Range<usize>, with: &str) -> LineChange {
    let mut new = line.to_owned();
    new.replace_range(range.clone(), with);
    LineChange { at: range.start, removed: range.len(), inserted: with.len(), line: new }
}

#[cfg(test)]
#[path = "line_format_tests.rs"]
mod tests;
