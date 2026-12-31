//! File search: scanning in the background and the "Search Files" mode.
//! The main search lists a few files too (see `cast_engine`); what can be
//! done with one is `file_action_run`; Settings → Files picks the folders
//! (see `file_settings_actions`).
//!
//! Nothing is scanned at startup: reading Desktop, Documents and Downloads
//! (inside the home folder) makes macOS ask for access, which should come when file search is first
//! used (a query, the command, the settings tab), not at login. After that
//! a scan runs when the launcher is shown and the last one is older than
//! `RESCAN_AFTER`, and right away when the folders change.
//!
//! The walk, following the folders' bookmarks and folding the names all
//! happen off the main thread; only the finished index is swapped in.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use cast_config::{FileSearchSettings, ScanFolder};
use cast_engine::FileIndex;
use cast_indexing::{FileEntry, FileScanOptions, expand_home, scan_files, tilde_path};
use gpui::{Context, SharedString, Window};

use super::{LauncherMode, LauncherView};
use crate::file_search_strings::FileSearchStrings;
use crate::ui_strings::{UiStrings, command_language};

/// Files changed since are missed until the next scan.
const RESCAN_AFTER: Duration = Duration::from_secs(5 * 60);
/// More than fit on screen; the list scrolls through them with ↑↓.
const FILE_RESULT_LIMIT: usize = 50;

/// What a background scan hands back.
pub(super) struct FileScanResult {
    /// Results of a scan older than the latest one started are dropped.
    generation: u64,
    index: FileIndex,
    unreadable_roots: Vec<PathBuf>,
    /// Folders found through their bookmark under a new path: (old, new).
    moved_folders: Vec<(String, String)>,
    /// Folders in the settings that no longer exist.
    missing_folders: Vec<String>,
}

impl LauncherView {
    pub(crate) fn is_file_mode(&self) -> bool {
        self.mode == LauncherMode::Files
    }

    /// The first scan, or a new one when the last is stale.
    pub(super) fn scan_files_if_needed(&mut self, cx: &mut Context<Self>) {
        let is_stale = self.files_scanned_at.is_none_or(|scanned_at| scanned_at.elapsed() > RESCAN_AFTER);
        if is_stale && !self.is_scanning_files {
            self.start_file_scan(cx);
        }
    }

    /// On show: keeps the index fresh, once file search has been used.
    pub(super) fn rescan_files_if_stale(&mut self, cx: &mut Context<Self>) {
        if self.files_scanned_at.is_some() {
            self.scan_files_if_needed(cx);
        }
    }

    /// Starts a scan now, even if one is running (its result will be dropped).
    pub(super) fn start_file_scan(&mut self, cx: &mut Context<Self>) {
        self.file_scan_generation += 1;
        self.is_scanning_files = true;
        let (generation, settings) = (self.file_scan_generation, self.settings.files.clone());
        let scan = cx.background_executor().spawn(async move { run_file_scan(generation, settings) });
        cx.spawn(async move |this, cx| {
            let result = scan.await;
            let _ = this.update(cx, |this, cx| this.on_files_scanned(result, cx));
        })
        .detach();
    }

    fn on_files_scanned(&mut self, result: FileScanResult, cx: &mut Context<Self>) {
        let FileScanResult { generation, index, unreadable_roots, moved_folders, missing_folders } = result;
        if generation != self.file_scan_generation {
            cx.background_executor().spawn(async move { drop(index) }).detach();
            return;
        }
        // Thousands of paths: freed off the main thread too.
        let old_index = self.engine.set_file_index(index);
        cx.background_executor().spawn(async move { drop(old_index) }).detach();
        self.files_scanned_at = Some(Instant::now());
        self.is_scanning_files = false;
        self.unreadable_file_roots = unreadable_roots;
        self.missing_file_folders = missing_folders;
        if self.follow_moved_folders(&moved_folders) {
            self.persist_settings();
        }
        // Refresh what is listed, unless the user is on a row or has armed a
        // command: moving the list under them would make Enter act on another.
        if self.selected_index == 0 && self.armed_command.is_none() {
            self.rerun_query(cx);
        }
        cx.notify();
    }

    /// Writes the new paths of folders that were renamed or moved.
    fn follow_moved_folders(&mut self, moved: &[(String, String)]) -> bool {
        let files = &mut self.settings.files;
        let mut changed = false;
        for (old, new) in moved {
            for folder in files.extra_folders.iter_mut().chain(files.skipped_folders.iter_mut()) {
                if &folder.path == old {
                    folder.path = new.clone();
                    changed = true;
                }
            }
        }
        changed
    }

