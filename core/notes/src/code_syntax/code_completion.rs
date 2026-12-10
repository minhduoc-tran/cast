//! Word completion inside a fenced code block: the word being typed, and the words that could finish
//! it: the language's keywords, types and common functions, and the names the note's code of that
//! language already uses.

use std::collections::HashSet;

use super::code_grammar::{Grammar, Scanner, grammar};
use super::fenced_code_blocks::{block_at, fenced_blocks};
use super::{CodeFramework, CodeLanguage, CodeTokenKind, code_tokens};
use crate::quick_insert::Token;

/// Letters typed before suggestions show.
const MIN_PREFIX: usize = 2;
/// Longest word that is still completed.
const MAX_PREFIX: usize = 40;
/// Most suggestions listed.
const MAX_COMPLETIONS: usize = 8;

/// The word the caret ends inside a code block, and the block's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeWord {
    /// From the word's start to the caret; its query is the word so far.
    pub token: Token,
    pub language: CodeLanguage,
    /// The framework the block names, whose words are offered too.
    pub framework: Option<CodeFramework>,
}

/// Where a suggestion comes from, for its icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletionKind {
    Keyword,
    Type,
    Constant,
    /// A common function or object of the language.
    Builtin,
    /// A word of the block's framework's API.
    Framework(CodeFramework),
    /// A name the note's code uses.
    Name,
}

/// A word that finishes the one being typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Completion {
    pub word: String,
    pub kind: CompletionKind,
}

/// Whether `byte` continues a word in `grammar` (CSS and markup names also hold `-`).
fn word_byte(grammar: &Grammar, byte: u8) -> bool {
    grammar.is_ident(byte) || (byte == b'-' && matches!(grammar.scanner, Scanner::Css | Scanner::Markup))
}

/// The word the caret at byte `caret` ends, when it is in the code of a block with a known language,
/// at least two letters long, and not in a comment or a string.
pub fn find_code_word(text: &str, caret: usize) -> Option<CodeWord> {
    if !text.is_char_boundary(caret) {
        return None;
    }
    let block = block_at(text, caret)?;
    let language = block.language?;
    let grammar = grammar(language);
    if matches!(grammar.scanner, Scanner::Plain | Scanner::Diff) {
        return None;
    }
    let bytes = text.as_bytes();
    if bytes.get(caret).is_some_and(|&byte| word_byte(&grammar, byte)) {
        return None; // in the middle of a word
    }
    let len = bytes[block.body.start..caret].iter().rev().take_while(|&&byte| word_byte(&grammar, byte)).count();
    let start = caret - len;
    let word = &text[start..caret];
    if !(MIN_PREFIX..=MAX_PREFIX).contains(&word.chars().count()) || !grammar.is_ident_start(bytes[start]) {
        return None;
    }
    let at = start - block.body.start;
    let quoted = code_tokens(language, &text[block.body.start..caret]).into_iter().any(|token| {
        matches!(token.kind, CodeTokenKind::Comment | CodeTokenKind::String)
            && token.range.start <= at
            && at < token.range.end
    });
    let token = Token { range: start..caret, query: word.to_owned() };
    (!quoted).then_some(CodeWord { token, language, framework: block.framework })
}

/// The names the code of `language` in `text` uses (not in comments or strings), except the word at
/// `skip`.
fn names_in(text: &str, language: CodeLanguage, skip: usize) -> Vec<String> {
    let grammar = grammar(language);
    let mut names = Vec::new();
    for block in fenced_blocks(text).into_iter().filter(|block| block.language == Some(language)) {
        let code = &text[block.body.clone()];
        let bytes = code.as_bytes();
        let quoted: Vec<_> = code_tokens(language, code)
            .into_iter()
            .filter(|token| matches!(token.kind, CodeTokenKind::Comment | CodeTokenKind::String))
            .map(|token| token.range)
            .collect();
        // Both sorted: one pass over the code and the quoted ranges together.
        let (mut i, mut next_quote) = (0, 0);
        while i < bytes.len() {
            while quoted.get(next_quote).is_some_and(|range| range.end <= i) {
                next_quote += 1;
            }
            if let Some(range) = quoted.get(next_quote).filter(|range| range.start <= i) {
                i = range.end;
                continue;
            }
            let len = bytes[i..].iter().take_while(|&&byte| word_byte(&grammar, byte)).count();
            if len == 0 {
                i += 1;
                continue;
            }
            if grammar.is_ident_start(bytes[i]) && len >= 3 && block.body.start + i != skip {
                names.push(code[i..i + len].to_owned());
            }
            i += len;
        }
    }
    names
}

/// What could finish `word` in `text`, best first: words that start with it in the same case, then in
/// any case; common functions after the rest; shorter first. Empty when the word is already one of them (so Enter breaks the line).
pub fn code_completions(text: &str, word: &CodeWord) -> Vec<Completion> {
    let grammar = grammar(word.language);
    let prefix = word.token.query.as_str();
    let lower = prefix.to_ascii_lowercase();
    // SQL typed in capitals gets capitals.
    let upper = grammar.ignore_case && prefix.bytes().all(|byte| !byte.is_ascii_lowercase());
    let listed = [
        (grammar.keywords, CompletionKind::Keyword),
        (grammar.types, CompletionKind::Type),
        (grammar.constants, CompletionKind::Constant),
        (grammar.builtins, CompletionKind::Builtin),
    ];
    // The framework's words come before the language's common functions, so a hook reads "React".
    let framework_words = word.framework.into_iter().flat_map(|framework| {
        let kind = CompletionKind::Framework(framework);
        framework.words().iter().map(move |word| Completion { word: (*word).to_owned(), kind })
    });
    let (own, builtins) = listed.split_at(3);
    let words_of = |lists: &[(&'static [&'static str], CompletionKind)]| {
        lists
            .iter()
            .flat_map(|&(words, kind)| {
                words.iter().map(move |word| {
                    let word = if upper { word.to_ascii_uppercase() } else { (*word).to_owned() };
                    Completion { word, kind }
                })
            })
            .collect::<Vec<_>>()
    };
    let candidates = words_of(own)
        .into_iter()
        .chain(framework_words)
        .chain(words_of(builtins))
        .chain(
            names_in(text, word.language, word.token.range.start)
                .into_iter()
                .map(|word| Completion { word, kind: CompletionKind::Name }),
        );
    let mut seen = HashSet::new();
    let mut found = Vec::new();
    for candidate in candidates {
        if candidate.word == prefix {
            return Vec::new();
        }
        let fits = candidate.word.len() > prefix.len() && candidate.word.to_ascii_lowercase().starts_with(&lower);
        if fits && seen.insert(candidate.word.clone()) {
            found.push(candidate);
        }
    }
    found.sort_by(|a, b| {
        // Common functions are guesses: the language's own words and the note's names go first.
        let key = |c: &Completion| (!c.word.starts_with(prefix), c.kind == CompletionKind::Builtin, c.word.len());
        key(a).cmp(&key(b)).then_with(|| a.word.cmp(&b.word))
    });
    found.truncate(MAX_COMPLETIONS);
    found
}

/// Spaces Tab inserts at byte `at` of `text`: the language's indent inside a code block, else `None`.
pub fn code_indent_at(text: &str, at: usize) -> Option<usize> {
    let language = block_at(text, at)?.language?;
    Some(grammar(language).indent)
}

#[cfg(test)]
#[path = "code_completion_tests.rs"]
mod tests;
