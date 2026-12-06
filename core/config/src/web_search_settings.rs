//! `[web]` in the settings file: where "Search the web for …" (the last row
//! of every search, the only one when nothing on the Mac matches) goes.
//!
//! ```toml
//! [web]
//! search_engine = "browser"  # the default browser's own engine (default),
//!                            # or "google", "duckduckgo", "bing", "brave", "perplexity"…,
//!                            # or any URL with {query}: "https://x.com/search?q={query}"
//! ```
//!
//! The launcher reads the browser's engine (see the desktop app's
//! `browser_search_engine`) and hands it to [`WebSearchSettings::target`].

use serde::{Deserialize, Serialize};

/// Follow the default browser's search engine.
pub const BROWSER_SEARCH_ENGINE: &str = "browser";

/// Engines known by name. The first key is what the file says; the others
/// are how browsers call it (Firefox's "ddg").
const SEARCH_ENGINES: [(&[&str], &str, &str); 11] = [
    (&["google"], "Google", "https://www.google.com/search?q={query}"),
    (&["duckduckgo", "ddg"], "DuckDuckGo", "https://duckduckgo.com/?q={query}"),
    (&["bing"], "Bing", "https://www.bing.com/search?q={query}"),
    (&["brave"], "Brave Search", "https://search.brave.com/search?q={query}"),
    (&["perplexity"], "Perplexity", "https://www.perplexity.ai/search?q={query}"),
    (&["kagi"], "Kagi", "https://kagi.com/search?q={query}"),
    (&["ecosia"], "Ecosia", "https://www.ecosia.org/search?q={query}"),
    (&["startpage"], "Startpage", "https://www.startpage.com/sp/search?query={query}"),
    (&["qwant"], "Qwant", "https://www.qwant.com/?q={query}"),
    (&["yahoo"], "Yahoo", "https://search.yahoo.com/search?p={query}"),
    (&["wikipedia"], "Wikipedia", "https://en.wikipedia.org/wiki/Special:Search?search={query}"),
];

/// Where the query goes in a URL template.
pub const QUERY_PLACEHOLDER: &str = "{query}";

/// A search engine: the name shown ("Google") and its URL with `{query}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchTarget {
    pub name: String,
    pub template: String,
}

impl SearchTarget {
    /// The page to open for `query`, the query percent-encoded.
    pub fn search_url(&self, query: &str) -> String {
        self.template.replace(QUERY_PLACEHOLDER, &percent_encode(query.trim()))
    }

    /// Google: every browser's fallback.
    pub fn google() -> Self {
        known_engine("google").expect("google is listed")
    }

    /// A URL with `{query}`, named by its host (`kagi.com`); `None` without it.
    pub fn from_template(template: &str) -> Option<Self> {
        let template = template.trim();
        let is_url = template.starts_with("https://") || template.starts_with("http://");
        (is_url && template.contains(QUERY_PLACEHOLDER))
            .then(|| Self { name: host_of(template).to_owned(), template: template.to_owned() })
    }
}

/// An engine by any of its names, any case ("DuckDuckGo", "ddg"); also by
/// its shown name ("Brave Search").
pub fn known_engine(name: &str) -> Option<SearchTarget> {
    let name = name.trim();
    let is_called = |keys: &[&str], shown: &str| {
        keys.iter().any(|key| key.eq_ignore_ascii_case(name)) || shown.eq_ignore_ascii_case(name)
    };
    SEARCH_ENGINES
        .iter()
        .find(|(keys, shown, _)| is_called(keys, shown))
        .map(|(_, shown, template)| SearchTarget { name: (*shown).to_owned(), template: (*template).to_owned() })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WebSearchSettings {
    /// `"browser"`, a name from `SEARCH_ENGINES`, or a URL containing `{query}`.
    pub search_engine: String,
}

impl Default for WebSearchSettings {
    fn default() -> Self {
        Self { search_engine: BROWSER_SEARCH_ENGINE.to_owned() }
    }
}

impl WebSearchSettings {
    /// Whether the launcher needs to read the default browser's engine.
    pub fn follows_browser(&self) -> bool {
        self.search_engine.trim().eq_ignore_ascii_case(BROWSER_SEARCH_ENGINE)
    }

    /// The engine to use. `browser` is the default browser's engine when
    /// it could be read; anything unusable (a typo, a URL without
    /// `{query}`, an unreadable browser) falls back to Google.
    pub fn target(&self, browser: Option<&SearchTarget>) -> SearchTarget {
        if self.follows_browser() {
            return browser.cloned().unwrap_or_else(SearchTarget::google);
        }
        known_engine(&self.search_engine)
            .or_else(|| SearchTarget::from_template(&self.search_engine))
            .unwrap_or_else(SearchTarget::google)
    }
}

/// "https://www.kagi.com/search?q={query}" → "kagi.com".
fn host_of(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let host = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    host.strip_prefix("www.").unwrap_or(host)
}

/// Every byte but letters, digits and `-_.~` as `%XX` (UTF-8), so spaces,
/// `&`, `#` and Vietnamese marks survive the trip.
fn percent_encode(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len() * 3);
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => encoded.push(byte as char),
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine(search_engine: &str) -> WebSearchSettings {
        WebSearchSettings { search_engine: search_engine.to_owned() }
    }

    #[test]
    fn the_browser_engine_by_default_google_without_one() {
        let web = WebSearchSettings::default();
        assert!(web.follows_browser());
        let ddg = known_engine("ddg").unwrap();
        assert_eq!(web.target(Some(&ddg)).name, "DuckDuckGo");
        assert_eq!(web.target(None), SearchTarget::google());
    }

    #[test]
    fn the_query_is_percent_encoded() {
        let expected = "https://www.google.com/search?q=c%C3%A1ch%20n%E1%BA%A5u%20ph%E1%BB%9F%20%26%20b%C3%BAn";
        assert_eq!(SearchTarget::google().search_url(" cách nấu phở & bún "), expected);
    }

    #[test]
    fn a_named_engine_overrides_the_browser() {
        let web = engine("DuckDuckGo");
        assert!(!web.follows_browser());
        assert_eq!(web.target(Some(&SearchTarget::google())).search_url("rust"), "https://duckduckgo.com/?q=rust");
        assert_eq!(known_engine("Brave Search").unwrap().name, "Brave Search");
    }

    #[test]
    fn a_custom_url_is_used_and_named_by_its_host() {
        let target = engine("https://www.kagi.com/search?q={query}").target(None);
        assert_eq!(target.search_url("a b"), "https://www.kagi.com/search?q=a%20b");
        assert_eq!(target.name, "kagi.com");
    }

    #[test]
    fn unusable_values_fall_back_to_google() {
        for value in ["gogle", "", "https://example.com/no-placeholder"] {
            assert_eq!(engine(value).target(None), SearchTarget::google(), "{value}");
        }
    }
}
