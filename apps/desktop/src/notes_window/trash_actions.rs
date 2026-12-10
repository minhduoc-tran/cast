//! The Trash's actions: a note goes there (⌘⌫, the toolbar), comes back,
//! or goes for good; each asks first (see `delete_confirm_dialog`), but a blank note just goes.

use gpui::{Context, Window};

use super::NotesWindow;
use super::delete_confirm_dialog::DeleteRequest;
use super::note_editing::{SelectCause, is_blank};
use super::note_filter::{NotesFilter, neighbour_after_leaving};
use super::notes_window_chrome::unix_now;

impl NotesWindow {
    /// ⌘⌫ and the toolbar: the open note goes to the Trash (a blank one is
    /// just dropped); in the Trash it is deleted permanently.
    pub(super) fn delete_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.selected_id() else {
            return;
        };
        if self.filter == NotesFilter::Trash {
            return self.ask_to_delete(DeleteRequest::NotePermanently(id), window, cx);
        }
        self.flush_open_note(cx);
        if self.note(id).is_some_and(|note| is_blank(&note.stored)) {
            return self.remove_note(id, true, window, cx);
        }
        self.ask_to_delete(DeleteRequest::NoteToTrash(id), window, cx);
    }

    /// Note `id` goes to the Trash, or, `blank`, is just dropped.
    pub(super) fn remove_note(&mut self, id: i64, blank: bool, window: &mut Window, cx: &mut Context<Self>) {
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

    /// Deletes note `id` (in the Trash) for good.
    pub(super) fn delete_permanently(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(error) = self.store.delete(id) {
            return eprintln!("cast: could not delete the note: {error}");
        }
        let visible = self.visible_ids();
        self.invalidate_counts();
        self.notes.retain(|note| note.stored.id != id);
        self.leave_note(id, &visible, window, cx);
    }

    /// Deletes every note in the Trash for good.
    pub(super) fn empty_trash(&mut self, cx: &mut Context<Self>) {
        if let Err(error) = self.store.empty_trash() {
            return eprintln!("cast: could not empty the Trash: {error}");
        }
        let gone: Vec<i64> =
            self.notes.iter().filter(|note| note.stored.deleted_at.is_some()).map(|note| note.stored.id).collect();
        self.notes.retain(|note| note.stored.deleted_at.is_none());
        self.invalidate_counts();
        gone.into_iter().for_each(|id| self.history.forget(id));
        self.open_note = None;
        self.reselect(cx);
    }

    /// Note `id` left the list it was in (`visible`, as it was): the one
    /// below it (above, at the end) opens, and the list takes the keys.
    fn leave_note(&mut self, id: i64, visible: &[i64], window: &mut Window, cx: &mut Context<Self>) {
        self.history.forget(id);
        self.open_note = None;
        if let Some(next) = neighbour_after_leaving(visible, id) {
            self.select_as(next, SelectCause::Auto, cx);
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }
}
