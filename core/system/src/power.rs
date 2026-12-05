//! Shut down / restart through System Events.

#[cfg(target_os = "macos")]
pub fn shut_down() -> Result<(), String> {
    crate::command::osascript(r#"tell application "System Events" to shut down"#)
}

#[cfg(target_os = "macos")]
pub fn restart() -> Result<(), String> {
    crate::command::osascript(r#"tell application "System Events" to restart"#)
}

#[cfg(not(target_os = "macos"))]
pub fn shut_down() -> Result<(), String> {
    Err(crate::command::UNSUPPORTED.into())
}

#[cfg(not(target_os = "macos"))]
pub fn restart() -> Result<(), String> {
    Err(crate::command::UNSUPPORTED.into())
}
