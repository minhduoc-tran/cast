//! The default browser's own search engine, for `[web] search_engine =
//! "browser"`: the browser that opens `https` links, then where it keeps
//! its choice (Chromium's `Preferences`, Firefox's `search.json.mozlz4`).
//! A browser it doesn't know, or one that never changed its engine, gives
//! that browser's built-in default. Blocking: run it off the main thread.

use std::fs;
use std::path::Path;

use cast_config::{SearchTarget, known_engine};
use serde_json::Value;

use crate::firefox_search_engine::firefox_search_engine;

enum Family {
    Chromium,
    Firefox,
}

/// Bundle id, family, its folder in `~/Library/Application Support`, and
/// the engine it uses until told otherwise.
const BROWSERS: [(&str, Family, &str, &str); 12] = [
    ("com.google.Chrome", Family::Chromium, "Google/Chrome", "google"),
    ("com.brave.Browser", Family::Chromium, "BraveSoftware/Brave-Browser", "brave"),
    ("com.microsoft.edgemac", Family::Chromium, "Microsoft Edge", "bing"),
    ("company.thebrowser.Browser", Family::Chromium, "Arc/User Data", "google"),
    ("com.vivaldi.Vivaldi", Family::Chromium, "Vivaldi", "google"),
    ("org.chromium.Chromium", Family::Chromium, "Chromium", "google"),
    ("com.operasoftware.Opera", Family::Chromium, "com.operasoftware.Opera", "google"),
    ("org.mozilla.firefox", Family::Firefox, "Firefox", "google"),
    ("app.zen-browser.zen", Family::Firefox, "zen", "google"),
    ("org.mozilla.librewolf", Family::Firefox, "librewolf", "duckduckgo"),
    ("one.ablaze.floorp", Family::Firefox, "Floorp", "google"),
    ("net.waterfox.waterfox", Family::Firefox, "Waterfox", "google"),
];

/// `None` when the default browser is unknown here (Safari included: its
/// settings sit in its sandbox, behind a permission prompt). The caller
/// then uses Google, which is also Safari's default.
#[cfg(target_os = "macos")]
pub fn default_browser_search() -> Option<SearchTarget> {
    let browser = crate::macos_open_with::default_app_for_url("https://example.com")?;
    let bundle_id = cast_indexing::app_entry_from_bundle(&browser)?.bundle_id?;
    let support = Path::new(&std::env::var_os("HOME")?).join("Library/Application Support");
    browser_search(&bundle_id, &support)
}

#[cfg(not(target_os = "macos"))]
pub fn default_browser_search() -> Option<SearchTarget> {
    None
}

fn browser_search(bundle_id: &str, support: &Path) -> Option<SearchTarget> {
    let (_, family, folder, builtin) = BROWSERS.iter().find(|(id, ..)| id.eq_ignore_ascii_case(bundle_id))?;
    let folder = support.join(folder);
    let chosen = match family {
        Family::Chromium => chromium_search_engine(&folder),
        Family::Firefox => firefox_search_engine(&folder),
    };
    chosen.or_else(|| known_engine(builtin))
}

/// The engine in the last used profile's `Preferences`; `None` while it is
/// still the built-in one (Chromium only writes a choice).
fn chromium_search_engine(browser_dir: &Path) -> Option<SearchTarget> {
    let read_json = |path: &Path| -> Option<Value> { serde_json::from_slice(&fs::read(path).ok()?).ok() };
    let local_state = read_json(&browser_dir.join("Local State")).unwrap_or_default();
    let profile = local_state["profile"]["last_used"].as_str().filter(|name| !name.is_empty()).unwrap_or("Default");
    chromium_engine_in_preferences(&read_json(&browser_dir.join(profile).join("Preferences"))?)
}

fn chromium_engine_in_preferences(preferences: &Value) -> Option<SearchTarget> {
    let data = &preferences["default_search_provider_data"]["template_url_data"];
    let url = data["url"].as_str().filter(|url| url.contains("{searchTerms}"))?;
    // Google's own entry is built from internal placeholders.
    if url.contains("{google:") {
        return Some(SearchTarget::google());
    }
    let template = strip_other_placeholders(&url.replace("{searchTerms}", "{query}"));
    let name = data["short_name"].as_str().filter(|name| !name.is_empty());
    match name {
        Some(name) => Some(SearchTarget { name: name.to_owned(), template }),
        None => SearchTarget::from_template(&template),
    }
}

/// Chromium's other `{inputEncoding}`-style fields have no value here.
fn strip_other_placeholders(template: &str) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let Some(close) = rest[open..].find('}') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let field = &rest[open..open + close + 1];
        if field == "{query}" {
            out.push_str(field);
        }
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_chosen_chromium_engine_is_read_with_its_name() {
        let preferences = json!({ "default_search_provider_data": { "template_url_data": {
            "short_name": "DuckDuckGo", "url": "https://duckduckgo.com/?q={searchTerms}&ie={inputEncoding}",
        } } });
        let target = chromium_engine_in_preferences(&preferences).unwrap();
        assert_eq!(target.name, "DuckDuckGo");
        assert_eq!(target.search_url("a b"), "https://duckduckgo.com/?q=a%20b&ie=");
    }

    #[test]
    fn google_placeholders_and_untouched_preferences() {
        let google = json!({ "default_search_provider_data": { "template_url_data": {
            "url": "{google:baseURL}search?q={searchTerms}&{google:RLZ}",
        } } });
        assert_eq!(chromium_engine_in_preferences(&google), Some(SearchTarget::google()));
        assert_eq!(chromium_engine_in_preferences(&json!({})), None);
    }

    #[test]
    fn unknown_or_unreadable_browsers() {
        let nowhere = Path::new("/nonexistent");
        assert_eq!(browser_search("com.apple.Safari", nowhere), None);
        // Known but never changed (no files): its built-in default.
        assert_eq!(browser_search("com.brave.Browser", nowhere).unwrap().name, "Brave Search");
        assert_eq!(browser_search("app.zen-browser.zen", nowhere), Some(SearchTarget::google()));
    }
}
