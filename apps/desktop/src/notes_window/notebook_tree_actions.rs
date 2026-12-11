//! What the sidebar's tree does besides naming: open or close a branch,
//! choose a notebook's icon, move a notebook under another.

use gpui::{Context, Focusable, Window};

use super::NotesWindow;
use super::note_filter::notebook_name_taken;
use super::notebook_icon_set::DEFAULT_KEY;
use super::notebook_tree::can_move;
use super::notes_popover::NotesPopover;

impl NotesWindow {
    /// Unfolds `parent` (when there is one), so a notebook made or moved into it shows.
    pub(super) fn open_in_tree(&mut self, parent: Option<i64>) {
        if let Some(parent) = parent {
            self.collapsed.remove(&parent);
        }
    }

    /// The chevron.
    pub(super) fn toggle_collapsed(&mut self, id: i64, cx: &mut Context<Self>) {
        if !self.collapsed.remove(&id) {
            self.collapsed.insert(id);
        }
        cx.notify();
    }

    /// A click on a notebook's icon opens its list (or closes it).
    pub(super) fn toggle_icon_picker(&mut self, id: i64, cx: &mut Context<Self>) {
        self.toggle_popover(NotesPopover::Icons(Some(id)), cx);
    }

    /// A click on the icon of the notebook being named: its list opens (or closes); the name keeps the keys.
    pub(super) fn toggle_draft_icons(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.toggle_popover(NotesPopover::Icons(None), cx);
        if let Some(draft) = &self.notebook_draft {
            window.focus(&draft.input.focus_handle(cx), cx);
        }
    }

    /// A click in the icon list: notebook `id`'s icon, or (`None`) the one of the notebook being named, kept
    /// until Enter makes it; the name field gets the keys back.
    pub(super) fn pick_icon(&mut self, id: Option<i64>, key: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = id else {
            self.close_popovers();
            if let Some(draft) = &mut self.notebook_draft {
                draft.icon = (key != DEFAULT_KEY).then_some(key);
                window.focus(&draft.input.focus_handle(cx), cx);
            }
            return cx.notify();
        };
        self.set_notebook_icon(id, Some(key), cx);
    }

    /// The hover button: where can this notebook go?
    pub(super) fn toggle_move_notebook(&mut self, id: i64, cx: &mut Context<Self>) {
        self.toggle_popover(NotesPopover::MoveNotebook(id), cx);
    }

    /// `None` (or the default's key): the default icon.
    pub(super) fn set_notebook_icon(&mut self, id: i64, key: Option<&'static str>, cx: &mut Context<Self>) {
        self.close_popovers();
        let key = key.filter(|key| *key != DEFAULT_KEY);
        match self.store.set_notebook_icon(id, key) {
            Ok(_) => {
                if let Some(notebook) = self.notebooks.iter_mut().find(|notebook| notebook.id == id) {
                    notebook.icon = key.map(str::to_owned);
                }
            }
            Err(error) => eprintln!("cast: could not set the icon: {error}"),
        }
        cx.notify();
    }

    /// Re-parents notebook `id` (`None`: to the top). A move into itself or
    /// below, or onto a namesake, is refused without a word (the list
    /// doesn't offer them).
    pub(super) fn move_notebook_to(&mut self, id: i64, parent: Option<i64>, cx: &mut Context<Self>) {
        self.close_popovers();
        let Some(name) = self.notebooks.iter().find(|notebook| notebook.id == id).map(|notebook| notebook.name.clone())
        else {
            return;
        };
        if !can_move(&self.notebooks, id, parent) || notebook_name_taken(&self.notebooks, &name, parent, Some(id)) {
            return cx.notify();
        }
        match self.store.move_notebook(id, parent) {
            Ok(true) => {
                self.open_in_tree(parent);
                self.reload_notebooks();
                // The viewed notebook may now hold more or fewer.
                self.reselect(cx);
            }
            Ok(false) => {}
            Err(error) => eprintln!("cast: could not move the notebook: {error}"),
        }
        cx.notify();
    }
}
