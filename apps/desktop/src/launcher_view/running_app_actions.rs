//! The running apps (see `running_apps`): read when the launcher shows,
//! a dot on their rows, and the strip in the empty bar with ⌘1…⌘9.

use gpui::{Context, KeyDownEvent, Window};

use super::{LauncherMode, LauncherView};
use crate::app_launcher::open_path;
use crate::running_apps::RunningApps;

impl LauncherView {
    pub(super) fn refresh_running_apps(&mut self) {
        self.running_apps = RunningApps::read();
    }

    /// In the empty main bar only (updates may be listed under it): typing takes the room back, and there
    /// ⌘ digits mean nothing else yet.
    pub(super) fn shows_running_apps(&self) -> bool {
        self.mode == LauncherMode::Search
            && !self.is_settings_open
            && (!self.is_expanded || self.lists_updates())
            && self.scope.is_none()
            && self.name_edit.is_none()
            && !self.running_apps.strip().is_empty()
    }

    /// Root key-down listener: ⌘1…⌘9 while the strip shows.
    pub(super) fn on_running_app_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let modifiers = &event.keystroke.modifiers;
        let only_command = modifiers.platform && !modifiers.control && !modifiers.alt && !modifiers.shift;
        let Some(digit) = event.keystroke.key.parse::<usize>().ok().filter(|digit| (1..=9).contains(digit)) else {
            return;
        };
        if only_command && self.shows_running_apps() {
            self.switch_to_running_app(digit - 1, window, cx);
            cx.stop_propagation();
        }
    }

    /// Brings the strip's app `index` to the front, as a click on its Dock
    /// icon does (`open`: shown again if hidden, a new window if it has none).
    pub(super) fn switch_to_running_app(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(app) = self.running_apps.strip_app(index) else {
            return;
        };
        match open_path(&app.path) {
            Ok(()) => self.hide_launcher(window, cx),
            Err(error) => eprintln!("cast: could not switch to {}: {error}", app.path.display()),
        }
    }
}
