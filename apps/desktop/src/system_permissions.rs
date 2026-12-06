//! What the welcome card and Settings ask macOS for: Accessibility (to
//! paste into the app in front) and opening at login. Stubs elsewhere.

#[cfg(target_os = "macos")]
pub use crate::macos_login_item::{LoginItemStatus, login_item_status, set_open_at_login};

#[cfg(target_os = "macos")]
pub fn accessibility_granted() -> bool {
    crate::macos_paste_keystroke::has_accessibility_permission()
}

/// The first time: macOS's own "allow Cast to control this computer" dialog,
/// which also adds Cast to the Accessibility list. After that (macOS shows
/// the dialog once per launch): the Accessibility pane itself.
#[cfg(target_os = "macos")]
pub fn ask_for_accessibility() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static ASKED: AtomicBool = AtomicBool::new(false);
    if !ASKED.swap(true, Ordering::Relaxed) {
        crate::macos_paste_keystroke::request_accessibility_permission();
        return;
    }
    let pane = "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";
    if let Err(error) = crate::app_launcher::open_url(pane) {
        eprintln!("cast: could not open the Accessibility settings: {error}");
    }
}

#[cfg(not(target_os = "macos"))]
mod other_platforms {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum LoginItemStatus {
        Off,
        On,
        NeedsApproval,
        Unavailable,
    }

    pub fn login_item_status() -> LoginItemStatus {
        LoginItemStatus::Unavailable
    }

    pub fn set_open_at_login(_on: bool) -> Result<(), String> {
        Err("macOS only".into())
    }

    pub fn accessibility_granted() -> bool {
        true
    }

    pub fn ask_for_accessibility() {}
}

#[cfg(not(target_os = "macos"))]
pub use other_platforms::*;
