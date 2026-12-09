//! Pure note logic, no UI: Markdown into a block model, what the notes list
//! shows of a note, checkbox toggling, and the "/" quick-insert menu.
//!
//! - [`parse_markdown`] turns a body into [`Block`]s the UI maps to elements.
//! - [`highlight_spans`] marks a body's Markdown syntax for the editor.
//! - [`digest`] gives a note's title, preview and checklist progress.
//! - [`toggle_task`] flips the `[ ]` / `[x]` at a [`TaskMarker`] offset.
//! - [`find_token`], [`matching`] and [`expand`] drive the "/" menu.
//! - [`utf16_to_byte`] and [`byte_to_utf16`] bridge editor and Rust offsets.
//!
//! All offsets in this crate's types are UTF-8 byte offsets unless a name
//! says `utf16`.

mod markdown_blocks;
mod markdown_highlight;
mod markdown_highlight_builder;
mod markdown_inline_collector;
mod markdown_parser;
mod markdown_parser_frames;
mod note_digest;
mod quick_insert;
mod task_toggle;
mod utf16_offsets;

pub use markdown_blocks::{Align, Block, InlineSpan, ListItem, SpanStyle, TaskMarker};
pub use markdown_highlight::{MarkdownSpan, MarkdownSpanKind, highlight_spans};
pub use markdown_parser::parse_markdown;
pub use note_digest::{NoteDigest, TaskProgress, digest};
pub use quick_insert::{Expansion, ExpansionContext, QuickInsert, Token, expand, find_token, matching};
pub use task_toggle::toggle_task;
pub use utf16_offsets::{byte_to_utf16, utf16_to_byte};
