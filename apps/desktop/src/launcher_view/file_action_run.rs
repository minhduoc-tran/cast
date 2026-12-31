//! Running a file action (see `file_actions`) on the selected file or
//! folder (or app or command, for the few that apply), from its shortcut or
//! from the ⌘K menu, and the menu itself: opening, moving through it and its
//! "Open With" list, closing.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use gpui::{Context, Window};

use super::LauncherView;
use super::home_actions::ARM_TIMEOUT;
use crate::app_launcher::{open_path, open_with, reveal_in_finder};
use crate::file_actions::{FileAction, FileActionMenu, FileActionStrings, OpenWithApp, terminal_folder};

impl LauncherView {
    /// ⌘K: shows (or hides) the actions of the selected row in the right card.
    pub(super) fn toggle_file_action_menu(&mut self, cx: &mut Context<Self>) {
        if self.file_action_menu.take().is_none() {
            self.file_action_menu = self.new_file_action_menu();
        }
        cx.notify();
    }

    /// For a file, reads which apps can open it (Launch Services). None in
    /// `Manage Aliases`, or on a row without actions (an answer, a prefix).
    fn new_file_action_menu(&self) -> Option<FileActionMenu> {
        let hit = self.selected_hit_to_name().filter(|_| !self.is_alias_mode())?;
        if FileAction::rows_for(&hit).is_empty() {
            return None;
        }
        let apps = hit.as_file().map(|file| apps_to_open(&file.path)).unwrap_or_default();
        // Cast's own update shows its Update button anyway: start on the first reminder.
        let selected = usize::from(self.cast_update().is_some());
        Some(FileActionMenu { selected, apps, app_selected: None })
    }

