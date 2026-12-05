//! App indexing: the data type every other crate works on, plus the scanner
//! that finds installed applications.

mod macos_app_scanner;

pub use macos_app_scanner::{app_entry_from_bundle, default_app_directories, scan_applications};

use std::path::PathBuf;

/// One installed application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppEntry {
    /// Stable id for usage stats / ranking: the bundle path, which stays the
    /// same across scans.
    pub id: String,
    /// What the user searches for and sees, e.g. "Visual Studio Code".
    pub name: String,
    /// Path to the `.app` bundle; this is what gets opened.
    pub path: PathBuf,
    /// `CFBundleShortVersionString` from Info.plist, when present.
    pub version: Option<String>,
    /// `CFBundleIdentifier`, e.g. "com.apple.Safari", when present.
    pub bundle_id: Option<String>,
}
