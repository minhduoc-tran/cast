//! One-shot system commands behind the launcher's command results: sleep,
//! log out, Trash, disks, sound. Each blocks until the tool returns, so call
//! it off the main thread. Off macOS they return `Err("unsupported")`.

use crate::command::{UNSUPPORTED, run};

/// The tool paths below mean something else (or nothing) on other systems.
fn macos_only() -> Result<(), String> {
    if cfg!(target_os = "macos") { Ok(()) } else { Err(UNSUPPORTED.into()) }
}

fn osascript(script: &str) -> Result<(), String> {
    macos_only()?;
    crate::command::osascript(script)
}

const PMSET: &str = "/usr/bin/pmset";

pub fn sleep_now() -> Result<(), String> {
    macos_only()?;
    run(PMSET, &["sleepnow"]).map(|_| ())
}

/// Displays off, apps keep running (like the hot corner).
pub fn sleep_displays() -> Result<(), String> {
    macos_only()?;
    run(PMSET, &["displaysleepnow"]).map(|_| ())
}

pub fn start_screen_saver() -> Result<(), String> {
    macos_only()?;
    run("/usr/bin/open", &["-b", "com.apple.ScreenSaver.Engine"]).map(|_| ())
}

/// Apps with unsaved work still get to ask before closing.
pub fn log_out() -> Result<(), String> {
    osascript(r#"tell application "System Events" to log out"#)
}

/// Needs the one-time Automation permission for Finder.
pub fn empty_trash() -> Result<(), String> {
    osascript(r#"tell application "Finder" to empty trash"#)
}

/// External drives and mounted disk images; internal volumes aren't ejectable.
pub fn eject_all_disks() -> Result<(), String> {
    osascript(r#"tell application "Finder" to eject (every disk whose ejectable is true)"#)
}

/// Returns whether the output is muted now (`None` if the device can't say).
pub fn toggle_mute() -> Result<Option<bool>, String> {
    macos_only()?;
    let muted = run(
        "/usr/bin/osascript",
        &[
            "-e",
            "set volume output muted not (output muted of (get volume settings))",
            "-e",
            "output muted of (get volume settings)",
        ],
    )?;
    Ok(parse_apple_script_bool(&muted))
}

/// AppleScript prints booleans as "true" / "false" ("missing value" if unknown).
fn parse_apple_script_bool(text: &str) -> Option<bool> {
    match text.trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apple_script_booleans_parse() {
        assert_eq!(parse_apple_script_bool("true\n"), Some(true));
        assert_eq!(parse_apple_script_bool("false"), Some(false));
        assert_eq!(parse_apple_script_bool("missing value"), None);
    }
}
