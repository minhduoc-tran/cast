//! Search engine: holds the indexed apps, the built-in commands, the
//! scanned files and what was opened lately, and answers queries with one
//! ranked list: the answer when the query is arithmetic (`2+2`), then apps
//! and commands, then a few files. A prefix (`@app`, `@file`, `@folder`,
//! `@recent`, `@bookmark`) narrows it to one kind (see `search_scope`); an alias puts
//! its app or command first (see `search_aliases`). `search_files` is
//! the file search on its own. The UI only calls these; it never filters or
//! ranks on its own.

mod bookmarks;
mod file_search;
mod recent_items;
mod scoped_search;
mod search_aliases;
mod search_scope;
mod web_link;

pub use bookmarks::{Bookmark, Bookmarks, bookmark_key, text_title};
pub use cast_calc::Calculation;
use cast_commands::{COMMANDS, CommandId, CommandLanguage, CommandSpec};
use cast_indexing::{AppEntry, FileEntry};
use cast_matching::{SCORE_WORD_PREFIX, fold, match_score};
pub use file_search::FileIndex;
use file_search::FileMatch;
use recent_items::RecentItems;
pub use search_aliases::{Aliases, SCORE_ALIAS, alias_target_names, same_alias};
pub use search_scope::SearchScope;
pub use search_scope::split_scope;
use search_scope::scopes_being_typed;

/// A hit on a keyword or on the name in the other UI language is a weaker
/// signal than a hit on the name shown: it counts as at most a word-prefix
/// match, minus this. So "settings" still opens System Settings, and an
/// English query like "man" doesn't put "Khoá màn hình" first.
const SECONDARY_PENALTY: u32 = 50;
/// Files in the main search: at most this many, after the apps and commands,
/// only on a strong match (see `FileMatch::Strong`) to a query of at least
/// `ROOT_FILE_MIN_QUERY` characters.
const ROOT_FILE_LIMIT: usize = 5;
const ROOT_FILE_MIN_QUERY: usize = 2;

#[derive(Debug, Clone, PartialEq)]
pub enum SearchHit {
    App(AppEntry),
    Command(CommandId),
    /// The query worked out: always the first hit when there is one.
    Calculation(Calculation),
    /// A file or folder from the scanned folders.
    File(FileEntry),
    /// A prefix being typed (`@f` → `@file`): picking it fills it in.
    Scope(SearchScope),
    /// A complete HTTP(S) link. Enter opens the page directly.
    OpenUrl(String),
    /// Search the web for the query (trimmed): always the last row, the
    /// only one when nothing on the Mac matches.
    WebSearch(String),
    /// Bookmarked text (from the clipboard history): Enter pastes it. Only
    /// under `@bookmark`.
    Text(String),
}

impl SearchHit {
    pub fn as_app(&self) -> Option<&AppEntry> {
        match self {
            Self::App(app) => Some(app),
            Self::Command(_) | Self::Calculation(_) | Self::File(_) | Self::Scope(_) | Self::OpenUrl(_) | Self::WebSearch(_) | Self::Text(_) => None,
        }
    }

    pub fn as_file(&self) -> Option<&FileEntry> {
        match self {
            Self::File(file) => Some(file),
            Self::App(_) | Self::Command(_) | Self::Calculation(_) | Self::Scope(_) | Self::OpenUrl(_) | Self::WebSearch(_) | Self::Text(_) => None,
        }
    }
}

pub struct SearchEngine {
    apps: Vec<AppEntry>,
    files: FileIndex,
    recent: RecentItems,
    aliases: Aliases,
    bookmarks: Bookmarks,
}

impl SearchEngine {
    pub fn new(apps: Vec<AppEntry>) -> Self {
        Self {
            apps,
            files: FileIndex::default(),
            recent: RecentItems::default(),
            aliases: Aliases::default(),
            bookmarks: Bookmarks::default(),
        }
    }