    /// The open menu's rows, for the selected row.
    fn file_action_rows(&self) -> &'static [FileAction] {
        self.results.get(self.selected_index).map(FileAction::rows_for).unwrap_or_default()
    }

    pub(super) fn close_file_action_menu(&mut self, cx: &mut Context<Self>) {
        if self.file_action_menu.take().is_some() {
            cx.notify();
        }
    }

    /// Esc in the menu: from the "Open With" list back to the actions, or
    /// closes it. `true` if it took the key.
    pub(super) fn back_out_of_file_action_menu(&mut self, cx: &mut Context<Self>) -> bool {
        match &mut self.file_action_menu {
            Some(menu) if menu.app_selected.is_some() => menu.app_selected = None,
            Some(_) => self.file_action_menu = None,
            None => return false,
        }
        cx.notify();
        true
    }

    /// ↑↓ while the menu is open: `true` if it took the key.
    pub(super) fn move_in_file_action_menu(&mut self, delta: isize, cx: &mut Context<Self>) -> bool {
        let row_count = self.file_action_rows().len();
        let Some(menu) = &mut self.file_action_menu else {
            return false;
        };
        let step = |index: usize, count: usize| (index as isize + delta).rem_euclid(count.max(1) as isize) as usize;
        match menu.app_selected {
            Some(app) => menu.app_selected = Some(step(app, menu.apps.len())),
            None => menu.selected = step(menu.selected, row_count),
        }
        cx.notify();
        true
    }

    /// Enter while the menu is open: `true` if it took the key.
    pub(super) fn run_file_action_from_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(menu) = &self.file_action_menu else {
            return false;
        };
        match menu.app_selected {
            Some(index) => {
                if let Some(app) = menu.apps.get(index).cloned() {
                    self.open_selected_file_with(&app, window, cx);
                }
            }
            None => {
                if let Some(&action) = self.file_action_rows().get(menu.selected) {
                    self.run_file_action(action, window, cx);
                }
            }
        }
        true
    }

    /// "Open With…" (⌘O): the list of apps, in the menu.
    fn show_open_with_list(&mut self, cx: &mut Context<Self>) {
        if self.file_action_menu.is_none() {
            self.file_action_menu = self.new_file_action_menu();
        }
        if let Some(menu) = &mut self.file_action_menu {
            menu.selected = FileAction::ALL.iter().position(|&action| action == FileAction::OpenWith).unwrap_or(0);
            menu.app_selected = Some(0);
        }
        cx.notify();
    }

    fn open_selected_file_with(&mut self, app: &OpenWithApp, window: &mut Window, cx: &mut Context<Self>) {
        let Some(file) = self.selected_file().cloned() else {
            return;
        };
        self.close_file_action_menu(cx);
        let opened = open_with(&file.path, &app.path);
        self.after_opening_file(file, opened, window, cx);
    }

    /// A file action's own shortcut: only on a file, never under Settings.
    pub(super) fn run_file_action_key(&mut self, action: FileAction, window: &mut Window, cx: &mut Context<Self>) {
        // Not while its bookmark name is typed: the keys belong to the edit.
        if !self.is_settings_open && self.name_edit.is_none() && self.selected_file().is_some() {
            self.run_file_action(action, window, cx);
        }
    }

    pub(super) fn run_file_action(&mut self, action: FileAction, window: &mut Window, cx: &mut Context<Self>) {
        // Any row's: an app's, a command's as well as a file's.
        match action {
            FileAction::Bookmark => {
                self.close_file_action_menu(cx);
                return self.toggle_selected_bookmark(window, cx);
            }
            FileAction::NameBookmark => {
                self.close_file_action_menu(cx);
                return self.start_bookmark_rename(cx);
            }
            FileAction::RemindInHour => return self.remind_later(1, window, cx),
            FileAction::RemindTomorrow => return self.remind_later(24, window, cx),
            FileAction::RemindInThreeDays => return self.remind_later(72, window, cx),
            FileAction::Uninstall => return self.uninstall_selected_extension(window, cx),
            // An app or a command: as Enter, now that the menu is closed.
            FileAction::Open if self.selected_file().is_none() => {
                self.close_file_action_menu(cx);
                return self.launch_selected(window, cx);
            }
            _ => {}
        }
        let Some(file) = self.selected_file().cloned() else {
            return;
        };
        // Deleted or renamed since the scan: drop the row, look again.
        if !file.path.exists() {
            self.forget_selected_file(cx);
            return;
        }
        if action == FileAction::OpenWith {
            return self.show_open_with_list(cx);
        }
        if action != FileAction::MoveToTrash {
            self.close_file_action_menu(cx);
        }
        let strings = FileActionStrings::for_language(self.settings.language);
        match action {
            FileAction::Open => {
                let opened = open_path(&file.path);
                self.after_opening_file(file, opened, window, cx);
            }
            FileAction::OpenWith => {}
            FileAction::RevealInFinder => self.hide_after(reveal_in_finder(&file.path), &file.path, window, cx),
            FileAction::CopyPath => {
                self.put_text_then_paste(&file.path.to_string_lossy(), false, window, cx);
            }
            FileAction::CopyName => {
                self.put_text_then_paste(&file.name, false, window, cx);
            }
            FileAction::CopyFile => self.copy_file(&file.path, window, cx),
            FileAction::OpenInTerminal => {
                let terminal = self.settings.files.terminal_app().to_owned();
                let folder = terminal_folder(&file).to_path_buf();
                self.hide_launcher(window, cx);
                let opened = cx.background_executor().spawn(async move { open_in_terminal(&terminal, &folder) });
                cx.spawn(async move |this, cx| {
                    if !opened.await {
                        let _ = this.update(cx, |this, cx| this.show_hud(strings.hud_terminal_failed, cx));
                    }
                })
                .detach();
            }
            FileAction::QuickLook => {
                // `qlmanage -p` shows the same preview panel as Space in Finder.
                let spawned = Command::new("/usr/bin/qlmanage")
                    .arg("-p")
                    .arg(&file.path)
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn();
                match spawned {
                    Ok(mut child) => {
                        std::thread::spawn(move || {
                            let _ = child.wait();
                        });
                        self.hide_launcher(window, cx);
                    }
                    Err(error) => eprintln!("cast: quick look: {error}"),
                }
            }
            FileAction::MoveToTrash => self.trash_selected_file(file.path, cx),
            FileAction::Bookmark
            | FileAction::NameBookmark
            | FileAction::Uninstall
            | FileAction::RemindInHour
            | FileAction::RemindTomorrow
            | FileAction::RemindInThreeDays => {}
        }
    }

    /// ⌃X on a file: the first press arms, a second (separate) press within
    /// `ARM_TIMEOUT` moves it to the Trash.
    fn trash_selected_file(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if !self.confirm_removal(&path, cx) {
            return;
        }
        self.close_file_action_menu(cx);
        let strings = FileActionStrings::for_language(self.settings.language);
        match move_to_trash(&path) {
            Ok(()) => {
                self.forget_selected_file(cx);
                self.show_hud(strings.hud_trashed, cx);
            }
            Err(error) => {
                eprintln!("cast: move {} to the Trash: {error}", path.display());
                self.show_hud(strings.hud_trash_failed, cx);
            }
        }
    }

    /// `true` on the second press for `path` within `ARM_TIMEOUT`; the first
    /// one arms it. Shared by files and extensions.
    pub(super) fn confirm_removal(&mut self, path: &Path, cx: &mut Context<Self>) -> bool {
        let is_confirming = self.armed_trash.as_deref() == Some(path) && self.trash_key_released_since_arm;
        self.disarm_command();
        if is_confirming {
            return true;
        }
        self.armed_trash = Some(path.to_path_buf());
        self.trash_key_released_since_arm = false;
        cx.notify();
        self._disarm_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ARM_TIMEOUT).await;
            let _ = this.update(cx, |this, cx| {
                this.armed_trash = None;
                cx.notify();
            });
        }));
        false
    }

    /// The selected row is gone from disk: drop it and scan again.
    fn forget_selected_file(&mut self, cx: &mut Context<Self>) {
        if self.selected_index < self.results.len() {
            self.results.remove(self.selected_index);
        }
        self.selected_index = self.selected_index.min(self.results.len().saturating_sub(1));
        self.start_file_scan(cx);
        cx.notify();
    }

    pub(super) fn hide_after(
        &mut self,
        opened: std::io::Result<()>,
        path: &Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match opened {
            Ok(()) => self.hide_launcher(window, cx),
            Err(error) => eprintln!("cast: could not open {}: {error}", path.display()),
        }
    }

    #[cfg(target_os = "macos")]
    fn copy_file(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        // A copy made in the last moments would be overwritten unrecorded.
        self.read_pasteboard(cx);
        match crate::macos_file_operations::copy_file_to_pasteboard(path) {
            Some(count) => {
                self.last_pasteboard_change = Some(count);
                self.paste_or_announce_copy(false, window, cx);
            }
            None => eprintln!("cast: could not put {} on the pasteboard", path.display()),
        }
    }

    #[cfg(not(target_os = "macos"))]
    fn copy_file(&mut self, _path: &Path, _window: &mut Window, _cx: &mut Context<Self>) {}
}

