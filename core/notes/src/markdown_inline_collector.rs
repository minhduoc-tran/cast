//! Gathers inline text into styled spans while the parser walks events.

use crate::markdown_blocks::{InlineSpan, SpanStyle};

/// An inline style that can nest.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Mark {
    Bold,
    Italic,
    Strike,
}

/// Builds spans: adjacent text with the same style and link is merged.
#[derive(Debug, Default)]
pub(crate) struct InlineCollector {
    spans: Vec<InlineSpan>,
    bold: u32,
    italic: u32,
    strike: u32,
    links: Vec<(String, bool)>,
}

impl InlineCollector {
    pub fn text(&mut self, text: &str) {
        self.push(text, false);
    }

    pub fn code(&mut self, text: &str) {
        self.push(text, true);
    }

    pub fn enter(&mut self, mark: Mark) {
        *self.counter(mark) += 1;
    }

    pub fn leave(&mut self, mark: Mark) {
        let counter = self.counter(mark);
        *counter = counter.saturating_sub(1);
    }

    pub fn open_link(&mut self, url: &str, image: bool) {
        self.links.push((url.to_owned(), image));
    }

    pub fn close_link(&mut self) {
        self.links.pop();
    }

    pub fn is_empty(&self) -> bool {
        self.spans.is_empty()
    }

    /// The spans so far; the collector starts over (open styles stay).
    pub fn take(&mut self) -> Vec<InlineSpan> {
        std::mem::take(&mut self.spans)
    }

    fn counter(&mut self, mark: Mark) -> &mut u32 {
        match mark {
            Mark::Bold => &mut self.bold,
            Mark::Italic => &mut self.italic,
            Mark::Strike => &mut self.strike,
        }
    }

    fn push(&mut self, text: &str, code: bool) {
        if text.is_empty() {
            return;
        }
        let image = self.links.last().is_some_and(|(_, image)| *image);
        let style = SpanStyle { bold: self.bold > 0, italic: self.italic > 0, strike: self.strike > 0, code, image };
        let link = self.links.last().map(|(url, _)| url.clone());
        match self.spans.last_mut() {
            Some(last) if last.style == style && last.link == link => last.text.push_str(text),
            _ => self.spans.push(InlineSpan { text: text.to_owned(), style, link }),
        }
    }
}
