//! Collects the spans `highlight_spans` finds, one helper per Markdown construct.

use std::ops::Range;

use crate::markdown_highlight::{MarkdownSpan, MarkdownSpanKind};

/// A link or image whose closing event has not arrived yet.
pub(crate) struct LinkInProgress {
    pub(crate) range: Range<usize>,
    /// Bytes before the text: `[` is 1, `![` is 2.
    pub(crate) prefix: usize,
    /// End of the last event inside the link, i.e. the end of its text.
    pub(crate) inner_end: usize,
}

impl LinkInProgress {
    pub(crate) fn new(range: Range<usize>, prefix: usize) -> Self {
        Self { inner_end: range.start + prefix, range, prefix }
    }
}

pub(crate) struct Spans<'a> {
    pub(crate) source: &'a str,
    pub(crate) spans: Vec<MarkdownSpan>,
}

impl Spans<'_> {
    pub(crate) fn push(&mut self, range: Range<usize>, kind: MarkdownSpanKind) {
        if range.start < range.end {
            self.spans.push(MarkdownSpan { range, kind });
        }
    }

    pub(crate) fn heading(&mut self, range: Range<usize>, level: u8) {
        let bytes = self.source.as_bytes();
        if bytes.get(range.start) != Some(&b'#') {
            return; // setext heading
        }
        let hashes = range.start + bytes[range.start..range.end].iter().take_while(|&&b| b == b'#').count();
        let text_start = hashes + bytes[hashes..range.end].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
        let end = trim_end(self.source, range.clone()).end;
        self.push(range.start..hashes, MarkdownSpanKind::HeadingMarker);
        self.push(text_start..end, MarkdownSpanKind::Heading(level));
    }

    /// An inline span whose first and last `delim` bytes are markers.
    pub(crate) fn wrapped(&mut self, range: Range<usize>, kind: MarkdownSpanKind, delim: usize) {
        if delim > 0 && range.len() >= 2 * delim {
            self.push(range.start..range.start + delim, MarkdownSpanKind::Delimiter);
            self.push(range.end - delim..range.end, MarkdownSpanKind::Delimiter);
        }
        self.push(range, kind);
    }

    pub(crate) fn inline_code(&mut self, range: Range<usize>) {
        let ticks = self.source[range.clone()].bytes().take_while(|&b| b == b'`').count();
        self.wrapped(range, MarkdownSpanKind::InlineCode, ticks);
    }

    pub(crate) fn link(&mut self, open: LinkInProgress, end: usize) {
        let LinkInProgress { range, prefix, inner_end } = open;
        let end = end.min(self.source.len());
        let bracketed = self.source.as_bytes()[range.start..range.end].get(prefix - 1) == Some(&b'[');
        if !bracketed || inner_end >= range.end || self.source.as_bytes().get(inner_end) != Some(&b']') {
            // Autolink, bare URL or reference-style link: the whole thing is the text.
            self.push(range, MarkdownSpanKind::LinkText);
            return;
        }
        self.push(range.start + prefix - 1..range.start + prefix, MarkdownSpanKind::Delimiter);
        self.push(range.start + prefix..inner_end, MarkdownSpanKind::LinkText);
        self.push(inner_end..inner_end + 1, MarkdownSpanKind::Delimiter);
        if self.source.as_bytes().get(inner_end + 1) == Some(&b'(') {
            self.push(inner_end + 1..end.max(inner_end + 1), MarkdownSpanKind::LinkUrl);
        }
    }

    pub(crate) fn list_marker(&mut self, start: usize) {
        let bytes = self.source.as_bytes();
        let start = start + bytes[start..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
        let digits = bytes[start..].iter().take_while(|b| b.is_ascii_digit()).count();
        let len = match bytes.get(start + digits) {
            Some(b'.' | b')') if digits > 0 => digits + 1,
            Some(b'-' | b'*' | b'+') if digits == 0 => 1,
            _ => return,
        };
        self.push(start..start + len, MarkdownSpanKind::ListMarker);
    }

    /// The `>` of every line of an outermost quote, including nested `> >` ones.
    pub(crate) fn quote_markers(&mut self, range: Range<usize>) {
        let bytes = self.source.as_bytes();
        let mut line = range.start;
        while line < range.end {
            let next = bytes[line..range.end].iter().position(|&b| b == b'\n').map_or(range.end, |i| line + i + 1);
            let mut i = line;
            loop {
                i += bytes[i..next].iter().take_while(|&&b| b == b' ').count();
                if bytes.get(i) != Some(&b'>') || i >= next {
                    break;
                }
                self.push(i..i + 1, MarkdownSpanKind::QuoteMarker);
                i += 1;
            }
            line = next;
        }
    }

    pub(crate) fn code_block(&mut self, range: Range<usize>, fenced: bool) {
        let range = trim_end(self.source, range);
        if !fenced {
            self.push(range, MarkdownSpanKind::CodeBlock);
            return;
        }
        let src = self.source;
        let first_end = src[range.clone()].find('\n').map_or(range.end, |i| range.start + i);
        self.push(range.start..first_end, MarkdownSpanKind::CodeFence);
        if first_end >= range.end {
            return;
        }
        let last_start = src[first_end..range.end].rfind('\n').map_or(first_end, |i| first_end + i) + 1;
        let fence = src[range.start..first_end].trim_start();
        let marker = fence.bytes().next().unwrap_or(b'`');
        let opening = fence.bytes().take_while(|&b| b == marker).count();
        let last = src[last_start..range.end].trim_start();
        let closes = last_start > first_end
            && last.bytes().take_while(|&b| b == marker).count() >= opening
            && last.bytes().all(|b| b == marker || b == b' ');
        let body_end = if closes { last_start.saturating_sub(1) } else { range.end };
        if closes {
            self.push(last_start..range.end, MarkdownSpanKind::CodeFence);
        }
        self.push(first_end + 1..body_end.max(first_end + 1), MarkdownSpanKind::CodeBlock);
    }
}

/// `range` without trailing newlines and spaces.
pub(crate) fn trim_end(source: &str, range: Range<usize>) -> Range<usize> {
    let trimmed = source[range.clone()].trim_end_matches(['\n', '\r', ' ', '\t']);
    range.start..range.start + trimmed.len()
}
