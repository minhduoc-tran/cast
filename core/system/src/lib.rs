//! macOS system state and actions for the launcher's home-screen tiles and
//! commands.
//!
//! Everything here blocks; call from a background thread. On non-macOS
//! targets reads return `None` and actions return `Err("unsupported")`.

mod ai_junk_cleanup;
mod app_update;
mod battery;
mod capacity;
mod command;
mod keep_awake;
mod power;
mod radio;
mod session_actions;
mod snapshot;
mod toggles;
mod weather;

pub use ai_junk_cleanup::{AiCleanupReport, AiJunkItem, AiJunkKind, AiJunkTarget, clean_ai_junk_items, scan_ai_junk};
pub use app_update::{AppRelease, fetch_latest_release, install_update, is_newer_version, relaunch_when_exited, running_app_bundle};
pub use battery::BatteryStatus;
pub use capacity::Capacity;
pub use keep_awake::KeepAwake;
pub use power::{lock_screen, restart, shut_down};
pub use radio::{set_bluetooth, set_dark_mode, set_wifi};
pub use session_actions::{eject_all_disks, empty_trash, log_out, sleep_displays, sleep_now, start_screen_saver, toggle_mute};
pub use snapshot::{SystemSnapshot, read_system_snapshot, refresh_system_snapshot};
pub use toggles::{toggle_bluetooth, toggle_dark_mode, toggle_wifi};
pub use weather::{WeatherKind, WeatherReport, fetch_weather};
