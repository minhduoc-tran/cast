//! Enter on a built-in command result. Commands that can't be undone (shut
//! down, empty Trash…) only arm on the first Enter; a second, separate Enter
//! within `ARM_TIMEOUT` runs them. System calls run off the main thread;
//! when one finishes, a HUD says what happened ("Wi-Fi: On").

use std::time::Duration;

use cast_commands::CommandId;
use gpui::{Context, KeyUpEvent, Window};

use super::LauncherView;
use super::home_actions::ARM_TIMEOUT;
use crate::command_hud_text::{CommandOutcome, ai_cleanup_hud_text, command_hud_text, reload_failed_text};

/// A blocking call into `cast_system`.
type SystemAction = fn() -> CommandOutcome;

/// How long the HUD stays up.
const HUD_DURATION: Duration = Duration::from_millis(1500);

impl LauncherView {
    pub(super) fn run_command(&mut self, command: CommandId, window: &mut Window, cx: &mut Context<Self>) {
        if command.spec().needs_confirmation {
            if self.armed_command != Some(command) {
                self.arm_command(command, cx);
                return;
            }
            // Holding Enter auto-repeats it; a repeat is not a second press.
            if !self.enter_released_since_arm {
                return;
            }
        }
        self.disarm_command();

        // Commands about the launcher itself.
        match command {
            CommandId::OpenSettings => {
                self.clear_query(cx);
                if !self.is_settings_open {
                    self.toggle_settings(window, cx);
                }
                return;
            }
            CommandId::QuitCast => {
                cx.quit();
                return;
            }
            CommandId::ClipboardHistory => {
                self.enter_released_since_list_opened = false;
                self.open_clipboard_history(false, window, cx);
                return;
            }
            CommandId::SearchEmoji => {
                self.enter_released_since_list_opened = false;
                self.open_emoji_picker(window, cx);
                return;
            }
            CommandId::SearchFiles => {
                self.enter_released_since_list_opened = false;
                self.open_file_search(window, cx);
                return;
            }
            CommandId::OpenCamera => {
                self.open_camera_window(window, cx);
                return;
            }
            CommandId::OpenNotes => {
                self.open_notes_window(window, cx);
                return;
            }
            CommandId::Welcome => {
                self.clear_query(cx);
                self.open_welcome_window(window, cx);
                return;
            }
            CommandId::ManageAliases => {
                self.enter_released_since_list_opened = false;
                self.open_alias_manager(window, cx);
                return;
            }
            CommandId::ToggleKeepAwake => {
                let on = !self.keep_awake.is_on();
                if let Err(error) = self.keep_awake.set(on) {
                    eprintln!("cast: keep awake: {error}");
                }
                self.home_status.keep_awake_on = self.keep_awake.is_on();
                self.show_command_hud(command, &Ok(Some(self.home_status.keep_awake_on)), cx);
            }
            CommandId::CleanAiJunk => {
                self.hide_launcher(window, cx);
                self.run_ai_cleanup(cx);
                return;
            }
            CommandId::ReloadConfig => match self.reload_settings(window, cx) {
                Ok(()) => self.show_command_hud(command, &Ok(None), cx),
                Err(error) => {
                    eprintln!("cast: reload config: {error}");
                    self.show_hud(reload_failed_text(self.settings.language), cx);
                }
            },
            _ => {}
        }

        let action = system_action(command);
        if !self.has_global_hotkey() {
            // Hiding quits in this mode, which could beat a background task:
            // run the action first (blocking is fine, the app is leaving).
            // No HUD: it would leave with the app.
            if let Some(Err(error)) = action.map(|action| action()) {
                eprintln!("cast: system action failed: {error}");
            }
            self.hide_launcher(window, cx);
            return;
        }
        // Like Raycast: the launcher gets out of the way, then the command runs.
        self.hide_launcher(window, cx);
        if let Some(action) = action {
            self.run_command_action(command, action, cx);
        }
    }

    fn run_command_action(&mut self, command: CommandId, action: SystemAction, cx: &mut Context<Self>) {
        let task = cx.background_executor().spawn(async move { action() });
        cx.spawn(async move |this, cx| {
            let outcome = task.await;
            if let Err(error) = &outcome {
                eprintln!("cast: system action failed: {error}");
            }
            let _ = this.update(cx, |this, cx| {
                this.after_system_action(cx);
                this.show_command_hud(command, &outcome, cx);
            });
        })
        .detach();
    }

