//! The system-wide hotkeys: one shows/hides the launcher, one opens the
//! clipboard history. Via `global-hotkey` (Carbon `RegisterEventHotKey` on
//! macOS: no Accessibility permission needed).
//!
//! The manager must be created on the main thread while the app's run loop is
//! running, i.e. from inside GPUI's `run` callback.

use std::sync::OnceLock;

use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

/// What a hotkey does when pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyTarget {
    Launcher,
    Clipboard,
}

pub struct GlobalHotkeys {
    manager: GlobalHotKeyManager,
    launcher: Option<HotKey>,
    clipboard: Option<HotKey>,
}

impl GlobalHotkeys {
    pub fn new() -> Result<Self, String> {
        // Install the press handler before anything can be registered: an event
        // sent before `set_event_handler` locks global-hotkey into its unused
        // channel mode for the rest of the process.
        let _ = hotkey_presses();
        let manager = GlobalHotKeyManager::new().map_err(|error| error.to_string())?;
        Ok(Self { manager, launcher: None, clipboard: None })
    }

    fn slot(&mut self, target: HotkeyTarget) -> &mut Option<HotKey> {
        match target {
            HotkeyTarget::Launcher => &mut self.launcher,
            HotkeyTarget::Clipboard => &mut self.clipboard,
        }
    }

    /// Whether any hotkey can bring a hidden launcher back.
    pub fn is_any_registered(&self) -> bool {
        self.launcher.is_some() || self.clipboard.is_some()
    }

    /// Which hotkey a press (`GlobalHotKeyEvent::id`) belongs to.
    pub fn target_of(&self, id: u32) -> Option<HotkeyTarget> {
        if self.launcher.is_some_and(|hotkey| hotkey.id() == id) {
            Some(HotkeyTarget::Launcher)
        } else if self.clipboard.is_some_and(|hotkey| hotkey.id() == id) {
            Some(HotkeyTarget::Clipboard)
        } else {
            None
        }
    }

    /// Swaps `target`'s hotkey for `accelerator`; an empty one frees the
    /// clipboard hotkey (the launcher's is required).
    /// If the new one can't be registered, the previous one is put back so
    /// the launcher stays reachable.
    pub fn register(&mut self, target: HotkeyTarget, accelerator: &str) -> Result<(), String> {
        if crate::hotkey_accelerator::is_reserved_accelerator(accelerator) {
            return Err(format!("{accelerator} is a system shortcut every app uses"));
        }
        let hotkey: Option<HotKey> = match accelerator.trim() {
            "" if target == HotkeyTarget::Launcher => return Err("the launcher needs a hotkey".into()),
            "" => None,
            accelerator => Some(accelerator.parse().map_err(|error| format!("{error}"))?),
        };
        let previous = self.slot(target).take();
        if let Some(previous) = previous {
            let _ = self.manager.unregister(previous);
        }
        let Some(hotkey) = hotkey else {
            return Ok(());
        };
        match self.manager.register(hotkey) {
            Ok(()) => {
                *self.slot(target) = Some(hotkey);
                Ok(())
            }
            Err(error) => {
                if let Some(previous) = previous
                    && self.manager.register(previous).is_ok()
                {
                    *self.slot(target) = Some(previous);
                }
                Err(error.to_string())
            }
        }
    }

    /// Frees the key (while the settings panel records a new one, so pressing
    /// the current chord reaches the recorder instead of toggling the window).
    /// Returns the hotkey to hand back to [`GlobalHotkeys::restore`].
    pub fn suspend(&mut self, target: HotkeyTarget) -> Option<HotKey> {
        let hotkey = self.slot(target).take()?;
        let _ = self.manager.unregister(hotkey);
        Some(hotkey)
    }

    pub fn restore(&mut self, target: HotkeyTarget, hotkey: HotKey) -> Result<(), String> {
        self.manager.register(hotkey).map_err(|error| error.to_string())?;
        *self.slot(target) = Some(hotkey);
        Ok(())
    }
}

/// The id of each pressed hotkey, for an async task on the GPUI side to await.
///
/// `global-hotkey` keeps a single process-wide handler (its first
/// `set_event_handler` call wins), so the channel is created once and shared.
pub fn hotkey_presses() -> async_channel::Receiver<u32> {
    static PRESSES: OnceLock<async_channel::Receiver<u32>> = OnceLock::new();
    PRESSES
        .get_or_init(|| {
            let (sender, receiver) = async_channel::unbounded();
            GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
                if event.state == HotKeyState::Pressed {
                    let _ = sender.try_send(event.id);
                }
            }));
            receiver
        })
        .clone()
}
