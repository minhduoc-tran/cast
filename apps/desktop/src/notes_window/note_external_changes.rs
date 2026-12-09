//! Another cast (or any other connection) writing the same library: when the window is activated
//! and the database changed since it last looked, the lists are read again. Going inactive saves
//! the open note first, so nothing typed here is lost either way.

use gpui::{Context, Window};

use super::NotesWindow;
use super::note_filter::NoteEntry;

impl NotesWindow {
    /// The window became active or inactive.
    pub(super) fn on_activation_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !window.is_window_active() {
            return self.flush_open_note(cx);
        }
        match self.store.data_version() {
            Ok(version) if Some(version) != self.data_version => {
                self.data_version = Some(version);
                self.reload_from_store(cx);
            }
            Ok(_) => {}
            Err(error) => eprintln!("cast: could not check the notes for changes: {error}"),
        }
    }

    /// Reads the notes, notebooks and tags again; the open note takes the stored text if it changed.
    fn reload_from_store(&mut self, cx: &mut Context<Self>) {
        self.flush_open_note(cx);
        let (notes, notebooks, tags) = (self.store.list(), self.store.list_notebooks(), self.store.list_tags());
        let (Ok(notes), Ok(notebooks), Ok(tags)) = (notes, notebooks, tags) else {
            return eprintln!("cast: could not read the notes again");
        };
        self.notes = notes.into_iter().map(NoteEntry::new).collect();
        self.notebooks = notebooks;
        self.tags = tags;
        self.invalidate_counts();
        self.refresh_scope();
        // Still dirty: the flush above could not write, so the fields keep what was typed here.
        if let Some(open) = self.open_note.as_ref().filter(|open| !open.dirty)
            && let Some(stored) = self.notes.iter().map(|note| &note.stored).find(|note| note.id == open.id)
        {
            for (input, text) in [(&open.title_input, &stored.title), (&open.input, &stored.body)] {
                if input.read(cx).as_str() != text {
                    input.update(cx, |input, cx| input.emplace(text, cx));
                }
            }
        }
        self.reselect(cx);
    }
}
