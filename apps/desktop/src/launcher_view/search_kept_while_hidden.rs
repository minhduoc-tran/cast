//! Like Raycast: putting the launcher away without running anything (the hotkey again, a click
//! outside it, another app taking focus) keeps what was typed, so showing it again brings the
//! same search back. After `POP_TO_ROOT_AFTER` hidden it starts from an empty bar again.
//! Running something still resets it (see `hide_launcher`).

use std::time::{Duration, Instant};

use gpui::{Context, Window};

use super::LauncherView;
use crate::result_list_panel::scroll_offset_to_show;

/// How long a dismissed search waits to be come back to (Raycast's default "Pop to Root Search").
const POP_TO_ROOT_AFTER: Duration = Duration::from_secs(90);

impl LauncherView {
    /// Hides the launcher, keeping the search to come back to.
    pub(super) fn dismiss_launcher(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_visible {
            return;
        }
        // The clipboard history opened by its own hotkey is a separate entry point: not kept.
        if self.is_clipboard_mode() {
            return self.hide_launcher(window, cx);
        }
        // Closing settings also puts back a hotkey suspended for recording; a name being typed is dropped.
        self.close_settings(window, cx);
        self.finish_name_edit(false, cx);
        self.dismissed_at = Some(Instant::now());
        self.hide_window(true, window, cx);
    }

    /// Called as the launcher shows: a search dismissed a moment ago comes back as it was left
    /// (hidden, the launcher dropped its results, so it searches again); an older one is reset.
    pub(super) fn restore_dismissed_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dismissed_at) = self.dismissed_at.take() else {
            return;
        };
        if dismissed_at.elapsed() >= POP_TO_ROOT_AFTER {
            self.leave_every_mode(cx);
            return self.clear_query(cx);
        }
        let selected = self.selected_index;
        let query = self.query_input.read(cx).as_str().to_owned();
        self.on_query_changed(&query, window, cx);
        self.selected_index = selected.min(self.results.len().saturating_sub(1));
        self.scroll_offset = scroll_offset_to_show(self.selected_index, 0, self.visible_rows());
    }
}
