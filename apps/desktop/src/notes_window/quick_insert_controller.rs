//! The "/" menu's state in the notes window: when it opens (the caret ends a
//! "/word" in the text), its highlight, and what choosing an entry does.

use std::ops::Range;

use cast_notes::{ExpansionContext, QuickInsert, Token, expand, find_token, matching};
use gpui::{Context, Focusable, Window};

use super::NotesWindow;
use crate::local_clock::local_now;

/// The entries shown for the "/word" under the caret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct QuickInsertMenu {
    pub token: Token,
    pub entries: Vec<QuickInsert>,
    pub highlight: usize,
}

/// The menu, and the "/" Esc closed (it stays closed until that token ends).
#[derive(Default)]
pub(super) struct QuickInsertState {
    pub menu: Option<QuickInsertMenu>,
    dismissed_at: Option<usize>,
}

/// The menu for `caret` in `text`, keeping the highlight if the token and its
/// matches did not change.
fn menu_at(text: &str, caret: usize, before: Option<&QuickInsertMenu>) -> Option<QuickInsertMenu> {
    let token = find_token(text, caret)?;
    let entries = matching(&token.query);
    if entries.is_empty() {
        return None;
    }
    let highlight = before.filter(|menu| menu.entries == entries).map_or(0, |menu| menu.highlight);
    Some(QuickInsertMenu { token, entries, highlight })
}

/// What choosing `entry` for `token` does to `text`: the byte range to
/// replace, the text, and where the caret goes (a byte offset in the new text).
fn insertion(text: &str, token: &Token, entry: QuickInsert, today: &str) -> (Range<usize>, String, usize) {
    let context = ExpansionContext::after(&text[..token.range.start], today);
    let expansion = expand(entry, &context);
    (token.range.clone(), expansion.text, token.range.start + expansion.caret)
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
            menu_at(input.as_str(), input.caret_byte_offset()?, self.quick_insert.menu.as_ref())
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

    /// ↑↓: moves the highlight, staying at the ends.
    pub(super) fn step_quick_insert(&mut self, step: isize, cx: &mut Context<Self>) {
        if let Some(menu) = &mut self.quick_insert.menu {
            menu.highlight = menu.highlight.saturating_add_signed(step).min(menu.entries.len() - 1);
            cx.notify();
        }
    }

    /// Enter / Tab: inserts the highlighted entry. `false` if nothing was inserted (the key
    /// should then do its usual job).
    pub(super) fn commit_quick_insert(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let highlight = self.quick_insert.menu.as_ref().map(|menu| menu.highlight);
        highlight.is_some_and(|index| self.insert_quick_entry(index, window, cx))
    }

    /// Replaces the "/word" with entry `index` (one undo step), caret placed. `false` if the
    /// menu was gone or the caret had moved off the "/word" (nothing changes then).
    pub(super) fn insert_quick_entry(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(menu) = self.quick_insert.menu.take() else {
            return false;
        };
        let (Some(&entry), Some(open)) = (menu.entries.get(index), self.open_note.as_ref()) else {
            return false;
        };
        let input = open.input.clone();
        let (range, text, caret) = {
            let state = input.read(cx);
            // The caret may have moved since the menu was drawn.
            let still_there = find_token(state.as_str(), menu.token.range.end).as_ref() == Some(&menu.token);
            if state.caret_byte_offset() != Some(menu.token.range.end) || !still_there {
                cx.notify();
                return false;
            }
            insertion(state.as_str(), &menu.token, entry, &today())
        };
        // Refused (menu stays closed, text unchanged) while an input method holds marked text.
        input.update(cx, |input, cx| input.edit_range_and_place_caret(range, &text, caret, cx));
        window.focus(&input.focus_handle(cx), cx);
        cx.notify();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_after_vietnamese_text_and_highlights_table() {
        let text = "Đi chợ /ta";
        let menu = menu_at(text, text.len(), None).expect("menu");
        assert_eq!(menu.entries[0], QuickInsert::Table);
        assert_eq!(menu.token.range, "Đi chợ ".len()..text.len());
    }

    #[test]
    fn no_menu_inside_words_or_without_match() {
        assert!(menu_at("a/b", 3, None).is_none());
        assert!(menu_at("/zzzz", 5, None).is_none());
    }

    #[test]
    fn highlight_is_kept_while_matches_do_not_change() {
        let first = menu_at("/", 1, None).unwrap();
        let moved = QuickInsertMenu { highlight: 3, ..first };
        assert_eq!(menu_at("/", 1, Some(&moved)).unwrap().highlight, 3);
        assert_eq!(menu_at("/h", 2, Some(&moved)).unwrap().highlight, 0);
    }

    #[test]
    fn insertion_uses_byte_range_after_vietnamese() {
        let text = "Đi chợ /date";
        let token = find_token(text, text.len()).unwrap();
        let (range, inserted, caret) = insertion(text, &token, QuickInsert::Date, "2026-12-09");
        assert_eq!(range, "Đi chợ ".len()..text.len());
        assert_eq!(inserted, "2026-12-09");
        assert_eq!(caret, "Đi chợ ".len() + 10);
    }
}
