//! macOS bookmarks for the folders file search covers: the same thing a
//! Finder alias keeps, so a folder picked in Settings is still found after
//! it is renamed or moved. Stored in the settings as base64 next to the
//! path (see `cast_config::ScanFolder`). Foundation only: any thread.

use std::ffi::{CStr, c_char, c_void};
use std::path::{Path, PathBuf};
use std::ptr;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use objc2::msg_send;
use objc2::rc::autoreleasepool;
use objc2::runtime::{AnyClass, AnyObject, Bool};
use objc2_foundation::NSString;

/// No UI and no mounting while resolving: a folder on an unplugged drive
/// just doesn't resolve.
const RESOLVE_WITHOUT_UI_OR_MOUNTING: usize = (1 << 8) | (1 << 9);

/// A bookmark to `folder`, base64; `None` if Foundation can't make one.
pub fn create_bookmark(folder: &Path) -> Option<String> {
    let path = NSString::from_str(folder.to_str()?);
    let bytes = autoreleasepool(|_| unsafe { bookmark_bytes(&path) })?;
    Some(BASE64.encode(bytes))
}

/// Where the folder `bookmark` points at is now, if it still exists.
pub fn resolve_bookmark(bookmark: &str) -> Option<PathBuf> {
    let bytes = BASE64.decode(bookmark.trim()).ok()?;
    autoreleasepool(|_| unsafe { resolved_path(&bytes) })
}

/// SAFETY: `fileURLWithPath:` and `bookmarkDataWithOptions:…` return
/// autoreleased objects, drained by the caller's pool.
unsafe fn bookmark_bytes(path: &NSString) -> Option<Vec<u8>> {
    let url_class = AnyClass::get(c"NSURL")?;
    unsafe {
        let url: *mut AnyObject = msg_send![url_class, fileURLWithPath: path];
        if url.is_null() {
            return None;
        }
        let none: *mut AnyObject = ptr::null_mut();
        let mut error: *mut AnyObject = ptr::null_mut();
        let data: *mut AnyObject = msg_send![
            url,
            bookmarkDataWithOptions: 0usize,
            includingResourceValuesForKeys: none,
            relativeToURL: none,
            error: &mut error
        ];
        if data.is_null() {
            return None;
        }
        let bytes: *const c_void = msg_send![data, bytes];
        let length: usize = msg_send![data, length];
        Some(std::slice::from_raw_parts(bytes.cast::<u8>(), length).to_vec())
    }
}

/// SAFETY: as above; `path` and `UTF8String` stay alive inside the pool.
unsafe fn resolved_path(bytes: &[u8]) -> Option<PathBuf> {
    let url_class = AnyClass::get(c"NSURL")?;
    let data_class = AnyClass::get(c"NSData")?;
    unsafe {
        let data: *mut AnyObject =
            msg_send![data_class, dataWithBytes: bytes.as_ptr().cast::<c_void>(), length: bytes.len()];
        let none: *mut AnyObject = ptr::null_mut();
        let mut is_stale = Bool::NO;
        let mut error: *mut AnyObject = ptr::null_mut();
        let url: *mut AnyObject = msg_send![
            url_class,
            URLByResolvingBookmarkData: data,
            options: RESOLVE_WITHOUT_UI_OR_MOUNTING,
            relativeToURL: none,
            bookmarkDataIsStale: &mut is_stale,
            error: &mut error
        ];
        if url.is_null() {
            return None;
        }
        let path: *mut AnyObject = msg_send![url, path];
        if path.is_null() {
            return None;
        }
        let text: *const c_char = msg_send![path, UTF8String];
        if text.is_null() {
            return None;
        }
        let path = PathBuf::from(CStr::from_ptr(text).to_str().ok()?);
        path.is_dir().then_some(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bookmark_follows_its_folder_through_a_rename() {
        let unique = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let base = std::env::temp_dir().join(format!("cast-bookmark-{}-{unique}", std::process::id()));
        let (before, after) = (base.join("before"), base.join("after"));
        std::fs::create_dir_all(&before).unwrap();

        let bookmark = create_bookmark(&before).expect("a bookmark for an existing folder");
        std::fs::rename(&before, &after).unwrap();
        let resolved = resolve_bookmark(&bookmark).expect("the renamed folder");
        assert_eq!(std::fs::canonicalize(resolved).unwrap(), std::fs::canonicalize(&after).unwrap());

        std::fs::remove_dir_all(&after).unwrap();
        assert_eq!(resolve_bookmark(&bookmark), None);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn garbage_does_not_resolve() {
        assert_eq!(resolve_bookmark("not base64!"), None);
        assert_eq!(resolve_bookmark("aGVsbG8="), None);
    }
}
