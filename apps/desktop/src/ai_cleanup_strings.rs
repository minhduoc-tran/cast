//! The words of the AI clean-up review window (see `ai_cleanup_window`), in English and Vietnamese.

use cast_config::Language;
use cast_system::AiJunkKind;

pub struct AiCleanupStrings {
    pub title: &'static str,
    pub ready: &'static str,
    pub ready_detail: &'static str,
    pub scan: &'static str,
    pub scan_again: &'static str,
    pub scanning: &'static str,
    pub cleaning: &'static str,
    pub failed: &'static str,
    pub nothing_found: &'static str,
    pub nothing_found_detail: &'static str,
    pub review_hint: &'static str,
    pub select_all: &'static str,
    pub select_none: &'static str,
    pub cancel: &'static str,
    pub close: &'static str,
    pub clean: &'static str,
    pub keys_hint: &'static str,
    tmp: &'static str,
    cache: &'static str,
    process: &'static str,
    running: &'static str,
    unchanged: &'static str,
    item: &'static str,
    items: &'static str,
}

const EN: AiCleanupStrings = AiCleanupStrings {
    title: "Clean Up AI Leftovers",
    ready: "Look for what AI tools left behind",
    ready_detail: "Temporary files AI sessions and tests left, caches they download again, MCP and dev servers left running. Nothing is removed until you review the list.",
    scan: "Scan",
    scan_again: "Scan again",
    scanning: "Looking for what AI tools left behind…",
    cleaning: "Cleaning…",
    failed: "Couldn't look for leftovers",
    nothing_found: "Nothing to clean",
    nothing_found_detail: "No old AI scratch, cache or stray server on this Mac.",
    review_hint: "Untick anything you want to keep. Nothing is removed until you press Clean.",
    select_all: "Select all",
    select_none: "Select none",
    cancel: "Cancel",
    close: "Close",
    clean: "Clean",
    keys_hint: "↑↓ move · Space tick · Enter clean · Esc cancel",
    tmp: "Temporary files (/tmp, $TMPDIR)",
    cache: "Caches (downloaded again when needed)",
    process: "Servers left running",
    running: "running",
    unchanged: "untouched",
    item: "item",
    items: "items",
};

const VI: AiCleanupStrings = AiCleanupStrings {
    title: "Dọn rác AI",
    ready: "Quét những gì AI để lại",
    ready_detail: "File tạm phiên AI và test để lại, cache tải lại được, MCP và dev server chạy sót. Chưa xoá gì cho tới khi anh xem danh sách.",
    scan: "Quét",
    scan_again: "Quét lại",
    scanning: "Đang quét những gì AI để lại…",
    cleaning: "Đang dọn…",
    failed: "Không quét được",
    nothing_found: "Không có gì để dọn",
    nothing_found_detail: "Không còn file tạm, cache cũ hay tiến trình chạy sót nào của AI.",
    review_hint: "Bỏ chọn những gì muốn giữ. Chưa xoá gì cho tới khi bấm Dọn.",
    select_all: "Chọn hết",
    select_none: "Bỏ chọn hết",
    cancel: "Huỷ",
    close: "Đóng",
    clean: "Dọn",
    keys_hint: "↑↓ di chuyển · Space chọn · Enter dọn · Esc huỷ",
    tmp: "File tạm (/tmp, $TMPDIR)",
    cache: "Cache (tải lại được khi cần)",
    process: "Tiến trình chạy sót",
    running: "chạy",
    unchanged: "không đổi",
    item: "mục",
    items: "mục",
};

impl AiCleanupStrings {
    pub fn for_language(language: Language) -> &'static Self {
        match language {
            Language::Vi => &VI,
            Language::En => &EN,
        }
    }

    pub fn kind(&self, kind: AiJunkKind) -> &'static str {
        match kind {
            AiJunkKind::TmpScratch => self.tmp,
            AiJunkKind::Cache => self.cache,
            AiJunkKind::Process => self.process,
        }
    }

    /// "running 3d" for a process, "untouched 12d" for a file.
    pub fn age(&self, kind: AiJunkKind, idle: std::time::Duration) -> String {
        let verb = if kind == AiJunkKind::Process { self.running } else { self.unchanged };
        format!("{verb} {}", short_duration(idle))
    }

    /// "item" or "items".
    pub fn items_word(&self, count: usize) -> &'static str {
        if count == 1 { self.item } else { self.items }
    }

    /// "Clean 3 items · 140 MB" (the size left out when it is only processes).
    pub fn clean_button(&self, count: usize, size: Option<String>) -> String {
        let items = self.items_word(count);
        match size {
            Some(size) => format!("{} {count} {items} · {size}", self.clean),
            None => format!("{} {count} {items}", self.clean),
        }
    }
}

/// The largest whole unit: "45m", "5h", "12d".
fn short_duration(duration: std::time::Duration) -> String {
    let minutes = duration.as_secs() / 60;
    match minutes {
        0..60 => format!("{minutes}m"),
        60..1440 => format!("{}h", minutes / 60),
        _ => format!("{}d", minutes / 1440),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn ages_use_the_largest_whole_unit() {
        assert_eq!(short_duration(Duration::from_secs(59)), "0m");
        assert_eq!(short_duration(Duration::from_secs(2 * 3600 + 5)), "2h");
        assert_eq!(short_duration(Duration::from_secs(3 * 86_400)), "3d");
        assert_eq!(EN.age(AiJunkKind::Process, Duration::from_secs(7200)), "running 2h");
    }

    #[test]
    fn the_clean_button_counts_what_is_ticked() {
        assert_eq!(VI.clean_button(3, Some("140 MB".into())), "Dọn 3 mục · 140 MB");
        assert_eq!(EN.clean_button(1, None), "Clean 1 item");
    }
}
