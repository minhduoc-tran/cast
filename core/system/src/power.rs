//! Shut down / restart through System Events, and locking the screen.

#[cfg(target_os = "macos")]
pub fn shut_down() -> Result<(), String> {
    crate::command::osascript(r#"tell application "System Events" to shut down"#)
}

#[cfg(target_os = "macos")]
pub fn restart() -> Result<(), String> {
    crate::command::osascript(r#"tell application "System Events" to restart"#)
}

/// Locks the screen at once (as Control-Command-Q does), via the login
/// framework's `SACLockScreenImmediate`. Unlike shutting down it needs no
/// Automation permission. The framework is private, so it's looked up at run
/// time and a missing symbol is an error rather than a crash.
#[cfg(target_os = "macos")]
pub fn lock_screen() -> Result<(), String> {
    const LOGIN_FRAMEWORK: &std::ffi::CStr = c"/System/Library/PrivateFrameworks/login.framework/login";
    // SAFETY: dlopen/dlsym with NUL-terminated names; the symbol is checked for
    // null before being called with its documented `int (void)` signature.
    unsafe {
        let handle = libc::dlopen(LOGIN_FRAMEWORK.as_ptr(), libc::RTLD_LAZY);
        if handle.is_null() {
            return Err("login framework not found".into());
        }
        let symbol = libc::dlsym(handle, c"SACLockScreenImmediate".as_ptr());
        if symbol.is_null() {
            return Err("SACLockScreenImmediate not found".into());
        }
        let lock: unsafe extern "C" fn() -> libc::c_int = std::mem::transmute(symbol);
        match lock() {
            0 => Ok(()),
            status => Err(format!("SACLockScreenImmediate returned {status}")),
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub fn lock_screen() -> Result<(), String> {
    Err(crate::command::UNSUPPORTED.into())
}

#[cfg(not(target_os = "macos"))]
pub fn shut_down() -> Result<(), String> {
    Err(crate::command::UNSUPPORTED.into())
}

#[cfg(not(target_os = "macos"))]
pub fn restart() -> Result<(), String> {
    Err(crate::command::UNSUPPORTED.into())
}
