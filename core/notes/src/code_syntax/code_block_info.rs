//! What a fenced block's info string says, for its header and line numbers. One way to write it:
//!
//! ```` ```php title="src/Order.php" line=12 ````
//!
//! the language first (a framework may follow: ```` ```py django ````), then `title="…"`, the file the code comes
//! from, and `line=N`, the number of its first line. With a title but no language, the title's extension names it.

use super::{CodeFramework, CodeLanguage};

/// Longest title kept (a header, not a paragraph).
const MAX_TITLE_CHARS: usize = 120;

/// A fenced block's info string, read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CodeBlockInfo {
    pub language: Option<CodeLanguage>,
    pub framework: Option<CodeFramework>,
    /// The first word when it names no language Cast knows (```` ```brainfuck ````), as written.
    pub unknown_language: Option<String>,
    /// `title="…"`: the file the code comes from.
    pub title: Option<String>,
    /// `line=N`: the number of its first line (1 otherwise).
    pub start_line: Option<usize>,
}

/// Reads `info`, the text after the opening fence.
pub fn code_block_info(info: &str) -> CodeBlockInfo {
    let mut found = CodeBlockInfo::default();
    let mut language_word = None;
    for (index, word) in info_words(info).into_iter().enumerate() {
        match word.split_once('=') {
            Some((key, value)) => {
                let value = value.trim_matches(['"', '\'']).trim();
                match key.to_ascii_lowercase().as_str() {
                    "title" if !value.is_empty() => found.title = Some(value.chars().take(MAX_TITLE_CHARS).collect()),
                    "line" => found.start_line = value.parse().ok().filter(|&number| number >= 1),
                    _ => {}
                }
            }
            None if index == 0 => language_word = Some(word.strip_prefix("language-").unwrap_or(&word).to_owned()),
            None => {}
        }
    }
    let extension = found.title.as_deref().map(extension_or_name);
    found.language = language_word.as_deref().and_then(CodeLanguage::from_alias);
    // A framework after the language, else one the title's extension names (`App.vue`).
    found.framework = CodeFramework::from_info(info).or_else(|| extension.and_then(CodeFramework::from_info));
    found.language = found
        .language
        .or_else(|| extension.and_then(CodeLanguage::from_alias))
        .or_else(|| found.framework.map(CodeFramework::language));
    if found.language.is_none() && found.framework.is_none() {
        found.unknown_language = language_word;
    }
    found
}

/// The words of `info`, a quoted value (`title="My file.php"`) kept whole.
pub(super) fn info_words(info: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quote: Option<char> = None;
    for ch in info.trim().chars() {
        match quote {
            Some(open) if ch == open => quote = None,
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch.is_whitespace() || ch == ',' => {
                if !word.is_empty() {
                    words.push(std::mem::take(&mut word));
                }
                continue;
            }
            _ => {}
        }
        word.push(ch);
    }
    if !word.is_empty() {
        words.push(word);
    }
    words
}

/// What a file name says its language is: the extension (`php`), or the whole name (`Dockerfile`, `Makefile`).
fn extension_or_name(file: &str) -> &str {
    let name = file.rsplit('/').next().unwrap_or(file);
    match name.rsplit_once('.') {
        Some((_, extension)) if !extension.is_empty() => extension,
        _ => name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(text: &str) -> CodeBlockInfo {
        code_block_info(text)
    }

    #[test]
    fn a_language_alone() {
        assert_eq!(info("php"), CodeBlockInfo { language: Some(CodeLanguage::Php), ..Default::default() });
        assert_eq!(info(""), CodeBlockInfo::default());
        let unknown = info("brainfuck");
        assert_eq!((unknown.language, unknown.unknown_language.as_deref()), (None, Some("brainfuck")));
    }

    #[test]
    fn title_and_line() {
        let read = info(r#"php title="src/Domain/Order.php" line=12"#);
        assert_eq!(read.language, Some(CodeLanguage::Php));
        assert_eq!(read.title.as_deref(), Some("src/Domain/Order.php"));
        assert_eq!(read.start_line, Some(12));
        assert_eq!(info(r#"ts title="my file.ts""#).title.as_deref(), Some("my file.ts"), "a quoted name keeps its spaces");
        assert_eq!(info("go line=0").start_line, None);
        assert_eq!(info("go line=x").start_line, None);
        assert_eq!(info(r#"go title="""#).title, None);
    }

    #[test]
    fn without_a_language_the_title_names_it() {
        let read = info(r#"title="src/Order.php""#);
        assert_eq!((read.language, read.unknown_language), (Some(CodeLanguage::Php), None));
        assert_eq!(info(r#"title="Dockerfile""#).language, Some(CodeLanguage::Dockerfile));
        assert_eq!(info(r#"title="App.vue""#).framework, Some(CodeFramework::Vue));
    }

    #[test]
    fn frameworks_follow_the_language() {
        let read = info(r#"py django title="views.py""#);
        assert_eq!((read.language, read.framework), (Some(CodeLanguage::Python), Some(CodeFramework::Django)));
    }
}
