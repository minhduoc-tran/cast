//! What can be done with a file or folder in the results, and the few
//! things with an app or a command (open it, bookmark it). Enter opens it;
//! ⌘K lists every action (Raycast's and look's action panel), and each also
//! has its own shortcut. Running them is `launcher_view::file_action_run`.

use std::path::{Path, PathBuf};

use cast_config::Language;
use cast_engine::SearchHit;
use cast_indexing::FileEntry;

use crate::extension_strings::ExtensionStrings;
use crate::keycap_hint::KEY_ENTER;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileAction {
    /// In its default app.
    Open,
    /// Another app that can open it (Finder's "Open With").
    OpenWith,
    RevealInFinder,
    CopyPath,
    /// The file itself, to paste into Finder, Mail, Slack…
    CopyFile,
    CopyName,
    /// A terminal window in the folder (the file's own folder for a file).
    OpenInTerminal,
    QuickLook,
    /// Bookmarks it, or not any more (see `bookmark_actions`).
    Bookmark,
    /// Types the name its bookmark is found by.
    NameBookmark,
    /// Asks for a second ⌃X first.
    MoveToTrash,
    /// An installed extension; asks for a second ⌃X first, like the Trash.
    Uninstall,
    /// An update: takes its row away until then.
    RemindInHour,
    RemindTomorrow,
    RemindInThreeDays,
}

impl FileAction {
    /// A file's or folder's, in the order the ⌘K menu lists them.
    pub const ALL: [FileAction; 11] = [
        Self::Open,
        Self::OpenWith,
        Self::RevealInFinder,
        Self::CopyPath,
        Self::CopyFile,
        Self::CopyName,
        Self::OpenInTerminal,
        Self::QuickLook,
        Self::Bookmark,
        Self::NameBookmark,
        Self::MoveToTrash,
    ];

    /// An app's, command's or bookmarked text's (whose Open pastes it).
    const APP_OR_COMMAND: [FileAction; 3] = [Self::Open, Self::Bookmark, Self::NameBookmark];

    const EXTENSION: [FileAction; 4] = [Self::Open, Self::Bookmark, Self::NameBookmark, Self::Uninstall];

    /// An update's, whose Open installs it.
    const UPDATE: [FileAction; 4] = [Self::Open, Self::RemindInHour, Self::RemindTomorrow, Self::RemindInThreeDays];

