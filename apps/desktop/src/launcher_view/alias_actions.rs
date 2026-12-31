//! Typing a name for the selected row in the search bar: an alias for an
//! app or command, from `Manage Aliases` (Enter) or the search (⌘⇧A), or a
//! bookmark's name (⌘⇧D, see `bookmark_actions`). The bar shows a chip
//! ("Alias · Safari", "Bookmark · Safari") and the current name; Enter saves
//! what is typed (empty removes the alias, or gives the bookmark its own
//! name back), Esc leaves it as it was. After a new alias, the bar holds it,
//! so the list shows it working: its app or command first.

use cast_engine::{SearchHit, alias_target_names, same_alias};
use gpui::Context;

use super::{LauncherMode, LauncherView};
use crate::alias_strings::AliasStrings;
use crate::bookmark_strings::BookmarkStrings;
use crate::command_icons::{BOOKMARK, TAG};
use crate::search_bar::ScopeChip;

/// What the typed name is for.
pub(super) enum NamePurpose {
    /// How `[aliases]` names the target: the app's name, the command's
    /// English name (the same whatever the UI language).
    Alias { target: String },
    BookmarkName,
}

pub(super) struct NameEdit {
    pub(super) hit: SearchHit,
    pub(super) purpose: NamePurpose,
    /// In the chip: the app's or file's name, the command's in the UI language.
    pub(super) shown: String,
    /// The query before the edit, back after it.
    pub(super) typed_before: String,
}

impl LauncherView {
    /// The selected row, when a name can be typed for it: in the main
    /// search (or `Manage Aliases`), nothing else going on.
    pub(super) fn selected_hit_to_name(&self) -> Option<SearchHit> {
        let is_listing = matches!(self.mode, LauncherMode::Search | LauncherMode::Aliases | LauncherMode::Files);
        let is_searching = is_listing && !self.is_settings_open && self.name_edit.is_none();
        self.results.get(self.selected_index).filter(|_| is_searching).cloned()
    }

    /// ⌘⇧A: on an app or a command in the main search.
    pub(super) fn start_alias_edit(&mut self, cx: &mut Context<Self>) {
        let Some(hit) = self.selected_hit_to_name().filter(|_| self.mode != LauncherMode::Files) else {
            return;
        };
        let target = match &hit {
            SearchHit::App(app) => app.name.clone(),
            SearchHit::Command(id) => id.spec().en.name.to_owned(),
            _ => return,
        };
        let current = self.engine.aliases().of(&hit).unwrap_or_default().to_owned();
        self.start_name_edit(hit, NamePurpose::Alias { target }, &current, cx);
    }

    /// Puts the bar into naming `hit`, starting from `current`.
    pub(super) fn start_name_edit(&mut self, hit: SearchHit, purpose: NamePurpose, current: &str, cx: &mut Context<Self>) {
        let shown = self.hit_title(&hit);
        let typed_before = self.query_input.read(cx).as_str().to_owned();
        self.file_action_menu = None;
        self.name_edit = Some(NameEdit { hit, purpose, shown, typed_before });
        // The input's change finds a name being typed: no search runs.
        self.query_input.update(cx, |input, cx| input.emplace(current, cx));
        cx.notify();
    }

    /// The name a row shows: an app's or file's, a command's in the UI
    /// language, a text's first line.
    pub(super) fn hit_title(&self, hit: &SearchHit) -> String {
        match hit {
            SearchHit::App(app) => app.name.clone(),
            SearchHit::File(file) => file.name.clone(),
            SearchHit::Command(id) => {
                let language = crate::ui_strings::command_language(self.settings.language);
                id.spec().text(language).name.to_owned()
            }
            SearchHit::Text(text) => cast_engine::text_title(text),
            SearchHit::InstallPlugin(offer) => offer.name.to_owned(),
            SearchHit::Update(update) => update.name.clone(),
            SearchHit::Plugin(cmd) => cmd.name.clone(),
            SearchHit::Calculation(_) | SearchHit::Scope(_) | SearchHit::OpenUrl(_) | SearchHit::WebSearch(_) => String::new(),
        }
    }

    /// Enter (`save`) or Esc. `false` when no name was being typed.
    pub(super) fn finish_name_edit(&mut self, save: bool, cx: &mut Context<Self>) -> bool {
        let Some(edit) = self.name_edit.take() else {
            return false;
        };
        let name = self.query_input.read(cx).as_str().trim().to_owned();
        let is_alias = matches!(edit.purpose, NamePurpose::Alias { .. });
        if save {
            match &edit.purpose {
                NamePurpose::Alias { target } => self.save_alias(&edit.hit, target, &name),
                NamePurpose::BookmarkName => self.save_bookmark_name(&edit.hit, &name, cx),
            }
        }
        // In the search, a new alias stays typed, to show it at work; else
        // the list comes back with the row still selected.
        let shows_new_alias = save && is_alias && !name.is_empty() && !self.is_alias_mode();
        let query = if shows_new_alias { name } else { edit.typed_before.clone() };
        if !shows_new_alias {
            self.reselect = Some(edit.hit.clone());
        }
        self.query_input.update(cx, |input, cx| input.emplace(query.as_str(), cx));
        cx.notify();
        true
    }

    /// `alias` becomes `hit`'s only one; it leaves whatever it named before.
    fn save_alias(&mut self, hit: &SearchHit, target: &str, alias: &str) {
        self.settings.aliases.retain(|key, aliased| {
            let is_this_ones = alias_target_names(aliased, hit);
            let is_taken = !alias.is_empty() && same_alias(key, alias);
            !is_this_ones && !is_taken
        });
        if !alias.is_empty() {
            self.settings.aliases.insert(alias.to_owned(), target.to_owned());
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
        let edit = self.name_edit.as_ref()?;
        let (glyph, chip, placeholder) = match edit.purpose {
            NamePurpose::Alias { .. } => {
                let strings = AliasStrings::for_language(language);
                (TAG, strings.chip, strings.placeholder)
            }
            NamePurpose::BookmarkName => {
                let strings = BookmarkStrings::for_language(language);
                (BOOKMARK, strings.chip, strings.placeholder)
            }
        };
        Some(ScopeChip { glyph, label: format!("{chip} · {}", edit.shown).into(), placeholder })
    }
}
