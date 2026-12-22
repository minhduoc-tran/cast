//! Another cast, or the notes MCP server an AI chat drives, writing the same library: every second, and
//! when the window is activated, the database is asked whether anything else wrote to it, and if so
//! the lists are read again. Going inactive saves the open note first, so nothing typed here is lost.

use std::time::Duration;

use gpui::{Context, Task, Window};

use super::NotesWindow;
use super::note_filter::{NoteEntry, NotesFilter};

const CHECK_INTERVAL: Duration = Duration::from_secs(1);

impl NotesWindow {
    /// The window became active or inactive.
    pub(super) fn on_activation_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !window.is_window_active() {
            return self.flush_open_note(cx);
        }
        self.reload_if_written_elsewhere(cx);
    }

    /// Checks for writes from elsewhere every `CHECK_INTERVAL` while the window is open, so a note an AI
    /// chat changes shows up without clicking the window. One `PRAGMA` read: nothing when idle.
    pub(super) fn watch_for_writes_elsewhere(cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(CHECK_INTERVAL).await;
                if this.update(cx, |this, cx| this.reload_if_written_elsewhere(cx)).is_err() {
                    break;
                }
            }
        })
    }

    fn reload_if_written_elsewhere(&mut self, cx: &mut Context<Self>) {
        // Mid-typing: the next check, after the pending save, picks it up (the save can't move the version).
        if self.open_note.as_ref().is_some_and(|open| open.dirty) {
            return;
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

    /// Reads the notes, notebooks, tags and statuses again; the open note takes the stored text if it changed.
    fn reload_from_store(&mut self, cx: &mut Context<Self>) {
        self.flush_open_note(cx);
        let (notes, notebooks) = (self.store.list(), self.store.list_notebooks());
        let (tags, statuses) = (self.store.list_tags(), self.store.list_statuses());
        let (Ok(notes), Ok(notebooks), Ok(tags), Ok(statuses)) = (notes, notebooks, tags, statuses) else {
            return eprintln!("cast: could not read the notes again");
        };
        self.notes = notes.into_iter().map(NoteEntry::new).collect();
        self.notebooks = notebooks;
        self.tags = tags;
        self.statuses = statuses;
        self.invalidate_counts();
        // The notebook, tag or status being shown was deleted elsewhere: show all notes, not an empty list.
        let gone = match self.filter {
            NotesFilter::Notebook(id) => !self.notebooks.iter().any(|notebook| notebook.id == id),
            NotesFilter::Tag(id) => !self.tags.iter().any(|tag| tag.id == id),
            NotesFilter::Status(id) => !self.statuses.iter().any(|status| status.id == id),
            NotesFilter::All | NotesFilter::Inbox | NotesFilter::Trash => false,
        };
        if gone {
            self.filter = NotesFilter::All;
        }
        self.refresh_scope();
        // Still dirty: the flush above could not write, so the fields keep what was typed here.
        if let Some(open) = self.open_note.as_ref().filter(|open| !open.dirty)
            && let Some(stored) = self.notes.iter().map(|note| &note.stored).find(|note| note.id == open.id)
        {
            for (input, text) in [(&open.title_input, &stored.title), (&open.input, &stored.body)] {
                let shown = input.read(cx);
                if shown.as_str() != text {
                    // The caret stays by the text it was at, not thrown to the end.
                    let caret = shown.caret_byte_offset().map(|caret| caret_after_edit(shown.as_str(), text, caret));
                    input.update(cx, |input, cx| {
                        input.emplace(text, cx);
                        if let Some(caret) = caret {
                            input.move_to(caret, cx);
                        }
                    });
                }
            }
        }
        self.reselect(cx);
    }
}

/// Where a caret at byte `caret` of `old` belongs in `new`: in place if the edit came after it, else moved by
/// the change in length (never into the unchanged start, always on a character boundary).
fn caret_after_edit(old: &str, new: &str, caret: usize) -> usize {
    let first_difference = old.char_indices().zip(new.chars()).find(|((_, a), b)| a != b);
    let same_start = first_difference.map_or(old.len().min(new.len()), |((index, _), _)| index);
    if caret <= same_start {
        return caret;
    }
    let moved = (caret + new.len()).saturating_sub(old.len()).max(same_start).min(new.len());
    new.floor_char_boundary(moved)
}

#[cfg(test)]
mod tests {
    use super::caret_after_edit;

    #[test]
    fn the_caret_keeps_its_place_around_an_edit() {
        // Edit after the caret: it stays.
        assert_eq!(caret_after_edit("abc def", "abc deXf", 2), 2);
        // Text inserted before it: it moves along.
        assert_eq!(caret_after_edit("abc def", "abc NEW def", 6), 10);
        // Text removed before it: it moves back, not past the edit.
        assert_eq!(caret_after_edit("abc def", "a", 6), 1);
        // Multi-byte text stays on a character boundary.
        let caret = caret_after_edit("ghi chú", "ghi chú tạm", 8);
        assert!("ghi chú tạm".is_char_boundary(caret));
    }
}
