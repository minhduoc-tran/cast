//! Text for aliases per language: the chip and placeholder while one is
//! typed, the alias line in the detail card, and `Manage Aliases`.

use cast_config::Language;

pub struct AliasStrings {
    /// The chip while an alias is typed: "Alias · Safari".
    pub chip: &'static str,
    pub placeholder: &'static str,
    /// The detail card's row, and its value when there is none.
    pub detail_label: &'static str,
    pub detail_none: &'static str,
    /// The same in `Manage Aliases`, where Enter adds one.
    pub detail_none_in_manager: &'static str,
    /// `Manage Aliases`: the search bar's placeholder, and the footer's
    /// Enter and ⌃X.
    pub manager_placeholder: &'static str,
    pub hint_set: &'static str,
    pub hint_remove: &'static str,
    /// The footer's Enter and Esc while one is typed.
    pub hint_save: &'static str,
    pub hint_cancel: &'static str,
}

impl AliasStrings {
    pub fn for_language(language: Language) -> &'static Self {
        match language {
            Language::Vi => &VIETNAMESE,
            Language::En => &ENGLISH,
        }
    }
}

const ENGLISH: AliasStrings = AliasStrings {
    chip: "Alias",
    placeholder: "Type a short name, Enter to save (empty removes it)",
    detail_label: "Alias",
    detail_none: "None · ⌘⇧A to add",
    detail_none_in_manager: "None · Enter to add",
    manager_placeholder: "Search apps and commands to give an alias…",
    hint_set: "Set alias",
    hint_remove: "Remove",
    hint_save: "Save",
    hint_cancel: "Cancel",
};

const VIETNAMESE: AliasStrings = AliasStrings {
    chip: "Alias",
    placeholder: "Gõ tên ngắn, Enter để lưu (để trống là xoá)",
    detail_label: "Alias",
    detail_none: "Chưa có · ⌘⇧A để đặt",
    detail_none_in_manager: "Chưa có · Enter để đặt",
    manager_placeholder: "Tìm app hoặc command để đặt alias…",
    hint_set: "Đặt alias",
    hint_remove: "Xoá",
    hint_save: "Lưu",
    hint_cancel: "Huỷ",
};
