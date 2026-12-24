//! Markdown text to [`Block`]s, walking pulldown-cmark events with a stack
//! of open containers (quote, list, item).

use std::ops::Range;

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

use crate::markdown_blocks::{Block, ListItem, TaskMarker};
use crate::markdown_parser_frames::{Frame, FrameKind, TableState, alert_kind, align};
use crate::markdown_inline_collector::{InlineCollector, Mark};

/// The Markdown features notes support (GFM: the `> [!NOTE]` alerts).
pub(crate) fn options() -> Options {
    Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_GFM
}

/// Parse a note body. Never fails: anything unknown shows up as plain text.
pub fn parse_markdown(source: &str) -> Vec<Block> {
    let mut builder = Builder::new();
    for (event, range) in Parser::new_ext(source, options()).into_offset_iter() {
        builder.event(event, range);
    }
    builder.finish()
}

struct Builder {
    frames: Vec<Frame>,
    inline: InlineCollector,
    /// The language and text of the code block being read.
    code: Option<(Option<String>, String)>,
    table: Option<TableState>,
}

impl Builder {
    fn new() -> Self {
        Self {
            frames: vec![Frame::new(FrameKind::Root)],
            inline: InlineCollector::default(),
            code: None,
            table: None,
        }
    }

    fn finish(mut self) -> Vec<Block> {
        self.flush_inline();
        // Unclosed containers cannot happen with pulldown; fold them anyway.
        while self.frames.len() > 1 {
            self.close_frame();
        }
        self.frames.pop().map(|frame| frame.blocks).unwrap_or_default()
    }

    fn event(&mut self, event: Event<'_>, range: Range<usize>) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) => match &mut self.code {
                Some((_, buffer)) => buffer.push_str(&text),
                None => self.inline.text(&text),
            },
            Event::Code(text) => self.inline.code(&text),
            Event::Html(text) | Event::InlineHtml(text) => self.inline.text(&text),
            Event::SoftBreak => self.inline.text(" "),
            Event::HardBreak => self.inline.text("\n"),
            Event::Rule => {
                self.flush_inline();
                self.push_block(Block::Rule);
            }
            Event::TaskListMarker(checked) => {
                // pulldown reports exactly the `[ ]` bytes (checked by a test).
                let offset = range.start;
                if let Some(frame) = self.frames.last_mut() {
                    frame.task = Some(TaskMarker { checked, offset });
                }
            }
            _ => {}
        }
    }

    fn start(&mut self, tag: Tag<'_>) {
        match tag {
            Tag::Paragraph | Tag::Heading { .. } | Tag::HtmlBlock => self.flush_inline(),
            Tag::BlockQuote(kind) => self.open_frame(FrameKind::Quote(kind.map(alert_kind))),
            Tag::CodeBlock(kind) => {
                self.flush_inline();
                let info = match kind {
                    CodeBlockKind::Fenced(info) => Some(info.trim().to_owned()).filter(|info| !info.is_empty()),
                    CodeBlockKind::Indented => None,
                };
                self.code = Some((info, String::new()));
            }
            Tag::List(start) => self.open_frame(FrameKind::List(start)),
            Tag::Item => self.open_frame(FrameKind::Item),
            Tag::Table(aligns) => {
                self.flush_inline();
                self.table = Some(TableState { aligns: aligns.iter().map(align).collect(), ..TableState::default() });
            }
            Tag::Emphasis => self.inline.enter(Mark::Italic),
            Tag::Strong => self.inline.enter(Mark::Bold),
            Tag::Strikethrough => self.inline.enter(Mark::Strike),
            Tag::Link { dest_url, .. } => self.inline.open_link(&dest_url, false),
            Tag::Image { dest_url, .. } => self.inline.open_link(&dest_url, true),
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph | TagEnd::HtmlBlock => self.flush_inline(),
            TagEnd::Heading(level) => {
                let spans = self.inline.take();
                self.push_block(Block::Heading { level: level as u8, spans });
            }
            TagEnd::BlockQuote(_) | TagEnd::List(_) => {
                self.flush_inline();
                self.close_frame();
            }
            TagEnd::Item => {
                self.flush_inline();
                self.close_frame();
            }
            TagEnd::CodeBlock => {
                if let Some((info, mut text)) = self.code.take() {
                    if text.ends_with('\n') {
                        text.pop();
                    }
                    self.push_block(Block::CodeBlock { info, text });
                }
            }
            TagEnd::Table => {
                if let Some(table) = self.table.take() {
                    let TableState { aligns, header, rows, .. } = table;
                    self.push_block(Block::Table { aligns, header, rows });
                }
            }
            TagEnd::TableHead => {
                if let Some(table) = &mut self.table {
                    table.header = std::mem::take(&mut table.row);
                }
            }
            TagEnd::TableRow => {
                if let Some(table) = &mut self.table {
                    let row = std::mem::take(&mut table.row);
                    table.rows.push(row);
                }
            }
            TagEnd::TableCell => {
                let cell = self.inline.take();
                if let Some(table) = &mut self.table {
                    table.row.push(cell);
                }
            }
            TagEnd::Emphasis => self.inline.leave(Mark::Italic),
            TagEnd::Strong => self.inline.leave(Mark::Bold),
            TagEnd::Strikethrough => self.inline.leave(Mark::Strike),
            TagEnd::Link | TagEnd::Image => self.inline.close_link(),
            _ => {}
        }
    }

    fn flush_inline(&mut self) {
        if !self.inline.is_empty() {
            let spans = self.inline.take();
            self.push_block(Block::Paragraph(spans));
        }
    }

    fn push_block(&mut self, block: Block) {
        if let Some(frame) = self.frames.last_mut() {
            frame.blocks.push(block);
        }
    }

    fn open_frame(&mut self, kind: FrameKind) {
        self.flush_inline();
        self.frames.push(Frame::new(kind));
    }

    /// Close the innermost container into its parent.
    fn close_frame(&mut self) {
        if self.frames.len() < 2 {
            return;
        }
        let Some(frame) = self.frames.pop() else { return };
        match frame.kind {
            FrameKind::Root => {}
            FrameKind::Quote(None) => self.push_block(Block::Quote(frame.blocks)),
            FrameKind::Quote(Some(kind)) => self.push_block(Block::Alert { kind, blocks: frame.blocks }),
            FrameKind::List(ordered) => self.push_block(Block::List { ordered, items: frame.items }),
            FrameKind::Item => {
                if let Some(list) = self.frames.last_mut() {
                    list.items.push(ListItem { task: frame.task, blocks: frame.blocks });
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "markdown_parser_tests.rs"]
mod tests;
