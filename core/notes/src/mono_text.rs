//! Which parts of a note the editor sets in the code font: code, tables (their columns line up) and
//! what opens a list line (so nested items step in evenly). The rest reads as text.

use std::ops::Range;

use crate::code_syntax::fenced_blocks;
use crate::list_continuation::prefix_len;
use crate::markdown_highlight::{MarkdownSpan, MarkdownSpanKind};

/// A fenced code block, for the panel behind it and its line numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodePanel {
    /// From the opening fence's line to the closing one's, without the newline after it.
    pub range: Range<usize>,
    /// The code between the fences.
    pub code: Range<usize>,
    /// The number of its first line.
    pub first_line: usize,
}

/// The fenced code blocks of `text`, in order.
pub fn code_panels(text: &str) -> Vec<CodePanel> {
    fenced_blocks(text)
        .into_iter()
        .map(|block| {
            let end = if block.closed {
                text[block.body.end..].find('\n').map_or(text.len(), |newline| block.body.end + newline)
            } else {
                text.len()
            };
            CodePanel { range: block.start..end, code: block.body, first_line: block.first_line }
        })
        .collect()
}

/// The byte ranges in the code font, sorted and apart. `spans` and `panels` are the text's own.
pub fn mono_ranges(text: &str, spans: &[MarkdownSpan], panels: &[CodePanel]) -> Vec<Range<usize>> {
    let mut ranges: Vec<Range<usize>> = panels.iter().map(|panel| panel.range.clone()).collect();
    ranges.extend(spans.iter().filter(|span| span.kind == MarkdownSpanKind::InlineCode).map(|span| span.range.clone()));
    let mut panels = panels.iter().peekable();
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        while panels.next_if(|panel| panel.range.end < start).is_some() {}
        if panels.peek().is_none_or(|panel| start < panel.range.start) {
            let indent = line.len() - line.trim_start_matches([' ', '\t']).len();
            let is_table = line[indent..].starts_with('|');
            let len = if is_table { line.trim_end().len() } else { prefix_len(line).max(indent) };
            if len > 0 {
                ranges.push(start..start + len);
            }
        }
        start += line.len();
    }
    ranges.sort_unstable_by_key(|range| (range.start, range.end));
    let mut merged: Vec<Range<usize>> = Vec::with_capacity(ranges.len());
    for range in ranges {
        match merged.last_mut() {
            Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
            _ => merged.push(range),
        }
    }
    merged
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::highlight_spans;

    fn mono(text: &str) -> Vec<&str> {
        let ranges = mono_ranges(text, &highlight_spans(text), &code_panels(text));
        ranges.into_iter().map(|range| &text[range]).collect()
    }

    #[test]
    fn code_tables_and_list_markers_are_mono() {
        assert_eq!(mono("Chữ `mã` thường\n- a\n  - [ ] b\n| x | y |\n"), ["`mã`", "- ", "  - [ ] ", "| x | y |"]);
        assert_eq!(mono("a\n```ts\nlet x\n```\nb"), ["```ts\nlet x\n```"]);
        assert_eq!(mono("chỉ có chữ"), Vec::<&str>::new());
    }

    #[test]
    fn panels_hold_the_fences_and_start_numbering_where_told() {
        let text = "a\n```php line=12\n$x;\n```\nb\n```\ny";
        let panels = code_panels(text);
        assert_eq!(&text[panels[0].range.clone()], "```php line=12\n$x;\n```");
        assert_eq!((&text[panels[0].code.clone()], panels[0].first_line), ("$x;\n", 12));
        assert_eq!((&text[panels[1].range.clone()], panels[1].first_line), ("```\ny", 1));
    }
}
