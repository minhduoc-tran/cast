//! What changes a note's pin, status and tags: the store first, then the
//! in-memory note (errors are printed and leave the note as it was). None of
//! it counts as an edit (`updated_at` stays).

use cast_storage::StoredNote;
use gpui::{Context, Window};

use super::NotesWindow;
use super::notes_popover::NotesPopover;
use super::tag_chip::next_tag_color;

impl NotesWindow {
    /// The open note, unless it is in the Trash (those cannot be changed).
    fn editable_note_id(&self) -> Option<i64> {
        let id = self.selected_id()?;
        self.note(id).filter(|note| note.stored.deleted_at.is_none()).map(|_| id)
    }

    pub(super) fn patch_note(&mut self, id: i64, patch: impl FnOnce(&mut StoredNote)) {
        self.invalidate_counts();
        if let Some(note) = self.notes.iter_mut().find(|note| note.stored.id == id) {
            patch(&mut note.stored);
        }
    }

    /// ⌘⇧P and the toolbar's pin.
    pub(super) fn toggle_pin(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.editable_note_id() else {
            return;
        };
        let pinned = !self.note(id).is_some_and(|note| note.stored.pinned);
        match self.store.set_pinned(id, pinned) {
            Ok(()) => self.patch_note(id, |note| note.pinned = pinned),
            Err(error) => eprintln!("cast: could not pin the note: {error}"),
        }
        cx.notify();
    }

    /// Sets the open note's status and closes the list.
    pub(super) fn set_open_note_status(&mut self, status: i64, cx: &mut Context<Self>) {
        self.close_popovers();
        if let Some(id) = self.editable_note_id() {
            match self.store.set_status(id, status) {
                Ok(()) => self.patch_note(id, |note| note.status = status),
                Err(error) => eprintln!("cast: could not set the status: {error}"),
            }
        }
        cx.notify();
    }

    /// The open note's status id (0: none).
    pub(super) fn open_note_status(&self) -> i64 {
        self.selected_id().and_then(|id| self.note(id)).map_or(0, |note| note.stored.status)
    }

    /// ⌘⇧S and the meta row's status button.
    pub(super) fn open_status_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.editable_note_id().is_none() {
            return;
        }
        let current = self.open_note_status();
        let highlight = self.picker_status_ids().iter().position(|&status| status == current).unwrap_or(0);
        self.toggle_popover(NotesPopover::Status { highlight }, cx);
        // The list takes the keys, so typing doesn't reach the note's text.
        window.focus(&self.focus, cx);
    }

    /// ⌘⇧T and "Add Tags": the tag list opens with its filter field focused.
    pub(super) fn open_tag_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.editable_note_id().is_none() {
            return;
        }
        self.tag_input.update(cx, |input, cx| input.emplace("", cx));
        self.tag_list_scroll.scroll_to_item(0);
        self.toggle_popover(NotesPopover::Tags { highlight: 0 }, cx);
        if matches!(self.popover, Some(NotesPopover::Tags { .. })) {
            window.focus(&gpui::Focusable::focus_handle(&self.tag_input, cx), cx);
        }
    }

    /// Tags the open note with `tag_id`, or untags it if it has it.
    pub(super) fn toggle_open_note_tag(&mut self, tag_id: i64, cx: &mut Context<Self>) {
        let Some(id) = self.editable_note_id() else {
            return;
        };
        if self.note(id).is_some_and(|note| note.stored.tag_ids.contains(&tag_id)) {
            return self.remove_open_note_tag(tag_id, cx);
        }
        match self.store.add_tag(id, tag_id) {
            Ok(()) => self.patch_note(id, |note| note.tag_ids.push(tag_id)),
            Err(error) => eprintln!("cast: could not tag the note: {error}"),
        }
        cx.notify();
    }

    /// The chip's ×.
    pub(super) fn remove_open_note_tag(&mut self, tag_id: i64, cx: &mut Context<Self>) {
        let Some(id) = self.editable_note_id() else {
            return;
        };
        match self.store.remove_tag(id, tag_id) {
            Ok(()) => self.patch_note(id, |note| note.tag_ids.retain(|&other| other != tag_id)),
            Err(error) => eprintln!("cast: could not untag the note: {error}"),
        }
        cx.notify();
    }

    /// "Create “x”": a new tag in the next palette colour, put on the open note
    /// (a tag already named so is just put on it).
    pub(super) fn create_tag_for_open_note(&mut self, name: &str, cx: &mut Context<Self>) {
        let name = name.trim();
        let lowered = name.to_lowercase();
        let tag_id = match self.tags.iter().find(|tag| tag.name.to_lowercase() == lowered) {
            Some(tag) => tag.id,
            None => match self.store.create_tag(name, next_tag_color(&self.tags)) {
                Ok(tag) => {
                    let id = tag.id;
                    self.tags.push(tag);
                    self.invalidate_counts();
                    self.tags.sort_by_key(|tag| tag.name.to_lowercase());
                    id
                }
                Err(error) => return eprintln!("cast: could not make the tag: {error}"),
            },
        };
        self.tag_input.update(cx, |input, cx| input.emplace("", cx));
        self.toggle_open_note_tag(tag_id, cx);
    }

    /// A new note starts with the status or tag being filtered on.
    pub(super) fn inherit_filter_metadata(&self, note: &mut StoredNote) {
        let (status, tag) = self.filter.metadata_for_new_note();
        if status != 0 {
            match self.store.set_status(note.id, status) {
                Ok(()) => note.status = status,
                Err(error) => eprintln!("cast: could not set the status: {error}"),
            }
        }
        if let Some(tag) = tag {
            match self.store.add_tag(note.id, tag) {
                Ok(()) => note.tag_ids.push(tag),
                Err(error) => eprintln!("cast: could not tag the note: {error}"),
            }
        }
    }
}
