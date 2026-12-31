//! What typing in a code block needs to know of its language: its quotes, how it writes comments,
//! and whether it has tags.

use super::CodeLanguage;
use super::code_grammar::{Scanner, grammar};

/// The quotes that open strings.
pub(crate) fn code_quotes(language: CodeLanguage) -> &'static [u8] {
    grammar(language).quotes
}

/// What goes before a commented line, and after it (empty for `//` and `#`). `None` when the language
/// has no comments.
pub(crate) fn code_comment(language: CodeLanguage) -> Option<(&'static str, &'static str)> {
    let grammar = grammar(language);
    if let Some(mark) = grammar.line_comments.first() {
        return Some((mark, ""));
    }
    grammar.block_comment.or(match grammar.scanner {
        Scanner::Markup => Some(("<!--", "-->")),
        Scanner::Css => Some(("/*", "*/")),
        Scanner::Yaml | Scanner::KeyValue => Some(("#", "")),
        _ => None,
    })
}

/// Whether the language is markup, and whether it has JSX.
pub(crate) fn code_has_tags(language: CodeLanguage) -> (bool, bool) {
    let grammar = grammar(language);
    (grammar.scanner == Scanner::Markup, grammar.jsx)
}
