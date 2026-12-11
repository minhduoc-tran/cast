//! Pure note logic, no UI: Markdown into a block model, what the notes list
//! shows of a note, checkbox toggling, and the "/" quick-insert menu.
//!
//! - [`parse_markdown`] turns a body into [`Block`]s the UI maps to elements.
//! - [`highlight_spans`] marks a body's Markdown syntax for the editor.
//! - [`digest`] gives a note's title, preview and checklist progress.
//! - [`toggle_task`] flips the `[ ]` / `[x]` at a [`TaskMarker`] offset.
//! - [`find_token`], [`matching`] and [`expand`] drive the "/" menu.
//! - [`continue_list`] carries a list, to-do or quote on to the next line on Enter.
//! - [`code_tokens`] colours a code block; [`find_code_word`] and [`code_completions`] complete words
//!   in one; [`find_fence_token`] offers languages after a typed fence.
//! - [`indent_lines`] is Tab and Shift+Tab: list nesting, or spaces.
//! - [`utf16_to_byte`] and [`byte_to_utf16`] bridge editor and Rust offsets.
//!
//! All offsets in this crate's types are UTF-8 byte offsets unless a name
//! says `utf16`.

mod code_syntax;
mod line_indent;
mod list_continuation;
mod markdown_blocks;
mod markdown_highlight;
mod markdown_highlight_builder;
mod markdown_highlight_code;
mod markdown_inline_collector;
mod markdown_parser;
mod markdown_parser_frames;
mod note_digest;
mod quick_insert;
mod task_toggle;
mod utf16_offsets;

pub use code_syntax::{
    CodeBlockInfo, CodeFramework, CodeLanguage, CodeToken, CodeTokenKind, CodeWord, Completion, CompletionKind,
    FenceAttribute, FenceChoice, code_block_info, code_completions, code_indent_at, code_tokens, continue_code_indent,
    fence_attribute_choices, fence_choices, fence_insertion, find_code_word, find_fence_attribute_token, find_fence_token,
};
pub use line_indent::{IndentEdit, indent_lines};
pub use list_continuation::{ListEdit, continue_list};
pub use markdown_blocks::{AlertKind, Align, Block, InlineSpan, ListItem, SpanStyle, TaskMarker};
pub use markdown_highlight::{MarkdownSpan, MarkdownSpanKind, highlight_spans};
pub use markdown_parser::parse_markdown;
pub use note_digest::{NoteDigest, TaskProgress, digest};
pub use quick_insert::{
    Expansion, ExpansionContext, NOTE_LINK_PREFIX, QuickInsert, Section, Token, expand,
    find_note_link_token, find_token, matching, note_link, note_link_target,
};
pub use task_toggle::toggle_task;
pub use utf16_offsets::{byte_to_utf16, utf16_to_byte};
