//! The search engine of a Firefox-family browser (Firefox, Zen, LibreWolf,
//! Floorp, Waterfox): the profile it starts with (`installs.ini`, else the
//! `Default=1` one in `profiles.ini`), then that profile's
//! `search.json.mozlz4` (JSON, LZ4-compressed behind Mozilla's header).

use std::fs;
use std::path::{Path, PathBuf};

use cast_config::{SearchTarget, known_engine};
use serde_json::Value;

/// Mozilla's header: magic, then the decompressed size (u32, little-endian).
const MOZLZ4_MAGIC: &[u8; 8] = b"mozLz40\0";
/// A search.json is a few KB; anything claiming more is not one.
const MAX_SEARCH_JSON: usize = 16 * 1024 * 1024;

/// `browser_dir` is the browser's folder in Application Support
/// (`…/zen`); `None` when nothing there says which engine.
pub fn firefox_search_engine(browser_dir: &Path) -> Option<SearchTarget> {
    let profile = default_profile(browser_dir)?;
    let compressed = fs::read(profile.join("search.json.mozlz4")).ok()?;
    let json: Value = serde_json::from_slice(&decode_mozlz4(&compressed)?).ok()?;
    engine_in_search_json(&json)
}

/// The profile folder the browser opens with.
fn default_profile(browser_dir: &Path) -> Option<PathBuf> {
    let installs = fs::read_to_string(browser_dir.join("installs.ini")).unwrap_or_default();
    let profiles = fs::read_to_string(browser_dir.join("profiles.ini")).unwrap_or_default();
    let from_install = ini_sections(&installs).into_iter().find_map(|section| value(&section, "Default"));
    let from_profiles = || {
        let sections = ini_sections(&profiles);
        let is_default = |section: &Vec<(String, String)>| value(section, "Default").as_deref() == Some("1");
        let section = sections.iter().find(|section| is_default(section) && value(section, "Path").is_some())?;
        value(section, "Path")
    };
    let path = from_install.or_else(from_profiles)?;
    // Relative to the browser's folder unless absolute (`IsRelative=0`).
    Some(if Path::new(&path).is_absolute() { PathBuf::from(path) } else { browser_dir.join(path) })
}

/// Each `[section]`'s `key=value` pairs, in order.
fn ini_sections(text: &str) -> Vec<Vec<(String, String)>> {
    let mut sections: Vec<Vec<(String, String)>> = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            sections.push(Vec::new());
        } else if let (Some(section), Some((key, value))) = (sections.last_mut(), line.split_once('=')) {
            section.push((key.trim().to_owned(), value.trim().to_owned()));
        }
    }
    sections
}

fn value(section: &[(String, String)], key: &str) -> Option<String> {
    section.iter().find(|(name, _)| name == key).map(|(_, value)| value.clone()).filter(|value| !value.is_empty())
}

/// The chosen engine: `metaData.defaultEngineId`, or (older versions) the
/// one named `metaData.current`, else the browser's own default
/// (`appDefaultEngineId`). An engine the user added carries its URL; the
/// built-in ones are known by id or name.
fn engine_in_search_json(json: &Value) -> Option<SearchTarget> {
    let meta = &json["metaData"];
    let text = |value: &Value| value.as_str().filter(|text| !text.is_empty()).map(str::to_owned);
    let engines = json["engines"].as_array().map(Vec::as_slice).unwrap_or_default();
    let by_id = |id: &str| engines.iter().find(|engine| engine["id"].as_str() == Some(id));
    let by_name = |name: &str| engines.iter().find(|engine| engine["_name"].as_str() == Some(name));

    let chosen_id = text(&meta["defaultEngineId"]);
    let engine = chosen_id.as_deref().and_then(by_id).or_else(|| text(&meta["current"]).as_deref().and_then(by_name));
    let id = chosen_id.or_else(|| text(&meta["appDefaultEngineId"]));
    match engine {
        Some(engine) => target_of(engine).or_else(|| id.as_deref().and_then(known_engine)),
        None => id.as_deref().and_then(|id| by_id(id).and_then(target_of).or_else(|| known_engine(id))),
    }
}

/// An engine entry as a target: its own URL template (added engines), or
/// a known engine by id, then by name ("Wikipedia (en)" → Wikipedia).
fn target_of(engine: &Value) -> Option<SearchTarget> {
    let name = engine["_name"].as_str().unwrap_or_default();
    let template = engine["_urls"].as_array().into_iter().flatten().find_map(|url| {
        let is_page = url["type"].as_str().is_none_or(|kind| kind == "text/html");
        url["template"].as_str().filter(|template| is_page && template.contains("{searchTerms}"))
    });
    if let Some(template) = template {
        let template = template.replace("{searchTerms}", "{query}");
        let named = SearchTarget { name: name.to_owned(), template: template.clone() };
        return if name.is_empty() { SearchTarget::from_template(&template) } else { Some(named) };
    }
    let plain_name = name.split(" (").next().unwrap_or(name);
    engine["id"].as_str().and_then(known_engine).or_else(|| known_engine(plain_name))
}

