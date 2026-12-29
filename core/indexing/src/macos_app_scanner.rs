//! Finds `.app` bundles in the standard macOS application folders.
//!
//! A `.app` is a *directory*: it is taken as a result and never descended into.
//! Plain folders (e.g. "Utilities", "Python 3.13") are searched a few levels deep.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::AppEntry;

/// Plain folders inside an app directory are searched this many levels deep.
const MAX_FOLDER_DEPTH: usize = 3;

/// Where macOS keeps applications, plus Finder (it lives in CoreServices).
pub fn default_app_directories() -> Vec<PathBuf> {
    let mut directories = vec![
        PathBuf::from("/Applications"),
        PathBuf::from("/System/Applications"),
        PathBuf::from("/System/Library/CoreServices/Finder.app"),
    ];
    if let Some(home) = std::env::var_os("HOME") {
        directories.push(Path::new(&home).join("Applications"));
    }
    directories
}

/// Scans `roots` and returns every app found, sorted by name, without duplicates.
/// Unreadable folders and broken bundles are skipped, never fatal.
pub fn scan_applications(roots: &[PathBuf]) -> Vec<AppEntry> {
    let mut apps = Vec::new();
    for root in roots {
        if is_app_bundle(root) {
            apps.extend(app_entry_from_bundle(root));
        } else {
            collect_apps(root, 0, &mut apps);
        }
    }

    let mut seen_ids = HashSet::new();
    apps.retain(|app| seen_ids.insert(app.id.clone()));
    apps.sort_by_cached_key(|app| app.name.to_lowercase());
    apps
}

fn collect_apps(folder: &Path, depth: usize, apps: &mut Vec<AppEntry>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        // An in-flight (or interrupted) plugin installation is not an app yet.
        if entry.file_name().to_string_lossy().starts_with(".cast-install-") {
            continue;
        }
        let path = entry.path();
        if is_app_bundle(&path) {
            apps.extend(app_entry_from_bundle(&path));
        } else if depth < MAX_FOLDER_DEPTH && path.is_dir() {
            collect_apps(&path, depth + 1, apps);
        }
    }
}

fn is_app_bundle(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "app") && path.is_dir()
}

/// Builds an entry from a `.app` bundle. The name is the bundle's file name
/// (what Finder shows, e.g. "System Settings"); version and bundle id come
/// from `Contents/Info.plist` when it can be read.
pub fn app_entry_from_bundle(bundle: &Path) -> Option<AppEntry> {
    let name = bundle.file_stem()?.to_string_lossy().into_owned();
    let info = plist::Value::from_file(bundle.join("Contents/Info.plist")).ok();
    let info = info.as_ref().and_then(plist::Value::as_dictionary);
    let read_string = |key: &str| {
        info.and_then(|dictionary| dictionary.get(key))
            .and_then(plist::Value::as_string)
            .map(str::to_owned)
    };

    Some(AppEntry {
        id: bundle.to_string_lossy().into_owned(),
        name,
        path: bundle.to_path_buf(),
        version: read_string("CFBundleShortVersionString"),
        bundle_id: read_string("CFBundleIdentifier"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A throwaway folder tree under the system temp dir, removed on drop.
    struct TempTree(PathBuf);

    impl TempTree {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!("cast-indexing-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).unwrap();
            Self(root)
        }

        fn add_app(&self, relative: &str, version: Option<&str>) {
            let contents = self.0.join(relative).join("Contents");
            fs::create_dir_all(&contents).unwrap();
            if let Some(version) = version {
                let plist = format!(
                    r#"<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict><key>CFBundleShortVersionString</key><string>{version}</string><key>CFBundleIdentifier</key><string>test.app</string></dict></plist>"#
                );
                fs::write(contents.join("Info.plist"), plist).unwrap();
            }
        }
    }

    impl Drop for TempTree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn finds_apps_at_top_level_and_in_plain_subfolders() {
        let tree = TempTree::new("nested");
        tree.add_app("Safari.app", Some("26.0"));
        tree.add_app("Utilities/Terminal.app", None);
        let names: Vec<_> = scan_applications(&[tree.0.clone()]).into_iter().map(|app| app.name).collect();
        assert_eq!(names, vec!["Safari", "Terminal"]);
    }

    #[test]
    fn does_not_descend_into_app_bundles() {
        let tree = TempTree::new("bundle");
        tree.add_app("Outer.app", None);
        tree.add_app("Outer.app/Contents/Helpers/Inner.app", None);
        let names: Vec<_> = scan_applications(&[tree.0.clone()]).into_iter().map(|app| app.name).collect();
        assert_eq!(names, vec!["Outer"]);
    }

    #[test]
    fn reads_version_and_bundle_id_from_info_plist() {
        let tree = TempTree::new("plist");
        tree.add_app("Notes.app", Some("4.12"));
        let app = app_entry_from_bundle(&tree.0.join("Notes.app")).unwrap();
        assert_eq!(app.version.as_deref(), Some("4.12"));
        assert_eq!(app.bundle_id.as_deref(), Some("test.app"));
    }

    #[test]
    fn missing_info_plist_still_yields_an_entry() {
        let tree = TempTree::new("noplist");
        tree.add_app("Bare.app", None);
        let app = app_entry_from_bundle(&tree.0.join("Bare.app")).unwrap();
        assert_eq!(app.name, "Bare");
        assert_eq!(app.version, None);
    }

    #[test]
    fn duplicate_roots_do_not_duplicate_results() {
        let tree = TempTree::new("dupe");
        tree.add_app("Finder.app", None);
        let roots = [tree.0.clone(), tree.0.join("Finder.app")];
        assert_eq!(scan_applications(&roots).len(), 1);
    }
}
