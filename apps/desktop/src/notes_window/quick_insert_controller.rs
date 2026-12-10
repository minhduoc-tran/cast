//! The "/" menu's state in the notes window: when it opens (the caret ends a "/word" or a "[[title"),
//! its highlight and scroll, and what choosing an entry does. Also Enter carrying a list on.

use std::cell::Cell;

use cast_matching::fold;
use cast_notes::{continue_list, find_note_link_token, find_token};
use gpui::{Context, Focusable, Pixels, Point, ScrollHandle, Window, point, px};

use super::NotesWindow;
use super::quick_insert_menu_model::{QuickInsertMenu, insertion, menu_at, row_child_index, starts_group};
use crate::local_clock::local_now;

/// Most notes a "[[" lists.
const MAX_NOTES: usize = 30;

/// The menu, and the token Esc closed (it stays closed until that token ends).
#[derive(Default)]
pub(super) struct QuickInsertState {
    pub menu: Option<QuickInsertMenu>,
    dismissed_at: Option<usize>,
    /// Where the card was last drawn, for the token starting at that byte: typing after the
    /// "/" keeps it there through the frame before the text is laid out again.
    pub anchor: Cell<Option<(usize, Point<Pixels>)>>,
    /// The list's scroll: ↑↓ keep the highlighted row in view.
    pub scroll: ScrollHandle,
}

fn today() -> String {
    let now = local_now();
    format!("{:04}-{:02}-{:02}", now.year, now.month, now.day)
}

impl NotesWindow {
    /// The menu is up: it has a match, the text is shown and in focus.
    pub(super) fn quick_insert_visible(&self, window: &Window, cx: &Context<Self>) -> bool {
        self.quick_insert.menu.is_some()
            && self.editor_mode.shows_text()
            && self.open_note.as_ref().is_some_and(|open| open.input.focus_handle(cx).is_focused(window))
    }

    /// The notes (not in the Trash, not the open one) whose title holds `query`, in list order.
    fn notes_to_link(&self, query: &str) -> Vec<(i64, String)> {
        let (query, open) = (fold(query.trim()), self.selected_id());
        let untitled = self.strings().untitled;
        self.notes
            .iter()
            .filter(|note| note.stored.deleted_at.is_none() && Some(note.stored.id) != open)
            .filter(|note| note.title_matches(&query))
            .take(MAX_NOTES)
            .map(|note| {
                let title = note.stored.title.trim();
                (note.stored.id, if title.is_empty() { untitled.to_owned() } else { title.to_owned() })
            })
            .collect()
    }

    /// Re-reads the caret and text: opens, updates or closes the menu.
    pub(super) fn refresh_quick_insert(&mut self, cx: &mut Context<Self>) {
        let trashed =
            self.selected_id().and_then(|id| self.note(id)).is_none_or(|note| note.stored.deleted_at.is_some());
        let menu = self.open_note.as_ref().filter(|_| !trashed && self.editor_mode.shows_text()).and_then(|open| {
            let input = open.input.read(cx);
            // Telex and friends: wait until the text is committed.
            if input.is_composing() {
                return None;
            }
            let before = self.quick_insert.menu.as_ref();
            menu_at(input.as_str(), input.caret_byte_offset()?, before, |query| self.notes_to_link(query))
        });
        let state = &mut self.quick_insert;
        let menu = match menu {
            Some(menu) if state.dismissed_at == Some(menu.token.range.start) => None,
            Some(menu) => Some(menu),
            None => {
                state.dismissed_at = None;
                None
            }
        };
        if state.menu != menu {
            // New matches start at the top.
            if menu.as_ref().is_none_or(|menu| state.menu.as_ref().is_none_or(|old| old.entries != menu.entries)) {
                state.scroll.set_offset(point(px(0.), px(0.)));
            }
            state.menu = menu;
            cx.notify();
        }
    }

    /// Closes the menu now (note or mode change); nothing is remembered.
    pub(super) fn reset_quick_insert(&mut self) {
        self.quick_insert = QuickInsertState::default();
    }

    /// Esc: closes the menu until the token ends.
    pub(super) fn dismiss_quick_insert(&mut self, cx: &mut Context<Self>) {
        if let Some(menu) = self.quick_insert.menu.take() {
            self.quick_insert.dismissed_at = Some(menu.token.range.start);
            cx.notify();
        }
    }

    /// ↑↓: moves the highlight, staying at the ends, and scrolls it into view.
    pub(super) fn step_quick_insert(&mut self, step: isize, cx: &mut Context<Self>) {
        let state = &mut self.quick_insert;
        if let Some(menu) = &mut state.menu {
            menu.highlight = menu.highlight.saturating_add_signed(step).min(menu.entries.len() - 1);
            let row = row_child_index(&menu.entries, menu.highlight);
            // Going up onto a group's first row, its heading comes into view too (going down, the row
            // lands at the bottom with the heading above it).
            let heading_too = step < 0 && starts_group(&menu.entries, menu.highlight);
            state.scroll.scroll_to_item(if heading_too { row - 1 } else { row });
            cx.notify();
        }
    }

    /// Enter / Tab: inserts the highlighted entry. `false` if nothing was inserted (the key
    /// should then do its usual job).
    pub(super) fn commit_quick_insert(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let highlight = self.quick_insert.menu.as_ref().map(|menu| menu.highlight);
        highlight.is_some_and(|index| self.insert_quick_entry(index, window, cx))
    }

    /// Replaces the token with entry `index` (one undo step), caret placed. `false` if the
    /// menu was gone or the caret had moved off the token (nothing changes then).
    pub(super) fn insert_quick_entry(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(menu) = self.quick_insert.menu.take() else {
            return false;
        };
        let (Some(entry), Some(open)) = (menu.entries.get(index), self.open_note.as_ref()) else {
            return false;
        };
        let input = open.input.clone();
        let (range, text, caret) = {
            let state = input.read(cx);
            // The caret may have moved since the menu was drawn.
            let at_end = state.caret_byte_offset() == Some(menu.token.range.end);
            let text = state.as_str();
            let end = menu.token.range.end;
            let unchanged =
                [find_token(text, end), find_note_link_token(text, end)].contains(&Some(menu.token.clone()));
            if !at_end || !unchanged {
                cx.notify();
                return false;
            }
            insertion(text, &menu.token, entry, &today())
        };
        // Refused (menu stays closed, text unchanged) while an input method holds marked text.
        input.update(cx, |input, cx| input.edit_range_and_place_caret(range, &text, caret, cx));
        window.focus(&input.focus_handle(cx), cx);
        cx.notify();
        true
    }

    /// Enter in the note's text on a list, to-do or quote line: the next line gets the marker, or an
    /// empty item ends the list. `false` when Enter should just break the line.
    pub(super) fn continue_list_on_enter(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        let Some(open) = self.open_note.as_ref().filter(|_| self.editor_mode.shows_text()) else {
            return false;
        };
        let input = open.input.clone();
        if !input.focus_handle(cx).is_focused(window) {
            return false;
        }
        let edit = {
            let state = input.read(cx);
            if state.is_composing() {
                return false;
            }
            state.caret_byte_offset().and_then(|caret| continue_list(state.as_str(), caret))
        };
        let Some(edit) = edit else {
            return false;
        };
        // Refused while an input method holds marked text: Enter then does its usual job.
        input.update(cx, |input, cx| input.edit_range_and_place_caret(edit.range, &edit.text, edit.caret, cx))
    }
}
