//! Every other app's folder in `~/Library/Caches`: apps keep there what they can download or rebuild (macOS itself
//! empties it when the disk runs low). One item per app, only when the app isn't running and nothing in the folder
//! changed for an hour. Apple's own (`com.apple.*` and a few system ones) stay: system services hold them open.

use std::fs;
use std::path::Path;

use super::running_apps::{CacheOwner, RunningApps};
use super::{AiJunkKind, CacheRule, HOUR, Scan, browser_caches, dev_tool_caches};

/// macOS services' caches that don't start with `com.apple.`.
const SYSTEM_FOLDERS: &[&str] = &["CloudKit", "GameKit", "FamilyCircle", "familycircled", "PassKit", "SiriTTS"];

/// Covered elsewhere or not a cache to drop: AI tools' logs, Playwright's browsers, Cast's own.
const OTHER_FOLDERS: &[&str] = &["claude-cli-nodejs", "ms-playwright", "io.github.minhduoc-tran.cast"];

pub(super) fn scan(caches: &Path, running: &RunningApps, scan: &mut Scan) {
    let Ok(entries) = fs::read_dir(caches) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !is_app_folder(&name) {
            continue;
        }
        let owner = CacheOwner::Folder(name);
        if running.runs(&owner) {
            continue;
        }
        let rule = CacheRule { min_age: HOUR, owner: Some(owner), open_app: None };
        scan.consider_cache(&entry.path(), AiJunkKind::AppCache, rule);
    }
}

/// Whether `name` in `~/Library/Caches` is an app's cache this scan may list.
fn is_app_folder(name: &str) -> bool {
    // The browsers' folders are their caches' first part (`Google` of `Google/Chrome`).
    let browser = browser_caches::BROWSERS.iter().any(|browser| browser.cache.split('/').next() == Some(name));
    let dev = dev_tool_caches::library_cache_folders().any(|folder| folder == name);
    !name.starts_with('.')
        && !name.starts_with("com.apple.")
        && !SYSTEM_FOLDERS.contains(&name)
        && !OTHER_FOLDERS.contains(&name)
        && !browser
        && !dev
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apple_browser_and_dev_folders_are_left_out() {
        for name in ["com.apple.helpd", "CloudKit", "Google", "zen", "Homebrew", "go-build", "claude-cli-nodejs", ".DS_Store"]
        {
            assert!(!is_app_folder(name), "{name}");
        }
        for name in ["Codex", "com.tdesktop.Telegram", "GeoServices", "Mozilla"] {
            assert!(is_app_folder(name), "{name}");
        }
    }
}
