//! The icons a notebook can wear: a small built-in set of line glyphs
//! (24×24, see `home_tile_icons`), kept in the store by key.

use super::notes_icons::NOTEBOOK;
use crate::home_tile_icons::line_icon;

/// The key every notebook without an icon (or with an unknown one) falls back to.
pub const DEFAULT_KEY: &str = "notebook";

/// In the order the picker lists them.
pub const ICONS: &[(&str, &[u8])] = &[
    (DEFAULT_KEY, NOTEBOOK),
    ("folder", line_icon!(r#"<path d="M3 6a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>"#)),
    (
        "book",
        line_icon!(r#"<path d="M2 5h7a3 3 0 0 1 3 3v12a2 2 0 0 0-2-2H2zM22 5h-7a3 3 0 0 0-3 3v12a2 2 0 0 1 2-2h8z"/>"#),
    ),
    (
        "briefcase",
        line_icon!(
            r#"<rect x="3" y="7" width="18" height="13" rx="2"/>
            <path d="M9 7V5a2 2 0 0 1 2-2h2a2 2 0 0 1 2 2v2M3 13h18"/>"#
        ),
    ),
    (
        "plane",
        line_icon!(
            r#"<path d="M10.5 13.5L3 11l1-2 8 1 4-6 2 1-2 7 5 2-1 2-6-1-4 5-2-1z"/>"#
        ),
    ),
    ("map", line_icon!(r#"<path d="M3 6l6-2 6 2 6-2v14l-6 2-6-2-6 2zM9 4v14M15 6v14"/>"#)),
    ("home", line_icon!(r#"<path d="M3 11l9-8 9 8M5 10v10h5v-6h4v6h5V10"/>"#)),
    ("heart", line_icon!(r#"<path d="M12 20s-8-5-8-11a4.5 4.5 0 0 1 8-2.8A4.5 4.5 0 0 1 20 9c0 6-8 11-8 11z"/>"#)),
    ("star", line_icon!(r#"<path d="M12 3l2.8 5.7 6.2.9-4.5 4.4 1.1 6.2L12 17.2l-5.6 3 1.1-6.2L3 9.6l6.2-.9z"/>"#)),
    ("code", line_icon!(r#"<path d="M8 7l-5 5 5 5M16 7l5 5-5 5M14 4l-4 16"/>"#)),
    (
        "music",
        line_icon!(r#"<path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/>"#),
    ),
    (
        "camera",
        line_icon!(
            r#"<path d="M4 8h3l2-3h6l2 3h3a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V9a1 1 0 0 1 1-1z"/>
            <circle cx="12" cy="13" r="3.5"/>"#
        ),
    ),
    (
        "cart",
        line_icon!(
            r#"<circle cx="9" cy="20" r="1.5"/>
            <circle cx="18" cy="20" r="1.5"/><path d="M2 3h3l3 12h11l2-8H6"/>"#
        ),
    ),
    (
        "globe",
        line_icon!(
            r#"<circle cx="12" cy="12" r="9"/>
            <path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/>"#
        ),
    ),
    ("flag", line_icon!(r#"<path d="M5 21V4M5 4h12l-2 4 2 4H5"/>"#)),
    (
        "bulb",
        line_icon!(
            r#"<path d="M9 18h6M10 21h4M12 3a6 6 0 0 0-4 10.5c.8.8 1 1.5 1 2.5h6c0-1 .2-1.7 1-2.5A6 6 0 0 0 12 3z"/>"#
        ),
    ),
    ("calendar", line_icon!(r#"<rect x="3" y="5" width="18" height="16" rx="2"/><path d="M3 10h18M8 3v4M16 3v4"/>"#)),
    (
        "chat",
        line_icon!(r#"<path d="M4 5h16a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1h-9l-5 4v-4H4a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1z"/>"#),
    ),
    (
        "archive",
        line_icon!(
            r#"<rect x="3" y="4" width="18" height="4" rx="1"/>
            <path d="M5 8v11a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V8M10 12h4"/>"#
        ),
    ),
    (
        "bug",
        line_icon!(
            r#"<path d="M9 8a3 3 0 0 1 6 0v1H9zM8 9h8v6a4 4 0 0 1-8 0zM12 9v10M4 13h4M16 13h4M5 7l3 2M19 7l-3 2M5 20l3-2M19 20l-3-2"/>"#
        ),
    ),
];

/// The glyph for a stored key; the default notebook for `None` or one we don't know.
pub fn glyph(key: Option<&str>) -> &'static [u8] {
    key.and_then(|key| ICONS.iter().find(|(name, _)| *name == key)).map_or(NOTEBOOK, |(_, glyph)| glyph)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_unique_and_unknown_ones_fall_back() {
        for (index, (key, _)) in ICONS.iter().enumerate() {
            assert!(ICONS[index + 1..].iter().all(|(other, _)| other != key), "duplicate icon key {key}");
        }
        assert_eq!(glyph(Some("bug")), ICONS.iter().find(|(key, _)| *key == "bug").unwrap().1);
        assert_eq!(glyph(Some("nope")), NOTEBOOK);
        assert_eq!(glyph(None), NOTEBOOK);
    }
}
