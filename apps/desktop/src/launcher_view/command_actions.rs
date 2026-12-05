//! Enter on a built-in command result. Commands that can't be undone (shut
//! down, empty Trash…) only arm on the first Enter; a second, separate Enter
//! within `ARM_TIMEOUT` runs them. System calls run off the main thread.

use cast_commands::CommandId;
use gpui::{Context, KeyUpEvent, Window};

use super::LauncherView;
use super::home_actions::ARM_TIMEOUT;

/// A blocking call into `cast_system`.
type SystemAction = fn() -> Result<(), String>;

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
            CommandId::ToggleKeepAwake => {
                let on = !self.keep_awake.is_on();
                if let Err(error) = self.keep_awake.set(on) {
                    eprintln!("cast: keep awake: {error}");
                }
                self.home_status.keep_awake_on = self.keep_awake.is_on();
            }
            _ => {}
        }

        let action = system_action(command);
        if !self.has_global_hotkey() {
            // Hiding quits in this mode, which could beat a background task:
            // run the action first (blocking is fine, the app is leaving).
            if let Some(Err(error)) = action.map(|action| action()) {
                eprintln!("cast: system action failed: {error}");
            }
            self.hide_launcher(window, cx);
            return;
        }
        // Like Raycast: the launcher gets out of the way, then the command runs.
        self.hide_launcher(window, cx);
        if let Some(action) = action {
            self.run_system_action(action, cx);
        }
    }

    /// Root key-up listener: a release counts towards confirming.
    pub(super) fn on_key_released(&mut self, event: &KeyUpEvent) {
        if event.keystroke.key == "enter" {
            self.enter_released_since_arm = true;
        }
    }

    pub(super) fn disarm_command(&mut self) {
        self.armed_command = None;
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
        CommandId::LockScreen => cast_system::lock_screen,
        CommandId::Sleep => cast_system::sleep_now,
        CommandId::SleepDisplays => cast_system::sleep_displays,
        CommandId::ScreenSaver => cast_system::start_screen_saver,
        CommandId::Restart => cast_system::restart,
        CommandId::ShutDown => cast_system::shut_down,
        CommandId::LogOut => cast_system::log_out,
        CommandId::EmptyTrash => cast_system::empty_trash,
        CommandId::EjectDisks => cast_system::eject_all_disks,
        CommandId::ToggleMute => cast_system::toggle_mute,
        CommandId::ToggleDarkMode => || cast_system::toggle_dark_mode().map(drop),
        CommandId::ToggleBluetooth => || cast_system::toggle_bluetooth().map(drop),
        CommandId::ToggleWifi => || cast_system::toggle_wifi().map(drop),
        CommandId::ToggleKeepAwake | CommandId::OpenSettings | CommandId::QuitCast => return None,
    })
}
