//! Cast runs in the menu bar. Opening Cast.app again brings Notes forward
//! while it owns the Dock icon, otherwise it opens the launcher.

use gpui::{Context, Window};

use super::LauncherView;

#[cfg(target_os = "macos")]
use crate::macos_menu_bar_item::{MenuBarClick, MenuBarCommand, MenuBarItem};

impl LauncherView {
    pub fn on_reopen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.activate_open_notes(window, cx) {
            self.open_cast(window, cx);
        }
    }

    fn open_cast(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.welcome_window {
            Some(_) => self.open_welcome_window(window, cx),
            None => self.show_launcher(window, cx),
        }
    }

    #[cfg(target_os = "macos")]
    pub fn attach_menu_bar(&mut self, item: MenuBarItem) {
        self.menu_bar = Some(item);
        self.sync_menu_bar_update();
        self.sync_menu_bar_extensions();
    }

    /// The menu's extension rows, after an extension may have come, changed or gone.
    pub(super) fn sync_menu_bar_extensions(&self) {
        #[cfg(target_os = "macos")]
        if let Some(item) = &self.menu_bar {
            item.set_extensions(self.engine.plugin_commands());
        }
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
    pub fn on_menu_bar_click(&mut self, click: MenuBarClick, window: &mut Window, cx: &mut Context<Self>) {
        let command = match click {
            MenuBarClick::Cast(command) => command,
            MenuBarClick::Extension(command) => {
                if let Err(error) = crate::app_launcher::open_with(command.url(), &command.app.path) {
                    eprintln!("cast: could not open {}: {error}", command.app.path.display());
                }
                return;
            }
        };
        let is_in_front = self.is_visible && window.is_window_active();
        match command {
            MenuBarCommand::Open => self.open_cast(window, cx),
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
            MenuBarCommand::CheckForUpdates => {
                if !is_in_front {
                    self.show_launcher(window, cx);
                }
                self.review_updates(window, cx);
            }
            MenuBarCommand::Quit => cx.quit(),
        }
    }
}
