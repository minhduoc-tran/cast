//! Settings → Files: adding a folder through the system picker (checked as
//! look does: a folder, not a system root, not overlapping one already
//! scanned), removing one, and the scan depth. Each change is saved and
//! starts a new scan at once.
//!
//! A picked folder is stored with a macOS bookmark, so it is still found
//! after a rename or a move (see `macos_folder_bookmark`).

use std::path::Path;

use cast_config::{FILE_SCAN_DEPTHS, ScanFolder};
use cast_indexing::{FolderProblem, check_new_folder, default_roots, expand_home, tilde_path};
use gpui::{Context, PathPromptOptions, Window};

use super::LauncherView;
use crate::file_search_strings::FileSearchStrings;
use crate::settings_files_tab::{FileScanStatus, FolderList};
use crate::settings_panel::SettingsNotice;

impl LauncherView {
    pub(crate) fn file_scan_status(&self) -> FileScanStatus<'_> {
        FileScanStatus {
            file_count: self.engine.file_count(),
            is_scanning: self.is_scanning_files,
            has_scanned: self.files_scanned_at.is_some(),
            unreadable_roots: &self.unreadable_file_roots,
            missing_folders: &self.missing_file_folders,
        }
    }

    /// "Add…": the system folder picker, then `add_scan_folder`.
    pub(crate) fn pick_scan_folder(&mut self, list: FolderList, window: &mut Window, cx: &mut Context<Self>) {
        let prompt = FileSearchStrings::for_language(self.settings.language).picker_prompt;
        let options = PathPromptOptions { files: false, directories: true, multiple: false, prompt: Some(prompt.into()) };
        let picked = cx.prompt_for_paths(options);
        self.is_picking_folder = true;
        // The picker is a normal-level panel: under the floating launcher.
        #[cfg(target_os = "macos")]
        let _ = crate::macos_native_window::set_floating(window, false);
        cx.spawn_in(window, async move |this, cx| {
            let folder = picked.await.ok().and_then(Result::ok).flatten().and_then(|paths| paths.into_iter().next());
            let _ = this.update_in(cx, |this, window, cx| {
                this.is_picking_folder = false;
                #[cfg(target_os = "macos")]
                let _ = crate::macos_native_window::set_floating(window, true);
                // The picker took the focus; bring the launcher back in front.
                cx.activate(true);
                window.activate();
                window.focus(&this.settings_focus, cx);
                if let Some(folder) = folder {
                    this.add_scan_folder(list, &folder, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn add_scan_folder(&mut self, list: FolderList, folder: &Path, cx: &mut Context<Self>) {
        let checked = match list {
            FolderList::Extra => {
                let mut scanned = default_roots();
                scanned.extend(self.settings.files.extra_paths().iter().filter_map(|path| expand_home(path)));
                check_new_folder(folder, &scanned)
            }
            FolderList::Skipped if !folder.is_dir() => Err(FolderProblem::NotAFolder),
            FolderList::Skipped => Ok(()),
        };
        if let Err(problem) = checked {
            self.settings_notice = Some(SettingsNotice::FolderRefused(problem));
            return;
        }
        let path = tilde_path(folder);
        let folders = self.folder_list_mut(list);
        if folders.iter().any(|existing| existing.path == path) {
            return;
        }
        folders.push(ScanFolder::new(path, folder_bookmark(folder)));
        folders.sort_by_key(|folder| folder.path.to_lowercase());
        self.after_file_settings_change(cx);
    }

    pub(crate) fn remove_scan_folder(&mut self, list: FolderList, index: usize, cx: &mut Context<Self>) {
        let folders = self.folder_list_mut(list);
        if index < folders.len() {
            folders.remove(index);
            self.after_file_settings_change(cx);
        }
    }

    pub(crate) fn set_file_scan_depth(&mut self, depth: usize, cx: &mut Context<Self>) {
        let depth = depth.clamp(*FILE_SCAN_DEPTHS.start(), *FILE_SCAN_DEPTHS.end());
        if self.settings.files.scan_depth() != depth {
            self.settings.files.depth = depth;
            self.after_file_settings_change(cx);
        }
    }

    fn folder_list_mut(&mut self, list: FolderList) -> &mut Vec<ScanFolder> {
        match list {
            FolderList::Extra => &mut self.settings.files.extra_folders,
            FolderList::Skipped => &mut self.settings.files.skipped_folders,
        }
    }

    fn after_file_settings_change(&mut self, cx: &mut Context<Self>) {
        self.settings_notice = None;
        self.persist_settings();
        self.start_file_scan(cx);
        cx.notify();
    }
}

#[cfg(target_os = "macos")]
fn folder_bookmark(folder: &Path) -> Option<String> {
    crate::macos_folder_bookmark::create_bookmark(folder)
}

#[cfg(not(target_os = "macos"))]
fn folder_bookmark(_folder: &Path) -> Option<String> {
    None
}