    /// The ⌘K menu's rows for `hit`; none for what has no menu.
    pub fn rows_for(hit: &SearchHit) -> &'static [FileAction] {
        match hit {
            SearchHit::File(_) => &Self::ALL,
            SearchHit::App(_) if crate::plugin_install::installed_offer(hit).is_some() => &Self::EXTENSION,
            SearchHit::App(_) | SearchHit::Command(_) | SearchHit::Text(_) => &Self::APP_OR_COMMAND,
            SearchHit::Update(_) => &Self::UPDATE,
            SearchHit::Plugin(_) | SearchHit::InstallPlugin(_) | SearchHit::Calculation(_) | SearchHit::Scope(_) | SearchHit::OpenUrl(_) | SearchHit::WebSearch(_) => &[],
        }
    }

    /// Keycaps of its shortcut (see the bindings in `main`); none for Copy Name.
    pub fn keys(self) -> &'static [&'static str] {
        match self {
            Self::Open => &[KEY_ENTER],
            Self::OpenWith => &["⌘", "O"],
            Self::RevealInFinder => &["⌘", KEY_ENTER],
            Self::CopyPath => &["⌘", "⇧", "C"],
            Self::CopyFile => &["⌘", "⇧", "F"],
            Self::CopyName | Self::RemindInHour | Self::RemindTomorrow | Self::RemindInThreeDays => &[],
            Self::OpenInTerminal => &["⌘", "T"],
            Self::QuickLook => &["⌘", "Y"],
            Self::Bookmark => &["⌘", "D"],
            Self::NameBookmark => &["⌘", "⇧", "D"],
            Self::MoveToTrash | Self::Uninstall => &["⌃", "X"],
        }
    }

    pub fn label(self, language: Language) -> &'static str {
        match (self, language) {
            (Self::Open, Language::Vi) => "Mở",
            (Self::Open, Language::En) => "Open",
            (Self::OpenWith, Language::Vi) => "Mở bằng…",
            (Self::OpenWith, Language::En) => "Open With…",
            (Self::RevealInFinder, Language::Vi) => "Hiện trong Finder",
            (Self::RevealInFinder, Language::En) => "Show in Finder",
            (Self::CopyPath, Language::Vi) => "Copy đường dẫn",
            (Self::CopyPath, Language::En) => "Copy Path",
            (Self::CopyFile, Language::Vi) => "Copy tệp",
            (Self::CopyFile, Language::En) => "Copy File",
            (Self::CopyName, Language::Vi) => "Copy tên",
            (Self::CopyName, Language::En) => "Copy Name",
            (Self::OpenInTerminal, Language::Vi) => "Mở trong Terminal",
            (Self::OpenInTerminal, Language::En) => "Open in Terminal",
            (Self::QuickLook, Language::Vi) => "Xem nhanh",
            (Self::QuickLook, Language::En) => "Quick Look",
            (Self::Bookmark, Language::Vi) => "Thêm bookmark",
            (Self::Bookmark, Language::En) => "Bookmark",
            (Self::NameBookmark, Language::Vi) => "Đặt tên bookmark…",
            (Self::NameBookmark, Language::En) => "Name Bookmark…",
            (Self::MoveToTrash, Language::Vi) => "Chuyển vào Thùng rác",
            (Self::MoveToTrash, Language::En) => "Move to Trash",
            (Self::RemindInHour, Language::Vi) => "Nhắc lại sau 1 giờ",
            (Self::RemindInHour, Language::En) => "Remind Me in 1 Hour",
            (Self::RemindTomorrow, Language::Vi) => "Nhắc lại ngày mai",
            (Self::RemindTomorrow, Language::En) => "Remind Me Tomorrow",
            (Self::RemindInThreeDays, Language::Vi) => "Nhắc lại sau 3 ngày",
            (Self::RemindInThreeDays, Language::En) => "Remind Me in 3 Days",
            (Self::Uninstall, language) => ExtensionStrings::for_language(language).uninstall,
        }
    }

    /// A reminder's delay alone, after "Remind me in".
    pub fn delay_label(self, language: Language) -> &'static str {
        match (self, language) {
            (Self::RemindInHour, Language::Vi) => "1 giờ",
            (Self::RemindInHour, Language::En) => "1 hour",
            (Self::RemindTomorrow, Language::Vi) => "1 ngày",
            (Self::RemindTomorrow, Language::En) => "1 day",
            (Self::RemindInThreeDays, Language::Vi) => "3 ngày",
            (Self::RemindInThreeDays, Language::En) => "3 days",
            _ => self.label(language),
        }
    }

    pub fn is_destructive(self) -> bool {
        matches!(self, Self::MoveToTrash | Self::Uninstall)
    }
}

/// An app that can open a file (see `macos_open_with`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenWithApp {
    pub name: String,
    /// The `.app` bundle.
    pub path: PathBuf,
    /// The one a double-click uses.
    pub is_default: bool,
}

/// The open ⌘K menu of the selected file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileActionMenu {
    /// Index into [`FileAction::ALL`].
    pub selected: usize,
    /// What can open the file, default first; read when the menu opens.
    pub apps: Vec<OpenWithApp>,
    /// `Some` while the "Open With" list shows, on this app.
    pub app_selected: Option<usize>,
}

impl FileActionMenu {
    pub fn default_app(&self) -> Option<&OpenWithApp> {
        self.apps.first().filter(|app| app.is_default)
    }

