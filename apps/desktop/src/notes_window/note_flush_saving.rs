//! Saving the open note: an edit only marks it dirty and (re)starts a short timer; the text is read
//! from the fields and written once typing pauses, and at once before anything that needs it
//! stored (another note opening, the window closing, the app quitting).

use std::time::Duration;

use cast_storage::{SaveOutcome, StoredNote};
use gpui::Context;

use super::NotesWindow;
use super::note_filter::NoteEntry;
use super::notes_window_chrome::unix_now;

/// How long typing must pause before the note is saved.
const SAVE_DELAY: Duration = Duration::from_millis(400);

impl NotesWindow {
    /// A field of the open note changed: save it once typing pauses.
    pub(super) fn on_open_note_edited(&mut self, cx: &mut Context<Self>) {
        let Some(open) = self.open_note.as_mut() else {
            return;
        };
        // The preview keeps its last parse until typing pauses (see `flush_open_note`).
        open.dirty = true;
        // Replacing the task cancels the earlier timer.
        open.save_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SAVE_DELAY).await;
            let _ = this.update(cx, |this, cx| this.flush_open_note(cx));
        }));
        cx.notify();
    }

    /// Writes the open note now if it changed since it was last saved. The note moves to the top of
    /// the list, as the last edited.
    pub(super) fn flush_open_note(&mut self, cx: &mut Context<Self>) {
        let Some(open) = self.open_note.as_mut().filter(|open| open.dirty) else {
            return;
        };
        open.dirty = false;
        open.preview.replace(None);
        open.preview_selection.clear();
        let (id, title, body) = (open.id, open.title_input.read(cx).as_str(), open.input.read(cx).as_str());
        let Some(index) = self.notes.iter().position(|note| note.stored.id == id) else {
            return;
        };
        let stored = &self.notes[index].stored;
        // Nothing to write (an edit undone, or the text another cast saved was loaded).
        if stored.title == title && stored.body == body {
            return;
        }
        let (title, body) = (title.to_owned(), body.to_owned());
        let mut stored = self.notes.remove(index).stored;
        let previous = (std::mem::replace(&mut stored.title, title), std::mem::replace(&mut stored.body, body));
        let saved = match self.store.save_text(id, &stored.title, &stored.body, stored.revision) {
            Ok(SaveOutcome::Saved { updated_at, revision }) => Some((updated_at, revision)),
            Ok(SaveOutcome::Conflict { theirs }) => self.keep_ours_over_theirs(&stored, theirs),
            Ok(SaveOutcome::Gone) => {
                stored = self.recover_deleted_note(stored);
                Some((stored.updated_at, stored.revision))
            }
            Err(error) => {
                eprintln!("cast: could not save the note: {error}");
                None
            }
        };
        match saved {
            Some((updated_at, revision)) => (stored.updated_at, stored.revision) = (updated_at, revision),
            // Not written: the list keeps the text as stored, so the next change (or flush) still sees
            // this one as unsaved and tries again.
            None => {
                (stored.title, stored.body) = previous;
                self.open_note.iter_mut().for_each(|open| open.dirty = true);
            }
        }
        self.notes.insert(0, NoteEntry::new(stored));
        cx.notify();
    }

    /// Another cast saved the note after this one read it. What it saved is kept as a new note
    /// ("(conflicted copy)"), then this cast's text is written over the note, so neither is lost.
    /// Returns the note's new `updated_at` and `revision`; `None` if it could not be written.
    fn keep_ours_over_theirs(&mut self, ours: &StoredNote, theirs: StoredNote) -> Option<(i64, i64)> {
        match self.store.create_conflict_copy(&theirs, self.strings().conflicted_copy) {
            Ok(copy) => self.notes.insert(0, NoteEntry::new(copy)),
            Err(error) => {
                eprintln!("cast: could not keep the other cast's text: {error}");
                return None;
            }
        }
        self.invalidate_counts();
        match self.store.save_text(ours.id, &ours.title, &ours.body, theirs.revision) {
            Ok(SaveOutcome::Saved { updated_at, revision }) => Some((updated_at, revision)),
            Ok(_) => None,
            Err(error) => {
                eprintln!("cast: could not save the note: {error}");
                None
            }
        }
    }

    /// Another cast deleted the open note's row: it is stored again, with what is known of it
    /// here, and the editor and history follow it to its new id.
    pub(super) fn recover_deleted_note(&mut self, mut stored: StoredNote) -> StoredNote {
        let old_id = stored.id;
        eprintln!("cast: note {old_id} was deleted by another cast; saving it again");
        stored.updated_at = unix_now();
        let recreated = match self.store.recreate(&stored) {
            Ok(recreated) => recreated,
            Err(error) => {
                eprintln!("cast: could not save the note again: {error}");
                return stored;
            }
        };
        if let Some(open) = self.open_note.as_mut().filter(|open| open.id == old_id) {
            open.id = recreated.id;
            self.history.forget(old_id);
            self.history.replace(recreated.id);
        }
        self.invalidate_counts();
        recreated
    }
}
