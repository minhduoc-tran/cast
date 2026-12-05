//! Showing and hiding the launcher. It hides (instead of quitting) on Esc,
//! after opening an app and when another app becomes active; the global
//! hotkey brings it back.

use gpui::{Context, Focusable, Window};

use super::LauncherView;

impl LauncherView {
    /// Without a registered hotkey nothing could bring a hidden launcher back.
    pub fn has_global_hotkey(&self) -> bool {
        self.hotkey.as_ref().is_some_and(|hotkey| hotkey.is_registered())
    }

    /// Window activation changed. Losing focus hides the launcher, but only
    /// once it has had focus since it was shown: macOS may refuse to activate
    /// an app while the user works in another one (cooperative activation),
    /// and that must not hide the launcher before the user ever saw it.
    pub(super) fn on_window_activation_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if window.is_window_active() {
            // Becoming active by any route (hotkey, Finder, `open -a`) counts as shown.
            self.is_visible = true;
            self.has_been_active_since_show = true;
        } else if self.has_been_active_since_show {
            self.hide_launcher(window, cx);
        }
    }

    /// The global hotkey: hide if in front, otherwise bring to front.
    pub fn toggle_visibility(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_visible && window.is_window_active() {
            self.hide_launcher(window, cx);
        } else {
            self.show_launcher(window, cx);
        }
    }

    pub fn show_launcher(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.is_visible = true;
        self.has_been_active_since_show = false;
        cx.activate(true);
        window.activate();
        window.focus(&self.query_input.focus_handle(cx), cx);
        cx.notify();
    }

    /// Resets to an empty bar, then hides the whole app, which hands focus
    /// back to the app that was in front before.
    pub(super) fn hide_launcher(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_visible {
            return;
        }
        // Closing settings also puts back a hotkey suspended for recording.
        self.close_settings(window, cx);
        self.clear_query(cx);
        if !self.has_global_hotkey() {
            cx.quit();
            return;
        }
        self.is_visible = false;
        cx.notify();

        // Hide only once the empty bar is on screen, so the next show doesn't
        // flash the old results. Next-frame callbacks run *before* that frame
        // is drawn, so the bar is drawn in frame N and we hide at N+1.
        let view = cx.weak_entity();
        window.on_next_frame(move |window, _| {
            window.on_next_frame(move |_, cx| {
                let still_hidden = view.upgrade().is_some_and(|view| !view.read(cx).is_visible);
                if still_hidden {
                    cx.hide();
                }
            });
        });
    }
}
