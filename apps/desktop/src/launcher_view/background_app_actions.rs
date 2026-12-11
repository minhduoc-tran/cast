//! Cast as a background app, like Raycast and look: no Dock icon, an icon
//! in the menu bar (see `macos_menu_bar_item`), and opening Cast.app again
//! (Finder, Spotlight, Launchpad) while it runs brings the launcher up.

use gpui::{Context, Window};

use super::LauncherView;

#[cfg(target_os = "macos")]
use crate::macos_menu_bar_item::{MenuBarCommand, MenuBarItem};

impl LauncherView {
    /// The app was opened again while running: show the launcher (or bring
    /// the welcome window to the front while it is up).
    pub fn on_reopen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.welcome_window {
            Some(_) => self.open_welcome_window(window, cx),
            None => self.show_launcher(window, cx),
        }
    }

    #[cfg(target_os = "macos")]
    pub fn attach_menu_bar(&mut self, item: MenuBarItem) {
        self.menu_bar = Some(item);
        self.sync_menu_bar_update();
    }

    /// The menu bar icon is up: Cast stays reachable without a hotkey.
    pub(super) fn has_menu_bar(&self) -> bool {
        #[cfg(target_os = "macos")]
        return self.menu_bar.is_some();
        #[cfg(not(target_os = "macos"))]
        false
    }

    /// The menu in the new UI language.
    pub(super) fn sync_menu_bar_language(&self) {
        #[cfg(target_os = "macos")]
        if let Some(item) = &self.menu_bar {
            item.set_language(self.settings.language);
        }
        // `set_language` put back the plain "Check for Updates…".
        self.sync_menu_bar_update();
    }

    #[cfg(target_os = "macos")]
    pub fn on_menu_bar_command(&mut self, command: MenuBarCommand, window: &mut Window, cx: &mut Context<Self>) {
        let is_in_front = self.is_visible && window.is_window_active();
        match command {
            MenuBarCommand::Open => self.on_reopen(window, cx),
            MenuBarCommand::ClipboardHistory => {
                if !is_in_front {
                    self.show_launcher(window, cx);
                }
                self.open_clipboard_history(true, window, cx);
            }
            MenuBarCommand::Settings => {
                if !is_in_front {
                    self.show_launcher(window, cx);
                }
                if !self.is_settings_open {
                    self.toggle_settings(window, cx);
                }
            }
            MenuBarCommand::Welcome => self.open_welcome_window(window, cx),
            MenuBarCommand::CheckForUpdates => self.update_now(cx),
            MenuBarCommand::Quit => cx.quit(),
        }
    }
}
