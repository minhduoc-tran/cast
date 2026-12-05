//! What the settings card does: open/close, record a new hotkey, switch
//! language and theme. Every change is applied and saved immediately.

use std::path::PathBuf;

use cast_config::{
    Language, LauncherSettings, SettingsFileError, backup_settings_file, default_settings_path, load_settings,
    save_settings,
};
use gpui::{Context, Focusable, Keystroke, Window};

use super::{LauncherView, RecordingHotkey};
use crate::global_hotkey_registration::LauncherHotkey;
use crate::hotkey_accelerator::{HotkeyRejection, accelerator_from_keystroke};
use crate::settings_panel::{SettingsNotice, SettingsTab};

/// Settings from disk, or the defaults if the file is missing or broken. A
/// broken file is first copied to `config.toml.bak`, since the next change
/// in the settings card saves over it; the notice tells the user.
pub(super) fn load_startup_settings() -> (LauncherSettings, Option<PathBuf>, Option<SettingsNotice>) {
    let Some(path) = default_settings_path() else {
        return (LauncherSettings::default(), None, None);
    };
    let (settings, notice) = match load_settings(&path) {
        Ok(settings) => (settings, None),
        Err(error @ SettingsFileError::Parse(_)) => {
            match backup_settings_file(&path) {
                Ok(backup) => eprintln!("cast: {error}; backed up to {}, using defaults", backup.display()),
                Err(backup_error) => eprintln!("cast: {error}; backup failed ({backup_error}), using defaults"),
            }
            (LauncherSettings::default(), Some(SettingsNotice::SettingsFileInvalid))
        }
        Err(error) => {
            eprintln!("cast: {error}; using default settings");
            (LauncherSettings::default(), Some(SettingsNotice::SettingsFileInvalid))
        }
    };
    (settings, Some(path), notice)
}

/// Registers the configured hotkey. On failure the notice tells the user in
/// the settings card why the hotkey does nothing.
pub(super) fn start_global_hotkey(accelerator: &str) -> (Option<LauncherHotkey>, Option<SettingsNotice>) {
    let mut hotkey = match LauncherHotkey::new() {
        Ok(hotkey) => hotkey,
        Err(error) => {
            eprintln!("cast: global hotkeys unavailable: {error}");
            return (None, Some(SettingsNotice::HotkeyUnavailable));
        }
    };
    match hotkey.register(accelerator) {
        Ok(()) => (Some(hotkey), None),
        Err(error) => {
            eprintln!("cast: could not register hotkey {accelerator}: {error}");
            (Some(hotkey), Some(SettingsNotice::HotkeyUnavailable))
        }
    }
}

/// Taps of a lone modifier also arrive as keystrokes ("shift", "alt", ...).
fn is_lone_modifier(keystroke: &Keystroke) -> bool {
    matches!(keystroke.key.as_str(), "shift" | "control" | "alt" | "platform" | "function")
}

