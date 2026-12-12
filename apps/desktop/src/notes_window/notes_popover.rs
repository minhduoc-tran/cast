//! The one popover the notes window may have open at a time, and the keys
//! (↑↓ Enter) the status and tag lists take while they are.

use gpui::{Context, Window};

use super::NotesWindow;
use super::tag_chip::{TagPick, tag_picks};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotesPopover {
    /// The editor header's notebook list.
    NotebookPicker,
    /// The notebook whose icon list is open (`None`: the one being named, not made yet).
    Icons(Option<i64>),
    /// The notebook whose "move to" list is open.
    MoveNotebook(i64),
    /// The open note's status list; `highlight` indexes `picker_status_ids`.
    Status { highlight: usize },
    /// The open note's tag list; `highlight` indexes `tag_picks`.
    Tags { highlight: usize },
    /// The colours of this tag.
    TagColor(i64),
    /// The colours of this custom status.
    StatusColor(i64),
}

impl NotesWindow {
    /// Closes the open popover; whether there was one.
    pub(super) fn close_popovers(&mut self) -> bool {
        self.popover.take().is_some()
    }

    /// A press outside, or Esc: closes it, and gives the keys back to the
    /// list if the tag field had them.
    pub(super) fn dismiss_popovers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.popover, Some(NotesPopover::Tags { .. })) {
            window.focus(&self.focus, cx);
        }
        self.close_popovers();
        cx.notify();
    }

    /// Opens `popover`, or closes it if it already is (same kind and target).
    pub(super) fn toggle_popover(&mut self, popover: NotesPopover, cx: &mut Context<Self>) {
        use NotesPopover::*;
        let same = match (self.popover, popover) {
            (Some(Icons(a)), Icons(b)) => a == b,
            (Some(MoveNotebook(a)), MoveNotebook(b))
            | (Some(TagColor(a)), TagColor(b))
            | (Some(StatusColor(a)), StatusColor(b)) => a == b,
            (Some(NotebookPicker), NotebookPicker) | (Some(Status { .. }), Status { .. }) => true,
            (Some(Tags { .. }), Tags { .. }) => true,
            _ => false,
        };
        self.popover = (!same).then_some(popover);
        cx.notify();
    }

    /// The rows the tag list shows for what is typed.
    pub(super) fn current_tag_picks(&self, cx: &Context<Self>) -> Vec<TagPick> {
        tag_picks(&self.tags, self.tag_input.read(cx).as_str())
    }

    /// ↑↓ while the status or tag list is open: moves its highlight (and
    /// says it did, so the key goes no further).
    pub(super) fn step_popover(&mut self, step: isize, cx: &mut Context<Self>) -> bool {
        let rows = match self.popover {
            Some(NotesPopover::Status { .. }) => self.picker_status_ids().len(),
            Some(NotesPopover::Tags { .. }) => self.current_tag_picks(cx).len(),
            _ => return false,
        };
        let last = rows.saturating_sub(1);
        if let Some(NotesPopover::Status { highlight } | NotesPopover::Tags { highlight }) = &mut self.popover {
            *highlight = highlight.saturating_add_signed(step).min(last);
        }
        if let Some(NotesPopover::Tags { highlight }) = self.popover {
            self.tag_list_scroll.scroll_to_item(highlight);
        }
        cx.notify();
        true
    }

    /// Enter while the status or tag list is open: takes the highlighted row.
    pub(super) fn commit_popover(&mut self, cx: &mut Context<Self>) -> bool {
        match self.popover {
            Some(NotesPopover::Status { highlight }) => {
                let status = self.picker_status_ids().get(highlight).copied().unwrap_or(0);
                self.set_open_note_status(status, cx);
                true
            }
            Some(NotesPopover::Tags { highlight }) => {
                match self.current_tag_picks(cx).get(highlight).cloned() {
                    Some(TagPick::Existing(id)) => self.toggle_open_note_tag(id, cx),
                    Some(TagPick::Create(name)) => self.create_tag_for_open_note(&name, cx),
                    None => {}
                }
                true
            }
            _ => false,
        }
    }
}
