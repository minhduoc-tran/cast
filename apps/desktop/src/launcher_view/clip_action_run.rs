//! The clipboard history's actions: ⌘K lists them for the selected clip
//! (see `clip_action_menu`), each also on its own key; a row's trash button
//! deletes that clip with the mouse.

use cast_clipboard::{ClipEntry, ClipId};
use gpui::{Context, Window};

use super::LauncherView;
use crate::clip_action_menu::{ClipAction, ClipActionMenu};

impl LauncherView {
    fn clip_actions(&self) -> &'static [ClipAction] {
        let is_text = self.selected_clip().is_some_and(|entry| !entry.content.is_image());
        ClipAction::all(self.has_global_hotkey(), is_text)
    }

    pub(super) fn selected_clip(&self) -> Option<&ClipEntry> {
        self.clip_history.get(*self.clip_results.get(self.selected_index)?)
    }

    /// ⌘K in the clipboard history.
    pub(super) fn toggle_clip_action_menu(&mut self, cx: &mut Context<Self>) {
        let has_clip = self.clip_results.get(self.selected_index).is_some();
        self.clip_action_menu = match self.clip_action_menu.take() {
            None if has_clip => Some(ClipActionMenu::default()),
            _ => None,
        };
        cx.notify();
    }

    /// Esc while the menu is open: `true` if it closed it.
    pub(super) fn close_clip_action_menu(&mut self, cx: &mut Context<Self>) -> bool {
        let was_open = self.clip_action_menu.take().is_some();
        if was_open {
            cx.notify();
        }
        was_open
    }

    /// ↑↓ while the menu is open: `true` if it took the key.
    pub(super) fn move_in_clip_action_menu(&mut self, delta: isize, cx: &mut Context<Self>) -> bool {
        let count = self.clip_actions().len() as isize;
        let Some(menu) = &mut self.clip_action_menu else {
            return false;
        };
        menu.selected = (menu.selected as isize + delta).rem_euclid(count) as usize;
        menu.is_delete_all_armed = false;
        cx.notify();
        true
    }

    /// Enter while the menu is open: `true` if it took the key.
    pub(super) fn run_clip_action_from_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(menu) = self.clip_action_menu else {
            return false;
        };
        if let Some(&action) = self.clip_actions().get(menu.selected) {
            self.run_clip_action(action, window, cx);
        }
        true
    }

    /// An action on the selected clip, from the menu or its own key.
    pub(super) fn run_clip_action(&mut self, action: ClipAction, window: &mut Window, cx: &mut Context<Self>) {
        match action {
            ClipAction::Paste => self.use_selected_clip(true, window, cx),
            ClipAction::Copy => self.use_selected_clip(false, window, cx),
            ClipAction::Bookmark => {
                self.clip_action_menu = None;
                self.toggle_selected_bookmark(window, cx);
            }
            ClipAction::NameBookmark => {
                self.clip_action_menu = None;
                self.start_bookmark_rename(cx);
            }
            ClipAction::Delete => {
                self.clip_action_menu = None;
                self.delete_selected_clip(cx);
            }
            ClipAction::DeleteAll => self.delete_all_clips(cx),
        }
    }

    /// ⌃⇧X or its row: the first press only arms it (the menu shows the
    /// row asking for a second press); the second forgets every clip.
    fn delete_all_clips(&mut self, cx: &mut Context<Self>) {
        let row = self.clip_actions().iter().position(|action| *action == ClipAction::DeleteAll).unwrap_or(0);
        match self.clip_action_menu {
            Some(menu) if menu.is_delete_all_armed => {
                self.clip_action_menu = None;
                self.clip_history.clear();
                self.clip_results = Vec::new();
                self.selected_index = 0;
                self.scroll_offset = 0;
            }
            _ if self.clip_history.is_empty() => {}
            _ => self.clip_action_menu = Some(ClipActionMenu { selected: row, is_delete_all_armed: true }),
        }
        cx.notify();
    }

    /// A row's trash button: that clip goes, the selection stays put.
    pub fn delete_clip(&mut self, id: ClipId, cx: &mut Context<Self>) {
        if !self.is_clipboard_mode() || !self.clip_history.remove(id) {
            return;
        }
        self.clip_action_menu = None;
        let selected = self.clip_results.get(self.selected_index).copied().filter(|selected| *selected != id);
        self.refresh_clip_results(selected, cx);
    }
}
