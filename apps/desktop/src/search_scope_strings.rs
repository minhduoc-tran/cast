//! Text for the prefix rows (`@app`, `@file`, `@folder`, `@recent`) per
//! language: what each one keeps, and an example to type.

use cast_config::Language;
use cast_engine::SearchScope;

pub struct ScopeStrings {
    /// The row's kind label and the detail card's badge.
    pub row_kind: &'static str,
    pub badge: &'static str,
    /// Enter on a prefix row fills the prefix in.
    pub hint_use: &'static str,
    pub detail_example: &'static str,
    /// In `SearchScope::ALL` order. The chip in the search bar:
    chips: [&'static str; 4],
    /// What each keeps (the row's note, and the placeholder after the chip):
    descriptions: [&'static str; 4],
    examples: [&'static str; 4],
}

impl ScopeStrings {
    pub fn for_language(language: Language) -> &'static Self {
        match language {
            Language::Vi => &VIETNAMESE,
            Language::En => &ENGLISH,
        }
    }

    pub fn description(&self, scope: SearchScope) -> &'static str {
        self.descriptions[index(scope)]
    }

    pub fn chip(&self, scope: SearchScope) -> &'static str {
        self.chips[index(scope)]
    }

    pub fn example(&self, scope: SearchScope) -> &'static str {
        self.examples[index(scope)]
    }
}

fn index(scope: SearchScope) -> usize {
    SearchScope::ALL.iter().position(|other| *other == scope).unwrap_or(0)
}

/// The same in both languages: what is typed.
const EXAMPLES: [&str; 4] = ["@app safari", "@file bao cao .xlsx", "@folder du an", "@recent"];

static VIETNAMESE: ScopeStrings = ScopeStrings {
    row_kind: "Tiền tố",
    badge: "TIỀN TỐ",
    hint_use: "Dùng",
    detail_example: "Ví dụ",
    chips: ["Ứng dụng", "Tệp", "Thư mục", "Gần đây"],
    descriptions: [
        "Chỉ tìm ứng dụng",
        "Chỉ tìm tệp",
        "Chỉ tìm thư mục",
        "Mở gần đây và tệp mới trên máy",
    ],
    examples: EXAMPLES,
};

static ENGLISH: ScopeStrings = ScopeStrings {
    row_kind: "Prefix",
    badge: "PREFIX",
    hint_use: "Use",
    detail_example: "Example",
    chips: ["Apps", "Files", "Folders", "Recent"],
    descriptions: ["Apps only", "Files only", "Folders only", "Opened lately, and new files on this Mac"],
    examples: EXAMPLES,
};
