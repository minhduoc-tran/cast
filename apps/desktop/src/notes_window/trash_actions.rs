//! The Trash's actions: a note goes there (⌘⌫, the toolbar), comes back,
//! or goes for good; every irreversible one asks with a second press.

use gpui::{Context, Window};

use super::NotesWindow;
use super::note_editing::{SelectCause, is_blank};
use super::note_filter::{NotesFilter, neighbour_after_leaving};
use super::notes_window_chrome::unix_now;

/// What a Trash button was pressed once for; the next press does it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TrashArm {
    /// Delete this note permanently.
    Note(i64),
    EmptyTrash,
}

impl NotesWindow {
    /// ⌘⌫ and the toolbar: the open note goes to the Trash (a blank one is
    /// just dropped); in the Trash it is deleted permanently.
    pub(super) fn delete_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.selected_id() else {
            return;
        };
        if self.filter == NotesFilter::Trash {
            return self.press_delete_permanently(id, window, cx);
        }
        self.flush_open_note(cx);
        let blank = self.note(id).is_some_and(|note| is_blank(&note.stored));
        let done = if blank { self.store.delete(id).map(drop) } else { self.store.trash(id).map(drop) };
        if let Err(error) = done {
            return eprintln!("cast: could not remove the note: {error}");
        }
        let visible = self.visible_ids();
        self.invalidate_counts();
        if blank {
            self.notes.retain(|note| note.stored.id != id);
        } else if let Some(note) = self.notes.iter_mut().find(|note| note.stored.id == id) {
            note.stored.deleted_at = Some(unix_now());
        }
        self.leave_note(id, &visible, window, cx);
    }

    /// The banner's button: the note returns to its notebook (the Inbox if that is gone).
    pub(super) fn restore_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.selected_id() else {
            return;
        };
        if let Err(error) = self.store.restore(id) {
            return eprintln!("cast: could not restore the note: {error}");
        }
        let visible = self.visible_ids();
        self.invalidate_counts();
        if let Some(note) = self.notes.iter_mut().find(|note| note.stored.id == id) {
            note.stored.deleted_at = None;
        }
        self.leave_note(id, &visible, window, cx);
    }

    /// First press asks, the second deletes the note for good.
    pub(super) fn press_delete_permanently(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        if self.trash_arm != Some(TrashArm::Note(id)) {
            self.trash_arm = Some(TrashArm::Note(id));
            return cx.notify();
        }
        if let Err(error) = self.store.delete(id) {
            return eprintln!("cast: could not delete the note: {error}");
        }
        let visible = self.visible_ids();
        self.invalidate_counts();
        self.notes.retain(|note| note.stored.id != id);
        self.leave_note(id, &visible, window, cx);
    }

    /// The list header's button: first press asks, the second empties the Trash.
    pub(super) fn press_empty_trash(&mut self, cx: &mut Context<Self>) {
        if self.trash_arm != Some(TrashArm::EmptyTrash) {
            self.trash_arm = Some(TrashArm::EmptyTrash);
            return cx.notify();
        }
        if let Err(error) = self.store.empty_trash() {
            return eprintln!("cast: could not empty the Trash: {error}");
        }
        let gone: Vec<i64> =
            self.notes.iter().filter(|note| note.stored.deleted_at.is_some()).map(|note| note.stored.id).collect();
        self.notes.retain(|note| note.stored.deleted_at.is_none());
        self.invalidate_counts();
        gone.into_iter().for_each(|id| self.history.forget(id));
        self.trash_arm = None;
        self.open_note = None;
        self.reselect(cx);
    }

    /// Note `id` left the list it was in (`visible`, as it was): the one
    /// below it (above, at the end) opens, and the list takes the keys.
    fn leave_note(&mut self, id: i64, visible: &[i64], window: &mut Window, cx: &mut Context<Self>) {
        self.history.forget(id);
        self.trash_arm = None;
        self.open_note = None;
        if let Some(next) = neighbour_after_leaving(visible, id) {
            self.select_as(next, SelectCause::Auto, cx);
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }
}