    /// The aliases from the settings (`[aliases]`: alias → app or command).
    pub fn set_aliases<'a>(&mut self, pairs: impl IntoIterator<Item = (&'a str, &'a str)>) {
        self.aliases = Aliases::new(pairs);
    }

    pub fn aliases(&self) -> &Aliases {
        &self.aliases
    }

    /// Replaces the file index with a new scan (see `cast_indexing::scan_files`).
    pub fn set_files(&mut self, files: Vec<FileEntry>) {
        self.files = FileIndex::new(files);
    }

    /// Swaps in an index built elsewhere (off the main thread); returns the
    /// old one, so dropping its thousands of paths can happen there too.
    pub fn set_file_index(&mut self, index: FileIndex) -> FileIndex {
        std::mem::replace(&mut self.files, index)
    }

    pub fn file_count(&self) -> usize {
        self.files.len()
    }

    /// Files and folders only, best match first; with an empty query, the
    /// files modified most recently.
    pub fn search_files(&self, query: &str, limit: usize) -> Vec<SearchHit> {
        let files = if query.trim().is_empty() {
            self.files.recent(limit)
        } else {
            self.files.matches(query, FileMatch::Any, |_| true, limit)
        };
        files.into_iter().map(SearchHit::File).collect()
    }

    /// Scans the standard macOS app folders and builds an engine from them.
    pub fn from_installed_apps() -> Self {
        Self::new(cast_indexing::scan_applications(&cast_indexing::default_app_directories()))
    }

    pub fn app_count(&self) -> usize {
        self.apps.len()
    }

    /// Best matches first, at most `limit`. Ties go to the shorter name, then
    /// alphabetical, so "Notes" ranks above "Notes Helper" for "no".
    /// On equal scores an app beats a command: an installed app is the more
    /// specific thing to have typed. `language` is the UI's, whose command
    /// names count fully (see `SECONDARY_PENALTY`). An answer to an
    /// arithmetic query comes first, then the matches as usual, then a few
    /// files (see `ROOT_FILE_LIMIT`), and last "search the web" (kept within
    /// `limit` unless that is 1). After a prefix, only its kind (see
    /// `search_in_scope`); while one is being typed, the prefixes come first
    /// and the web row is left out. A complete web link opens directly.
    pub fn search(&self, query: &str, limit: usize, language: CommandLanguage) -> Vec<SearchHit> {
        if limit == 0 {
            return Vec::new();
        }
        if let Some((scope, rest)) = split_scope(query) {
            return self.search_in_scope(scope, rest, limit);
        }
        if let Some(url) = web_link::web_link(query) {
            return vec![SearchHit::OpenUrl(url)];
        }
        let scopes = scopes_being_typed(query);
        let web = (!query.trim().is_empty() && scopes.is_empty()).then(|| SearchHit::WebSearch(query.trim().to_owned()));
        let scopes = scopes.into_iter().map(SearchHit::Scope);
        let calculation = cast_calc::eval_query(query).map(SearchHit::Calculation);
        let matches = self.apps_and_commands(query, language);
        let files = if fold(query.trim()).chars().count() >= ROOT_FILE_MIN_QUERY {
            self.files.matches(query, FileMatch::Strong, |_| true, ROOT_FILE_LIMIT)
        } else {
            Vec::new()
        };
        let files = files.into_iter().map(SearchHit::File);
        let room = if web.is_some() && limit > 1 { limit - 1 } else { limit };
        let mut hits: Vec<SearchHit> = scopes.chain(calculation).chain(matches).chain(files).take(room).collect();
        if hits.len() < limit {
            hits.extend(web);
        }
        hits
    }

    /// Apps and commands matching `query` (names and aliases), best first:
    /// ties to an app over a command, then the shorter name, then A–Z.
    fn apps_and_commands(&self, query: &str, language: CommandLanguage) -> impl Iterator<Item = SearchHit> + '_ {
        let aliases = self.aliases.hits(query);
        let apps = self.apps.iter().filter_map(|app| {
            let score = match_score(query, &app.name).max(aliases.app_score(app))?;
            Some((score, app.name.as_str(), Candidate::App(app)))
        });
        let commands = COMMANDS.iter().filter_map(|spec| {
            let score = command_score(query, spec, language).max(aliases.command_score(spec.id))?;
            Some((score, spec.text(language).name, Candidate::Command(spec.id)))
        });
        let mut scored: Vec<(u32, &str, Candidate<'_>)> = apps.chain(commands).collect();

        scored.sort_by(|(score_a, name_a, candidate_a), (score_b, name_b, candidate_b)| {
            score_b
                .cmp(score_a)
                .then_with(|| candidate_a.is_command().cmp(&candidate_b.is_command()))
                .then_with(|| name_a.len().cmp(&name_b.len()))
                .then_with(|| name_a.to_lowercase().cmp(&name_b.to_lowercase()))
        });
        scored.into_iter().map(|(_, _, candidate)| match candidate {
            Candidate::App(app) => SearchHit::App(app.clone()),
            Candidate::Command(id) => SearchHit::Command(id),
        })
    }

    /// What `Manage Aliases` lists: with nothing typed, what has an alias (by
    /// alias), then every other app A–Z; else the apps and commands matching.
    pub fn search_aliasable(&self, query: &str, limit: usize, language: CommandLanguage) -> Vec<SearchHit> {
        if !query.trim().is_empty() {
            return self.apps_and_commands(query, language).take(limit).collect();
        }
        let aliased = self.aliases.targets(&self.apps);
        let mut apps: Vec<&AppEntry> = self.apps.iter().filter(|app| !aliased.iter().any(|hit| hit.as_app() == Some(*app))).collect();
        apps.sort_by_key(|app| app.name.to_lowercase());
        aliased.iter().cloned().chain(apps.into_iter().map(|app| SearchHit::App(app.clone()))).take(limit).collect()
    }
}