/// `mozLz40\0` + size + one LZ4 block.
fn decode_mozlz4(data: &[u8]) -> Option<Vec<u8>> {
    let rest = data.strip_prefix(MOZLZ4_MAGIC)?;
    let size = u32::from_le_bytes(rest.get(..4)?.try_into().ok()?) as usize;
    (size <= MAX_SEARCH_JSON).then_some(())?;
    decode_lz4_block(&rest[4..], size)
}

/// The LZ4 block format: runs of (literals, then a copy from earlier
/// output), lengths extended with 255-bytes. `None` on malformed input.
fn decode_lz4_block(src: &[u8], size: usize) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(size);
    let mut at = 0;
    let read_length = |at: &mut usize, mut length: usize| -> Option<usize> {
        if length == 15 {
            loop {
                let byte = *src.get(*at)?;
                *at += 1;
                length += byte as usize;
                if byte != 255 {
                    break;
                }
            }
        }
        Some(length)
    };
    while at < src.len() {
        let token = src[at];
        at += 1;
        let literals = read_length(&mut at, (token >> 4) as usize)?;
        out.extend_from_slice(src.get(at..at + literals)?);
        at += literals;
        if at >= src.len() {
            break;
        }
        let offset = u16::from_le_bytes([*src.get(at)?, *src.get(at + 1)?]) as usize;
        at += 2;
        let length = read_length(&mut at, (token & 15) as usize)? + 4;
        if offset == 0 || offset > out.len() || out.len() + length > MAX_SEARCH_JSON {
            return None;
        }
        // Byte by byte: a copy may overlap what it is writing.
        let start = out.len() - offset;
        for index in 0..length {
            out.push(out[start + index]);
        }
    }
    (out.len() == size).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn lz4_literals_and_overlapping_copies_decode() {
        // "abcabcabcabc": 3 literals, then copy 9 bytes from 3 back.
        let block = [0x35, b'a', b'b', b'c', 3, 0];
        assert_eq!(decode_lz4_block(&block, 12).unwrap(), b"abcabcabcabc");
        let mut file = MOZLZ4_MAGIC.to_vec();
        file.extend_from_slice(&12u32.to_le_bytes());
        file.extend_from_slice(&block);
        assert_eq!(decode_mozlz4(&file).unwrap(), b"abcabcabcabc");
        assert!(decode_lz4_block(&[0x35, b'a', 9, 0], 12).is_none(), "offset past the start");
        assert!(decode_mozlz4(b"not mozlz4").is_none());
    }

    #[test]
    fn the_chosen_engine_wins_over_the_app_default() {
        let engines = json!([{ "id": "google", "_name": "Google" }, { "id": "ddg", "_name": "DuckDuckGo" }]);
        let meta = json!({ "defaultEngineId": "ddg", "appDefaultEngineId": "google" });
        let chosen = json!({ "engines": engines, "metaData": meta });
        assert_eq!(engine_in_search_json(&chosen).unwrap().name, "DuckDuckGo");
        let untouched = json!({ "engines": engines, "metaData": { "appDefaultEngineId": "google" } });
        assert_eq!(engine_in_search_json(&untouched).unwrap(), SearchTarget::google());
    }

    #[test]
    fn an_added_engine_brings_its_url() {
        let json = json!({
            "engines": [{ "id": "x1", "_name": "Kagi Search", "_urls": [
                { "type": "application/x-suggestions+json", "template": "https://kagi.com/suggest?q={searchTerms}" },
                { "template": "https://kagi.com/search?q={searchTerms}" },
            ] }],
            "metaData": { "defaultEngineId": "x1" },
        });
        let target = engine_in_search_json(&json).unwrap();
        assert_eq!(target.name, "Kagi Search");
        assert_eq!(target.search_url("a b"), "https://kagi.com/search?q=a%20b");
    }

    #[test]
    fn older_files_name_the_current_engine() {
        let json = json!({ "engines": [{ "_name": "Wikipedia (en)" }], "metaData": { "current": "Wikipedia (en)" } });
        assert_eq!(engine_in_search_json(&json).unwrap().name, "Wikipedia");
    }

    #[test]
    fn the_install_profile_comes_first() {
        let installs = "[6ED35B3CA1B5D3AF]\nDefault=Profiles/abc.Default (release)\nLocked=1\n";
        let profiles = "[Profile1]\nName=Other\nPath=Profiles/zzz.Other\nDefault=1\n[General]\nVersion=2\n";
        let dir = std::env::temp_dir().join(format!("cast-firefox-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("profiles.ini"), profiles).unwrap();
        assert_eq!(default_profile(&dir), Some(dir.join("Profiles/zzz.Other")));
        fs::write(dir.join("installs.ini"), installs).unwrap();
        assert_eq!(default_profile(&dir), Some(dir.join("Profiles/abc.Default (release)")));
        let _ = fs::remove_dir_all(dir);
    }
}
