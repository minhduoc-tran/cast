//! Text about updates per language: the menu bar row, the HUD messages and
//! the update rows. `{v}` is replaced by the version.

use cast_config::Language;

use crate::update_detail_view::Impact;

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
    pub reminder_not_saved: &'static str,
    /// The update rows: ⌘K's hint, and their detail panel.
    pub later: &'static str,
    impacts: [&'static str; 3],
    pub whats_new: &'static str,
    pub no_notes: &'static str,
    pub release_page: &'static str,
    pub detail_size: &'static str,
    pub detail_then: &'static str,
    /// Cast's own update, over the whole card.
    pub cast_ready: &'static str,
    pub remind_in: &'static str,
    pub then_cast_reopens: &'static str,
    pub then_extension_closes: &'static str,
}

impl AppUpdateStrings {
    pub fn for_language(language: Language) -> &'static Self {
        match language {
            Language::Vi => &VIETNAMESE,
            Language::En => &ENGLISH,
        }
    }

    pub fn impact(&self, impact: Impact) -> &'static str {
        self.impacts[impact as usize]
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
    up_to_date: "Cast {v} and your extensions are up to date",
    check_failed: "Couldn't check for updates",
    downloading: "Downloading Cast {v}…",
    install_failed: "Couldn't update Cast · try brew upgrade --cask cast",
    reopen_needed: "Cast updated · quit and open it again",
    reminder_not_saved: "Hidden until Cast restarts",
    later: "Later",
    impacts: ["PATCH", "MINOR UPDATE", "MAJOR UPDATE"],
    whats_new: "What’s New",
    no_notes: "No release notes for this version.",
    release_page: "Details ↗",
    detail_size: "Download",
    detail_then: "After updating",
    cast_ready: "Cast {v} is here",
    remind_in: "Remind me in",
    then_cast_reopens: "Cast reopens by itself. Your settings and notes stay.",
    then_extension_closes: "Closes if running",
};

const VIETNAMESE: AppUpdateStrings = AppUpdateStrings {
    menu_check: "Kiểm tra cập nhật…",
    menu_update: "Cập nhật lên Cast {v}…",
    menu_installing: "Đang cập nhật Cast…",
    checking: "Đang kiểm tra cập nhật…",
    up_to_date: "Cast {v} và các tiện ích đều đã cập nhật",
    check_failed: "Không kiểm tra được cập nhật",
    downloading: "Đang tải Cast {v}…",
    install_failed: "Không cập nhật được Cast · thử brew upgrade --cask cast",
    reopen_needed: "Đã cập nhật Cast · thoát rồi mở lại nhé",
    reminder_not_saved: "Ẩn tới khi mở lại Cast",
    later: "Để sau",
    impacts: ["BẢN VÁ", "BẢN NHỎ", "BẢN LỚN"],
    whats_new: "Có gì mới",
    no_notes: "Phiên bản này chưa có ghi chú thay đổi.",
    release_page: "Chi tiết ↗",
    detail_size: "Tải về",
    detail_then: "Khi cập nhật",
    cast_ready: "Đã có Cast {v}",
    remind_in: "Nhắc lại sau",
    then_cast_reopens: "Cast tự mở lại. Cài đặt và ghi chú vẫn còn.",
    then_extension_closes: "Đóng nếu đang chạy",
};
