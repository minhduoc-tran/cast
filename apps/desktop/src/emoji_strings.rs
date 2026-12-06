//! Emoji picker text per language.

use cast_config::Language;
use cast_emoji::{EmojiEntry, EmojiGroup};

use crate::emoji_grid_layout::EmojiSection;

pub struct EmojiStrings {
    pub placeholder: &'static str,
    pub no_match: &'static str,
    pub hint_select: &'static str,
    recent: &'static str,
    /// In `EmojiGroup::iter()` order.
    groups: [&'static str; 9],
    language: Language,
}

impl EmojiStrings {
    pub fn for_language(language: Language) -> &'static Self {
        match language {
            Language::Vi => &VIETNAMESE,
            Language::En => &ENGLISH,
        }
    }

    pub fn section(&self, section: EmojiSection) -> &'static str {
        match section {
            EmojiSection::Recent => self.recent,
            EmojiSection::Group(group) => {
                let index = EmojiGroup::iter().position(|other| other == group).unwrap_or(0);
                self.groups[index]
            }
        }
    }

    /// "Mặt cười với nước mắt vui sướng" / "Face with tears of joy".
    pub fn emoji_name(&self, entry: &EmojiEntry) -> String {
        let name = match self.language {
            Language::Vi => entry.vi_name().unwrap_or(entry.name()),
            Language::En => entry.name(),
        };
        let mut chars = name.chars();
        chars.next().map(|first| first.to_uppercase().chain(chars).collect()).unwrap_or_default()
    }
}

const VIETNAMESE: EmojiStrings = EmojiStrings {
    placeholder: "Tìm emoji…",
    no_match: "Không có emoji nào khớp",
    hint_select: "Chọn",
    recent: "Dùng gần đây",
    groups: [
        "Mặt cười & cảm xúc",
        "Người & cơ thể",
        "Động vật & thiên nhiên",
        "Đồ ăn & thức uống",
        "Du lịch & địa điểm",
        "Hoạt động",
        "Đồ vật",
        "Biểu tượng",
        "Cờ",
    ],
    language: Language::Vi,
};

const ENGLISH: EmojiStrings = EmojiStrings {
    placeholder: "Search emoji…",
    no_match: "No matching emoji",
    hint_select: "Select",
    recent: "Recently Used",
    groups: [
        "Smileys & Emotion",
        "People & Body",
        "Animals & Nature",
        "Food & Drink",
        "Travel & Places",
        "Activities",
        "Objects",
        "Symbols",
        "Flags",
    ],
    language: Language::En,
};

#[cfg(test)]
mod tests {
    use cast_emoji::EmojiCatalog;

    use super::*;

    #[test]
    fn every_group_has_a_label() {
        assert_eq!(EmojiGroup::iter().count(), VIETNAMESE.groups.len());
        let en = EmojiStrings::for_language(Language::En);
        assert_eq!(en.section(EmojiSection::Group(EmojiGroup::Flags)), "Flags");
        assert_eq!(en.section(EmojiSection::Group(EmojiGroup::SmileysAndEmotion)), "Smileys & Emotion");
    }

    #[test]
    fn names_are_capitalised_in_the_chosen_language() {
        let catalog = EmojiCatalog::load();
        let joy = catalog.get(catalog.find("😂").unwrap()).unwrap();
        assert_eq!(EmojiStrings::for_language(Language::En).emoji_name(joy), "Face with tears of joy");
        assert_eq!(EmojiStrings::for_language(Language::Vi).emoji_name(joy), "Mặt cười với nước mắt vui sướng");
    }
}