    /// Cleans up AI leftovers off the main thread, then says in the HUD how much it freed.
    fn run_ai_cleanup(&mut self, cx: &mut Context<Self>) {
        let task = cx.background_executor().spawn(async move { cast_system::clean_ai_junk() });
        cx.spawn(async move |this, cx| {
            let outcome = task.await;
            let _ = this.update(cx, |this, cx| {
                let language = this.settings.language;
                let text = match &outcome {
                    Ok(report) => ai_cleanup_hud_text(report, language),
                    Err(error) => {
                        eprintln!("cast: AI clean-up failed: {error}");
                        command_hud_text(CommandId::CleanAiJunk, &Err(error.clone()), language).unwrap_or_default()
                    }
                };
                this.show_hud(&text, cx);
            });
        })
        .detach();
    }

    fn show_command_hud(&mut self, command: CommandId, outcome: &CommandOutcome, cx: &mut Context<Self>) {
        if let Some(text) = command_hud_text(command, outcome, self.settings.language) {
            self.show_hud(&text, cx);
        }
    }

    /// Shows `text` for `HUD_DURATION`; a newer message replaces it and
    /// restarts the clock (the old timer is dropped, i.e. cancelled).
    #[cfg(target_os = "macos")]
    pub(super) fn show_hud(&mut self, text: &str, cx: &mut Context<Self>) {
        if self.hud.is_none() {
            match crate::macos_hud_panel::HudPanel::new() {
                Ok(hud) => self.hud = Some(hud),
                Err(error) => return eprintln!("cast: HUD: {error}"),
            }
        }
        let theme = self.theme();
        if let Some(hud) = &self.hud {
            hud.show(text, theme.is_dark, theme.glass_tint);
        }
        self._hud_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(HUD_DURATION).await;
            let _ = this.update(cx, |this, _| {
                if let Some(hud) = &this.hud {
                    hud.hide();
                }
            });
        }));
    }

    #[cfg(not(target_os = "macos"))]
    pub(super) fn show_hud(&mut self, _text: &str, _cx: &mut Context<Self>) {}

    /// Root key-up listener: a release counts towards confirming.
    pub(super) fn on_key_released(&mut self, event: &KeyUpEvent) {
        match event.keystroke.key.as_str() {
            "enter" => {
                self.enter_released_since_arm = true;
                self.enter_released_since_list_opened = true;
            }
            "x" => self.trash_key_released_since_arm = true,
            _ => {}
        }
    }

    /// Also a file armed for the Trash (they share the timer).
    pub(super) fn disarm_command(&mut self) {
        self.armed_command = None;
        self.armed_trash = None;
        self._disarm_timer = None;
    }

    /// Waits for the confirming Enter; forgets it after `ARM_TIMEOUT`.
    /// Replacing the timer drops (cancels) one left from an earlier arm.
    fn arm_command(&mut self, command: CommandId, cx: &mut Context<Self>) {
        self.armed_command = Some(command);
        self.enter_released_since_arm = false;
        cx.notify();
        self._disarm_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ARM_TIMEOUT).await;
            // Not `disarm_command`: that would drop this very task.
            let _ = this.update(cx, |this, cx| {
                this.armed_command = None;
                cx.notify();
            });
        }));
    }
}

fn system_action(command: CommandId) -> Option<SystemAction> {
    Some(match command {
        CommandId::LockScreen => || cast_system::lock_screen().map(|()| None),
        CommandId::Sleep => || cast_system::sleep_now().map(|()| None),
        CommandId::SleepDisplays => || cast_system::sleep_displays().map(|()| None),
        CommandId::ScreenSaver => || cast_system::start_screen_saver().map(|()| None),
        CommandId::Restart => || cast_system::restart().map(|()| None),
        CommandId::ShutDown => || cast_system::shut_down().map(|()| None),
        CommandId::LogOut => || cast_system::log_out().map(|()| None),
        CommandId::EmptyTrash => || cast_system::empty_trash().map(|()| None),
        CommandId::EjectDisks => || cast_system::eject_all_disks().map(|()| None),
        // The HUD reports the sound: on = not muted.
        CommandId::ToggleMute => || cast_system::toggle_mute().map(|muted| muted.map(|muted| !muted)),
        CommandId::ToggleDarkMode => || cast_system::toggle_dark_mode().map(Some),
        CommandId::ToggleBluetooth => || cast_system::toggle_bluetooth().map(Some),
        CommandId::ToggleWifi => || cast_system::toggle_wifi().map(Some),
        CommandId::ToggleKeepAwake
        | CommandId::CleanAiJunk
        | CommandId::ClipboardHistory
        | CommandId::SearchEmoji
        | CommandId::SearchFiles
        | CommandId::OpenCamera
        | CommandId::OpenNotes
        | CommandId::ManageAliases
        | CommandId::Welcome
        | CommandId::ReloadConfig
        | CommandId::OpenSettings
        | CommandId::QuitCast => {
            return None;
        }
    })
}