/// Borrowed while ranking; only the `limit` winners get cloned.
enum Candidate<'a> {
    App(&'a AppEntry),
    Command(CommandId),
}

impl Candidate<'_> {
    fn is_command(&self) -> bool {
        matches!(self, Self::Command(_))
    }
}

/// Best of: the shown name at full score, or the other language's name or a
/// keyword at a reduced one.
fn command_score(query: &str, spec: &CommandSpec, language: CommandLanguage) -> Option<u32> {
    let shown = match_score(query, spec.text(language).name);
    let secondary = std::iter::once(spec.other_name(language))
        .chain(spec.keywords.iter().copied())
        .filter_map(|text| match_score(query, text))
        .map(|score| score.min(SCORE_WORD_PREFIX) - SECONDARY_PENALTY);
    shown.into_iter().chain(secondary).max()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn app(name: &str) -> AppEntry {
        AppEntry {
            id: format!("/Applications/{name}.app"),
            name: name.to_owned(),
            path: PathBuf::from(format!("/Applications/{name}.app")),
            version: None,
            bundle_id: None,
        }
    }

    /// Apps by name, commands by their English name (English UI).
    fn names(engine: &SearchEngine, query: &str) -> Vec<String> {
        names_in(engine, query, CommandLanguage::En)
    }

    /// Without the web row, which ends every list (see `the_web_row_comes_last`).
    fn names_in(engine: &SearchEngine, query: &str, language: CommandLanguage) -> Vec<String> {
        engine
            .search(query, 10, language)
            .into_iter()
            .filter(|hit| !matches!(hit, SearchHit::WebSearch(_)))
            .map(|hit| match hit {
                SearchHit::App(app) => app.name,
                SearchHit::Command(id) => id.spec().en.name.to_owned(),
                SearchHit::Calculation(calc) => format!("= {}", calc.display),
                SearchHit::File(file) => format!("file {}", file.name),
                SearchHit::Scope(scope) => scope.keyword().to_owned(),
                SearchHit::OpenUrl(url) => format!("open {url}"),
                SearchHit::WebSearch(query) => format!("web {query}"),
                SearchHit::Text(text) => format!("text {text}"),
            })
            .collect()
    }

    #[test]
    fn better_match_tier_ranks_first() {
        let engine = SearchEngine::new(vec![app("Visual Studio Code"), app("Codex"), app("Xcode")]);
        // prefix "Codex" > word-prefix "...Code" > substring "Xcode"
        assert_eq!(names(&engine, "code"), vec!["Codex", "Visual Studio Code", "Xcode"]);
    }

    #[test]
    fn ties_prefer_shorter_names() {
        let engine = SearchEngine::new(vec![app("Notes Helper"), app("Notes")]);
        // The `Quick Notes` command matches at a word start only: after both.
        assert_eq!(names(&engine, "no"), vec!["Notes", "Notes Helper", "Quick Notes"]);
    }

    #[test]
    fn limit_caps_the_result_count() {
        let engine = SearchEngine::new(vec![app("Safari"), app("Safe Exam"), app("Safety")]);
        assert_eq!(engine.search("saf", 2, CommandLanguage::En).len(), 2);
    }

    #[test]
    fn commands_rank_alongside_apps() {
        let engine = SearchEngine::new(vec![app("Clock")]);
        assert_eq!(names(&engine, "lock"), ["Lock Screen", "Clock"]);
    }

    #[test]
    fn apps_win_ties_with_commands() {
        let engine = SearchEngine::new(vec![app("System Settings")]);
        assert_eq!(names(&engine, "settings")[..2], ["System Settings", "cast Settings"]);
    }

    #[test]
    fn vietnamese_ui_matches_names_without_marks() {
        let engine = SearchEngine::new(Vec::new());
        assert_eq!(names_in(&engine, "khoa", CommandLanguage::Vi)[0], "Lock Screen");
        assert_eq!(names_in(&engine, "tat may", CommandLanguage::Vi)[0], "Shut Down");
    }

    #[test]
    fn the_other_language_and_keywords_rank_below_apps() {
        let engine = SearchEngine::new(vec![app("Battery Toolkit"), app("Caffeinated")]);
        // Still found: English UI, Vietnamese name; Vietnamese UI, English name.
        assert_eq!(names_in(&engine, "khoa", CommandLanguage::En), ["Lock Screen"]);
        assert_eq!(names_in(&engine, "lock", CommandLanguage::Vi), ["Lock Screen"]);
        // But below an app that matches as well: "bat" is "Bật/tắt…" in Vietnamese.
        assert_eq!(names(&engine, "bat")[0], "Battery Toolkit");
        assert_eq!(names(&engine, "caffeinate"), ["Caffeinated", "Toggle Keep Awake"]);
        assert_eq!(names(&engine, "reboot"), ["Restart"]);
    }

    #[test]
    fn arithmetic_puts_the_answer_first() {
        let engine = SearchEngine::new(vec![app("2048"), app("Calculator")]);
        assert_eq!(names(&engine, "2+2"), ["= 4"]);
        assert_eq!(names(&engine, "2048"), ["2048"]);
        assert_eq!(engine.search("6*7", 1, CommandLanguage::En).len(), 1);
    }

    fn file(name: &str) -> FileEntry {
        FileEntry {
            name: name.to_owned(),
            path: PathBuf::from(format!("/Users/me/Documents/{name}")),
            is_folder: false,
            is_package: false,
            size: 1,
            modified: None,
        }
    }

    #[test]
    fn files_follow_apps_and_commands_on_strong_matches_only() {
        let mut engine = SearchEngine::new(vec![app("Notes")]);
        engine.set_files(vec![file("notes.txt"), file("meeting notes.md"), file("footnotes.md")]);
        assert_eq!(names(&engine, "notes"), ["Notes", "Quick Notes", "file notes.txt", "file meeting notes.md"]);
        // One letter matches too much to list files in the main search.
        assert_eq!(names(&engine, "n")[..1], ["Notes"]);
        assert!(!names(&engine, "n").iter().any(|name| name.starts_with("file ")));
    }

    #[test]
    fn main_search_lists_a_few_files_at_most() {
        let mut engine = SearchEngine::new(Vec::new());
        engine.set_files((0..20).map(|n| file(&format!("draft {n}.txt"))).collect());
        let files = engine.search("draft", 50, CommandLanguage::En).into_iter().filter(|hit| hit.as_file().is_some());
        assert_eq!(files.count(), ROOT_FILE_LIMIT);
        assert_eq!(engine.search_files("draft", 50).len(), 20);
    }

    #[test]
    fn the_main_search_finds_files_by_extension() {
        let mut engine = SearchEngine::new(vec![app("Python Launcher")]);
        engine.set_files(vec![file("main.py"), file("notes.md"), file("setup.py")]);
        let found = names(&engine, ".py");
        assert_eq!(found.len(), 2);
        assert!(found.iter().all(|name| name.ends_with(".py")));
    }

    #[test]
    fn file_search_has_weak_matches_too() {
        let mut engine = SearchEngine::new(vec![app("Footnote")]);
        engine.set_files(vec![file("footnotes.md")]);
        // Substring only: not in the main search, but in file search.
        assert!(engine.search("notes", 10, CommandLanguage::En).iter().all(|hit| hit.as_file().is_none()));
        assert_eq!(engine.search_files("notes", 10).len(), 1);
        assert!(engine.search_files("notes", 10)[0].as_app().is_none());
    }

    #[test]
    fn the_web_row_comes_last() {
        let engine = SearchEngine::new(vec![app("Safari"), app("Safe Exam")]);
        let hits = engine.search(" saf ", 10, CommandLanguage::En);
        assert_eq!(hits.last(), Some(&SearchHit::WebSearch("saf".into())));
        // Kept within the limit: it takes the last place.
        let hits = engine.search("saf", 2, CommandLanguage::En);
        assert_eq!(hits, [SearchHit::App(app("Safari")), SearchHit::WebSearch("saf".into())]);
        // Nothing on the Mac: the only row.
        assert_eq!(engine.search("phở bò", 10, CommandLanguage::En), [SearchHit::WebSearch("phở bò".into())]);
        // Not while a prefix is being picked, nor after one.
        for query in ["@f", "@app x"] {
            let hits = engine.search(query, 10, CommandLanguage::En);
            assert!(!hits.iter().any(|hit| matches!(hit, SearchHit::WebSearch(_))), "{query}");
        }
    }

    #[test]
    fn an_alias_puts_its_target_first() {
        let mut engine = SearchEngine::new(vec![app("Notes"), app("Obsidian"), app("Visual Studio Code")]);
        engine.set_aliases([("notes", "Obsidian"), ("vs", "visual studio code"), ("lk", "Lock Screen")]);
        // Above an app named exactly like the alias: the user chose it.
        assert_eq!(names(&engine, "notes")[..2], ["Obsidian", "Notes"]);
        assert_eq!(names(&engine, "VS")[0], "Visual Studio Code");
        assert_eq!(names(&engine, "lk")[0], "Lock Screen");
        // The start of an alias counts like the start of a name.
        assert!(names(&engine, "no").contains(&"Obsidian".to_owned()));
        // After `@app` too.
        assert_eq!(names(&engine, "@app vs")[0], "Visual Studio Code");
        // Gone with its entry.
        engine.set_aliases([("ob", "Not Installed")]);
        assert_eq!(names(&engine, "ob"), ["Obsidian"]);
    }

    #[test]
    fn manage_aliases_lists_the_aliased_first_then_every_app() {
        let mut engine = SearchEngine::new(vec![app("Zen"), app("Notes"), app("Calendar")]);
        engine.set_aliases([("b", "Zen"), ("lk", "Lock Screen"), ("brw", "Zen"), ("x", "Gone")]);
        let list = |query: &str| -> Vec<String> {
            let hits = engine.search_aliasable(query, 10, CommandLanguage::En);
            hits.into_iter()
                .map(|hit| match hit {
                    SearchHit::App(app) => app.name,
                    SearchHit::Command(id) => id.spec().en.name.to_owned(),
                    other => format!("{other:?}"),
                })
                .collect()
        };
        assert_eq!(list(""), ["Zen", "Lock Screen", "Calendar", "Notes"]);
        // Typed: apps and commands only (no files, web row or answer).
        assert_eq!(list("lock"), ["Lock Screen"]);
        assert_eq!(list("brw"), ["Zen"]);
    }

    #[test]
    fn empty_query_returns_nothing() {
        let engine = SearchEngine::new(vec![app("Safari")]);
        assert!(engine.search("", 10, CommandLanguage::En).is_empty());
    }
}
