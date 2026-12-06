//! Typing, moving the selection, opening the selected app or running the
//! selected command, Esc.

use cast_engine::SearchHit;
use gpui::{Context, Window};

use super::{LauncherMode, LauncherView};
use crate::app_launcher::open_application;
use crate::result_list_panel::scroll_offset_to_show;
use crate::ui_strings::command_language;

/// More than fit on screen; the list scrolls through them with ↑↓.
const SEARCH_RESULT_LIMIT: usize = 50;

impl LauncherView {
    pub(super) fn on_query_changed(&mut self, query: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_clipboard_mode() {
            return self.on_clip_query_changed(query, cx);
        }
        if self.is_emoji_mode() {
            return self.on_emoji_query_changed(query, cx);
        }
        let language = command_language(self.settings.language);
        self.results = self.engine.search(query, SEARCH_RESULT_LIMIT, language);
        self.selected_index = 0;
        self.disarm_command();
        self.scroll_offset = 0;

        let should_expand = !query.trim().is_empty();
        if should_expand != self.is_expanded {
            self.is_expanded = should_expand;
            self.sync_card_glass(window, cx);
        }
        cx.notify();
    }

    pub(super) fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.is_emoji_mode() {
            return self.move_emoji_selection(true, delta, cx);
        }
        let len = if self.is_clipboard_mode() { self.clip_results.len() } else { self.results.len() };
        if len == 0 {
            return;
        }
        self.disarm_command();
        let len = len as isize;
        self.selected_index = (self.selected_index as isize + delta).rem_euclid(len) as usize;
        self.scroll_offset = scroll_offset_to_show(self.selected_index, self.scroll_offset, self.visible_rows());
        cx.notify();
    }

    pub(super) fn launch_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Enter in the settings card isn't "open the app"; in the font
        // picker's filter it picks the first match.
        if self.is_settings_open {
            if self.is_font_picker_open {
                self.pick_first_font_match(window, cx);
            }
            return;
        }
        // Holding the Enter that opened the list auto-repeats it.
        if (self.is_clipboard_mode() || self.is_emoji_mode()) && !self.enter_released_since_list_opened {
            return;
        }
        if self.is_clipboard_mode() {
            return self.use_selected_clip(true, window, cx);
        }
        if self.is_emoji_mode() {
            return self.use_selected_emoji(true, window, cx);
        }
        match self.results.get(self.selected_index) {
            Some(SearchHit::App(app)) => match open_application(&app.path) {
                Ok(()) => self.hide_launcher(window, cx),
                Err(error) => eprintln!("cast: could not open {}: {error}", app.path.display()),
            },
            Some(&SearchHit::Command(command)) => self.run_command(command, window, cx),
            Some(SearchHit::Calculation(_)) => self.use_selected_answer(true, window, cx),
            None => {}
        }
    }

    /// Enter (`paste`) or ⌘Enter on the calculator's row: the answer as typed
    /// back, without `,` grouping (`1500`, not `1,500`).
    pub(super) fn use_selected_answer(&mut self, paste: bool, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(SearchHit::Calculation(calc)) = self.results.get(self.selected_index) {
            let answer = calc.raw.clone();
            self.put_text_then_paste(&answer, paste, window, cx);
        }
    }

    /// Esc: first clears the query, then leaves the emoji picker or the
    /// clipboard history (if opened from its command), then hides the launcher.
    pub(super) fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.query_input.read(cx).as_str().is_empty() {
            self.clear_query(cx);
        } else if self.mode == (LauncherMode::Clipboard { via_hotkey: false }) {
            self.close_clipboard_history(window, cx);
        } else if self.is_emoji_mode() {
            self.close_emoji_picker(window, cx);
        } else {
            self.hide_launcher(window, cx);
        }
    }

    pub(super) fn clear_query(&mut self, cx: &mut Context<Self>) {
        self.query_input.update(cx, |input, cx| input.emplace("", cx));
    }
}
