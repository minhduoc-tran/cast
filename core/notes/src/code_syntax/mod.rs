//! Code in fenced blocks: the languages a block can be tagged with, colouring its code, completing
//! words in it, and picking a language right after typing a fence.

mod code_completion;
mod code_enter_indent;
mod code_framework;
mod code_framework_words;
mod code_grammar;
mod code_grammar_tables;
mod code_grammar_tables_compiled;
mod code_language;
mod code_tokenizer;
mod code_tokenizer_formats;
mod fenced_code_blocks;

pub use code_completion::{CodeWord, Completion, CompletionKind, code_completions, code_indent_at, find_code_word};
pub use code_enter_indent::continue_code_indent;
pub use code_framework::CodeFramework;
pub use code_language::CodeLanguage;
pub use code_tokenizer::{CodeToken, CodeTokenKind, code_tokens};
pub use fenced_code_blocks::{FenceChoice, fence_choices, fence_insertion, find_fence_token};
pub(crate) use fenced_code_blocks::block_at;