    fn rerun_query(&mut self, cx: &mut Context<Self>) {
        let typed = self.query_input.read(cx).as_str().to_owned();
        let query = if self.is_file_mode() { typed } else { self.full_query(&typed) };
        if self.is_file_mode() {
            self.on_file_query_changed(&query, cx);
        } else if self.mode == LauncherMode::Search && !query.trim().is_empty() {
            let language = command_language(self.settings.language);
            self.results = self.engine.search(&query, super::search_actions::SEARCH_RESULT_LIMIT, language);
            self.scroll_offset = 0;
        }
    }

    /// The "Search Files" command: files only, the newest first until something is typed.
    pub(super) fn open_file_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_settings(window, cx);
        self.disarm_command();
        self.leave_every_mode(cx);
        self.mode = LauncherMode::Files;
        self.clear_query(cx);
        self.on_file_query_changed("", cx);
        self.is_expanded = true;
        self.scan_files_if_needed(cx);
        self.sync_card_glass(window, cx);
    }

    /// Back to the main search (Esc with an empty query).
    pub(super) fn close_file_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.leave_file_mode(cx);
        self.list_updates(window, cx);
        self.sync_card_glass(window, cx);
        cx.notify();
    }

    pub(super) fn leave_file_mode(&mut self, cx: &mut Context<Self>) {
        if !self.is_file_mode() {
            return;
        }
        self.mode = LauncherMode::Search;
        self.results = Vec::new();
        self.selected_index = 0;
        self.scroll_offset = 0;
        self.file_action_menu = None;
        self.is_expanded = !self.query_input.read(cx).as_str().trim().is_empty();
    }

    pub(super) fn on_file_query_changed(&mut self, query: &str, cx: &mut Context<Self>) {
        self.results = self.engine.search_files(query, FILE_RESULT_LIMIT);
        self.file_action_menu = None;
        self.disarm_command();
        self.selected_index = self.take_reselect_index();
        self.scroll_offset = 0;
        cx.notify();
    }

    pub(super) fn selected_file(&self) -> Option<&FileEntry> {
        self.results.get(self.selected_index)?.as_file()
    }

    /// Why file search lists nothing.
    pub(super) fn file_search_empty_message(&self, strings: &'static UiStrings) -> SharedString {
        let file_strings = FileSearchStrings::for_language(strings.language);
        if self.is_scanning_files && self.engine.file_count() == 0 {
            file_strings.scanning.into()
        } else if let Some(root) = self.unreadable_file_roots.first() {
            file_strings.no_access(root).into()
        } else {
            file_strings.no_match.into()
        }
    }
}

/// Off the main thread: find the folders (following bookmarks), walk them,
/// fold the names.
fn run_file_scan(generation: u64, settings: FileSearchSettings) -> FileScanResult {
    let mut moved_folders = Vec::new();
    let mut missing_folders = Vec::new();
    let mut locate = |folder: &ScanFolder| -> String {
        if let Some(path) = folder.bookmark.as_deref().and_then(follow_bookmark) {
            let now = tilde_path(&path);
            if now != folder.path {
                moved_folders.push((folder.path.clone(), now.clone()));
            }
            return now;
        }
        if !expand_home(&folder.path).is_some_and(|path| path.is_dir()) {
            missing_folders.push(folder.path.clone());
        }
        folder.path.clone()
    };
    let extra: Vec<String> = settings.extra_folders.iter().map(&mut locate).collect();
    let skipped: Vec<String> = settings.skipped_folders.iter().map(&mut locate).collect();
    let scan = scan_files(&FileScanOptions::new(&extra, &skipped, settings.scan_depth()));
    FileScanResult {
        generation,
        index: FileIndex::new(scan.entries),
        unreadable_roots: scan.unreadable_roots,
        moved_folders,
        missing_folders,
    }
}

#[cfg(target_os = "macos")]
fn follow_bookmark(bookmark: &str) -> Option<PathBuf> {
    crate::macos_folder_bookmark::resolve_bookmark(bookmark)
}

#[cfg(not(target_os = "macos"))]
fn follow_bookmark(_bookmark: &str) -> Option<PathBuf> {
    None
}
