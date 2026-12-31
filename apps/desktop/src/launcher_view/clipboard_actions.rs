//! Clipboard history mode: watching the pasteboard for new copies, opening
//! and leaving the clip list, and pasting, copying or forgetting a clip.
//!
//! Pasting is Raycast's flow: the clip goes on the pasteboard, the launcher
//! hides (which gives focus back to the previous app), then ⌘V is typed.

use std::time::{Duration, SystemTime};

use cast_clipboard::{ClipContent, ClipId};
use cast_engine::SearchHit;
use gpui::{Context, Task, Window};

use super::{LauncherMode, LauncherView};
use crate::clipboard_strings::ClipboardStrings;
use crate::global_hotkey_registration::HotkeyTarget;
use crate::result_list_panel::scroll_offset_to_show;

/// How often the pasteboard's change count is read. Cheap (one integer from
/// the pasteboard server); a copy made just before opening the history is
/// caught by an extra read on open.
const WATCH_INTERVAL: Duration = Duration::from_millis(500);

impl LauncherView {
    pub(super) fn start_clipboard_watch(cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                if this.update(cx, |this, cx| this.read_pasteboard(cx)).is_err() {
                    break;
                }
                cx.background_executor().timer(WATCH_INTERVAL).await;
            }
        })
    }

    pub(crate) fn is_clipboard_mode(&self) -> bool {
        matches!(self.mode, LauncherMode::Clipboard { .. })
    }

    pub(super) fn can_paste(&self) -> bool {
        self.has_global_hotkey() || self.notes_paste_target.is_some()
    }

    /// The clipboard hotkey or the "Clipboard History" command.
    pub(super) fn open_clipboard_history(&mut self, via_hotkey: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.close_settings(window, cx);
        self.disarm_command();
        self.leave_every_mode(cx);
        self.read_pasteboard(cx);
        self.mode = LauncherMode::Clipboard { via_hotkey };
        self.clear_query(cx);
        self.clip_results = self.clip_history.search("");
        self.selected_index = 0;
        self.scroll_offset = 0;
        self.is_expanded = true;
        self.sync_card_glass(window, cx);
        cx.notify();
    }

    /// Back to app search (Esc after opening the history from the command).
    pub(super) fn close_clipboard_history(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.leave_clipboard_mode(cx);
        self.list_updates(window, cx);
        self.sync_card_glass(window, cx);
        cx.notify();
    }

    pub(super) fn leave_clipboard_mode(&mut self, cx: &mut Context<Self>) {
        if !self.is_clipboard_mode() {
            return;
        }
        self.mode = LauncherMode::Search;
        self.clip_action_menu = None;
        self.clip_results = Vec::new();
        self.selected_index = 0;
        self.scroll_offset = 0;
        self.is_expanded = !self.query_input.read(cx).as_str().trim().is_empty();
    }

    /// A global hotkey was pressed (`id` from `hotkey_presses`).
    pub fn on_global_hotkey(&mut self, id: u32, window: &mut Window, cx: &mut Context<Self>) {
        // While a new chord is being recorded, the other hotkey's press is
        // most likely the user trying it out: don't hide or switch modes.
        if self.recording_hotkey.is_some() {
            return;
        }
        match self.hotkey.as_ref().and_then(|hotkeys| hotkeys.target_of(id)) {
            Some(HotkeyTarget::Launcher) => self.toggle_visibility(window, cx),
            Some(HotkeyTarget::Clipboard) => {
                let is_in_front = self.is_visible && window.is_window_active();
                if is_in_front && self.is_clipboard_mode() {
                    self.hide_launcher(window, cx);
                    return;
                }
                if !is_in_front {
                    self.show_launcher(window, cx);
                }
                self.open_clipboard_history(true, window, cx);
            }
            None => {}
        }
    }

    pub(super) fn on_clip_query_changed(&mut self, query: &str, cx: &mut Context<Self>) {
        self.clip_action_menu = None;
        self.clip_results = self.clip_history.search(query);
        // After a bookmark's name was typed: back on its clip.
        let reselect = match self.reselect.take() {
            Some(SearchHit::Text(text)) => {
                let is_it = |entry: &cast_clipboard::ClipEntry| matches!(&entry.content, ClipContent::Text(clip) if *clip == text);
                self.clip_results.iter().position(|id| self.clip_history.get(*id).is_some_and(is_it))
            }
            _ => None,
        };
        self.selected_index = reselect.unwrap_or(0);
        self.scroll_offset = 0;
        cx.notify();
    }

    /// Re-runs the search after clips were added or removed. The selected
    /// clip stays selected; if it is gone, the one now at its place is.
    pub(super) fn refresh_clip_results(&mut self, keep: Option<ClipId>, cx: &mut Context<Self>) {
        let query = self.query_input.read(cx).as_str().to_owned();
        self.clip_results = self.clip_history.search(&query);
        let kept = keep.and_then(|id| self.clip_results.iter().position(|result| *result == id));
        self.selected_index = kept.unwrap_or(self.selected_index).min(self.clip_results.len().saturating_sub(1));
        self.scroll_offset = scroll_offset_to_show(self.selected_index, self.scroll_offset, self.visible_rows());
        cx.notify();
    }

    pub(super) fn on_clips_changed(&mut self, cx: &mut Context<Self>) {
        if self.is_visible && self.is_clipboard_mode() {
            let selected = self.clip_results.get(self.selected_index).copied();
            self.refresh_clip_results(selected, cx);
        }
    }

    /// ⌃X: forget the selected clip.
    pub(super) fn delete_selected_clip(&mut self, cx: &mut Context<Self>) {
        if !self.is_clipboard_mode() {
            return;
        }
        if let Some(&id) = self.clip_results.get(self.selected_index) {
            self.clip_history.remove(id);
            self.refresh_clip_results(None, cx);
        }
    }

    /// Enter (`paste`) or ⌘Enter on a clip: put it on the pasteboard, hide,
    /// then type ⌘V into the app in front when pasting.
    pub(super) fn use_selected_clip(&mut self, paste: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(&id) = self.clip_results.get(self.selected_index) else {
            return;
        };
        if !self.put_clip_on_pasteboard(id) {
            return;
        }
        self.clip_history.promote(id, SystemTime::now());
        self.paste_or_announce_copy(paste, window, cx);
    }

    /// Enter (`paste`) or ⌘Enter on an emoji or an answer: put `text` on the
    /// pasteboard, hide, then type ⌘V into the app in front when pasting.
    /// `false` if the pasteboard refused the write.
    pub(super) fn put_text_then_paste(
        &mut self,
        text: &str,
        paste: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        // A copy made in the last moments would be overwritten unrecorded.
        self.read_pasteboard(cx);
        if !self.put_text_on_pasteboard(text) {
            return false;
        }
        self.paste_or_announce_copy(paste, window, cx);
        true
    }

    pub(super) fn paste_or_announce_copy(&mut self, paste: bool, window: &mut Window, cx: &mut Context<Self>) {
        let strings = ClipboardStrings::for_language(self.settings.language);
        let paste = paste && self.can_paste();
        let notes_target = self.notes_paste_target.take();
        self.hide_launcher(window, cx);
        if !paste {
            self.show_hud(strings.hud_copied, cx);
            return;
        }
        // Waiting for another PID would time out inside Cast. Send Paste to
        // the same field only if it still has focus in the same window.
        if let Some((notes, focus)) = notes_target {
            let pasted = notes.update(cx, |_, window, cx| {
                use gpui_ce_elements::editable_text::actions::Paste;
                window.activate();
                if !focus.is_focused(window) || !window.is_action_available_in(&Paste, &focus) {
                    return false;
                }
                window.dispatch_action(Box::new(Paste), cx);
                true
            });
            if !pasted.unwrap_or(false) {
                self.show_hud(strings.hud_copied, cx);
            }
            return;
        }
        #[cfg(target_os = "macos")]
        {
            use crate::macos_paste_keystroke::{has_accessibility_permission, request_accessibility_permission};
            if has_accessibility_permission() {
                self._paste_task = Some(self.paste_into_front_app(cx));
            } else {
                request_accessibility_permission();
                self.show_hud(strings.hud_needs_accessibility, cx);
            }
        }
    }
}
