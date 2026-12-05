//! Flip a setting from whatever it is now (for commands, which, unlike the
//! home tiles, don't keep the current state around). Blocking.

use crate::radio::{read_bluetooth, read_dark_mode, read_wifi, set_bluetooth, set_dark_mode, set_wifi};

/// Returns the new state.
fn flip(read: fn() -> Option<bool>, set: fn(bool) -> Result<(), String>, what: &str) -> Result<bool, String> {
    let on = !read().ok_or_else(|| format!("can't read the {what} state"))?;
    set(on).map(|()| on)
}

pub fn toggle_bluetooth() -> Result<bool, String> {
    flip(read_bluetooth, set_bluetooth, "Bluetooth")
}

pub fn toggle_wifi() -> Result<bool, String> {
    flip(read_wifi, set_wifi, "Wi-Fi")
}

pub fn toggle_dark_mode() -> Result<bool, String> {
    flip(read_dark_mode, set_dark_mode, "appearance")
}
