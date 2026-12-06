//! Giving the selected app or command an alias, from `Manage Aliases`
//! (Enter) or the search (⌘⇧A):
//! the search bar shows a chip "Alias · Safari" and its current alias;
//! Enter saves what is typed into `[aliases]` (empty removes it), Esc
//! leaves it as it was. After saving, the bar holds the new alias, so the
//! list shows it working: its app or command first.

use cast_engine::{SearchHit, alias_target_names, same_alias};
use gpui::Context;

use super::{LauncherMode, LauncherView};
use crate::alias_strings::AliasStrings;
use crate::command_icons::TAG;
use crate::search_bar::ScopeChip;

pub(super) struct AliasEdit {
    hit: SearchHit,
    /// How `[aliases]` names it: the app's name, the command's English name
    /// (the same whatever the UI language).
    target: String,
    /// In the chip: the app's name, the command's in the UI language.
    shown: String,
    /// The query before ⌘⇧A, back after Esc.
    typed_before: String,
}

impl LauncherView {
    /// ⌘⇧A: on an app or a command in the main search.
    pub(super) fn start_alias_edit(&mut self, cx: &mut Context<Self>) {
        let is_listing = matches!(self.mode, LauncherMode::Search | LauncherMode::Aliases);
        let is_searching = is_listing && !self.is_settings_open && self.alias_edit.is_none();
        let Some(hit) = self.results.get(self.selected_index).filter(|_| is_searching).cloned() else {
            return;
        };
        let (target, shown) = match &hit {
            SearchHit::App(app) => (app.name.clone(), app.name.clone()),
            SearchHit::Command(id) => {
                let language = crate::ui_strings::command_language(self.settings.language);
                (id.spec().en.name.to_owned(), id.spec().text(language).name.to_owned())
            }
            _ => return,
        };
        let current = self.engine.aliases().of(&hit).unwrap_or_default().to_owned();
        let typed_before = self.query_input.read(cx).as_str().to_owned();
        self.file_action_menu = None;
        self.alias_edit = Some(AliasEdit { hit, target, shown, typed_before });
        // The input's change finds an alias being typed: no search runs.
        self.query_input.update(cx, |input, cx| input.emplace(current.as_str(), cx));
        cx.notify();
    }

    /// Enter (`save`) or Esc. `false` when no alias was being typed.
    pub(super) fn finish_alias_edit(&mut self, save: bool, cx: &mut Context<Self>) -> bool {
        let Some(edit) = self.alias_edit.take() else {
            return false;
        };
        let alias = self.query_input.read(cx).as_str().trim().to_owned();
        if save {
            self.save_alias(&edit, &alias);
        }
        // In the search, a new alias stays typed, to show it at work; in
        // `Manage Aliases`, the list comes back with the row still selected.
        let shows_new_alias = save && !alias.is_empty() && !self.is_alias_mode();
        let query = if shows_new_alias { alias } else { edit.typed_before.clone() };
        if self.is_alias_mode() {
            self.alias_reselect = Some(edit.hit.clone());
        }
        self.query_input.update(cx, |input, cx| input.emplace(query.as_str(), cx));
        cx.notify();
        true
    }

    /// `alias` becomes `edit`'s only one; it leaves whatever it named before.
    fn save_alias(&mut self, edit: &AliasEdit, alias: &str) {
        self.settings.aliases.retain(|key, target| {
            let is_this_ones = alias_target_names(target, &edit.hit);
            let is_taken = !alias.is_empty() && same_alias(key, alias);
            !is_this_ones && !is_taken
        });
        if !alias.is_empty() {
            self.settings.aliases.insert(alias.to_owned(), edit.target.clone());
        }
        self.persist_settings();
        self.apply_aliases();
    }

    /// The engine's aliases, from the settings.
    pub(super) fn apply_aliases(&mut self) {
        let aliases = self.settings.aliases.iter().map(|(alias, target)| (alias.as_str(), target.as_str()));
        self.engine.set_aliases(aliases);
    }

    pub(super) fn alias_chip(&self, language: cast_config::Language) -> Option<ScopeChip> {
        let edit = self.alias_edit.as_ref()?;
        let strings = AliasStrings::for_language(language);
        Some(ScopeChip { glyph: TAG, label: format!("{} · {}", strings.chip, edit.shown).into(), placeholder: strings.placeholder })
    }
}
