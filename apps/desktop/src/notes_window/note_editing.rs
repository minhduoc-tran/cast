//! What the notes window does with its notes: which one is open, new and
//! deleted notes, the search, and focus (saving as the text changes is
//! `note_edit_saving`).

use std::cell::RefCell;

use cast_matching::fold;
use gpui::{Context, Focusable, Window};

use super::note_edit_saving::NoteField;
use super::note_filter::{NoteEntry, NotesFilter, selection_after_change, visible};
use super::{NotesWindow, OpenNote};

/// Why a note opens: the user chose it (it goes in the history), the
/// history stepped to it, or the list changed under the open note.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum SelectCause {
    User,
    History,
    Auto,
}

/// No title and no text (spaces and blank lines only).
pub(super) fn is_blank(note: &cast_storage::StoredNote) -> bool {
    note.title.trim().is_empty() && note.body.trim().is_empty()
}

impl NotesWindow {
    pub(super) fn selected_id(&self) -> Option<i64> {
        self.open_note.as_ref().map(|open| open.id)
    }

    pub(super) fn note(&self, id: i64) -> Option<&NoteEntry> {
        self.notes.iter().find(|note| note.stored.id == id)
    }

    /// The notes the sidebar's pick and the search keep, in list order.
    pub(super) fn visible_notes(&self) -> Vec<&NoteEntry> {
        visible(&self.notes, self.filter, &self.filter_scope, &self.query)
    }

    pub(super) fn visible_ids(&self) -> Vec<i64> {
        self.visible_notes().iter().map(|note| note.stored.id).collect()
    }

    /// Opens note `id` in the editor, the caret after its text. The note
    /// left behind is dropped if it was left empty.
    pub(super) fn select(&mut self, id: i64, cx: &mut Context<Self>) {
        self.select_as(id, SelectCause::User, cx);
    }

    pub(super) fn select_as(&mut self, id: i64, cause: SelectCause, cx: &mut Context<Self>) {
        if self.selected_id() == Some(id) {
            return;
        }
        self.drop_open_note_if_empty(cx);
        let Some((title, body)) = self.note(id).map(|note| (note.stored.title.clone(), note.stored.body.clone())) else {
            return;
        };
        let (title_input, title_changes) = self.new_field(NoteField::Title, &title, cx);
        let (input, changes) = self.new_field(NoteField::Body, &body, cx);
        self.open_note = Some(OpenNote {
            id,
            title_input,
            input,
            preview: RefCell::new(None),
            preview_selection: Default::default(),
            diagram_drag: Default::default(),
            dirty: false,
            save_task: None,
            _title_changes: title_changes,
            _changes: changes,
        });
        self.reset_quick_insert();
        self.refresh_find(cx);
        match cause {
            SelectCause::User => self.history.visit(id),
            SelectCause::Auto => self.history.replace(id),
            // The step moved it; a filter change on the way may have replaced it.
            SelectCause::History => self.history.replace(id),
        }
        if let Some(index) = self.visible_ids().iter().position(|&other| other == id) {
            self.list_scroll.scroll_to_item(index, gpui::ScrollStrategy::Nearest);
        }
        cx.notify();
    }

    /// ↑↓: the note above or below in the list, staying at its ends.
    pub(super) fn move_selection(&mut self, step: isize, cx: &mut Context<Self>) {
        let visible = self.visible_ids();
        let Some(last) = visible.len().checked_sub(1) else {
            return;
        };
        let index = match self.selected_id().and_then(|id| visible.iter().position(|&other| other == id)) {
            Some(index) => index.saturating_add_signed(step).min(last),
            None => 0,
        };
        self.select(visible[index], cx);
    }

    /// ⌘N: a new note, ready to type in (the open one if it is still empty).
    pub(super) fn new_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A note made in the Trash would be hidden at once.
        if self.filter == NotesFilter::Trash {
            self.set_filter(NotesFilter::All, cx);
        }
        self.flush_open_note(cx);
        // Reusable if it is also where a new note would go.
        let open_is_empty = self
            .selected_id()
            .and_then(|id| self.note(id))
            .is_some_and(|note| is_blank(&note.stored) && self.filter.matches(&note.stored, &self.filter_scope));
        // It would be hidden by a search.
        if !self.query.is_empty() {
            self.search_input.update(cx, |input, cx| input.emplace("", cx));
            self.query.clear();
        }
        if !open_is_empty {
            self.create_note(cx);
        }
        self.focus_title(window, cx);
    }

    pub(super) fn create_note(&mut self, cx: &mut Context<Self>) {
        match self.store.create(self.filter.notebook_for_new_note()) {
            Ok(mut note) => {
                self.inherit_filter_metadata(&mut note);
                let id = note.id;
                self.notes.insert(0, NoteEntry::new(note));
                self.invalidate_counts();
                self.select(id, cx);
            }
            Err(error) => eprintln!("cast: could not make a note: {error}"),
        }
    }

    /// An open note with no title and no text is not kept (as in Notes):
    /// when another opens, and when the window closes.
    pub(super) fn drop_open_note_if_empty(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected_id() else {
            return;
        };
        self.flush_open_note(cx);
        if !self.note(id).is_some_and(|note| is_blank(&note.stored)) {
            return;
        }
        if let Err(error) = self.store.delete(id) {
            eprintln!("cast: could not drop the empty note: {error}");
        }
        self.notes.retain(|note| note.stored.id != id);
        self.invalidate_counts();
        self.history.forget(id);
        self.open_note = None;
    }

    /// The open note stays open while the search keeps it; otherwise the
    /// first note it keeps opens.
    pub(super) fn on_search_changed(&mut self, query: &str, cx: &mut Context<Self>) {
        self.query = fold(query);
        self.reselect(cx);
    }

    /// After the list changed under it: keep the open note if it is still
    /// listed, else open the first one (none: the editor goes empty).
    pub(super) fn reselect(&mut self, cx: &mut Context<Self>) {
        match selection_after_change(&self.visible_ids(), self.selected_id()) {
            Some(id) => self.select_as(id, SelectCause::Auto, cx),
            None => {
                self.drop_open_note_if_empty(cx);
                self.open_note = None;
            }
        }
        cx.notify();
    }

    pub(super) fn focus_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let trashed =
            self.selected_id().and_then(|id| self.note(id)).is_some_and(|note| note.stored.deleted_at.is_some());
        if let Some(open) = self.open_note.as_ref().filter(|_| !trashed) {
            window.focus(&open.input.focus_handle(cx), cx);
        }
        cx.notify();
    }

    pub(super) fn focus_title(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(open) = &self.open_note {
            window.focus(&open.title_input.focus_handle(cx), cx);
        }
        cx.notify();
    }

    /// ⌘F. A status or tag list open closes: its keys (Enter, ↑↓) must not follow the focus.
    pub(super) fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_popovers();
        // The search box is in the list.
        self.list_collapsed = false;
        window.focus(&self.search_input.focus_handle(cx), cx);
        cx.notify();
    }

    /// A click on a row: it opens, and the list takes the keys.
    pub(super) fn click_note(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        self.close_popovers();
        self.select(id, cx);
        window.focus(&self.focus, cx);
        cx.notify();
    }
}
