//! Indexing: the data types every other crate works on, plus the scanners
//! that find installed applications and the user's files.

mod file_scanner;
mod macos_app_scanner;
mod plugin;

pub use plugin::{PluginCommand, plugin_commands, plugin_directory, plugin_keywords};

pub use file_scanner::{
    DEFAULT_FILE_FOLDERS, FileEntry, FileScan, FileScanOptions, FolderProblem, MAX_FILE_ENTRIES, check_new_folder,
    default_roots, expand_home, file_entry_at, scan_files, tilde_path,
};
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
