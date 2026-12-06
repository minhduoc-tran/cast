//! The `Manage Aliases` command: a list of apps and commands, the ones with
//! an alias first (with nothing typed), to search through and give aliases.
//! Enter types an alias for the selected one (see `alias_actions`), ⌃X
//! removes its alias, Esc goes back to the search.

use cast_engine::alias_target_names;
use gpui::{Context, Window};

use super::{LauncherMode, LauncherView};
use crate::ui_strings::command_language;

/// Every app fits: the list with nothing typed is the whole catalog.
const ALIAS_LIST_LIMIT: usize = 500;

impl LauncherView {
    pub(crate) fn is_alias_mode(&self) -> bool {
        self.mode == LauncherMode::Aliases
    }

    pub(super) fn open_alias_manager(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_settings(window, cx);
        self.disarm_command();
        self.leave_every_mode(cx);
        self.mode = LauncherMode::Aliases;
        self.clear_query(cx);
        self.on_alias_query_changed("", cx);
        self.is_expanded = true;
        self.sync_card_glass(window, cx);
    }

    /// Back to the main search (Esc with an empty query).
    pub(super) fn close_alias_manager(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.leave_alias_mode(cx);
        self.sync_card_glass(window, cx);
        cx.notify();
    }

    pub(super) fn leave_alias_mode(&mut self, cx: &mut Context<Self>) {
        if !self.is_alias_mode() {
            return;
        }
        self.mode = LauncherMode::Search;
        self.alias_edit = None;
        self.alias_reselect = None;
        self.results = Vec::new();
        self.selected_index = 0;
        self.scroll_offset = 0;
        self.is_expanded = !self.query_input.read(cx).as_str().trim().is_empty();
    }

    pub(super) fn on_alias_query_changed(&mut self, query: &str, cx: &mut Context<Self>) {
        let language = command_language(self.settings.language);
        self.results = self.engine.search_aliasable(query, ALIAS_LIST_LIMIT, language);
        let reselect = self.alias_reselect.take();
        self.selected_index = reselect.and_then(|hit| self.results.iter().position(|row| *row == hit)).unwrap_or(0);
        // The render scrolls the selection into view.
        self.scroll_offset = 0;
        cx.notify();
    }

    /// ⌃X: the selected row loses its alias (every one written for it).
    pub(super) fn remove_selected_alias(&mut self, cx: &mut Context<Self>) {
        let Some(hit) = self.results.get(self.selected_index).cloned() else {
            return;
        };
        let before = self.settings.aliases.len();
        self.settings.aliases.retain(|_, target| !alias_target_names(target, &hit));
        if self.settings.aliases.len() == before {
            return;
        }
        self.persist_settings();
        self.apply_aliases();
        self.alias_reselect = Some(hit);
        let typed = self.query_input.read(cx).as_str().to_owned();
        self.on_alias_query_changed(&typed, cx);
    }
}