impl LauncherView {
    pub(super) fn toggle_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_settings_open {
            self.close_settings(window, cx);
        } else {
            self.open_settings(window, cx);
        }
    }

    fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.is_settings_open = true;
        window.focus(&self.settings_focus, cx);
        self.sync_card_glass(window, cx);
        cx.notify();
    }

    pub(super) fn close_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_settings_open {
            return;
        }
        let _ = self.stop_hotkey_recording();
        self.close_font_picker(window, cx);
        self.dragging_slider = None;
        self.is_settings_open = false;
        self.settings_notice = None;
        window.focus(&self.query_input.focus_handle(cx), cx);
        self.sync_card_glass(window, cx);
        cx.notify();
    }

    pub(crate) fn set_settings_tab(&mut self, tab: SettingsTab, window: &mut Window, cx: &mut Context<Self>) {
        self.close_font_picker(window, cx);
        self.settings_tab = tab;
        cx.notify();
    }

    pub(crate) fn set_language(&mut self, language: Language, cx: &mut Context<Self>) {
        if self.settings.language != language {
            self.settings.language = language;
            self.persist_settings();
            cx.notify();
        }
    }

    /// Frees the current hotkey so pressing it reaches the recorder instead
    /// of hiding the launcher. The next keystroke becomes the new hotkey.
    pub(crate) fn start_hotkey_recording(&mut self, cx: &mut Context<Self>) {
        let suspended = self.hotkey.as_mut().and_then(LauncherHotkey::suspend);
        self.recording_hotkey = Some(RecordingHotkey { suspended });
        self.settings_notice = None;
        cx.notify();
    }

    /// Ends recording and puts the old hotkey back. `false` if that failed
    /// (the notice is set; the next hide quits, as there's no hotkey left).
    fn stop_hotkey_recording(&mut self) -> bool {
        let Some(recording) = self.recording_hotkey.take() else {
            return true;
        };
        if let (Some(hotkey), Some(suspended)) = (self.hotkey.as_mut(), recording.suspended)
            && let Err(error) = hotkey.restore(suspended)
        {
            eprintln!("cast: could not restore the launcher hotkey: {error}");
            self.settings_notice = Some(SettingsNotice::HotkeyUnavailable);
            return false;
        }
        true
    }

    fn record_hotkey(&mut self, keystroke: &Keystroke) {
        let accelerator = match accelerator_from_keystroke(keystroke) {
            Ok(accelerator) => accelerator,
            // Keep recording: the user can try another chord right away.
            Err(HotkeyRejection::NeedsModifier) => {
                self.settings_notice = Some(SettingsNotice::HotkeyNeedsModifier);
                return;
            }
            Err(HotkeyRejection::UnsupportedKey) => {
                self.settings_notice = Some(SettingsNotice::HotkeyUnsupportedKey);
                return;
            }
            Err(HotkeyRejection::Reserved) => {
                self.settings_notice = Some(SettingsNotice::HotkeyReserved);
                return;
            }
        };

        // Old hotkey back first: `register` swaps it out, or keeps it on failure.
        if !self.stop_hotkey_recording() {
            return;
        }
        let registered = self.hotkey.as_mut().map(|hotkey| hotkey.register(&accelerator));
        match registered {
            Some(Ok(())) => {
                self.settings.hotkey = accelerator;
                self.settings_notice = None;
                self.persist_settings();
            }
            Some(Err(error)) => {
                eprintln!("cast: could not register hotkey {accelerator}: {error}");
                self.settings_notice = Some(SettingsNotice::HotkeyUnavailable);
            }
            None => self.settings_notice = Some(SettingsNotice::HotkeyUnavailable),
        }
    }

    /// Keyboard handling while settings are open (runs before key bindings):
    /// records the new hotkey, or closes the card on Esc.
    pub(super) fn intercept_settings_keystroke(&mut self, keystroke: &Keystroke, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_settings_open {
            return;
        }
        let is_bare_escape = keystroke.key == "escape" && !keystroke.modifiers.modified();
        if self.recording_hotkey.is_some() {
            if is_bare_escape {
                let _ = self.stop_hotkey_recording();
            } else if !is_lone_modifier(keystroke) {
                self.record_hotkey(keystroke);
            }
            cx.stop_propagation();
            cx.notify();
        } else if is_bare_escape {
            // Esc closes the innermost thing: the font picker, then settings.
            if self.is_font_picker_open {
                self.close_font_picker(window, cx);
            } else {
                self.close_settings(window, cx);
            }
            cx.stop_propagation();
        }
    }

    pub(super) fn persist_settings(&mut self) {
        let Some(path) = &self.settings_path else {
            return;
        };
        if let Err(error) = save_settings(path, &self.settings) {
            eprintln!("cast: could not save settings to {}: {error}", path.display());
            self.settings_notice = Some(SettingsNotice::SaveFailed);
        }
    }
}
