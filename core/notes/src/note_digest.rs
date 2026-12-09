//! What the notes list shows of a note's body: a preview and checklist progress.

use pulldown_cmark::{Event, Parser};

use crate::markdown_parser::options;

/// How many tasks of a note are done.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TaskProgress {
    pub done: usize,
    pub total: usize,
}

/// A note's summary for the list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NoteDigest {
    /// The first lines with text, joined: enough to fill the list's one line.
    pub preview: Option<String>,
    pub tasks: TaskProgress,
}

/// How many lines the preview takes.
const PREVIEW_LINES: usize = 4;

/// Summarise a note body. Tasks are counted by the same parser that draws
/// the note, so tasks inside code fences do not count.
pub fn digest(body: &str) -> NoteDigest {
    let lines: Vec<String> = body.lines().filter_map(clean_line).take(PREVIEW_LINES).collect();
    NoteDigest { preview: (!lines.is_empty()).then(|| lines.join(" ")), tasks: count_tasks(body) }
}

fn count_tasks(body: &str) -> TaskProgress {
    let mut progress = TaskProgress::default();
    for event in Parser::new_ext(body, options()) {
        if let Event::TaskListMarker(checked) = event {
            progress.total += 1;
            progress.done += usize::from(checked);
        }
    }
    progress
}

/// A line as plain text, or `None` for lines that show nothing (blank,
/// fence lines, rules, bare markers).
fn clean_line(line: &str) -> Option<String> {
    let line = line.trim();
    if line.starts_with("```") || line.starts_with("~~~") || is_rule(line) || is_table_divider(line) {
        return None;
    }
    let text = plain_inline(strip_markers(line));
    // A table row's cells, without the pipes between them.
    let text = if line.starts_with('|') {
        text.split('|').map(str::trim).filter(|cell| !cell.is_empty()).collect::<Vec<_>>().join(" ")
    } else {
        text
    };
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// The line's text without inline markup: `**bold**` → `bold`,
/// `[link](url)` → `link`, `` `code` `` → `code`.
fn plain_inline(line: &str) -> String {
    let mut text = String::with_capacity(line.len());
    for event in Parser::new_ext(line, options()) {
        match event {
            Event::Text(part) | Event::Code(part) | Event::InlineHtml(part) | Event::Html(part) => text.push_str(&part),
            Event::SoftBreak | Event::HardBreak => text.push(' '),
            _ => {}
        }
    }
    text
}

/// `| --- | :-: |`: the line under a table's header.
fn is_table_divider(line: &str) -> bool {
    line.starts_with('|') && line.contains('-') && line.chars().all(|ch| matches!(ch, '|' | '-' | ':' | ' ' | '\t'))
}

fn is_rule(line: &str) -> bool {
    let mut chars = line.chars().filter(|ch| !ch.is_whitespace());
    let Some(first @ ('-' | '*' | '_')) = chars.next() else { return false };
    let mut count = 1;
    for ch in chars {
        if ch != first {
            return false;
        }
        count += 1;
    }
    count >= 3
}

/// Drop leading `#`, `>`, bullets, `1.` and `[ ]` / `[x]` markers.
fn strip_markers(line: &str) -> &str {
    let mut rest = line;
    loop {
        let next = strip_one_marker(rest).trim_start();
        if next.len() == rest.len() {
            return rest;
        }
        rest = next;
    }
}

fn strip_one_marker(text: &str) -> &str {
    let first = text.chars().next();
    let after = |len: usize| text.get(len..).filter(|tail| tail.is_empty() || tail.starts_with(' '));
    match first {
        Some('#') => {
            let rest = text.trim_start_matches('#');
            if rest.is_empty() || rest.starts_with(' ') { rest } else { text }
        }
        Some('>') => &text[1..],
        Some('-' | '*' | '+') => after(1).unwrap_or(text),
        Some('0'..='9') => {
            let digits = text.len() - text.trim_start_matches(|ch: char| ch.is_ascii_digit()).len();
            match text[digits..].strip_prefix('.') {
                Some(tail) if tail.is_empty() || tail.starts_with(' ') => tail,
                _ => text,
            }
        }
        Some('[') => match text.get(..3) {
            Some("[ ]" | "[x]" | "[X]") => after(3).unwrap_or(text),
            _ => text,
        },
        _ => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_preview_starts_at_the_first_line_with_text() {
        assert_eq!(digest("\n  trứng  \n\nsữa\n").preview.as_deref(), Some("trứng sữa"));
        assert_eq!(digest(" \n ").preview, None);
        assert_eq!(digest("# Heading\nx").preview.as_deref(), Some("Heading x"));
        assert_eq!(digest("#hashtag").preview.as_deref(), Some("#hashtag"));
    }

    #[test]
    fn the_preview_strips_markers_and_skips_fences() {
        let body = "> quote\n- bullet\n* star\n1. one\n- [ ] todo\n- [x] done\n";
        assert_eq!(digest(body).preview.as_deref(), Some("quote bullet star one"));
        let body = "```rust\nlet x = 1;\n```\n---\n10. ten\n";
        assert_eq!(digest(body).preview.as_deref(), Some("let x = 1; ten"));
        assert_eq!(digest("- [x] done\n> - nested").preview.as_deref(), Some("done nested"));
    }

    #[test]
    fn the_preview_drops_inline_markup() {
        let body = "## Concept\nSome **bold** and *it* plus ~~old~~, `code` and [link](https://x.com).";
        assert_eq!(digest(body).preview.as_deref(), Some("Concept Some bold and it plus old, code and link."));
        assert_eq!(digest("**ghi chú** đi chợ").preview.as_deref(), Some("ghi chú đi chợ"));
        assert_eq!(digest("a * b * c").preview.as_deref(), Some("a * b * c"));
    }

    #[test]
    fn the_preview_reads_table_cells() {
        let body = "Đi chợ\n| Món | Giá |\n| --- | :-: |\n| Táo | 3 |\n";
        assert_eq!(digest(body).preview.as_deref(), Some("Đi chợ Món Giá Táo 3"));
        assert_eq!(digest("| | |").preview, None);
    }

    #[test]
    fn the_preview_takes_four_lines() {
        assert_eq!(digest("1\n2\n3\n4\n5").preview.as_deref(), Some("1 2 3 4"));
    }

    #[test]
    fn progress_counts_done_of_total() {
        let d = digest("# List\n- [x] a\n- [ ] b\n  - [x] c\n- [ ] d\n");
        assert_eq!(d.tasks, TaskProgress { done: 2, total: 4 });
    }

    #[test]
    fn tasks_in_code_fences_do_not_count() {
        let d = digest("t\n```\n- [ ] not a task\n```\n- [x] real\n");
        assert_eq!(d.tasks, TaskProgress { done: 1, total: 1 });
    }

    #[test]
    fn an_empty_body_has_nothing() {
        assert_eq!(digest(""), NoteDigest::default());
    }
}