    /// The Open row: "Mở bằng Preview" when the default app is known.
    pub fn open_label(&self, language: Language) -> String {
        match (self.default_app(), language) {
            (Some(app), Language::Vi) => format!("Mở bằng {}", app.name),
            (Some(app), Language::En) => format!("Open with {}", app.name),
            (None, _) => FileAction::Open.label(language).to_owned(),
        }
    }
}

/// The folder a terminal opens in: the folder itself, or the one holding the file.
pub fn terminal_folder(file: &FileEntry) -> &Path {
    if file.is_folder { &file.path } else { file.path.parent().unwrap_or(&file.path) }
}

/// The other texts around file actions.
pub struct FileActionStrings {
    /// The Bookmark row on what is bookmarked already.
    pub remove_bookmark: &'static str,
    pub menu_title: &'static str,
    pub open_with_title: &'static str,
    pub default_app: &'static str,
    pub no_apps: &'static str,
    pub hint_actions: &'static str,
    pub confirm_trash: &'static str,
    pub hud_trashed: &'static str,
    pub hud_trash_failed: &'static str,
    pub hud_terminal_failed: &'static str,
}

impl FileActionStrings {
    pub fn for_language(language: Language) -> &'static Self {
        match language {
            Language::Vi => &VIETNAMESE,
            Language::En => &ENGLISH,
        }
    }
}

const VIETNAMESE: FileActionStrings = FileActionStrings {
    remove_bookmark: "Bỏ bookmark",
    menu_title: "Thao tác",
    open_with_title: "Mở bằng",
    default_app: "mặc định",
    no_apps: "Không có app nào mở được",
    hint_actions: "Thao tác",
    confirm_trash: "Nhấn ⌃X lần nữa để xoá",
    hud_trashed: "Đã chuyển vào Thùng rác",
    hud_trash_failed: "Không chuyển được vào Thùng rác",
    hud_terminal_failed: "Không mở được Terminal (xem [files] terminal trong config)",
};

const ENGLISH: FileActionStrings = FileActionStrings {
    remove_bookmark: "Remove Bookmark",
    menu_title: "Actions",
    open_with_title: "Open With",
    default_app: "default",
    no_apps: "No app can open it",
    hint_actions: "Actions",
    confirm_trash: "Press ⌃X again to trash",
    hud_trashed: "Moved to Trash",
    hud_trash_failed: "Couldn't move it to the Trash",
    hud_terminal_failed: "Couldn't open the terminal (see [files] terminal in the config)",
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn entry(path: &str, is_folder: bool) -> FileEntry {
        FileEntry {
            name: path.rsplit('/').next().unwrap().to_owned(),
            path: PathBuf::from(path),
            is_folder,
            is_package: false,
            size: 0,
            modified: None,
        }
    }

    #[test]
    fn a_terminal_opens_in_the_folder_or_next_to_the_file() {
        assert_eq!(terminal_folder(&entry("/Users/me/project", true)), Path::new("/Users/me/project"));
        assert_eq!(terminal_folder(&entry("/Users/me/project/notes.md", false)), Path::new("/Users/me/project"));
    }

    #[test]
    fn the_open_row_names_the_default_app() {
        let app = |name: &str, is_default| OpenWithApp { name: name.into(), path: PathBuf::from("/A.app"), is_default };
        let menu = FileActionMenu { selected: 0, apps: vec![app("Preview", true), app("Xcode", false)], app_selected: None };
        assert_eq!(menu.open_label(Language::Vi), "Mở bằng Preview");
        let no_default = FileActionMenu { apps: vec![app("Xcode", false)], ..menu };
        assert_eq!(no_default.open_label(Language::En), "Open");
    }

    #[test]
    fn every_action_has_a_name_in_both_languages() {
        for action in FileAction::ALL {
            assert!(!action.label(Language::Vi).is_empty() && !action.label(Language::En).is_empty());
        }
        assert_eq!(FileAction::ALL.iter().filter(|action| action.is_destructive()).count(), 1);
    }
}
