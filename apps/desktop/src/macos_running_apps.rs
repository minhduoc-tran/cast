//! `NSWorkspace.runningApplications`, kept to the apps with a Dock icon
//! (activation policy "regular"), cast itself left out.

use std::ffi::{CStr, c_char};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use cast_indexing::AppEntry;
use objc2::msg_send;
use objc2::rc::autoreleasepool;
use objc2::runtime::{AnyClass, AnyObject, Bool};
use objc2_foundation::NSString;

/// `NSApplicationActivationPolicyRegular`: in the Dock, with a menu bar.
const ACTIVATION_POLICY_REGULAR: isize = 0;

const QUIT_TIMEOUT: Duration = Duration::from_secs(3);

/// A few hundred µs: fine on the main thread, where AppKit keeps the list.
pub fn running_apps() -> Vec<AppEntry> {
    let own_pid = std::process::id() as i32;
    autoreleasepool(|_| {
        let Some(class) = AnyClass::get(c"NSWorkspace") else {
            return Vec::new();
        };
        // SAFETY: the shared workspace and its array of NSRunningApplication
        // are live for the pool; every object is checked for nil before use.
        unsafe {
            let workspace: *mut AnyObject = msg_send![class, sharedWorkspace];
            let running: *mut AnyObject = msg_send![workspace, runningApplications];
            if running.is_null() {
                return Vec::new();
            }
            let count: usize = msg_send![running, count];
            (0..count)
                .filter_map(|index| {
                    let app: *mut AnyObject = msg_send![running, objectAtIndex: index];
                    let policy: isize = msg_send![app, activationPolicy];
                    let pid: i32 = msg_send![app, processIdentifier];
                    if policy != ACTIVATION_POLICY_REGULAR || pid == own_pid {
                        return None;
                    }
                    let url: *mut AnyObject = msg_send![app, bundleURL];
                    if url.is_null() {
                        return None;
                    }
                    let path = PathBuf::from(string(msg_send![url, path])?);
                    let bundle_id = string(msg_send![app, bundleIdentifier]);
                    let name = string(msg_send![app, localizedName])
                        .or_else(|| path.file_stem().map(|stem| stem.to_string_lossy().into_owned()))?;
                    Some(AppEntry { id: path.display().to_string(), name, path, version: None, bundle_id })
                })
                .collect()
        }
    })
}

/// Asks every running copy of `bundle_id` to quit and waits for it (up to
/// `QUIT_TIMEOUT`, so not on the main thread). `true` if none is left.
pub fn quit_app(bundle_id: &str) -> bool {
    let pids: Vec<i32> = autoreleasepool(|_| {
        let Some(class) = AnyClass::get(c"NSRunningApplication") else {
            return Vec::new();
        };
        let id = NSString::from_str(bundle_id);
        // SAFETY: an autoreleased array of live NSRunningApplications (a
        // thread-safe class), used inside the pool.
        unsafe {
            let apps: *mut AnyObject = msg_send![class, runningApplicationsWithBundleIdentifier: &*id];
            if apps.is_null() {
                return Vec::new();
            }
            let count: usize = msg_send![apps, count];
            (0..count)
                .map(|index| {
                    let app: *mut AnyObject = msg_send![apps, objectAtIndex: index];
                    let _: Bool = msg_send![app, terminate];
                    msg_send![app, processIdentifier]
                })
                .collect()
        }
    });
    let started = Instant::now();
    // SAFETY: signal 0 only asks whether the process exists. A pid of -1
    // (already gone) must not be passed: it would mean every process.
    while pids.iter().any(|&pid| pid > 0 && unsafe { libc::kill(pid, 0) } == 0) {
        if started.elapsed() > QUIT_TIMEOUT {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    true
}

/// SAFETY: `text` is nil or a live NSString (inside the caller's pool).
unsafe fn string(text: *mut AnyObject) -> Option<String> {
    if text.is_null() {
        return None;
    }
    let utf8: *const c_char = unsafe { msg_send![text, UTF8String] };
    (!utf8.is_null()).then(|| unsafe { CStr::from_ptr(utf8) }.to_string_lossy().into_owned())
}
