//! The main search narrowed by a prefix (see `search_scope`): `@app`,
//! `@file`, `@folder`, `@recent`, `@bookmark` (see `bookmarks`), and the
//! opened-lately list behind `@recent` (see `recent_items`).

use std::cmp::{Ordering, Reverse};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use cast_indexing::{AppEntry, FileEntry, expand_home, file_entry_at};
use cast_matching::match_score;

use crate::SearchEngine;
use crate::SearchHit;
use crate::file_search::FileMatch;
use crate::recent_items::{hit_path, parse_recent};
use crate::search_scope::SearchScope;

/// `@recent` mixes in this many of the files modified last in
/// `LANDING_FOLDERS` with what was opened from cast.
const RECENT_FILES_ON_DISK: usize = 50;
/// Where new files land: downloads, screenshots (the Desktop), documents
/// just saved. Elsewhere, apps keep rewriting their own data (photo and TV
/// libraries, build output), which is not "something new".
const LANDING_FOLDERS: [&str; 3] = ["~/Downloads", "~/Desktop", "~/Documents"];

impl SearchEngine {
    /// `query` is what follows the prefix; empty lists everything in the
    /// scope (apps by name, files and folders newest first).
    pub(crate) fn search_in_scope(&self, scope: SearchScope, query: &str, limit: usize) -> Vec<SearchHit> {
        let files = |keep: fn(&FileEntry) -> bool| {
            let files = if query.is_empty() {
                self.files.newest(keep, limit)
            } else {
                self.files.matches(query, FileMatch::Any, keep, limit)
            };
            files.into_iter().map(SearchHit::File).collect()
        };
        match scope {
            SearchScope::Extensions => self.extension_hits(query, limit),
            SearchScope::Apps => self.apps_matching(query, limit),
            SearchScope::Files => files(|file| !file.is_folder),
            SearchScope::Folders => files(|file| file.is_folder),
            SearchScope::Recent => self.recent_matching(query, limit),
            SearchScope::Bookmarks => self.bookmarks_matching(query, limit),
        }
    }

    /// One row per extension. Typing a command also finds it in this scope.
    pub(crate) fn extension_hits(&self, query: &str, limit: usize) -> Vec<SearchHit> {
        let entries = self.catalog.iter().filter_map(|offer| {
            let score = if query.is_empty() { 0 } else { match_score(query, &offer.name)? };
            let hit = self.installed_plugin(offer).cloned().map(SearchHit::App)
                .unwrap_or_else(|| SearchHit::InstallPlugin(offer.clone()));
            Some((score, hit))
        });
        let commands = self.plugins.iter().filter_map(|cmd| {
            Some((match_score(query, &cmd.name)?, SearchHit::Plugin(cmd.clone())))
        });
        let mut hits: Vec<_> = entries.chain(commands).collect();
        hits.sort_by_key(|(score, _)| Reverse(*score));
        hits.into_iter().take(limit).map(|(_, hit)| hit).collect()
    }

