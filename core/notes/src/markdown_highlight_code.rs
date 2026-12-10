//! The coloured tokens inside a fenced code block with a known language, for the editor.

use std::ops::Range;

use crate::code_syntax::{CodeLanguage, code_tokens};
use crate::markdown_highlight::MarkdownSpanKind;
use crate::markdown_highlight_builder::Spans;

/// A code block whose text events are still arriving.
pub(crate) struct CodeInProgress {
    pub(crate) language: CodeLanguage,
    /// The source ranges of its text: one per line in a quote or a list, else one for it all.
    pub(crate) segments: Vec<Range<usize>>,
}

impl Spans<'_> {
    /// The block's tokens as spans of the source. Its text may come in pieces (a block in a quote
    /// leaves out each line's `>`): the pieces are joined to be read, and the tokens split back.
    pub(crate) fn code_tokens(&mut self, code: CodeInProgress) {
        let mut joined = String::new();
        let mut pieces: Vec<(usize, Range<usize>)> = Vec::with_capacity(code.segments.len());
        for segment in code.segments {
            pieces.push((joined.len(), segment.clone()));
            joined.push_str(&self.source[segment]);
        }
        // Tokens and pieces are both in order: the first piece a token may touch only moves forward.
        let mut first = 0;
        for token in code_tokens(code.language, &joined) {
            while pieces.get(first).is_some_and(|(at, segment)| at + segment.len() <= token.range.start) {
                first += 1;
            }
            for (at, segment) in pieces[first..].iter().take_while(|(at, _)| *at < token.range.end) {
                let start = token.range.start.max(*at);
                let end = token.range.end.min(at + segment.len());
                if start < end {
                    let range = segment.start + start - at..segment.start + end - at;
                    self.push(range, MarkdownSpanKind::Code(token.kind));
                }
            }
        }
    }
}
