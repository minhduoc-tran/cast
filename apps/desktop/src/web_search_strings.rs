//! Text for the "search the web" row and its detail card, per language.

use cast_config::Language;

pub struct WebSearchStrings {
    pub row_kind: &'static str,
    pub badge: &'static str,
    pub open_link: &'static str,
    /// Enter's hint on the search row.
    pub hint_search: &'static str,
    pub description: &'static str,
    pub detail_engine: &'static str,
    pub detail_opens_in: &'static str,
    pub default_browser: &'static str,
    language: Language,
}

impl WebSearchStrings {
    pub fn for_language(language: Language) -> &'static Self {
        match language {
            Language::Vi => &VIETNAMESE,
            Language::En => &ENGLISH,
        }
    }

    /// `Tìm "phở bò" trên Google` / `Search Google for "phở bò"`.
    pub fn row_title(&self, engine: &str, query: &str) -> String {
        match self.language {
            Language::Vi => format!("Tìm \u{201c}{query}\u{201d} trên {engine}"),
            Language::En => format!("Search {engine} for \u{201c}{query}\u{201d}"),
        }
    }
}

static VIETNAMESE: WebSearchStrings = WebSearchStrings {
    row_kind: "Web",
    badge: "WEB",
    open_link: "Mở liên kết",
    hint_search: "Tìm",
    description: "Mở kết quả tìm kiếm trong trình duyệt. Đổi công cụ tìm kiếm ở [web] search_engine \
                  trong file cấu hình.",
    detail_engine: "Công cụ",
    detail_opens_in: "Mở trong",
    default_browser: "Trình duyệt mặc định",
    language: Language::Vi,
};

static ENGLISH: WebSearchStrings = WebSearchStrings {
    row_kind: "Web",
    badge: "WEB",
    open_link: "Open link",
    hint_search: "Search",
    description: "Opens the results in your browser. Change the engine with [web] search_engine in the config file.",
    detail_engine: "Engine",
    detail_opens_in: "Opens in",
    default_browser: "Default browser",
    language: Language::En,
};
