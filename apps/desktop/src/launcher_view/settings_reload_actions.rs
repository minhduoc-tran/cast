//! The "Reload Config" command and Settings' "Reload from file" button:
//! read `config.toml` again after a hand edit (like look's `⌘⇧;`) and apply
//! it without a restart. A file that no longer parses changes nothing: the
//! settings in use stay, and are not saved over the file (the user is
//! mid-edit).

use cast_commands::CommandId;
use cast_config::{LauncherSettings, load_settings};
use gpui::{Context, Window};

use super::LauncherView;
use crate::command_hud_text::command_hud_text;
use crate::global_hotkey_registration::HotkeyTarget;
use crate::home_screen::WeatherState;
use crate::settings_panel::SettingsNotice;

impl LauncherView {
    /// The button: the HUD says it worked; a broken file shows in the card.
    pub(crate) fn reload_settings_from_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.reload_settings(window, cx) {
            Ok(()) => {
                if let Some(text) = command_hud_text(CommandId::ReloadConfig, &Ok(None), self.settings.language) {
                    self.show_hud(&text, cx);
                }
            }
            Err(error) => {
                eprintln!("cast: reload config: {error}");
                self.settings_notice = Some(SettingsNotice::ConfigReloadFailed);
                cx.notify();
            }
        }
    }

    /// `Err` with why the file couldn't be used; nothing changed then.
    pub(super) fn reload_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<(), String> {
        let path = self.settings_path.clone().ok_or("no settings file (neither $CAST_CONFIG_PATH nor $HOME is set)")?;
        let mut loaded = load_settings(&path).map_err(|error| error.to_string())?;
        let _ = self.stop_hotkey_recording();
        self.apply_reloaded_hotkeys(&mut loaded);
        let previous = std::mem::replace(&mut self.settings, loaded);

        if previous.home.weather_city != self.settings.home.weather_city {
            let city = self.settings.home.weather_city.clone().unwrap_or_default();
            // `set_weather_city` (on the input's change) sees no difference left.
            self.weather_city_input.update(cx, |input, cx| input.emplace(city.as_str(), cx));
            self.home_status.weather = WeatherState::NoCity;
            self.weather_fetch = None;
        }
        // Only if file search is in use: the first scan still waits for it.
        if previous.files != self.settings.files && self.files_scanned_at.is_some() {
            self.start_file_scan(cx);
        }
        if previous.aliases != self.settings.aliases {
            self.apply_aliases();
        }
        if previous.web != self.settings.web {
            self.refresh_browser_search(cx);
        }
        if previous.language != self.settings.language {
            self.sync_menu_bar_language();
        }
        self.engine.refresh_apps();
        self.sync_menu_bar_extensions();
        self.settings_notice = None;
        // Colours, card gap, launcher size: whatever the file changed.
        self.apply_native_theme(window);
        self.fit_window_to_launcher_size(window, cx);
        self.sync_card_glass(window, cx);
        cx.notify();
        Ok(())
    }

    /// Registers changed hotkeys. One the system refuses keeps the old chord,
    /// in `loaded` too, so the launcher stays reachable.
    fn apply_reloaded_hotkeys(&mut self, loaded: &mut LauncherSettings) {
        let Some(hotkeys) = self.hotkey.as_mut() else {
            return;
        };
        let targets = [
            (HotkeyTarget::Launcher, &self.settings.hotkey, &mut loaded.hotkey),
            (HotkeyTarget::Clipboard, &self.settings.clipboard_hotkey, &mut loaded.clipboard_hotkey),
        ];
        for (target, current, wanted) in targets {
            if current == wanted {
                continue;
            }
            if let Err(error) = hotkeys.register(target, wanted) {
                eprintln!("cast: reload: could not register hotkey {wanted}: {error}; keeping {current}");
                *wanted = current.clone();
            }
        }
    }
}
