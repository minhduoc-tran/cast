//! One-shot read of all tile state.

use crate::battery::{BatteryStatus, read_battery};
use crate::capacity::{Capacity, read_disk, read_memory};
use crate::radio::{read_bluetooth, read_dark_mode, read_wifi};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SystemSnapshot {
    pub bluetooth_on: Option<bool>,
    pub wifi_on: Option<bool>,
    pub dark_mode: Option<bool>,
    /// None on Macs without a battery.
    pub battery: Option<BatteryStatus>,
    /// Boot volume "/".
    pub disk: Option<Capacity>,
    pub memory: Option<Capacity>,
}

/// Reads everything; each field is independently None on failure.
pub fn read_system_snapshot() -> SystemSnapshot {
    refresh_system_snapshot(&SystemSnapshot::default(), true)
}

/// Cheap refresh for frequent polling. Disk, memory and dark mode are read
/// in-process every time (microseconds). Bluetooth (an IOBluetooth round
/// trip), Wi-Fi and battery (each spawns a helper process) are re-read only
/// with `include_costly`, otherwise carried over from `previous`.
pub fn refresh_system_snapshot(previous: &SystemSnapshot, include_costly: bool) -> SystemSnapshot {
    let (bluetooth_on, wifi_on, battery) = if include_costly {
        (read_bluetooth(), read_wifi(), read_battery())
    } else {
        (previous.bluetooth_on, previous.wifi_on, previous.battery)
    };
    SystemSnapshot { bluetooth_on, wifi_on, dark_mode: read_dark_mode(), battery, disk: read_disk(), memory: read_memory() }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    /// Manual smoke test: `cargo test -p cast-system -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live_snapshot() {
        let t0 = std::time::Instant::now();
        let bt = crate::radio::read_bluetooth();
        println!("bluetooth {bt:?} took {:?}", t0.elapsed());
        let t = std::time::Instant::now();
        let s = read_system_snapshot();
        println!("{s:#?}\nelapsed: {:?}", t.elapsed());
    }
}