    /// Apps only: best match first, ties to the shorter name; all of them
    /// alphabetically for an empty query.
    fn apps_matching(&self, query: &str, limit: usize) -> Vec<SearchHit> {
        let aliases = self.aliases.hits(query);
        let score = |app: &AppEntry| match query.is_empty() {
            true => Some(0),
            false => match_score(query, &app.name).max(aliases.app_score(app)),
        };
        let mut apps: Vec<(u32, &AppEntry)> =
            self.apps.iter().filter_map(|app| score(app).map(|score| (score, app))).collect();
        // Everything listed (no query): plain alphabetical, short names not first.
        let by_length = |a: &AppEntry, b: &AppEntry| match query.is_empty() {
            true => Ordering::Equal,
            false => a.name.len().cmp(&b.name.len()),
        };
        apps.sort_by(|(score_a, a), (score_b, b)| {
            score_b
                .cmp(score_a)
                .then_with(|| by_length(a, b))
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        apps.into_iter().take(limit).map(|(_, app)| SearchHit::App(app.clone())).collect()
    }

    /// Opened from cast, and files modified lately, newest first, each once;
    /// a query keeps the ones whose name matches it (order unchanged).
    fn recent_matching(&self, query: &str, limit: usize) -> Vec<SearchHit> {
        let opened = self.recent.iter().cloned();
        let landing: Vec<PathBuf> = LANDING_FOLDERS.iter().filter_map(|folder| expand_home(folder)).collect();
        let has_landed =
            |file: &FileEntry| !file.is_folder && landing.iter().any(|folder| file.path.starts_with(folder));
        let on_disk = self.files.newest(has_landed, RECENT_FILES_ON_DISK).into_iter();
        let on_disk = on_disk.filter_map(|file| file.modified.map(|at| (SearchHit::File(file), at)));
        let mut items: Vec<(SearchHit, SystemTime)> = opened.chain(on_disk).collect();
        // Stable: on equal times, opened from cast stays first.
        items.sort_by_key(|(_, at)| Reverse(*at));
        let mut seen = HashSet::new();
        items
            .into_iter()
            .map(|(hit, _)| hit)
            .filter(|hit| hit_path(hit).is_some_and(|path| seen.insert(path.to_path_buf())))
            .filter(|hit| query.is_empty() || match_score(query, hit_name(hit)).is_some())
            .take(limit)
            .collect()
    }

    /// Remembers that `hit` (an app, file or folder) was just opened.
    pub fn note_opened(&mut self, hit: &SearchHit) {
        self.recent.record(hit, SystemTime::now());
    }

    /// The opened-lately list as text, for the UI to save.
    pub fn recent_text(&self) -> String {
        self.recent.to_text()
    }

    /// Reads back what `recent_text` saved: apps are looked up among the
    /// installed ones, files on disk; what is gone is dropped.
    pub fn restore_recent(&mut self, text: &str) {
        for (path, at) in parse_recent(text).into_iter().rev() {
            if let Some(hit) = self.hit_at(&path) {
                self.recent.record(&hit, at);
            }
        }
    }

    fn hit_at(&self, path: &Path) -> Option<SearchHit> {
        match self.apps.iter().find(|app| app.path == path) {
            Some(app) => Some(SearchHit::App(app.clone())),
            None => file_entry_at(path).map(SearchHit::File),
        }
    }
}

fn hit_name(hit: &SearchHit) -> &str {
    match hit {
        SearchHit::App(app) => &app.name,
        SearchHit::File(file) => &file.name,
        SearchHit::Command(_) | SearchHit::Plugin(_) | SearchHit::InstallPlugin(_) | SearchHit::Update(_) | SearchHit::Calculation(_) | SearchHit::Scope(_) | SearchHit::OpenUrl(_) | SearchHit::WebSearch(_) | SearchHit::Text(_) => "",
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use cast_commands::CommandLanguage;

    use super::*;

    fn app(name: &str) -> AppEntry {
        let path = PathBuf::from(format!("/Applications/{name}.app"));
        AppEntry { id: path.display().to_string(), name: name.to_owned(), path, version: None, bundle_id: None }
    }

    /// In `~/Downloads` (one of `LANDING_FOLDERS`), modified at second `modified`.
    fn entry(name: &str, is_folder: bool, modified: u64) -> FileEntry {
        entry_in("~/Downloads", name, is_folder, modified)
    }

    fn entry_in(folder: &str, name: &str, is_folder: bool, modified: u64) -> FileEntry {
        FileEntry {
            name: name.to_owned(),
            path: expand_home(folder).unwrap().join(name),
            is_folder,
            is_package: false,
            size: 1,
            modified: Some(SystemTime::UNIX_EPOCH + Duration::from_secs(modified)),
        }
    }

    fn engine() -> SearchEngine {
        let mut engine = SearchEngine::new(vec![app("Notes"), app("Safari"), app("Notion")]);
        engine.set_files(vec![
            entry("notes.txt", false, 10),
            entry("Notes", true, 30),
            entry("old.pdf", false, 5),
            entry("new.png", false, 20),
            // Rewritten by its app all the time: not new.
            entry_in("~/Pictures", "Photos Library.photoslibrary", false, 40),
        ]);
        engine
    }

    fn names(engine: &SearchEngine, query: &str) -> Vec<String> {
        let hits = engine.search(query, 10, CommandLanguage::En);
        hits.iter()
            .map(|hit| match hit {
                SearchHit::Scope(scope) => scope.keyword().to_owned(),
                SearchHit::WebSearch(query) => format!("web {query}"),
                other => hit_name(other).to_owned(),
            })
            .collect()
    }

    #[test]
    fn app_prefix_lists_only_apps() {
        let engine = engine();
        assert_eq!(names(&engine, "@app no"), ["Notes", "Notion"]);
        assert_eq!(names(&engine, "@app"), ["Notes", "Notion", "Safari"]);
        // No "Lock Screen" command, no files.
        assert_eq!(names(&engine, "@apps lock"), Vec::<String>::new());
    }

    #[test]
    fn file_and_folder_prefixes_split_files_from_folders() {
        let engine = engine();
        assert_eq!(names(&engine, "@file notes"), ["notes.txt"]);
        assert_eq!(names(&engine, "@folder notes"), ["Notes"]);
        assert_eq!(names(&engine, "@file"), ["Photos Library.photoslibrary", "new.png", "notes.txt", "old.pdf"]);
        assert_eq!(names(&engine, "@file .pdf"), ["old.pdf"]);
    }

    #[test]
    fn recent_mixes_opened_items_with_new_files_newest_first() {
        let mut engine = engine();
        let safari = engine.search("@app safari", 1, CommandLanguage::En).remove(0);
        engine.note_opened(&safari);
        let old = engine.search("@file old", 1, CommandLanguage::En).remove(0);
        engine.note_opened(&old);
        // Opened just now (old.pdf last), then files by modification; old.pdf once.
        assert_eq!(names(&engine, "@recent"), ["old.pdf", "Safari", "new.png", "notes.txt"]);
        assert_eq!(names(&engine, "@recent sa"), ["Safari"]);
    }

    #[test]
    fn the_opened_list_survives_a_restart() {
        let mut engine = engine();
        let notes = engine.search("@app notes", 1, CommandLanguage::En).remove(0);
        engine.note_opened(&notes);
        let saved = format!("{}1\t/no/such/file.txt\n", engine.recent_text());
        let mut restarted = SearchEngine::new(vec![app("Notes")]);
        restarted.restore_recent(&saved);
        assert_eq!(names(&restarted, "@recent"), ["Notes"]);
    }

    #[test]
    fn a_half_typed_prefix_offers_the_prefixes() {
        let engine = engine();
        assert_eq!(names(&engine, "@"), ["@app", "@file", "@folder", "@recent", "@bookmark", "@extensions"]);
        assert_eq!(names(&engine, "@f"), ["@file", "@folder"]);
    }
}
