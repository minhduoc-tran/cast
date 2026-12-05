//! The system-wide hotkey that shows/hides the launcher, via `global-hotkey`
//! (Carbon `RegisterEventHotKey` on macOS: no Accessibility permission needed).
//!
//! The manager must be created on the main thread while the app's run loop is
//! running, i.e. from inside GPUI's `run` callback.

use std::sync::OnceLock;

use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

pub struct LauncherHotkey {
    manager: GlobalHotKeyManager,
    registered: Option<HotKey>,
}

impl LauncherHotkey {
    pub fn new() -> Result<Self, String> {
        // Install the press handler before anything can be registered: an event
        // sent before `set_event_handler` locks global-hotkey into its unused
        // channel mode for the rest of the process.
        let _ = hotkey_presses();
        let manager = GlobalHotKeyManager::new().map_err(|error| error.to_string())?;
        Ok(Self { manager, registered: None })
    }

    pub fn is_registered(&self) -> bool {
        self.registered.is_some()
    }

    /// Swaps the current hotkey for `accelerator`. If the new one can't be
    /// registered, the previous one is put back so the launcher stays reachable.
    pub fn register(&mut self, accelerator: &str) -> Result<(), String> {
        let hotkey: HotKey = accelerator.parse().map_err(|error| format!("{error}"))?;
        let previous = self.registered.take();
        if let Some(previous) = previous {
            let _ = self.manager.unregister(previous);
        }
        match self.manager.register(hotkey) {
            Ok(()) => {
                self.registered = Some(hotkey);
                Ok(())
            }
            Err(error) => {
                if let Some(previous) = previous
                    && self.manager.register(previous).is_ok()
                {
                    self.registered = Some(previous);
                }
                Err(error.to_string())
            }
        }
    }

    /// Frees the key (while the settings panel records a new one, so pressing
    /// the current chord reaches the recorder instead of toggling the window).
    /// Returns the hotkey to hand back to [`LauncherHotkey::restore`].
    pub fn suspend(&mut self) -> Option<HotKey> {
        let hotkey = self.registered.take()?;
        let _ = self.manager.unregister(hotkey);
        Some(hotkey)
    }

    pub fn restore(&mut self, hotkey: HotKey) -> Result<(), String> {
        self.manager.register(hotkey).map_err(|error| error.to_string())?;
        self.registered = Some(hotkey);
        Ok(())
    }
}

/// One message per hotkey press, for an async task on the GPUI side to await.
///
/// `global-hotkey` keeps a single process-wide handler (its first
/// `set_event_handler` call wins), so the channel is created once and shared.
pub fn hotkey_presses() -> async_channel::Receiver<()> {
    static PRESSES: OnceLock<async_channel::Receiver<()>> = OnceLock::new();
    PRESSES
        .get_or_init(|| {
            let (sender, receiver) = async_channel::unbounded();
            GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
                if event.state == HotKeyState::Pressed {
                    let _ = sender.try_send(());
                }
            }));
            receiver
        })
        .clone()
}
