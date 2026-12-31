//! The `@` prefixes (see `cast_engine::SearchScope`) and the opened-lately
//! list behind `@recent`, kept in `recent.txt` next to the config file so it
//! outlives a restart.
//!
//! A prefix typed out (`@app ` with its space) or picked from its row turns
//! into a chip in the search bar, apart from the text: the query input then
//! holds only what follows it. Backspace in an empty input, or Esc once the
//! text is cleared, takes the chip away.

use std::path::{Path, PathBuf};

use cast_engine::{SearchEngine, SearchHit, SearchScope, split_scope};
use cast_indexing::FileEntry;
use gpui::{Context, Keystroke, Window};

use super::{LauncherMode, LauncherView};

/// Beside `config.toml` (or `$CAST_CONFIG_PATH`).
const RECENT_FILE_NAME: &str = "recent.txt";

fn recent_file(settings_path: Option<&Path>) -> Option<PathBuf> {
    Some(settings_path?.parent()?.join(RECENT_FILE_NAME))
}

/// The installed apps, the aliases, plus what was opened lately (a few file lookups).
pub(super) fn startup_engine(settings_path: Option<&Path>, settings: &cast_config::LauncherSettings) -> SearchEngine {
    let mut engine = SearchEngine::from_installed_apps();
    if cast_indexing::plugin_directory().is_some() {
        engine.set_plugin_catalog(crate::plugin_registry::cached());
    }
    engine.set_aliases(settings.aliases.iter().map(|(alias, target)| (alias.as_str(), target.as_str())));
    if let Some(text) = recent_file(settings_path).and_then(|path| std::fs::read_to_string(path).ok()) {
        engine.restore_recent(&text);
    }
    engine
}

impl LauncherView {
    /// What the engine is asked: the chip's prefix back in front of `typed`.
    pub(super) fn full_query(&self, typed: &str) -> String {
        match self.scope {
            Some(scope) => format!("{} {typed}", scope.keyword()),
            None => typed.to_owned(),
        }
    }

    /// `@file`, `@folder` or `@recent` in use: an empty list is explained as
    /// in file search ("Scanning…", no access).
    pub(super) fn is_scoped_to_files(&self, cx: &gpui::App) -> bool {
        let query = self.full_query(self.query_input.read(cx).as_str());
        let is_file_scope = |scope| matches!(scope, SearchScope::Files | SearchScope::Folders | SearchScope::Recent);
        split_scope(&query).is_some_and(|(scope, _)| is_file_scope(scope))
    }

    /// `typed` starts with a whole prefix and a space (`@app saf`): the
    /// prefix becomes the chip and the input keeps the rest. `true` when it
    /// did; the input then changes again, which runs the search.
    pub(super) fn make_chip_from_typed(&mut self, typed: &str, cx: &mut Context<Self>) -> bool {
        let is_whole_word = typed.trim_start().contains(char::is_whitespace);
        let Some((scope, rest)) = split_scope(typed).filter(|_| is_whole_word && self.scope.is_none()) else {
            return false;
        };
        self.scope = Some(scope);
        let rest = rest.to_owned();
        self.query_input.update(cx, |input, cx| input.emplace(rest.as_str(), cx));
        true
    }

    /// Enter on a prefix row (or a click): its chip, with an empty input.
    pub(super) fn use_scope(&mut self, scope: SearchScope, cx: &mut Context<Self>) {
        self.scope = Some(scope);
        self.query_input.update(cx, |input, cx| input.emplace("", cx));
    }

    /// Back to the whole search, keeping what was typed after the chip.
    pub(super) fn remove_chip(&mut self, cx: &mut Context<Self>) {
        self.scope = None;
        let typed = self.query_input.read(cx).as_str().to_owned();
        self.query_input.update(cx, |input, cx| input.emplace(typed.as_str(), cx));
    }

    /// Backspace with nothing typed after the chip deletes the chip, as if
    /// it were the text before the caret.
    pub(super) fn intercept_chip_backspace(&mut self, keystroke: &Keystroke, cx: &mut Context<Self>) {
        let is_backspace = keystroke.key == "backspace" && !keystroke.modifiers.modified();
        let is_input_empty = self.query_input.read(cx).as_str().is_empty();
        let has_chip = self.scope.is_some()
            && self.mode == LauncherMode::Search
            && !self.is_settings_open
            && self.name_edit.is_none();
        if is_backspace && is_input_empty && has_chip {
            self.remove_chip(cx);
            cx.stop_propagation();
        }
    }

    /// `hit` was opened from cast: first under `@recent`, saved off the main thread.
    pub(super) fn remember_opened(&mut self, hit: &SearchHit, cx: &mut Context<Self>) {
        self.engine.note_opened(hit);
        let Some(path) = recent_file(self.settings_path.as_deref()) else {
            return;
        };
        let text = self.engine.recent_text();
        cx.background_executor()
            .spawn(async move {
                let folder = path.parent().map_or(Ok(()), std::fs::create_dir_all);
                let written = folder.and_then(|()| std::fs::write(&path, text));
                if let Err(error) = written {
                    eprintln!("cast: could not save {}: {error}", path.display());
                }
            })
            .detach();
    }

    /// Opening `file` (in its app or a chosen one) went as `opened` says:
    /// remembered when it worked, then the launcher hides.
    pub(super) fn after_opening_file(
        &mut self,
        file: FileEntry,
        opened: std::io::Result<()>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if opened.is_ok() {
            self.remember_opened(&SearchHit::File(file.clone()), cx);
        }
        self.hide_after(opened, &file.path, window, cx);
    }
}
