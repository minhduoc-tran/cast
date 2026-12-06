//! The file half of search: the scanned files with their names folded once
//! (thousands of them are matched on every keystroke), ranked by match
//! quality, then the most recently modified, then the shorter name.
//!
//! Built off the main thread ([`FileIndex::new`] folds every name), then
//! handed to the engine with `SearchEngine::set_file_index`.

use std::cmp::Reverse;
use std::path::Path;

use cast_indexing::FileEntry;
use cast_matching::{SCORE_PREFIX, fold, match_folded, match_word_start};

/// How picky a file search is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileMatch {
    /// The main search: the name, or a word of it, starts with the query.
    /// The extension doesn't count as a word there: "md" or "pn" would
    /// otherwise list every `.md` or `.png`.
    Strong,
    /// File search: any match, substrings too.
    Any,
}

#[derive(Default)]
pub struct FileIndex {
    files: Vec<IndexedFile>,
}

struct IndexedFile {
    entry: FileEntry,
    folded_name: String,
    /// Without the extension: "bao cao" for "Báo cáo.xlsx".
    folded_stem: String,
    /// "xlsx"; `None` for folders and names without one.
    folded_extension: Option<String>,
}

impl FileIndex {
    pub fn new(files: Vec<FileEntry>) -> Self {
        let files = files
            .into_iter()
            .map(|entry| {
                // A folder's dot ("v1.2") is no extension.
                let stem = Path::new(&entry.name).file_stem().and_then(|stem| stem.to_str());
                let stem = if entry.is_folder { None } else { stem };
                let stem = stem.unwrap_or(&entry.name);
                let extension = Path::new(&entry.name).extension().and_then(|ext| ext.to_str());
                let folded_extension = if entry.is_folder { None } else { extension.map(fold) };
                IndexedFile { folded_name: fold(&entry.name), folded_stem: fold(stem), folded_extension, entry }
            })
            .collect();
        Self { files }
    }

