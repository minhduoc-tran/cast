//! The bookmarks behind `@bookmark`: apps, commands, files, folders and
//! pieces of copied text the user keeps at hand, each with an optional name to find it by. The
//! UI keeps them in `cast_storage::BookmarkStore` and hands the saved rows to
//! `SearchEngine::set_bookmarks`, which looks each one up again (what is
//! gone is left out until it is back).

use std::path::Path;

use cast_commands::CommandId;
use cast_indexing::file_entry_at;
use cast_matching::match_score;
use cast_storage::{BookmarkKey, BookmarkKind, StoredBookmark};

use crate::{SearchEngine, SearchHit};

/// A bookmarked text is matched on this much of its start.
const TEXT_MATCH_MAX_BYTES: usize = 1024;

pub struct Bookmark {
    pub key: BookmarkKey,
    pub hit: SearchHit,
    /// The name it was given, if any.
    pub name: Option<String>,
}

/// Newest first.
#[derive(Default)]
pub struct Bookmarks {
    items: Vec<Bookmark>,
}

impl Bookmarks {
    pub fn get(&self, hit: &SearchHit) -> Option<&Bookmark> {
        let key = bookmark_key(hit)?;
        self.items.iter().find(|bookmark| bookmark.key == key)
    }

    /// `get` for a copied text, without making a hit of it (no copy).
    pub fn get_text(&self, text: &str) -> Option<&Bookmark> {
        self.items.iter().find(|bookmark| bookmark.key.kind == BookmarkKind::Text && bookmark.key.target == text)
    }

    pub fn contains(&self, hit: &SearchHit) -> bool {
        self.get(hit).is_some()
    }

    /// The name `hit`'s bookmark was given.
    pub fn name_of(&self, hit: &SearchHit) -> Option<&str> {
        self.get(hit)?.name.as_deref()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// All of them, newest first, for an empty `query`; else the ones whose
    /// given name or own name (a command's in either language) matches,
    /// best first, newest first on a tie.
    fn matching(&self, query: &str, limit: usize) -> Vec<SearchHit> {
        let query = query.trim();
        if query.is_empty() {
            return self.items.iter().take(limit).map(|bookmark| bookmark.hit.clone()).collect();
        }
        let mut scored: Vec<(u32, &Bookmark)> = self
            .items
            .iter()
            .filter_map(|bookmark| {
                let given = bookmark.name.as_deref().and_then(|name| match_score(query, name));
                let own = own_names(&bookmark.hit).into_iter().filter_map(|name| match_score(query, name)).max();
                Some((given.max(own)?, bookmark))
            })
            .collect();
        // Stable: equal scores keep the newest first.
        scored.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
        scored.into_iter().take(limit).map(|(_, bookmark)| bookmark.hit.clone()).collect()
    }
}

/// How a bookmarked text is shown in a row: its first line that has
/// something on it, cut to a row's worth.
pub fn text_title(text: &str) -> String {
    const TITLE_MAX_CHARS: usize = 200;
    let line = text.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or_default();
    line.chars().take(TITLE_MAX_CHARS).collect()
}

/// What a bookmark of `hit` is saved as; `None` for what can't be
/// bookmarked (an answer, a prefix row, the web row).
pub fn bookmark_key(hit: &SearchHit) -> Option<BookmarkKey> {
    let (kind, target) = match hit {
        SearchHit::App(app) => (BookmarkKind::App, app.path.to_string_lossy().into_owned()),
        SearchHit::File(file) => (BookmarkKind::File, file.path.to_string_lossy().into_owned()),
        SearchHit::Command(id) => (BookmarkKind::Command, id.key()),
        SearchHit::Text(text) => (BookmarkKind::Text, text.clone()),
        SearchHit::Plugin(_) | SearchHit::InstallPlugin(_) | SearchHit::Update(_) | SearchHit::Calculation(_) | SearchHit::Scope(_) | SearchHit::OpenUrl(_) | SearchHit::WebSearch(_) => return None,
    };
    Some(BookmarkKey { kind, target })
}

fn own_names(hit: &SearchHit) -> Vec<&str> {
    match hit {
        SearchHit::App(app) => vec![&app.name],
        SearchHit::File(file) => vec![&file.name],
        SearchHit::Command(id) => vec![id.spec().en.name, id.spec().vi.name],
        // Its start: enough to find it, without matching against megabytes.
        SearchHit::Text(text) => vec![&text[..text.floor_char_boundary(TEXT_MATCH_MAX_BYTES)]],
        SearchHit::Plugin(_) | SearchHit::InstallPlugin(_) | SearchHit::Update(_) | SearchHit::Calculation(_) | SearchHit::Scope(_) | SearchHit::OpenUrl(_) | SearchHit::WebSearch(_) => Vec::new(),
    }
}

impl SearchEngine {
    /// The saved bookmarks (newest first), each looked up among the
    /// installed apps, on disk or among the commands.
    pub fn set_bookmarks(&mut self, stored: &[StoredBookmark]) {
        let items = stored
            .iter()
            .filter_map(|bookmark| {
                let target = Path::new(&bookmark.key.target);
                let hit = match bookmark.key.kind {
                    BookmarkKind::App => self.apps.iter().find(|app| app.path == target).cloned().map(SearchHit::App),
                    BookmarkKind::File => file_entry_at(target).map(SearchHit::File),
                    BookmarkKind::Command => CommandId::from_key(&bookmark.key.target).map(SearchHit::Command),
                    BookmarkKind::Text => Some(SearchHit::Text(bookmark.key.target.clone())),
                }?;
                Some(Bookmark { key: bookmark.key.clone(), hit, name: bookmark.name.clone() })
            })
            .collect();
        self.bookmarks = Bookmarks { items };
    }

