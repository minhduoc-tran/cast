//! Text about updating Cast per language: the menu bar row and the HUD
//! messages. `{v}` is replaced by the version.

use cast_config::Language;

pub struct AppUpdateStrings {
    /// The menu bar row.
    pub menu_check: &'static str,
    pub menu_update: &'static str,
    pub menu_installing: &'static str,
    /// HUD.
    pub checking: &'static str,
    pub up_to_date: &'static str,
    pub check_failed: &'static str,
    pub downloading: &'static str,
    pub install_failed: &'static str,
    pub reopen_needed: &'static str,
}

impl AppUpdateStrings {
    pub fn for_language(language: Language) -> &'static Self {
        match language {
            Language::Vi => &VIETNAMESE,
            Language::En => &ENGLISH,
        }
    }
}

/// `template` with `{v}` replaced by `version`.
pub fn with_version(template: &str, version: &str) -> String {
    template.replace("{v}", version)
}

const ENGLISH: AppUpdateStrings = AppUpdateStrings {
    menu_check: "Check for Updates…",
    menu_update: "Update to Cast {v}…",
    menu_installing: "Updating Cast…",
    checking: "Checking for updates…",
    up_to_date: "Cast {v} is the latest",
    check_failed: "Couldn't check for updates",
    downloading: "Downloading Cast {v}…",
    install_failed: "Couldn't update Cast · try brew upgrade --cask cast",
    reopen_needed: "Cast updated · quit and open it again",
};

const VIETNAMESE: AppUpdateStrings = AppUpdateStrings {
    menu_check: "Kiểm tra cập nhật…",
    menu_update: "Cập nhật lên Cast {v}…",
    menu_installing: "Đang cập nhật Cast…",
    checking: "Đang kiểm tra cập nhật…",
    up_to_date: "Cast {v} là bản mới nhất",
    check_failed: "Không kiểm tra được cập nhật",
    downloading: "Đang tải Cast {v}…",
    install_failed: "Không cập nhật được Cast · thử brew upgrade --cask cast",
    reopen_needed: "Đã cập nhật Cast · thoát rồi mở lại nhé",
};
