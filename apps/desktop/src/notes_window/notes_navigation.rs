//! What the navigation column drives: the filter the list shows, the
//! column's own visibility, and moving the open note to a notebook.

use std::collections::HashSet;

use gpui::{Context, Window};

use super::NotesWindow;
use super::note_editing::SelectCause;
use super::note_filter::{NotesFilter, neighbour_after_leaving};
use super::notes_popover::NotesPopover;
use super::notebook_tree::{ancestors, subtree};
use super::notes_icons::{ALL_NOTES, INBOX, TAG, status_glyph};
use super::notes_window_chrome::ClosingState;
use crate::command_icons::TRASH;

impl NotesWindow {
    /// A click on All Notes, the Inbox or a notebook.
    pub(super) fn set_filter(&mut self, filter: NotesFilter, cx: &mut Context<Self>) {
        self.cancel_notebook_draft();
        self.close_popovers();
        self.filter = filter;
        if let NotesFilter::Notebook(id) = filter {
            // Shown in the tree, whatever was collapsed.
            for ancestor in ancestors(&self.notebooks, id) {
                self.collapsed.remove(&ancestor);
            }
        }
        self.refresh_scope();
        self.reselect(cx);
    }

    /// The filtered notebook and everything below it; after the filter or the tree changed.
    pub(super) fn refresh_scope(&mut self) {
        self.filter_scope = match self.filter {
            NotesFilter::Notebook(id) => subtree(&self.notebooks, id),
            _ => HashSet::new(),
        };
    }

    /// What the launcher keeps of this window once it closed.
    pub(super) fn closing_state(&self, window: &Window) -> ClosingState {
        ClosingState {
            bounds: window.bounds(),
            nav_collapsed: self.nav_collapsed,
            list_collapsed: self.list_collapsed,
            editor_mode: self.editor_mode,
            collapsed_notebooks: self.collapsed.clone(),
            list_width: self.list_width,
        }
    }

    /// The list's header: the filter's name.
    pub(super) fn filter_title(&self) -> String {
        let strings = self.strings();
        match self.filter {
            NotesFilter::All => strings.all_notes.to_owned(),
            NotesFilter::Inbox => strings.inbox.to_owned(),
            NotesFilter::Trash => strings.trash.to_owned(),
            NotesFilter::Status(id) => self
                .status_by_id(id)
                .map_or_else(|| strings.status.to_owned(), |status| self.status_name(status).to_string()),
            NotesFilter::Tag(id) => {
                self.tags.iter().find(|tag| tag.id == id).map_or_else(|| strings.tags.to_owned(), |t| t.name.clone())
            }
            NotesFilter::Notebook(id) => self
                .notebooks
                .iter()
                .find(|notebook| notebook.id == id)
                .map_or_else(|| strings.all_notes.to_owned(), |notebook| notebook.name.clone()),
        }
    }

    /// The glyph of what the list shows.
    pub(super) fn filter_glyph(&self) -> &'static [u8] {
        match self.filter {
            NotesFilter::All => ALL_NOTES,
            NotesFilter::Inbox => INBOX,
            NotesFilter::Notebook(id) => self.notebook_glyph(id),
            NotesFilter::Trash => TRASH,
            NotesFilter::Status(status) => status_glyph(status),
            NotesFilter::Tag(_) => TAG,
        }
    }

    /// ⌘[ and ⌘], and the toolbar's arrows: the note opened before (or
    /// after) this one. One the list doesn't show brings its notebook up,
    /// and the search goes.
    pub(super) fn step_history(&mut self, back: bool, cx: &mut Context<Self>) {
        let notes = &self.notes;
        let alive = |id: i64| notes.iter().any(|note| note.stored.id == id && note.stored.deleted_at.is_none());
        let reached = if back { self.history.back(alive) } else { self.history.forward(alive) };
        let Some(id) = reached else {
            return;
        };
        if self.reveal_note(id, cx) {
            self.select_as(id, SelectCause::History, cx);
            cx.notify();
        }
    }

    /// A click on a link to note `id` in the preview: opens it (in the history, as a pick from the list).
    /// A note in the Trash, or gone, does not open.
    pub(super) fn open_linked_note(&mut self, id: i64, cx: &mut Context<Self>) {
        if self.note(id).is_some_and(|note| note.stored.deleted_at.is_none()) && self.reveal_note(id, cx) {
            self.select(id, cx);
            cx.notify();
        }
    }

    /// Makes the list show note `id`: one it doesn't show brings its notebook up, and the search goes.
    /// `false` if there is no such note.
    fn reveal_note(&mut self, id: i64, cx: &mut Context<Self>) -> bool {
        let Some(filter) = self.note(id).map(|note| NotesFilter::of_note(&note.stored)) else {
            return false;
        };
        if !self.visible_ids().contains(&id) {
            if !self.query.is_empty() {
                self.search_input.update(cx, |input, cx| input.emplace("", cx));
                self.query.clear();
            }
            self.set_filter(filter, cx);
        }
        true
    }

    /// The toolbar button and ⌘⇧L; kept for the session (see `NotesSetup`).
    pub(super) fn toggle_nav(&mut self, cx: &mut Context<Self>) {
        // With the list hidden the navigation is too: ⌘⇧L brings both back.
        if std::mem::take(&mut self.list_collapsed) {
            self.nav_collapsed = false;
            cx.notify();
            return;
        }
        self.nav_collapsed = !self.nav_collapsed;
        if self.nav_collapsed {
            self.cancel_notebook_draft();
        }
        cx.notify();
    }

    /// ⌘⇧M and the header's button.
    pub(super) fn toggle_picker(&mut self, cx: &mut Context<Self>) {
        if self.selected_id().is_some() && self.filter != NotesFilter::Trash {
            self.toggle_popover(NotesPopover::NotebookPicker, cx);
        }
    }

    /// Moves the open note to a notebook (`None`: the Inbox).
    pub(super) fn move_open_note(&mut self, notebook_id: Option<i64>, cx: &mut Context<Self>) {
        self.close_popovers();
        if let Some(id) = self.selected_id() {
            self.move_note(id, notebook_id, cx);
        }
    }

    /// Moves note `id` to a notebook (`None`: the Inbox), from the picker or a drop. If it was open and the filter no
    /// longer lists it, the row below it (else above) opens, as when a note leaves the list any other way.
    pub(super) fn move_note(&mut self, id: i64, notebook_id: Option<i64>, cx: &mut Context<Self>) {
        let was_open = self.selected_id() == Some(id);
        let listed = self.visible_ids();
        match self.store.set_notebook(id, notebook_id) {
            Ok(()) => self.patch_note(id, |note| note.notebook_id = notebook_id),
            Err(error) => return eprintln!("cast: could not move the note: {error}"),
        }
        if was_open && !self.visible_ids().contains(&id) {
            match neighbour_after_leaving(&listed, id) {
                Some(next) => self.select_as(next, SelectCause::Auto, cx),
                None => self.reselect(cx),
            }
        }
        cx.notify();
    }
}
