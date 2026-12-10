//! The launcher's side of the welcome window (see `welcome_window`): it
//! opens in the launcher's place on first launch (no `config.toml` yet) and
//! from the `Welcome to Cast` command, and hands back when closed. The
//! settings it changes and the hotkey recorder stay here.

use cast_config::LauncherSettings;
use gpui::{Context, Window};

use super::LauncherView;
use crate::global_hotkey_registration::HotkeyTarget;
use crate::settings_panel::SettingsNotice;
use crate::system_permissions::set_open_at_login;
use crate::welcome_window::WelcomeWindow;

impl LauncherView {
    /// At startup: the welcome window on first launch, else the launcher.
    pub fn show_launcher_or_welcome(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.is_welcome_pending) {
            self.open_welcome_window(window, cx);
        } else {
            self.show_launcher(window, cx);
        }
    }

    /// The launcher steps aside (like for the camera) and the welcome
    /// window comes up, or to the front if it is already open.
    pub(super) fn open_welcome_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let launcher_window = window.window_handle().downcast::<LauncherView>();
        self.put_launcher_away(false, window, cx);
        if let Some(handle) = self.welcome_window {
            if handle.update(cx, |_, window, _| window.activate()).is_ok() {
                return;
            }
            self.welcome_window = None;
        }
        let Some(launcher_window) = launcher_window else {
            return;
        };
        let launcher = cx.entity();
        // Opened once this update is over, not in the middle of it.
        cx.spawn(async move |this, cx| {
            let handle = cx.update(|cx| WelcomeWindow::open(launcher, launcher_window, cx));
            let _ = this.update(cx, |this, _| this.welcome_window = handle);
        })
        .detach();
    }

    /// Done or skipped: saved (so the next launch is not a first one),
    /// then the launcher, to start using it.
    pub fn on_welcome_window_closed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.welcome_window = None;
        self.persist_settings();
        self.show_launcher(window, cx);
    }

    /// The camera, notes, welcome or AI clean-up window is open: hiding the
    /// app would take it too.
    pub(super) fn has_own_window(&self) -> bool {
        self.camera_window.is_some()
            || self.notes_window.is_some()
            || self.welcome_window.is_some()
            || self.ai_cleanup_window.is_some()
    }

    pub fn settings(&self) -> &LauncherSettings {
        &self.settings
    }

    pub fn recording_hotkey_target(&self) -> Option<HotkeyTarget> {
        self.recording_hotkey.as_ref().map(|recording| recording.target)
    }

    pub fn settings_notice(&self) -> Option<SettingsNotice> {
        self.settings_notice
    }

    /// Puts the old hotkey back if one was being recorded.
    pub fn cancel_hotkey_recording(&mut self, cx: &mut Context<Self>) {
        if self.recording_hotkey.is_some() {
            let _ = self.stop_hotkey_recording();
            cx.notify();
        }
    }

    /// From the welcome window and Settings → General.
    pub(crate) fn set_open_at_login(&mut self, on: bool, cx: &mut Context<Self>) {
        if let Err(error) = set_open_at_login(on) {
            eprintln!("cast: open at login: {error}");
        }
        cx.notify();
    }
}
