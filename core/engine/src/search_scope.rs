//! Prefixes that narrow the main search to one kind of result, like look's
//! `a"` / `f"` / `d"` / `rc"`: `@app spotify`, `@file report`, `@folder`,
//! `@recent`, `@bookmark` (or `@bm`). A prefix counts once its word is complete (a space or the end
//! after it); while it is still being typed (`@`, `@f`) the matching ones
//! are offered as rows, so they can be found without reading the docs.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchScope {
    /// Installed apps only (no commands, no files).
    Apps,
    /// Files only, no folders.
    Files,
    /// Folders only.
    Folders,
    /// Opened from cast lately, and files that recently landed on disk.
    Recent,
    /// Bookmarked apps, commands, files and folders (see `bookmarks`).
    Bookmarks,
    Extensions,
}

impl SearchScope {
    pub const ALL: [SearchScope; 6] = [Self::Apps, Self::Files, Self::Folders, Self::Recent, Self::Bookmarks, Self::Extensions];

    /// What is typed for it, `@` included; also what a prefix row fills in.
    pub fn keyword(self) -> &'static str {
        match self {
            Self::Apps => "@app",
            Self::Files => "@file",
            Self::Folders => "@folder",
            Self::Recent => "@recent",
            Self::Bookmarks => "@bookmark",
            Self::Extensions => "@extensions",
        }
    }

    /// The words after `@` that pick it (the plural reads naturally too).
    fn words(self) -> &'static [&'static str] {
        match self {
            Self::Apps => &["app", "apps"],
            Self::Files => &["file", "files"],
            Self::Folders => &["folder", "folders"],
            Self::Recent => &["recent"],
            Self::Extensions => &["extensions", "extension", "ext"],
            Self::Bookmarks => &["bookmark", "bookmarks", "bm"],
        }
    }
}

/// `"@file  report"` → `(Files, "report")`, `"@app"` → `(Apps, "")`;
/// `None` without a complete prefix (`"@fi"`, `"report"`).
pub fn split_scope(query: &str) -> Option<(SearchScope, &str)> {
    let rest = query.trim_start().strip_prefix('@')?;
    let (word, tail) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    let word = word.to_lowercase();
    let scope = SearchScope::ALL.into_iter().find(|scope| scope.words().contains(&word.as_str()))?;
    Some((scope, tail.trim()))
}

/// The prefixes `query` is the start of: all of them for `"@"`, `Files`
/// and `Folders` for `"@f"`, none once a space is typed.
pub fn scopes_being_typed(query: &str) -> Vec<SearchScope> {
    let Some(word) = query.trim_start().strip_prefix('@') else {
        return Vec::new();
    };
    if word.chars().any(char::is_whitespace) {
        return Vec::new();
    }
    let word = word.to_lowercase();
    SearchScope::ALL
        .into_iter()
        .filter(|scope| scope.words().iter().any(|candidate| candidate.starts_with(word.as_str())))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_complete_prefix_splits_off_the_rest() {
        assert_eq!(split_scope("@file  bao cao "), Some((SearchScope::Files, "bao cao")));
        assert_eq!(split_scope("@app"), Some((SearchScope::Apps, "")));
        assert_eq!(split_scope("  @Recent x"), Some((SearchScope::Recent, "x")));
        assert_eq!(split_scope("@folders"), Some((SearchScope::Folders, "")));
        assert_eq!(split_scope("@bm web"), Some((SearchScope::Bookmarks, "web")));
    }

    #[test]
    fn half_typed_or_unknown_prefixes_are_not_one() {
        assert_eq!(split_scope("@fi"), None);
        assert_eq!(split_scope("@apple"), None);
        assert_eq!(split_scope("file report"), None);
        assert_eq!(split_scope("me@app"), None);
    }

    #[test]
    fn prefixes_being_typed_are_offered() {
        assert_eq!(scopes_being_typed("@"), SearchScope::ALL.to_vec());
        assert_eq!(scopes_being_typed("@F"), vec![SearchScope::Files, SearchScope::Folders]);
        assert_eq!(scopes_being_typed("@recent"), vec![SearchScope::Recent]);
        assert!(scopes_being_typed("@app x").is_empty());
        assert!(scopes_being_typed("@zz").is_empty());
        assert!(scopes_being_typed("app").is_empty());
    }
}
