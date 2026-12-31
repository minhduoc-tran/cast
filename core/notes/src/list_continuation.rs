//! Enter at the end of a list item, a to-do or a quote line: the next line gets the same marker
//! (`1.` → `2.`, `- [x]` → `- [ ]`, `>` → `>`). Enter on an item with nothing in it ends the list
//! instead: its marker goes and the line is left empty.

use std::ops::Range;

/// What Enter does to the text: replace `range` with `text`, then put the caret at byte `caret`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListEdit {
    pub range: Range<usize>,
    pub text: String,
    pub caret: usize,
}

/// The edit for Enter with the caret at byte `caret`, or `None` when Enter should just break
/// the line (not on a list or quote line, caret inside the marker, or inside a fenced code block).
pub fn continue_list(text: &str, caret: usize) -> Option<ListEdit> {
    if !text.is_char_boundary(caret) {
        return None;
    }
    let line_start = text[..caret].rfind('\n').map_or(0, |newline| newline + 1);
    let line_end = text[caret..].find('\n').map_or(text.len(), |newline| caret + newline);
    if in_code_fence(&text[..line_start]) {
        return None;
    }
    let line = &text[line_start..line_end];
    let marker = Marker::read(line)?;
    if caret < line_start + marker.len {
        return None;
    }
    if line[marker.len..].trim().is_empty() {
        // An empty item: Enter ends the list, keeping the quote around it (if any); an empty
        // quote line ends the quote.
        // A nested item's indent goes too: nothing is left to indent.
        let quote = &line[..marker.quote_len];
        let keep = if marker.list.is_some() && quote.contains('>') { quote } else { "" };
        return Some(ListEdit {
            range: line_start..line_end,
            text: keep.to_owned(),
            caret: line_start + keep.len(),
        });
    }
    let next = format!("\n{}", marker.next(line));
    Some(ListEdit { range: caret..caret, caret: caret + next.len(), text: next })
}

/// Whether a line after `before` sits inside a ``` or ~~~ fence (an odd number of fences above it).
fn in_code_fence(before: &str) -> bool {
    let fences = before.lines().filter(|line| {
        let line = line.trim_start();
        line.starts_with("```") || line.starts_with("~~~")
    });
    fences.count() % 2 == 1
}

/// The marker a line starts with: indent, `>`s, then maybe a list marker and a task box.
struct Marker {
    /// Bytes of indent plus `> ` quote markers.
    quote_len: usize,
    /// The list marker (`-`, `*`, `+`, `3.`, `3)`), if there is one.
    list: Option<Range<usize>>,
    has_task: bool,
    /// Bytes of the whole marker, with the spaces after it.
    len: usize,
}

impl Marker {
    fn read(line: &str) -> Option<Self> {
        let bytes = line.as_bytes();
        let mut at = bytes.iter().take_while(|byte| matches!(byte, b' ' | b'\t')).count();
        let mut quoted = false;
        while bytes.get(at) == Some(&b'>') {
            quoted = true;
            at += 1;
            if bytes.get(at) == Some(&b' ') {
                at += 1;
            }
        }
        let quote_len = at;
        let list = list_marker(&line[at..]).map(|len| at..at + len);
        let mut has_task = false;
        if let Some(list) = &list {
            at = list.end + 1;
            for task in ["[ ] ", "[x] ", "[X] "] {
                if line[at..].starts_with(task) {
                    has_task = true;
                    at += task.len();
                }
            }
        }
        (quoted || list.is_some()).then_some(Self { quote_len, list, has_task, len: at })
    }

    /// The marker for the next line: the same, numbered one more, its task box unticked.
    fn next(&self, line: &str) -> String {
        let mut next = line[..self.quote_len].to_owned();
        if let Some(list) = &self.list {
            let marker = &line[list.clone()];
            match marker[..marker.len() - 1].parse::<u64>() {
                Ok(number) => next.push_str(&format!("{}{}", number.saturating_add(1), &marker[marker.len() - 1..])),
                Err(_) => next.push_str(marker),
            }
            next.push(' ');
            if self.has_task {
                next.push_str("[ ] ");
            }
        }
        next
    }
}

/// Bytes of indent, quote and list markers (with a to-do's box) before `line`'s words.
pub(crate) fn prefix_len(line: &str) -> usize {
    Marker::read(line).map_or(0, |marker| marker.len)
}

/// Where `line`'s to-do box (`[ ]`, `[x]`) starts, if it is a to-do.
pub(crate) fn task_box(line: &str) -> Option<usize> {
    let list = Marker::read(line).filter(|marker| marker.has_task)?.list?;
    Some(list.end + 1)
}

/// The length of a list marker at the start of `rest` when a space follows it: `-`, `*`, `+`,
/// or up to nine digits then `.` or `)`.
pub(crate) fn list_marker(rest: &str) -> Option<usize> {
    let bytes = rest.as_bytes();
    let len = match bytes.first()? {
        b'-' | b'*' | b'+' => 1,
        _ => {
            let digits = bytes.iter().take(9).take_while(|byte| byte.is_ascii_digit()).count();
            (digits > 0 && matches!(bytes.get(digits), Some(b'.' | b')'))).then_some(digits + 1)?
        }
    };
    (bytes.get(len) == Some(&b' ')).then_some(len)
}

#[cfg(test)]
#[path = "list_continuation_tests.rs"]
mod tests;
