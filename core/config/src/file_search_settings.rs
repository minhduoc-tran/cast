//! `[files]` in the settings file: what file search covers beyond the home
//! folder (always scanned), what it skips, and how deep it walks.
//!
//! ```toml
//! [files]
//! depth = 12
//!
//! [[files.skipped_folders]]
//! path = "~/working/big-repo"
//! bookmark = "Ym9vazwC…"   # written by cast; finds the folder after a rename
//! ```
//!
//! A folder can also be written as plain text: `extra_folders = ["/Volumes/Data"]`.

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

/// Levels below the home folder: `~/working/coding/cast/src` is level 4.
/// Code keeps its notes deep (`~/working/coding/app/plans/2026-12/notes.md`
/// is level 6, its files level 7), so the default goes well past that.
pub const DEFAULT_FILE_SCAN_DEPTH: usize = 12;
pub const FILE_SCAN_DEPTHS: RangeInclusive<usize> = 1..=16;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FileSearchSettings {
    /// Levels walked below each folder; see [`FileSearchSettings::scan_depth`].
    pub depth: usize,
    /// Scanned on top of the home folder (another drive, say).
    pub extra_folders: Vec<ScanFolder>,
    /// Never entered, wherever they are.
    pub skipped_folders: Vec<ScanFolder>,
    /// The app "Open in Terminal" uses: "Terminal", "iTerm", "Ghostty", "Warp"…
    pub terminal: String,
}

pub const DEFAULT_TERMINAL: &str = "Terminal";

impl Default for FileSearchSettings {
    fn default() -> Self {
        Self {
            depth: DEFAULT_FILE_SCAN_DEPTH,
            extra_folders: Vec::new(),
            skipped_folders: Vec::new(),
            terminal: DEFAULT_TERMINAL.to_owned(),
        }
    }
}

impl FileSearchSettings {
    /// `depth`, kept within [`FILE_SCAN_DEPTHS`] (a hand-edited 0 or 99 too).
    pub fn scan_depth(&self) -> usize {
        self.depth.clamp(*FILE_SCAN_DEPTHS.start(), *FILE_SCAN_DEPTHS.end())
    }

    pub fn extra_paths(&self) -> Vec<String> {
        self.extra_folders.iter().map(|folder| folder.path.clone()).collect()
    }

    pub fn skipped_paths(&self) -> Vec<String> {
        self.skipped_folders.iter().map(|folder| folder.path.clone()).collect()
    }

    /// `terminal`, or Terminal when left empty.
    pub fn terminal_app(&self) -> &str {
        Some(self.terminal.trim()).filter(|name| !name.is_empty()).unwrap_or(DEFAULT_TERMINAL)
    }
}

/// A folder the user picked: its path (absolute or `~/…`) and, when cast
/// made one, a macOS bookmark (base64) that still finds it after it is
/// renamed or moved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(from = "ScanFolderInFile")]
pub struct ScanFolder {
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bookmark: Option<String>,
}

impl ScanFolder {
    pub fn new(path: impl Into<String>, bookmark: Option<String>) -> Self {
        Self { path: path.into(), bookmark }
    }
}

/// Either way of writing a folder in the file.
#[derive(Deserialize)]
#[serde(untagged)]
enum ScanFolderInFile {
    Path(String),
    Table { path: String, bookmark: Option<String> },
}

impl From<ScanFolderInFile> for ScanFolder {
    fn from(folder: ScanFolderInFile) -> Self {
        match folder {
            ScanFolderInFile::Path(path) => Self { path, bookmark: None },
            ScanFolderInFile::Table { path, bookmark } => Self { path, bookmark },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LauncherSettings;

    #[test]
    fn defaults_add_nothing_and_walk_twelve_levels() {
        let settings: LauncherSettings = toml::from_str("").unwrap();
        assert_eq!(settings.files, FileSearchSettings::default());
        assert_eq!(settings.files.scan_depth(), 12);
    }

    #[test]
    fn folders_read_as_text_or_tables_and_round_trip() {
        let text = "[files]\ndepth = 99\nextra_folders = [\"~/working\", { path = \"/Volumes/Data\", bookmark = \"Ym9v\" }]\n";
        let settings: LauncherSettings = toml::from_str(text).unwrap();
        assert_eq!(settings.files.extra_folders, [
            ScanFolder::new("~/working", None),
            ScanFolder::new("/Volumes/Data", Some("Ym9v".into())),
        ]);
        assert_eq!(settings.files.scan_depth(), *FILE_SCAN_DEPTHS.end());
        let saved = toml::to_string(&settings).unwrap();
        assert_eq!(toml::from_str::<LauncherSettings>(&saved).unwrap(), settings);
    }
}
