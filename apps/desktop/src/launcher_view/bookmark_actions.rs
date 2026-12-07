//! Bookmarks (see `cast_engine::Bookmarks`): ⌘D on an app, command, file,
//! folder or (in the clipboard history) copied text bookmarks it (or not any
//! more), ⌘⇧D types the name it is found by under `@bookmark` (see
//! `alias_actions`); both are also in its ⌘K menu.
//! Saved in `bookmarks.db` next to the config file, as they change.

use std::path::Path;

use cast_clipboard::ClipContent;
use cast_engine::{SearchEngine, SearchHit, bookmark_key};
use cast_storage::BookmarkStore;
use gpui::{Context, Window};

use super::LauncherView;
use super::alias_actions::NamePurpose;
use crate::bookmark_strings::BookmarkStrings;

/// Beside `config.toml` (or `$CAST_CONFIG_PATH`).
const BOOKMARK_FILE_NAME: &str = "bookmarks.db";

/// Opens the database and hands its bookmarks to `engine`. `None` when
/// there is nowhere to keep it, or it can't be opened (said on stderr).
pub(super) fn open_bookmark_store(settings_path: Option<&Path>, engine: &mut SearchEngine) -> Option<BookmarkStore> {
    let path = settings_path?.parent()?.join(BOOKMARK_FILE_NAME);
    let store = BookmarkStore::open(&path)
        .inspect_err(|error| eprintln!("cast: could not open {}: {error}", path.display()))
        .ok()?;
    match store.list() {
        Ok(saved) => engine.set_bookmarks(&saved),
        Err(error) => eprintln!("cast: could not read the bookmarks: {error}"),
    }
    Some(store)
}

impl LauncherView {
    /// ⌘D: the selected row is bookmarked, or not any more.
    pub(super) fn toggle_selected_bookmark(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let strings = BookmarkStrings::for_language(self.settings.language);
        if self.is_clipboard_mode() && self.selected_clip().is_some_and(|entry| entry.content.is_image()) {
            return self.show_hud(strings.hud_text_only, cx);
        }
        let Some(hit) = self.selected_hit_to_bookmark() else {
            return;
        };
        let Some(key) = bookmark_key(&hit) else {
            return;
        };
        let was_bookmarked = self.engine.bookmarks().contains(&hit);
        let saved = match &self.bookmark_store {
            Some(store) if was_bookmarked => store.remove(&key).map(drop),
            Some(store) => store.add(&key).map(drop),
            None => return self.show_hud(strings.hud_failed, cx),
        };
        match saved {
            Ok(()) => self.show_hud(if was_bookmarked { strings.hud_removed } else { strings.hud_added }, cx),
            Err(error) => {
                eprintln!("cast: could not save the bookmark: {error}");
                self.show_hud(strings.hud_failed, cx);
            }
        }
        self.reload_bookmarks();
        self.refresh_results(&hit, window, cx);
    }

    /// ⌘⇧D: the bar takes the name the selected row's bookmark is found by.
    pub(super) fn start_bookmark_rename(&mut self, cx: &mut Context<Self>) {
        let Some(hit) = self.selected_hit_to_bookmark().filter(|hit| bookmark_key(hit).is_some()) else {
            return;
        };
        let current = self.engine.bookmarks().name_of(&hit).unwrap_or_default().to_owned();
        self.start_name_edit(hit, NamePurpose::BookmarkName, &current, cx);
    }

    /// Enter after ⌘⇧D: `name` (blank: its own name again), bookmarking
    /// `hit` if it wasn't yet.
    pub(super) fn save_bookmark_name(&mut self, hit: &SearchHit, name: &str, cx: &mut Context<Self>) {
        let strings = BookmarkStrings::for_language(self.settings.language);
        let (Some(store), Some(key)) = (&self.bookmark_store, bookmark_key(hit)) else {
            return self.show_hud(strings.hud_failed, cx);
        };
        if let Err(error) = store.rename(&key, name) {
            eprintln!("cast: could not name the bookmark: {error}");
            self.show_hud(strings.hud_failed, cx);
        }
        self.reload_bookmarks();
    }

    /// As for a name, but not in `Manage Aliases` (whose ⌘K is off too); in
    /// the clipboard history, the selected clip's text (an image can't be).
    fn selected_hit_to_bookmark(&self) -> Option<SearchHit> {
        if self.is_clipboard_mode() {
            let is_free = !self.is_settings_open && self.name_edit.is_none();
            return match &self.selected_clip().filter(|_| is_free)?.content {
                ClipContent::Text(text) => Some(SearchHit::Text(text.clone())),
                ClipContent::Image(_) => None,
            };
        }
        self.selected_hit_to_name().filter(|_| !self.is_alias_mode())
    }

    fn reload_bookmarks(&mut self) {
        let Some(store) = &self.bookmark_store else {
            return;
        };
        match store.list() {
            Ok(saved) => self.engine.set_bookmarks(&saved),
            Err(error) => eprintln!("cast: could not read the bookmarks: {error}"),
        }
    }

    /// Searches again (a bookmark changed what `@bookmark` lists), keeping
    /// `hit` selected; if it left the list, the row that took its place.
    fn refresh_results(&mut self, hit: &SearchHit, window: &mut Window, cx: &mut Context<Self>) {
        // The clip list is the same; only its detail card changes.
        if self.is_clipboard_mode() {
            return cx.notify();
        }
        let typed = self.query_input.read(cx).as_str().to_owned();
        let index = self.selected_index;
        self.reselect = Some(hit.clone());
        self.on_query_changed(&typed, window, cx);
        if self.results.get(self.selected_index) != Some(hit) {
            self.selected_index = index.min(self.results.len().saturating_sub(1));
        }
    }

    /// The row selected after a refresh: the one waiting in `reselect` if
    /// it is still listed, else the first.
    pub(super) fn take_reselect_index(&mut self) -> usize {
        let reselect = self.reselect.take();
        reselect.and_then(|hit| self.results.iter().position(|row| *row == hit)).unwrap_or(0)
    }
}