    pub fn len(&self) -> usize {
        self.files.len()
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    /// Files and folders matching `query` that `keep` lets through, best
    /// first. A last word written as an extension (`.json`, `*.py`,
    /// `report .pdf`) keeps only files with it (or one starting with it:
    /// `.js` also finds `.json`, after `.js`).
    pub(crate) fn matches(
        &self,
        query: &str,
        kind: FileMatch,
        keep: impl Fn(&FileEntry) -> bool,
        limit: usize,
    ) -> Vec<FileEntry> {
        let (name_query, extension) = split_extension(query);
        let (query, extension) = (fold(name_query), extension.map(fold));
        let name_score = |file: &IndexedFile| match kind {
            // Only an extension typed: every file with it, newest first.
            _ if query.is_empty() => Some(SCORE_PREFIX),
            FileMatch::Any => match_folded(&query, &file.folded_name),
            // The whole name typed out ("notes.md") still counts.
            FileMatch::Strong => match_word_start(&query, &file.folded_name)
                .filter(|&score| score >= SCORE_PREFIX)
                .or_else(|| match_word_start(&query, &file.folded_stem)),
        };
        // The exact extension a little above the longer ones it begins.
        let extension_bonus = |file: &IndexedFile| match (&extension, &file.folded_extension) {
            (None, _) => Some(0),
            (Some(wanted), Some(has)) if has == wanted => Some(1),
            (Some(wanted), Some(has)) if has.starts_with(wanted.as_str()) => Some(0),
            (Some(_), _) => None,
        };
        let score = |file: &IndexedFile| Some(name_score(file)? * 2 + extension_bonus(file)?);
        let kept = self.files.iter().filter(|file| keep(&file.entry));
        let mut scored: Vec<(u32, &IndexedFile)> = kept.filter_map(|file| score(file).map(|score| (score, file))).collect();
        scored.sort_by(|(score_a, a), (score_b, b)| {
            score_b
                .cmp(score_a)
                .then_with(|| b.entry.modified.cmp(&a.entry.modified))
                .then_with(|| a.entry.name.len().cmp(&b.entry.name.len()))
                .then_with(|| a.folded_name.cmp(&b.folded_name))
        });
        scored.into_iter().take(limit).map(|(_, file)| file.entry.clone()).collect()
    }

    /// Files (not folders: theirs changes with anything inside) by the time
    /// they were last modified, newest first.
    pub fn recent(&self, limit: usize) -> Vec<FileEntry> {
        self.newest(|file| !file.is_folder, limit)
    }

    /// The entries `keep` lets through, last modified first.
    pub(crate) fn newest(&self, keep: impl Fn(&FileEntry) -> bool, limit: usize) -> Vec<FileEntry> {
        let mut files: Vec<&IndexedFile> = self.files.iter().filter(|file| keep(&file.entry)).collect();
        files.sort_by_key(|file| Reverse(file.entry.modified));
        files.into_iter().take(limit).map(|file| file.entry.clone()).collect()
    }
}

/// `"report .pdf"` → `("report", Some("pdf"))`; `".py"` and `"*.py"` →
/// `("", Some("py"))`; anything else is all name.
fn split_extension(query: &str) -> (&str, Option<&str>) {
    let query = query.trim();
    let (rest, last) = match query.rsplit_once(char::is_whitespace) {
        Some((rest, last)) => (rest.trim_end(), last),
        None => ("", query),
    };
    let extension = last.strip_prefix("*.").or_else(|| last.strip_prefix('.'));
    let is_extension = |text: &str| !text.is_empty() && text.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-');
    match extension {
        Some(extension) if is_extension(extension) => (rest, Some(extension)),
        _ => (query, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime};

    /// `age` seconds old.
    fn file(name: &str, age: u64) -> FileEntry {
        FileEntry {
            name: name.to_owned(),
            path: PathBuf::from(format!("/Users/me/Documents/{name}")),
            is_folder: !name.contains('.'),
            is_package: false,
            size: 1,
            modified: Some(SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000 - age)),
        }
    }

    fn names(entries: Vec<FileEntry>) -> Vec<String> {
        entries.into_iter().map(|entry| entry.name).collect()
    }

    #[test]
    fn better_matches_first_then_newer() {
        let index = FileIndex::new(vec![
            file("old report.pdf", 500),
            file("report-old.pdf", 900),
            file("report-new.pdf", 10),
            file("annual-report.pdf", 1),
        ]);
        assert_eq!(names(index.matches("report", FileMatch::Any, |_| true, 10)), [
            "report-new.pdf",
            "report-old.pdf",
            "annual-report.pdf",
            "old report.pdf"
        ]);
    }

    #[test]
    fn strong_matches_drop_substrings_and_extensions() {
        let index = FileIndex::new(vec![file("invoice.pdf", 1), file("my invoice.pdf", 1), file("xinvoicex.txt", 1)]);
        assert_eq!(names(index.matches("invoice", FileMatch::Strong, |_| true, 10)), ["invoice.pdf", "my invoice.pdf"]);
        assert_eq!(names(index.matches("invoice", FileMatch::Any, |_| true, 10)).len(), 3);
        // An extension alone is no match in the main search…
        assert!(index.matches("pdf", FileMatch::Strong, |_| true, 10).is_empty());
        assert_eq!(names(index.matches("pdf", FileMatch::Any, |_| true, 10)).len(), 2);
        // …but the full name typed out is.
        assert_eq!(names(index.matches("invoice.pdf", FileMatch::Strong, |_| true, 10)), ["invoice.pdf"]);
    }

    #[test]
    fn an_extension_alone_lists_those_files_newest_first() {
        let index = FileIndex::new(vec![
            file("old.json", 50),
            file("package.json", 5),
            file("app.js", 1),
            file("main.py", 1),
            file("json-notes", 1),
        ]);
        for kind in [FileMatch::Strong, FileMatch::Any] {
            assert_eq!(names(index.matches(".json", kind, |_| true, 10)), ["package.json", "old.json"]);
            assert_eq!(names(index.matches("*.py", kind, |_| true, 10)), ["main.py"]);
        }
        // `.js` first, then what begins with it.
        assert_eq!(names(index.matches(".js", FileMatch::Strong, |_| true, 10)), ["app.js", "package.json", "old.json"]);
    }

    #[test]
    fn a_name_and_an_extension_narrow_each_other() {
        let index = FileIndex::new(vec![file("Báo cáo.xlsx", 1), file("Báo cáo.pdf", 1), file("notes.xlsx", 1)]);
        assert_eq!(names(index.matches("bao cao .xlsx", FileMatch::Strong, |_| true, 10)), ["Báo cáo.xlsx"]);
        assert!(index.matches("missing .xlsx", FileMatch::Any, |_| true, 10).is_empty());
    }

    #[test]
    fn only_a_last_word_like_an_extension_is_one() {
        assert_eq!(split_extension("report .pdf"), ("report", Some("pdf")));
        assert_eq!(split_extension("*.tar"), ("", Some("tar")));
        assert_eq!(split_extension("package.json"), ("package.json", None));
        assert_eq!(split_extension("..."), ("...", None));
        assert_eq!(split_extension("."), (".", None));
    }

    #[test]
    fn vietnamese_names_match_without_marks() {
        let index = FileIndex::new(vec![file("Báo cáo tháng 12.xlsx", 1)]);
        assert_eq!(names(index.matches("bao cao", FileMatch::Strong, |_| true, 10)), ["Báo cáo tháng 12.xlsx"]);
    }

    #[test]
    fn recent_lists_newest_files_without_folders() {
        let index = FileIndex::new(vec![file("a.txt", 30), file("Projects", 0), file("b.txt", 10), file("c.txt", 20)]);
        assert_eq!(names(index.recent(2)), ["b.txt", "c.txt"]);
    }
}
