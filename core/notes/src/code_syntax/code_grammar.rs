//! How each language's code is read for highlighting and completion: a small table of words and
//! comment, string and identifier rules per language (no parser, so the app stays light).

use super::code_grammar_tables as tables;
use super::{CodeLanguage, CodeTokenKind};

/// Which scanner reads the code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scanner {
    /// Words, comments, strings and numbers: most programming languages.
    Code,
    /// Tags, attributes and entities: HTML, XML.
    Markup,
    /// Selectors, properties and values.
    Css,
    /// Keys, strings, numbers and literals.
    Json,
    /// `key: value` lines.
    Yaml,
    /// `[section]` and `key = value` lines: TOML, INI, .env.
    KeyValue,
    /// `+` and `-` lines.
    Diff,
    /// Nothing is coloured.
    Plain,
}

/// The rules for one language. Word lists are what the language reserves or ships; they are also
/// what code completion offers before the note's own names.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Grammar {
    pub scanner: Scanner,
    pub keywords: &'static [&'static str],
    pub types: &'static [&'static str],
    pub constants: &'static [&'static str],
    /// Common functions and objects: offered by completion, not coloured.
    pub builtins: &'static [&'static str],
    pub line_comments: &'static [&'static str],
    pub block_comment: Option<(&'static str, &'static str)>,
    pub quotes: &'static [u8],
    /// Quotes whose strings may run over several lines (JavaScript's backtick).
    pub multiline_quotes: &'static [u8],
    /// `"""` and `'''` strings.
    pub triple_quotes: bool,
    /// Keywords match in any case (SQL).
    pub ignore_case: bool,
    /// Bytes besides letters, digits and `_` that identifiers may hold (`$` in JavaScript).
    pub ident_extra: &'static [u8],
    /// Bytes that may end an identifier (`?` and `!` in Ruby).
    pub ident_trailing: &'static [u8],
    /// A byte that, right before an identifier, makes it a variable, symbol or annotation.
    pub sigils: &'static [(u8, CodeTokenKind)],
    /// `#include` and friends at a line's start.
    pub hash_directives: bool,
    /// `Capitalized` names are types.
    pub capitalized_types: bool,
    /// JavaScript and TypeScript: `<Tag attr={…}>` is JSX.
    pub jsx: bool,
    /// Rust: `'a` is a lifetime unless it is a char literal, and `name!(` is a macro call.
    pub rust_quirks: bool,
    /// Spaces Tab inserts inside a block of this language.
    pub indent: usize,
}

pub(crate) const BASE: Grammar = Grammar {
    scanner: Scanner::Code,
    keywords: &[],
    types: &[],
    constants: &[],
    builtins: &[],
    line_comments: &[],
    block_comment: None,
    quotes: b"\"'",
    multiline_quotes: &[],
    triple_quotes: false,
    ignore_case: false,
    ident_extra: &[],
    ident_trailing: &[],
    sigils: &[],
    hash_directives: false,
    capitalized_types: false,
    rust_quirks: false,
    jsx: false,
    indent: 4,
};

/// The rules for `language`.
pub(crate) fn grammar(language: CodeLanguage) -> Grammar {
    use CodeLanguage as L;
    match language {
        L::Bash => tables::BASH,
        L::JavaScript => tables::JAVASCRIPT,
        L::TypeScript => tables::TYPESCRIPT,
        L::Python => tables::PYTHON,
        L::Rust => tables::RUST,
        L::Go => tables::GO,
        L::Swift => tables::SWIFT,
        L::Java => tables::JAVA,
        L::Kotlin => tables::KOTLIN,
        L::C => tables::C,
        L::Cpp => tables::CPP,
        L::CSharp => tables::CSHARP,
        L::ObjectiveC => tables::OBJECTIVE_C,
        L::Php => tables::PHP,
        L::Ruby => tables::RUBY,
        L::Dart => tables::DART,
        L::Scala => tables::SCALA,
        L::Lua => tables::LUA,
        L::Elixir => tables::ELIXIR,
        L::Haskell => tables::HASKELL,
        L::R => tables::R,
        L::Zig => tables::ZIG,
        L::PowerShell => tables::POWERSHELL,
        L::Sql => tables::SQL,
        L::GraphQL => tables::GRAPHQL,
        L::Dockerfile => tables::DOCKERFILE,
        L::Makefile => tables::MAKEFILE,
        L::Json => Grammar { scanner: Scanner::Json, constants: &["true", "false", "null"], indent: 2, ..BASE },
        L::Yaml => Grammar { scanner: Scanner::Yaml, indent: 2, ..BASE },
        L::Toml | L::Ini => Grammar { scanner: Scanner::KeyValue, ..BASE },
        L::Xml | L::Html => Grammar { scanner: Scanner::Markup, indent: 2, ..BASE },
        L::Css => Grammar { scanner: Scanner::Css, indent: 2, ..BASE },
        L::Diff => Grammar { scanner: Scanner::Diff, ..BASE },
        L::Markdown => Grammar { scanner: Scanner::Plain, indent: 2, ..BASE },
    }
}

impl Grammar {
    /// Whether `byte` can be inside an identifier.
    pub(crate) fn is_ident(&self, byte: u8) -> bool {
        byte.is_ascii_alphanumeric() || byte == b'_' || byte >= 0x80 || self.ident_extra.contains(&byte)
    }

    /// Whether `byte` can start an identifier.
    pub(crate) fn is_ident_start(&self, byte: u8) -> bool {
        self.is_ident(byte) && !byte.is_ascii_digit()
    }

    /// The length of the identifier at `at` (0 if none starts there), trailing `?`/`!` included.
    pub(crate) fn ident_len(&self, bytes: &[u8], at: usize) -> usize {
        if !bytes.get(at).is_some_and(|&byte| self.is_ident_start(byte)) {
            return 0;
        }
        let mut len = bytes[at..].iter().take_while(|&&byte| self.is_ident(byte)).count();
        let after = at + len;
        if bytes.get(after).is_some_and(|byte| self.ident_trailing.contains(byte)) && bytes.get(after + 1) != Some(&b'=')
        {
            len += 1;
        }
        len
    }

    fn has(&self, list: &[&str], word: &str) -> bool {
        if self.ignore_case {
            list.iter().any(|entry| entry.eq_ignore_ascii_case(word))
        } else {
            list.contains(&word)
        }
    }

    pub(crate) fn is_keyword(&self, word: &str) -> bool {
        self.has(self.keywords, word)
    }

    pub(crate) fn is_type(&self, word: &str) -> bool {
        self.has(self.types, word)
    }

    pub(crate) fn is_constant(&self, word: &str) -> bool {
        self.has(self.constants, word)
    }
}
