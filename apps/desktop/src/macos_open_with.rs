//! The apps that can open a file or folder, as Finder's "Open With" lists
//! them (Launch Services, via NSWorkspace): the default one first; and the
//! app a link opens in (the default browser).

use std::ffi::{CStr, c_char};
use std::path::{Path, PathBuf};

use objc2::msg_send;
use objc2::rc::autoreleasepool;
use objc2::runtime::{AnyClass, AnyObject};
use objc2_foundation::NSString;

use crate::file_actions::OpenWithApp;

/// Default app first, then the others by name; one entry per app name (the
/// same app installed twice shows once).
pub fn apps_to_open(path: &Path) -> Vec<OpenWithApp> {
    let Some(text) = path.to_str() else {
        return Vec::new();
    };
    let (default, all) = autoreleasepool(|_| unsafe { app_urls(&NSString::from_str(text)) }).unwrap_or_default();
    let mut apps: Vec<OpenWithApp> = all
        .into_iter()
        .map(|app| OpenWithApp { name: app_name(&app), is_default: Some(&app) == default.as_ref(), path: app })
        .collect();
    apps.sort_by(|a, b| b.is_default.cmp(&a.is_default).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    let mut seen = Vec::new();
    apps.retain(|app| {
        let is_new = !seen.contains(&app.name);
        seen.push(app.name.clone());
        is_new
    });
    apps
}

/// The app that opens `url` (`https://…`: the default browser).
pub fn default_app_for_url(url: &str) -> Option<PathBuf> {
    let url_class = AnyClass::get(c"NSURL")?;
    let workspace_class = AnyClass::get(c"NSWorkspace")?;
    autoreleasepool(|_| unsafe {
        // SAFETY: as in `app_urls`; every object is null-checked.
        let workspace: *mut AnyObject = msg_send![workspace_class, sharedWorkspace];
        let url: *mut AnyObject = msg_send![url_class, URLWithString: &*NSString::from_str(url)];
        if workspace.is_null() || url.is_null() {
            return None;
        }
        let app: *mut AnyObject = msg_send![workspace, URLForApplicationToOpenURL: url];
        url_path(app)
    })
}

/// "Visual Studio Code" for `/Applications/Visual Studio Code.app`.
fn app_name(path: &Path) -> String {
    path.file_stem().map_or_else(|| path.display().to_string(), |stem| stem.to_string_lossy().into_owned())
}

/// SAFETY: NSWorkspace / NSURL / NSArray calls on live, autoreleased
/// objects inside the caller's pool; every result is null-checked.
unsafe fn app_urls(path: &NSString) -> Option<(Option<PathBuf>, Vec<PathBuf>)> {
    let workspace_class = AnyClass::get(c"NSWorkspace")?;
    let url_class = AnyClass::get(c"NSURL")?;
    unsafe {
        let workspace: *mut AnyObject = msg_send![workspace_class, sharedWorkspace];
        let url: *mut AnyObject = msg_send![url_class, fileURLWithPath: path];
        if workspace.is_null() || url.is_null() {
            return None;
        }
        let default: *mut AnyObject = msg_send![workspace, URLForApplicationToOpenURL: url];
        let list: *mut AnyObject = msg_send![workspace, URLsForApplicationsToOpenURL: url];
        let mut apps = Vec::new();
        if !list.is_null() {
            let count: usize = msg_send![list, count];
            for index in 0..count {
                let app: *mut AnyObject = msg_send![list, objectAtIndex: index];
                apps.extend(url_path(app));
            }
        }
        Some((url_path(default), apps))
    }
}

unsafe fn url_path(url: *mut AnyObject) -> Option<PathBuf> {
    if url.is_null() {
        return None;
    }
    unsafe {
        let path: *mut AnyObject = msg_send![url, path];
        if path.is_null() {
            return None;
        }
        let text: *const c_char = msg_send![path, UTF8String];
        (!text.is_null()).then(|| PathBuf::from(CStr::from_ptr(text).to_string_lossy().into_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_file_opens_in_textedit_among_others() {
        let file = std::env::temp_dir().join(format!("cast-open-with-{}.txt", std::process::id()));
        std::fs::write(&file, b"hi").unwrap();
        let apps = apps_to_open(&file);
        let _ = std::fs::remove_file(&file);
        assert!(apps.iter().any(|app| app.name == "TextEdit"), "{apps:?}");
        assert!(apps.iter().filter(|app| app.is_default).count() <= 1);
        if let Some(first) = apps.first() {
            assert!(first.is_default || !apps.iter().any(|app| app.is_default));
        }
    }
}
