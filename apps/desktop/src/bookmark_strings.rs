//! Text for bookmarks per language: the chip and placeholder while a name
//! is typed, the detail card's line, and the HUD after ⌘D.

use cast_config::Language;

pub struct BookmarkStrings {
    /// The chip while a name is typed: "Bookmark · Safari".
    pub chip: &'static str,
    pub placeholder: &'static str,
    /// The detail card's row, and its value for one without a name.
    pub detail_label: &'static str,
    pub detail_unnamed: &'static str,
    pub hud_added: &'static str,
    pub hud_removed: &'static str,
    pub hud_failed: &'static str,
    /// `@bookmark` with none saved yet.
    pub empty: &'static str,
    /// The detail card's badge on a bookmarked text.
    pub badge_text: &'static str,
    /// ⌘D on a copied image: only text can be bookmarked.
    pub hud_text_only: &'static str,
}

impl BookmarkStrings {
    pub fn for_language(language: Language) -> &'static Self {
        match language {
            Language::Vi => &VIETNAMESE,
            Language::En => &ENGLISH,
        }
    }
}

const ENGLISH: BookmarkStrings = BookmarkStrings {
    chip: "Bookmark",
    placeholder: "Name to find it by, Enter to save (empty keeps its own name)",
    detail_label: "Bookmark",
    detail_unnamed: "Yes · ⌘⇧D to name it",
    hud_added: "Bookmarked",
    hud_removed: "Bookmark removed",
    hud_failed: "Could not save the bookmark",
    empty: "No bookmarks yet · ⌘D on any app, command, file or copied text adds one",
    badge_text: "TEXT",
    hud_text_only: "Only copied text can be bookmarked",
};

const VIETNAMESE: BookmarkStrings = BookmarkStrings {
    chip: "Bookmark",
    placeholder: "Tên gợi nhớ, Enter để lưu (để trống là dùng tên gốc)",
    detail_label: "Bookmark",
    detail_unnamed: "Có · ⌘⇧D để đặt tên",
    hud_added: "Đã thêm bookmark",
    hud_removed: "Đã bỏ bookmark",
    hud_failed: "Không lưu được bookmark",
    empty: "Chưa có bookmark · ⌘D trên app, lệnh, tệp hay đoạn đã copy để thêm",
    badge_text: "VĂN BẢN",
    hud_text_only: "Chỉ bookmark được đoạn chữ, chưa được ảnh",
};