    pub fn bookmarks(&self) -> &Bookmarks {
        &self.bookmarks
    }

    pub(crate) fn bookmarks_matching(&self, query: &str, limit: usize) -> Vec<SearchHit> {
        self.bookmarks.matching(query, limit)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use cast_commands::CommandLanguage;
    use cast_indexing::AppEntry;

    use super::*;

    fn app(name: &str) -> AppEntry {
        let path = PathBuf::from(format!("/Applications/{name}.app"));
        AppEntry { id: path.display().to_string(), name: name.to_owned(), path, version: None, bundle_id: None }
    }

    fn stored(kind: BookmarkKind, target: &str, name: Option<&str>) -> StoredBookmark {
        let key = BookmarkKey { kind, target: target.to_owned() };
        StoredBookmark { key, name: name.map(str::to_owned), created_at: 0 }
    }

    fn engine() -> SearchEngine {
        let mut engine = SearchEngine::new(vec![app("Safari"), app("Notes")]);
        engine.set_bookmarks(&[
            stored(BookmarkKind::Command, "LockScreen", None),
            stored(BookmarkKind::App, "/Applications/Safari.app", Some("web")),
            stored(BookmarkKind::App, "/Applications/Gone.app", None),
            stored(BookmarkKind::File, "/no/such/file.txt", Some("gone")),
            stored(BookmarkKind::Command, "NoSuchCommand", None),
            stored(BookmarkKind::Text, "ssh deploy@10.0.0.7 -p 2222", Some("server")),
        ]);
        engine
    }

    fn names(engine: &SearchEngine, query: &str) -> Vec<String> {
        engine
            .search(query, 10, CommandLanguage::En)
            .iter()
            .map(|hit| match hit {
                SearchHit::App(app) => app.name.clone(),
                SearchHit::Command(id) => id.spec().en.name.to_owned(),
                SearchHit::File(file) => file.name.clone(),
                SearchHit::Scope(scope) => scope.keyword().to_owned(),
                SearchHit::Text(text) => text.clone(),
                other => format!("{other:?}"),
            })
            .collect()
    }

    #[test]
    fn the_prefix_lists_what_still_exists_newest_first() {
        let engine = engine();
        let all = ["Lock Screen", "Safari", "ssh deploy@10.0.0.7 -p 2222"];
        assert_eq!(names(&engine, "@bookmark"), all);
        assert_eq!(names(&engine, "@bm"), all);
        assert_eq!(engine.bookmarks().len(), 3);
    }

    #[test]
    fn found_by_given_name_own_name_or_the_other_language() {
        let engine = engine();
        assert_eq!(names(&engine, "@bookmark web"), ["Safari"]);
        assert_eq!(names(&engine, "@bookmark safa"), ["Safari"]);
        assert_eq!(names(&engine, "@bookmark khoa man hinh"), ["Lock Screen"]);
        assert!(names(&engine, "@bookmark notes").is_empty(), "not bookmarked");
        assert_eq!(names(&engine, "@bm server"), ["ssh deploy@10.0.0.7 -p 2222"]);
        assert_eq!(names(&engine, "@bm deploy"), ["ssh deploy@10.0.0.7 -p 2222"]);
    }

    #[test]
    fn keys_and_names_of_hits() {
        let engine = engine();
        let safari = SearchHit::App(app("Safari"));
        assert_eq!(engine.bookmarks().name_of(&safari), Some("web"));
        assert!(engine.bookmarks().contains(&SearchHit::Command(CommandId::LockScreen)));
        assert!(!engine.bookmarks().contains(&SearchHit::App(app("Notes"))));
        assert_eq!(bookmark_key(&SearchHit::WebSearch("x".into())), None);
        let text = engine.bookmarks().get_text("ssh deploy@10.0.0.7 -p 2222").unwrap();
        assert_eq!(text.name.as_deref(), Some("server"));
        assert!(engine.bookmarks().get_text("ssh").is_none());
        let key = bookmark_key(&SearchHit::Command(CommandId::Sleep)).unwrap();
        assert_eq!((key.kind, key.target.as_str()), (BookmarkKind::Command, "Sleep"));
    }
}
