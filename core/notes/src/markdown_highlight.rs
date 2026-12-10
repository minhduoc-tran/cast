//! Styled byte ranges of a Markdown body, for syntax highlighting while editing.
//!
//! [`highlight_spans`] keeps every character of the text in place: it only says which byte ranges
//! are what, so the editor can bold, dim or colour them. Spans may overlap (a [`Strong`] contains its
//! [`Delimiter`]s); they come sorted by start, outer before inner, so apply them in order and let the
//! later one win. All offsets are UTF-8 byte offsets on char boundaries.
//!
//! [`Strong`]: MarkdownSpanKind::Strong
//! [`Delimiter`]: MarkdownSpanKind::Delimiter

use std::{cmp::Reverse, ops::Range};

use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};

use crate::code_syntax::{CodeLanguage, CodeTokenKind};
use crate::markdown_highlight_builder::{LinkInProgress, Spans, trim_end};
use crate::markdown_highlight_code::CodeInProgress;
use crate::markdown_parser::options;

/// What a [`MarkdownSpan`] marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkdownSpanKind {
    /// The `#`s that open a heading.
    HeadingMarker,
    /// A heading's text (level 1 to 6), without its `#`s.
    Heading(u8),
    /// `**bold**`, delimiters included.
    Strong,
    /// `*italic*`, delimiters included.
    Emphasis,
    /// `~~struck~~`, delimiters included.
    Strike,
    /// `` `code` ``, backticks included.
    InlineCode,
    /// An inline marker: `**`, `*`, `_`, `~~`, backticks, link brackets.
    Delimiter,
    /// The text of a link or image, or a whole autolink.
    LinkText,
    /// The `(url)` after a link's text, parentheses included.
    LinkUrl,
    /// A bullet (`-`, `*`, `+`) or number (`1.`, `1)`).
    ListMarker,
    /// The `[ ]` or `[x]` of a task item.
    TaskMarker { checked: bool },
    /// A `>` that opens a quote line.
    QuoteMarker,
    /// A fenced code block's opening or closing fence line.
    CodeFence,
    /// The body of a code block.
    CodeBlock,
    /// A token of a code block in a known language (inside its [`CodeBlock`](Self::CodeBlock) span).
    Code(CodeTokenKind),
    /// A horizontal rule.
    Rule,
}

/// A byte range and what it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkdownSpan {
    pub range: Range<usize>,
    pub kind: MarkdownSpanKind,
}

/// The highlight spans of `source`, sorted by start (longer first on ties). Never fails: text that is
/// not Markdown simply has no spans. Only ATX headings (`# Title`) are marked.
pub fn highlight_spans(source: &str) -> Vec<MarkdownSpan> {
    let mut out = Spans { source, spans: Vec::new() };
    let mut quote_depth = 0usize;
    let mut link: Option<LinkInProgress> = None;
    let mut code: Option<CodeInProgress> = None;
    for (event, range) in Parser::new_ext(source, options()).into_offset_iter() {
        if matches!(event, Event::End(TagEnd::Link | TagEnd::Image)) {
            if let Some(open) = link.take() {
                out.link(open, range.end);
            }
            continue;
        }
        if let Some(open) = link.as_mut() {
            open.inner_end = open.inner_end.max(range.end).min(open.range.end);
        }
        match event {
            Event::Start(Tag::Heading { level, .. }) => out.heading(range, level as u8),
            Event::Start(Tag::Strong) => out.wrapped(range, MarkdownSpanKind::Strong, 2),
            Event::Start(Tag::Emphasis) => out.wrapped(range, MarkdownSpanKind::Emphasis, 1),
            Event::Start(Tag::Strikethrough) => {
                let tildes = source[range.clone()].bytes().take_while(|&b| b == b'~').count().min(2);
                out.wrapped(range, MarkdownSpanKind::Strike, tildes);
            }
            Event::Code(_) => out.inline_code(range),
            Event::Start(Tag::Link { .. }) => link = Some(LinkInProgress::new(range, 1)),
            Event::Start(Tag::Image { .. }) => link = Some(LinkInProgress::new(range, 2)),
            Event::Start(Tag::Item) => out.list_marker(range.start),
            Event::TaskListMarker(checked) => out.push(range, MarkdownSpanKind::TaskMarker { checked }),
            Event::Start(Tag::BlockQuote(_)) => {
                if quote_depth == 0 {
                    out.quote_markers(range);
                }
                quote_depth += 1;
            }
            Event::End(TagEnd::BlockQuote(_)) => quote_depth = quote_depth.saturating_sub(1),
            Event::Start(Tag::CodeBlock(kind)) => {
                if let CodeBlockKind::Fenced(info) = &kind {
                    code = CodeLanguage::from_info(info).map(|language| CodeInProgress { language, segments: Vec::new() });
                }
                out.code_block(range, matches!(kind, CodeBlockKind::Fenced(_)));
            }
            Event::Text(_) if code.is_some() => {
                if let Some(code) = code.as_mut() {
                    code.segments.push(range);
                }
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some(code) = code.take() {
                    out.code_tokens(code);
                }
            }
            Event::Rule => out.push(trim_end(source, range), MarkdownSpanKind::Rule),
            _ => {}
        }
    }
    let mut spans = out.spans;
    spans.sort_by_key(|s| (s.range.start, Reverse(s.range.end)));
    spans
}

#[cfg(test)]
#[path = "markdown_highlight_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "markdown_highlight_block_tests.rs"]
mod block_tests;
