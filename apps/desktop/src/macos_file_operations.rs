//! File actions that need AppKit / Foundation: putting a file (not its
//! path) on the pasteboard, so pasting into Finder, Mail or Slack drops the
//! file itself; and moving a file to the Trash, where Finder's "Put Back"
//! can restore it.

use std::path::Path;
use std::ptr;

use objc2::msg_send;
use objc2::rc::autoreleasepool;
use objc2::runtime::{AnyClass, AnyObject, Bool};
use objc2_foundation::NSString;

/// `fileURLWithPath:` for `path` (autoreleased), or null.
unsafe fn file_url(path: &Path) -> *mut AnyObject {
    let (Some(url_class), Some(text)) = (AnyClass::get(c"NSURL"), path.to_str()) else {
        return ptr::null_mut();
    };
    let text = NSString::from_str(text);
    unsafe { msg_send![url_class, fileURLWithPath: &*text] }
}

/// Puts the file at `path` on the general pasteboard; returns the new change
/// count (so the clipboard watcher can skip this write).
pub fn copy_file_to_pasteboard(path: &Path) -> Option<isize> {
    autoreleasepool(|_| {
        let pasteboard = crate::macos_pasteboard::general_pasteboard()?;
        let array_class = AnyClass::get(c"NSArray")?;
        // SAFETY: autoreleased objects inside the pool, null-checked.
        unsafe {
            let url = file_url(path);
            if url.is_null() {
                return None;
            }
            let items: *mut AnyObject = msg_send![array_class, arrayWithObject: url];
            let _: isize = msg_send![pasteboard, clearContents];
            let written: Bool = msg_send![pasteboard, writeObjects: items];
            written.as_bool().then(|| msg_send![pasteboard, changeCount])
        }
    })
}

/// Moves `path` to the Trash (Finder's ⌘⌫). `Err` with the reason.
pub fn move_to_trash(path: &Path) -> Result<(), String> {
    autoreleasepool(|_| {
        let manager_class = AnyClass::get(c"NSFileManager").ok_or("no NSFileManager")?;
        // SAFETY: `defaultManager` is shared; the URL and error are
        // autoreleased; the out-parameter for the new URL is not wanted (null).
        unsafe {
            let url = file_url(path);
            if url.is_null() {
                return Err("not a valid path".into());
            }
            let manager: *mut AnyObject = msg_send![manager_class, defaultManager];
            let mut error: *mut AnyObject = ptr::null_mut();
            let no_new_url: *mut *mut AnyObject = ptr::null_mut();
            let moved: Bool = msg_send![manager, trashItemAtURL: url, resultingItemURL: no_new_url, error: &mut error];
            if moved.as_bool() {
                return Ok(());
            }
            Err(error_text(error))
        }
    })
}

/// `localizedDescription` of an `NSError`.
unsafe fn error_text(error: *mut AnyObject) -> String {
    if error.is_null() {
        return "unknown error".into();
    }
    unsafe {
        let text: *mut AnyObject = msg_send![error, localizedDescription];
        if text.is_null() {
            return "unknown error".into();
        }
        let utf8: *const std::ffi::c_char = msg_send![text, UTF8String];
        if utf8.is_null() { "unknown error".into() } else { std::ffi::CStr::from_ptr(utf8).to_string_lossy().into_owned() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // No test trashes a real file: it would land in the user's own Trash.
    #[test]
    fn a_missing_file_is_an_error() {
        assert!(move_to_trash(Path::new("/definitely/not/here.txt")).is_err());
    }
}