/// `open -a <terminal> <folder>`: a new terminal window there. Waits for
/// `open` (off the main thread) to learn whether the app exists.
fn open_in_terminal(terminal: &str, folder: &Path) -> bool {
    let status = Command::new("/usr/bin/open").arg("-a").arg(terminal).arg(folder).stderr(Stdio::null()).status();
    match status {
        Ok(status) if status.success() => true,
        Ok(status) => {
            eprintln!("cast: open -a {terminal} {}: {status}", folder.display());
            false
        }
        Err(error) => {
            eprintln!("cast: open -a {terminal}: {error}");
            false
        }
    }
}

#[cfg(target_os = "macos")]
fn move_to_trash(path: &Path) -> Result<(), String> {
    crate::macos_file_operations::move_to_trash(path)
}

#[cfg(not(target_os = "macos"))]
fn move_to_trash(_path: &Path) -> Result<(), String> {
    Err("moving to the Trash is macOS-only for now".into())
}

#[cfg(target_os = "macos")]
fn apps_to_open(path: &Path) -> Vec<OpenWithApp> {
    crate::macos_open_with::apps_to_open(path)
}

#[cfg(not(target_os = "macos"))]
fn apps_to_open(_path: &Path) -> Vec<OpenWithApp> {
    Vec::new()
}
