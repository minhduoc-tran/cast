//! Clipboard history text per language (kept apart from `ui_strings`, which
//! is long enough already).

use std::time::Duration;

use cast_config::Language;

pub struct ClipboardStrings {
    pub placeholder: &'static str,
    pub empty: &'static str,
    pub no_match: &'static str,
    pub kind_text: &'static str,
    pub kind_image: &'static str,
    pub detail_kind: &'static str,
    pub detail_source: &'static str,
    pub detail_copied: &'static str,
    pub detail_size: &'static str,
    pub detail_length: &'static str,
    pub unknown_source: &'static str,
    pub hint_paste: &'static str,
    pub hint_copy: &'static str,
    pub hint_delete: &'static str,
    /// ⌘K: the footer hint and the menu's badge.
    pub hint_actions: &'static str,
    pub delete_all: &'static str,
    /// Delete All after its first press.
    pub confirm_delete_all: &'static str,
    pub hud_copied: &'static str,
    pub hud_needs_accessibility: &'static str,
    pub hud_secure_input: &'static str,
    pub settings_hotkey: &'static str,
    pub settings_hotkey_none: &'static str,
    pub settings_hotkey_recording: &'static str,
    pub language: Language,
}

impl ClipboardStrings {
    pub fn for_language(language: Language) -> &'static Self {
        match language {
            Language::Vi => &VIETNAMESE,
            Language::En => &ENGLISH,
        }
    }

    /// Row title of an image clip: "Ảnh 1920×1080".
    pub fn image_title(&self, width: u32, height: u32) -> String {
        format!("{} {width}×{height}", self.kind_image)
    }

    /// "1.234 ký tự · 5 dòng" / "1,234 characters · 5 lines".
    pub fn text_length(&self, chars: usize, lines: usize) -> String {
        match self.language {
            Language::Vi => format!("{} ký tự · {lines} dòng", group_thousands(chars, '.')),
            Language::En => {
                let lines_word = if lines == 1 { "line" } else { "lines" };
                format!("{} characters · {lines} {lines_word}", group_thousands(chars, ','))
            }
        }
    }

    /// How long ago a clip was copied: "vừa xong", "5 phút", "2 giờ", "3 ngày".
    pub fn ago(&self, elapsed: Duration) -> String {
        let minutes = elapsed.as_secs() / 60;
        let (hours, days) = (minutes / 60, minutes / (60 * 24));
        match (self.language, minutes, hours, days) {
            (Language::Vi, 0, _, _) => "vừa xong".into(),
            (Language::Vi, m, 0, _) => format!("{m} phút trước"),
            (Language::Vi, _, h, 0) => format!("{h} giờ trước"),
            (Language::Vi, _, _, d) => format!("{d} ngày trước"),
            (Language::En, 0, _, _) => "just now".into(),
            (Language::En, m, 0, _) => format!("{m} min ago"),
            (Language::En, _, h, 0) => format!("{h} h ago"),
            (Language::En, _, _, d) => format!("{d} d ago"),
        }
    }
}

fn group_thousands(value: usize, separator: char) -> String {
    let digits = value.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(separator);
        }
        grouped.push(digit);
    }
    grouped
}

const VIETNAMESE: ClipboardStrings = ClipboardStrings {
    placeholder: "Tìm trong clipboard…",
    empty: "Chưa có gì. Copy thứ gì đó rồi quay lại nhé.",
    no_match: "Không có clip nào khớp",
    kind_text: "Văn bản",
    kind_image: "Ảnh",
    detail_kind: "Loại",
    detail_source: "Copy từ",
    detail_copied: "Thời gian",
    detail_size: "Kích thước",
    detail_length: "Độ dài",
    unknown_source: "—",
    hint_paste: "Dán",
    hint_copy: "Copy",
    hint_delete: "Xoá",
    hint_actions: "Thao tác",
    delete_all: "Xoá tất cả",
    confirm_delete_all: "Nhấn lần nữa để xoá tất cả",
    hud_copied: "Đã copy",
    hud_needs_accessibility: "Đã copy · cấp quyền Trợ năng cho cast để tự dán",
    hud_secure_input: "Đã copy · ô mật khẩu đang chặn dán tự động",
    settings_hotkey: "Phím tắt clipboard",
    settings_hotkey_none: "Không có",
    settings_hotkey_recording: "Nhấn tổ hợp phím mới… (Esc huỷ, ⌫ tắt)",
    language: Language::Vi,
};

const ENGLISH: ClipboardStrings = ClipboardStrings {
    placeholder: "Search the clipboard…",
    empty: "Nothing yet. Copy something and come back.",
    no_match: "No matching clip",
    kind_text: "Text",
    kind_image: "Image",
    detail_kind: "Kind",
    detail_source: "Copied from",
    detail_copied: "Copied",
    detail_size: "Size",
    detail_length: "Length",
    unknown_source: "—",
    hint_paste: "Paste",
    hint_copy: "Copy",
    hint_delete: "Delete",
    hint_actions: "Actions",
    delete_all: "Delete All",
    confirm_delete_all: "Press again to delete all",
    hud_copied: "Copied",
    hud_needs_accessibility: "Copied · allow cast in Accessibility to paste",
    hud_secure_input: "Copied · a password field is blocking paste",
    settings_hotkey: "Clipboard hotkey",
    settings_hotkey_none: "None",
    settings_hotkey_recording: "Press the new shortcut… (Esc cancels, ⌫ turns off)",
    language: Language::En,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ago_picks_the_largest_whole_unit() {
        let vi = ClipboardStrings::for_language(Language::Vi);
        assert_eq!(vi.ago(Duration::from_secs(30)), "vừa xong");
        assert_eq!(vi.ago(Duration::from_secs(5 * 60)), "5 phút trước");
        assert_eq!(vi.ago(Duration::from_secs(3 * 3600 + 59)), "3 giờ trước");
        let en = ClipboardStrings::for_language(Language::En);
        assert_eq!(en.ago(Duration::from_secs(2 * 86400)), "2 d ago");
    }

    #[test]
    fn lengths_group_thousands_per_language() {
        assert_eq!(ClipboardStrings::for_language(Language::Vi).text_length(1234, 5), "1.234 ký tự · 5 dòng");
        assert_eq!(ClipboardStrings::for_language(Language::En).text_length(1234567, 1), "1,234,567 characters · 1 line");
        assert_eq!(group_thousands(999, ','), "999");
    }
}
