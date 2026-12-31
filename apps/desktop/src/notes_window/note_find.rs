//! ⌘F in the open note: finding words in its text and replacing them. The match being looked at is the
//! text's selection; the bar is `note_find_bar`, the matching `note_find_matches`.

use std::ops::Range;

use gpui::{AppContext, Context, Entity, Focusable, Subscription, Window};
use gpui_ce_elements::editable_text::{EditableTextState, StringStorage, TextChanged};

use super::NotesWindow;
use super::markdown_editor_style::markdown_highlighter;
use super::note_find_matches::{find_matches, next_match, replace_all};

/// The find bar while it is open.
pub(super) struct NoteFind {
    pub query: Entity<EditableTextState>,
    pub replacement: Entity<EditableTextState>,
    /// The line to replace with is open.
    pub replacing: bool,
    pub matches: Vec<Range<usize>>,
    _query_changes: Subscription,
}

impl NotesWindow {
    /// ⌘F: in the note while it is being read or written, else in the list of notes.
    pub(super) fn find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let in_list = self.focus.is_focused(window) || self.search_input.focus_handle(cx).is_focused(window);
        let Some(open) = self.open_note.as_ref().filter(|_| !in_list && self.editor_mode.shows_text()) else {
            return self.focus_search(window, cx);
        };
        let text = open.input.read(cx);
        let selected = text.as_str()[text.selection_byte_range()].to_owned();
        self.close_popovers();
        self.reset_quick_insert();
        if self.find.is_none() {
            let query = cx.new(|cx| EditableTextState::new(StringStorage::default(), cx));
            let replacement = cx.new(|cx| EditableTextState::new(StringStorage::default(), cx));
            let changes = cx.subscribe(&query, |this, _, _: &TextChanged, cx| {
                this.refresh_find(cx);
                this.step_find(false, cx);
            });
            self.find = Some(NoteFind { query, replacement, replacing: false, matches: Vec::new(), _query_changes: changes });
        }
        if let Some(find) = &self.find {
            let query = find.query.clone();
            query.update(cx, |query, cx| {
                if !selected.trim().is_empty() && !selected.contains('\n') {
                    query.emplace(&selected, cx);
                }
                query.select_document(cx);
            });
            window.focus(&query.focus_handle(cx), cx);
        }
        self.refresh_find(cx);
    }

    /// The text or the words changed: finds them again and marks them in the text.
    pub(super) fn refresh_find(&mut self, cx: &mut Context<Self>) {
        let (Some(find), Some(open)) = (&mut self.find, &self.open_note) else {
            return;
        };
        find.matches = find_matches(open.input.read(cx).as_str(), find.query.read(cx).as_str());
        self.restyle_text(cx);
    }

    /// Gives the open note's text its colours again: after a find, or a new theme.
    pub(super) fn restyle_text(&self, cx: &mut Context<Self>) {
        let Some(open) = &self.open_note else {
            return;
        };
        let query = self.find.as_ref().map(|find| find.query.read(cx).as_str().to_owned()).unwrap_or_default();
        let highlighter = markdown_highlighter(&self.theme, query);
        open.input.update(cx, |input, cx| input.set_highlighter(Some(highlighter), cx));
        cx.notify();
    }

    /// The match selected in the text, counted from 0.
    pub(super) fn current_match(&self, cx: &Context<Self>) -> Option<usize> {
        let selection = self.open_note.as_ref()?.input.read(cx).selection_byte_range();
        self.find.as_ref()?.matches.iter().position(|found| *found == selection)
    }

    /// Enter / ⇧Enter, ⌘G / ⌘⇧G and the arrows: selects the next match (or the one before), in view.
    pub(super) fn step_find(&mut self, back: bool, cx: &mut Context<Self>) {
        let (Some(find), Some(open)) = (&self.find, &self.open_note) else {
            return;
        };
        let selection = open.input.read(cx).selection_byte_range();
        if let Some(index) = next_match(&find.matches, &selection, back) {
            let found = find.matches[index].clone();
            open.input.update(cx, |input, cx| input.select_byte_range(found, cx));
        }
        cx.notify();
    }

    /// Replaces the match selected (none yet: goes to one first), then goes to the next.
    pub(super) fn replace_match(&mut self, cx: &mut Context<Self>) {
        if let Some(index) = self.current_match(cx)
            && let (Some(find), Some(open)) = (&self.find, &self.open_note)
            && self.note(open.id).is_some_and(|note| note.stored.deleted_at.is_none())
        {
            let (found, with) = (find.matches[index].clone(), find.replacement.read(cx).as_str().to_owned());
            let caret = found.start + with.len();
            open.input.update(cx, |input, cx| input.edit_range_and_place_caret(found, &with, caret, cx));
            self.refresh_find(cx);
        }
        self.step_find(false, cx);
    }

    /// Replaces every match; one ⌘Z brings them all back.
    pub(super) fn replace_all_matches(&mut self, cx: &mut Context<Self>) {
        let (Some(find), Some(open)) = (&self.find, &self.open_note) else {
            return;
        };
        if self.note(open.id).is_none_or(|note| note.stored.deleted_at.is_some()) {
            return;
        }
        let edit = replace_all(open.input.read(cx).as_str(), &find.matches, find.replacement.read(cx).as_str());
        if let Some((range, text)) = edit {
            let caret = range.start;
            open.input.update(cx, |input, cx| input.edit_range_and_place_caret(range, &text, caret, cx));
            self.refresh_find(cx);
        }
    }

    /// Enter in the bar. `false` when the keys are elsewhere.
    pub(super) fn find_on_enter(&mut self, back: bool, window: &Window, cx: &mut Context<Self>) -> bool {
        let Some(find) = &self.find else {
            return false;
        };
        if find.query.focus_handle(cx).is_focused(window) {
            self.step_find(back, cx);
        } else if find.replacement.focus_handle(cx).is_focused(window) {
            self.replace_match(cx);
        } else {
            return false;
        }
        true
    }

    /// ⌥⌘F: opens the bar with its second line, or from the bar shows and hides that line.
    pub(super) fn toggle_replace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.find.is_none() {
            self.find(window, cx);
            if let Some(find) = &mut self.find {
                find.replacing = true;
            }
        } else if let Some(find) = &mut self.find {
            find.replacing = !find.replacing;
            let field = if find.replacing { &find.replacement } else { &find.query };
            window.focus(&field.focus_handle(cx), cx);
        }
        cx.notify();
    }

    /// Tab goes from one of the bar's fields to the other, opening the second line.
    pub(super) fn find_on_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(find) = &mut self.find else {
            return false;
        };
        let (query, replacement) = (find.query.focus_handle(cx), find.replacement.focus_handle(cx));
        let next = if query.is_focused(window) {
            find.replacing = true;
            replacement
        } else if replacement.is_focused(window) {
            query
        } else {
            return false;
        };
        window.focus(&next, cx);
        cx.notify();
        true
    }

    /// Esc or ✕: the bar goes, the match stays selected in the text. `false` when it was not open.
    pub(super) fn close_find(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.find.take().is_none() {
            return false;
        }
        self.restyle_text(cx);
        self.focus_editor(window, cx);
        true
    }
}
