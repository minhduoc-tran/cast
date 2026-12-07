//! What the notes window does with its notes: which one is open, new and
//! deleted notes, saving as the text changes, the search, and focus.

use cast_matching::fold;
use cast_storage::StoredNote;
use gpui::{AppContext, Context, Focusable, Window};
use gpui_ce_elements::editable_text::{EditableTextState, StringStorage, TextChanged};

use super::note_text_summary::note_matches;
use super::{NotesWindow, OpenNote};

impl NotesWindow {
    pub(super) fn selected_id(&self) -> Option<i64> {
        self.open_note.as_ref().map(|open| open.id)
    }

    pub(super) fn note(&self, id: i64) -> Option<&StoredNote> {
        self.notes.iter().find(|note| note.id == id)
    }

    /// The notes the search keeps, in list order.
    pub(super) fn visible_notes(&self) -> impl Iterator<Item = &StoredNote> {
        self.notes.iter().filter(|note| note_matches(&note.body, &self.query))
    }

    /// Opens note `id` in the editor, the caret after its text. The note
    /// left behind is dropped if it was left empty.
    pub(super) fn select(&mut self, id: i64, cx: &mut Context<Self>) {
        if self.selected_id() == Some(id) {
            return;
        }
        self.drop_open_note_if_empty();
        let Some(body) = self.note(id).map(|note| note.body.clone()) else {
            return;
        };
        let input = cx.new(|cx| {
            let mut input = EditableTextState::new(StringStorage::from(body.as_str()), cx);
            input.move_to(body.len(), cx);
            input
        });
        let changes = cx.subscribe(&input, move |this, input, _: &TextChanged, cx| {
            let text = input.read(cx).as_str().to_owned();
            this.on_note_edited(id, text, cx);
        });
        self.open_note = Some(OpenNote { id, input, _changes: changes });
        if let Some(index) = self.visible_notes().position(|note| note.id == id) {
            self.list_scroll.scroll_to_item(index);
        }
        cx.notify();
    }

    /// ↑↓: the note above or below in the list, staying at its ends.
    pub(super) fn move_selection(&mut self, step: isize, cx: &mut Context<Self>) {
        let visible: Vec<i64> = self.visible_notes().map(|note| note.id).collect();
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
        let open_is_empty =
            self.selected_id().and_then(|id| self.note(id)).is_some_and(|note| note.body.trim().is_empty());
        // It would be hidden by a search.
        if !self.query.is_empty() {
            self.search_input.update(cx, |input, cx| input.emplace("", cx));
            self.query.clear();
        }
        if !open_is_empty {
            self.create_note(cx);
        }
        self.focus_editor(window, cx);
    }

    pub(super) fn create_note(&mut self, cx: &mut Context<Self>) {
        match self.store.create() {
            Ok(note) => {
                let id = note.id;
                self.notes.insert(0, note);
                self.select(id, cx);
            }
            Err(error) => eprintln!("cast: could not make a note: {error}"),
        }
    }

    /// ⌘⌫ in the list: the selected note goes for good; the one below it
    /// (or above, at the end) opens instead.
    pub(super) fn delete_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.selected_id() else {
            return;
        };
        let visible: Vec<i64> = self.visible_notes().map(|note| note.id).collect();
        if let Err(error) = self.store.delete(id) {
            return eprintln!("cast: could not delete the note: {error}");
        }
        self.notes.retain(|note| note.id != id);
        self.open_note = None;
        // Not in the list (the search no longer keeps it): the first row opens.
        let next = match visible.iter().position(|&other| other == id) {
            Some(position) => {
                visible.get(position + 1).or_else(|| position.checked_sub(1).and_then(|above| visible.get(above)))
            }
            None => visible.first(),
        };
        if let Some(&next) = next {
            self.select(next, cx);
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }

    /// Saved at every change; the note moves to the top of the list, as
    /// the last edited.
    fn on_note_edited(&mut self, id: i64, text: String, cx: &mut Context<Self>) {
        let Some(index) = self.notes.iter().position(|note| note.id == id) else {
            return;
        };
        if self.notes[index].body == text {
            return;
        }
        let mut note = self.notes.remove(index);
        match self.store.save(id, &text) {
            Ok(updated_at) => note.updated_at = updated_at,
            Err(error) => eprintln!("cast: could not save the note: {error}"),
        }
        note.body = text;
        self.notes.insert(0, note);
        cx.notify();
    }

    /// An open note with no text is not kept (as in Notes): when another
    /// opens, and when the window closes.
    pub(super) fn drop_open_note_if_empty(&mut self) {
        let Some(id) = self.selected_id() else {
            return;
        };
        if !self.note(id).is_some_and(|note| note.body.trim().is_empty()) {
            return;
        }
        if let Err(error) = self.store.delete(id) {
            eprintln!("cast: could not drop the empty note: {error}");
        }
        self.notes.retain(|note| note.id != id);
        self.open_note = None;
    }

    /// The open note stays open while the search keeps it; otherwise the
    /// first note it keeps opens.
    pub(super) fn on_search_changed(&mut self, query: &str, cx: &mut Context<Self>) {
        self.query = fold(query);
        let keeps_open =
            self.selected_id().and_then(|id| self.note(id)).is_some_and(|note| note_matches(&note.body, &self.query));
        let first = self.visible_notes().next().map(|note| note.id);
        if !keeps_open && let Some(first) = first {
            self.select(first, cx);
        }
        cx.notify();
    }

    pub(super) fn focus_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(open) = &self.open_note {
            window.focus(&open.input.focus_handle(cx), cx);
        }
        cx.notify();
    }

    pub(super) fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.search_input.focus_handle(cx), cx);
        cx.notify();
    }

    /// A click on a row: it opens, and the list takes the keys.
    pub(super) fn click_note(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        self.select(id, cx);
        window.focus(&self.focus, cx);
        cx.notify();
    }
}
