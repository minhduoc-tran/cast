//! Typing, moving the selection, opening the selected app, Esc.

use gpui::{Context, Window};

use super::LauncherView;
use crate::app_launcher::open_application;
use crate::result_list_panel::scroll_offset_to_show;

/// More than fit on screen; the list scrolls through them with ↑↓.
const SEARCH_RESULT_LIMIT: usize = 50;

impl LauncherView {
    pub(super) fn on_query_changed(&mut self, query: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.results = self.engine.search(query, SEARCH_RESULT_LIMIT).into_iter().cloned().collect();
        self.selected_index = 0;
        self.scroll_offset = 0;

        let should_expand = !query.trim().is_empty();
        if should_expand != self.is_expanded {
            self.is_expanded = should_expand;
            self.sync_card_glass(window, cx);
        }
        cx.notify();
    }

    pub(super) fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.results.is_empty() {
            return;
        }
        let len = self.results.len() as isize;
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
        let Some(app) = self.results.get(self.selected_index) else {
            return;
        };
        match open_application(&app.path) {
            Ok(()) => self.hide_launcher(window, cx),
            Err(error) => eprintln!("cast: could not open {}: {error}", app.path.display()),
        }
    }

    /// Esc: first clears the query, then hides the launcher.
    pub(super) fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.query_input.read(cx).as_str().is_empty() {
            self.hide_launcher(window, cx);
        } else {
            self.clear_query(cx);
        }
    }

    pub(super) fn clear_query(&mut self, cx: &mut Context<Self>) {
        self.query_input.update(cx, |input, cx| input.emplace("", cx));
    }
}
