//! Bluetooth, Wi-Fi and dark-mode read/control.

use crate::command::{UNSUPPORTED, osascript, run};

const NETWORKSETUP: &str = "/usr/sbin/networksetup";

/// Find the Wi-Fi device (e.g. "en0") in `networksetup -listallhardwareports` output.
pub(crate) fn parse_wifi_device(text: &str) -> Option<String> {
    let mut in_wifi = false;
    for line in text.lines() {
        let line = line.trim();
        if let Some(port) = line.strip_prefix("Hardware Port:") {
            in_wifi = matches!(port.trim(), "Wi-Fi" | "AirPort");
        } else if in_wifi && let Some(dev) = line.strip_prefix("Device:") {
            let dev = dev.trim();
            return (!dev.is_empty()).then(|| dev.to_string());
        }
    }
    None
}

/// Parse `networksetup -getairportpower` output ("Wi-Fi Power (en0): On").
pub(crate) fn parse_airport_power(text: &str) -> Option<bool> {
    let state = text.trim().rsplit(':').next()?.trim();
    match state {
        "On" => Some(true),
        "Off" => Some(false),
        _ => None,
    }
}

/// Hardware ports don't change while we run: look the device up once.
fn wifi_device() -> Result<String, String> {
    static DEVICE: std::sync::OnceLock<Result<String, String>> = std::sync::OnceLock::new();
    DEVICE
        .get_or_init(|| {
            let out = run(NETWORKSETUP, &["-listallhardwareports"])?;
            parse_wifi_device(&out).ok_or_else(|| "no Wi-Fi device found".to_string())
        })
        .clone()
}

pub(crate) fn read_wifi() -> Option<bool> {
    let dev = wifi_device().ok()?;
    parse_airport_power(&run(NETWORKSETUP, &["-getairportpower", &dev]).ok()?)
}

pub fn set_wifi(on: bool) -> Result<(), String> {
    let dev = wifi_device()?;
    run(NETWORKSETUP, &["-setairportpower", &dev, if on { "on" } else { "off" }]).map(|_| ())
}

/// `defaults read -g AppleInterfaceStyle`: "Dark" => dark; key missing (non-zero exit) => light.
pub(crate) fn parse_interface_style(stdout: &str) -> bool {
    stdout.trim().eq_ignore_ascii_case("dark")
}

/// The global `AppleInterfaceStyle` preference, read in-process through
/// CoreFoundation (what `defaults read -g AppleInterfaceStyle` prints, minus
/// the process spawn). Missing key = light.
#[cfg(target_os = "macos")]
pub(crate) fn read_dark_mode() -> Option<bool> {
    preferences::global_string("AppleInterfaceStyle").map_or(Some(false), |style| Some(parse_interface_style(&style)))
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn read_dark_mode() -> Option<bool> {
    None
}

#[cfg(target_os = "macos")]
mod preferences {
    use std::ffi::{CStr, CString, c_char, c_void};

    type CFTypeRef = *const c_void;
    const UTF8: u32 = 0x0800_0100; // kCFStringEncodingUTF8

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        static kCFPreferencesAnyApplication: CFTypeRef;
        fn CFStringCreateWithCString(allocator: CFTypeRef, text: *const c_char, encoding: u32) -> CFTypeRef;
        fn CFPreferencesCopyAppValue(key: CFTypeRef, application: CFTypeRef) -> CFTypeRef;
        fn CFGetTypeID(value: CFTypeRef) -> usize;
        fn CFStringGetTypeID() -> usize;
        fn CFStringGetCString(string: CFTypeRef, buffer: *mut c_char, size: isize, encoding: u32) -> u8;
        fn CFRelease(value: CFTypeRef);
    }

    /// A string value from the global preferences domain.
    pub fn global_string(key: &str) -> Option<String> {
        let key = CString::new(key).ok()?;
        // SAFETY: CF "Create"/"Copy" results are owned and released below;
        // the value is type-checked before being read as a string, and the
        // buffer is NUL-terminated by CFStringGetCString on success.
        unsafe {
            let cf_key = CFStringCreateWithCString(std::ptr::null(), key.as_ptr(), UTF8);
            if cf_key.is_null() {
                return None;
            }
            let value = CFPreferencesCopyAppValue(cf_key, kCFPreferencesAnyApplication);
            CFRelease(cf_key);
            if value.is_null() {
                return None;
            }
            let mut buffer = [0 as c_char; 64];
            let text = (CFGetTypeID(value) == CFStringGetTypeID()
                && CFStringGetCString(value, buffer.as_mut_ptr(), buffer.len() as isize, UTF8) != 0)
                .then(|| CStr::from_ptr(buffer.as_ptr()).to_string_lossy().into_owned());
            CFRelease(value);
            text
        }
    }
}

pub fn set_dark_mode(on: bool) -> Result<(), String> {
    if !cfg!(target_os = "macos") {
        return Err(UNSUPPORTED.into());
    }
    osascript(&format!(
        r#"tell application "System Events" to tell appearance preferences to set dark mode to {on}"#
    ))
}

#[cfg(target_os = "macos")]
mod bt {
    #[link(name = "IOBluetooth", kind = "framework")]
    unsafe extern "C" {
        // Private IOBluetooth API: 1 = powered on, 0 = off.
        fn IOBluetoothPreferenceGetControllerPowerState() -> libc::c_int;
        fn IOBluetoothPreferenceSetControllerPowerState(state: libc::c_int);
    }

    pub fn get() -> bool {
        // SAFETY: no-argument C function with no memory preconditions.
        unsafe { IOBluetoothPreferenceGetControllerPowerState() != 0 }
    }

    pub fn set(on: bool) {
        // SAFETY: plain C call taking an int by value.
        unsafe { IOBluetoothPreferenceSetControllerPowerState(on as libc::c_int) }
    }
}

#[cfg(target_os = "macos")]
pub(crate) fn read_bluetooth() -> Option<bool> {
    Some(bt::get())
}

#[cfg(target_os = "macos")]
pub fn set_bluetooth(on: bool) -> Result<(), String> {
    bt::set(on);
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn read_bluetooth() -> Option<bool> {
    None
}

#[cfg(not(target_os = "macos"))]
pub fn set_bluetooth(_on: bool) -> Result<(), String> {
    Err(UNSUPPORTED.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PORTS: &str = "Hardware Port: Ethernet Adapter (en3)\nDevice: en3\nEthernet Address: 52:f2\n\nHardware Port: Wi-Fi\nDevice: en0\nEthernet Address: aa:bb\n\nHardware Port: Thunderbolt Bridge\nDevice: bridge0\n";

    #[test]
    fn wifi_device_found() {
        assert_eq!(parse_wifi_device(PORTS).as_deref(), Some("en0"));
    }

    #[test]
    fn wifi_device_missing() {
        assert_eq!(parse_wifi_device("Hardware Port: Ethernet\nDevice: en3\n"), None);
    }

    #[test]
    fn airport_power() {
        assert_eq!(parse_airport_power("Wi-Fi Power (en0): On\n"), Some(true));
        assert_eq!(parse_airport_power("Wi-Fi Power (en0): Off\n"), Some(false));
        assert_eq!(parse_airport_power("garbage"), None);
    }

    #[test]
    fn interface_style() {
        assert!(parse_interface_style("Dark\n"));
        assert!(!parse_interface_style(""));
    }
}
