//! macOS system state for the launcher's home-screen tiles.
//!
//! Everything here blocks; call from a background thread. On non-macOS
//! targets reads return `None` and actions return `Err("unsupported")`.

mod battery;
mod capacity;
mod command;
mod keep_awake;
mod power;
mod radio;
mod snapshot;
mod weather;

pub use battery::BatteryStatus;
pub use capacity::Capacity;
pub use keep_awake::KeepAwake;
pub use power::{lock_screen, restart, shut_down};
pub use radio::{set_bluetooth, set_dark_mode, set_wifi};
pub use snapshot::{SystemSnapshot, read_system_snapshot, refresh_system_snapshot};
pub use weather::{WeatherKind, WeatherReport, fetch_weather};
