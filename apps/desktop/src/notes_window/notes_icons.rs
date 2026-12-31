//! Line glyphs for the notes window's navigation (24×24, see
//! `home_tile_icons`); the trash and compose glyphs come from `command_icons`.

use gpui::{Rgba, rgb};

use crate::home_tile_icons::line_icon;

/// Stacked sheets: All Notes.
pub const ALL_NOTES: &[u8] =
    line_icon!(r#"<rect x="6" y="3" width="13" height="15" rx="2"/><path d="M3 7v11a3 3 0 0 0 3 3h10"/>"#);
/// A page with a folded corner: the file a code block comes from (Lucide `file`).
pub const FILE: &[u8] = line_icon!(
    r#"<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/>"#
);
/// An in-tray: the Inbox.
pub const INBOX: &[u8] =
    line_icon!(r#"<path d="M3 13l3-8h12l3 8v5a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zM3 13h5l1 3h6l1-3h5"/>"#);
/// A closed book: a notebook.
pub const NOTEBOOK: &[u8] =
    line_icon!(r#"<path d="M5 4a2 2 0 0 1 2-2h12v18H7a2 2 0 0 0-2 2zM5 4v18M9 7h6"/>"#);
pub const PLUS: &[u8] = line_icon!(r#"<path d="M12 5v14M5 12h14"/>"#);
/// One thing for another (Lucide `arrow-right-left`): the find bar's second line.
pub const REPLACE: &[u8] = line_icon!(r#"<path d="M16 3l4 4-4 4M20 7H4M8 21l-4-4 4-4M4 17h16"/>"#);
/// The match before, in the find bar.
pub const CHEVRON_UP: &[u8] = line_icon!(r#"<path d="M6 15l6-6 6 6"/>"#);
pub const CHEVRON_DOWN: &[u8] = line_icon!(r#"<path d="M6 9l6 6 6-6"/>"#);
/// A window with its left column: the sidebar toggle.
/// The editor alone (list hidden) and back: arrows out, arrows in.
pub const EXPAND: &[u8] = line_icon!(r#"<path d="M15 3h6v6M9 21H3v-6M21 3l-7 7M3 21l7-7"/>"#);
pub const COLLAPSE: &[u8] = line_icon!(r#"<path d="M4 14h6v6M20 10h-6V4M14 10l7-7M3 21l7-7"/>"#);
pub const SIDEBAR: &[u8] = line_icon!(r#"<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16"/>"#);
/// Closed: the notebook has sub-notebooks to open.
pub const CHEVRON_RIGHT: &[u8] = line_icon!(r#"<path d="M9 6l6 6-6 6"/>"#);
/// Move a notebook.
pub const ARROW_RIGHT: &[u8] = line_icon!(r#"<path d="M5 12h14M13 6l6 6-6 6"/>"#);
/// The top level, in a notebook's move list.
pub const ARROW_UP: &[u8] = line_icon!(r#"<path d="M12 19V5M6 11l6-6 6 6"/>"#);
/// Back in the note history.
pub const ARROW_LEFT: &[u8] = line_icon!(r#"<path d="M19 12H5M11 6l-6 6 6 6"/>"#);
/// Restore a trashed note: an arrow curling back.
pub const RESTORE: &[u8] = line_icon!(r#"<path d="M3 12a9 9 0 1 0 3-6.7L3 8M3 3v5h5"/>"#);
/// A push-pin: pinned notes.
pub const PIN: &[u8] = line_icon!(r#"<path d="M9 3h6l-1 6 3 3v2H7v-2l3-3zM12 14v7"/>"#);
/// A label: tags.
pub const TAG: &[u8] = line_icon!(r#"<path d="M3 4h9l9 9-8 8-9-9z"/><path d="M7.5 8.5h.01"/>"#);
/// A cross: removes a tag.
pub const CLOSE: &[u8] = line_icon!(r#"<path d="M6 6l12 12M18 6L6 18"/>"#);
/// A pencil: rename.
pub const PENCIL: &[u8] = line_icon!(r#"<path d="M4 20l1-5L16 4l4 4L9 19zM14 6l4 4"/>"#);
/// A window split in two: the editor mode with text and preview side by side.
pub const SPLIT_VIEW: &[u8] = line_icon!(r#"<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M12 5v14"/>"#);
/// An eye: the preview.
pub const EYE: &[u8] =
    line_icon!(r#"<path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7-10-7-10-7z"/><circle cx="12" cy="12" r="3"/>"#);
/// The "/" menu's entries: H1-H4, lists, to-do, code, quote, divider, table, link, date; the inline styles, image
/// and alert glyphs are Lucide's (via Rust/UI, MIT / ISC), copied as markup.
pub const QI_HEADING1: &[u8] = line_icon!(r#"<path d="M3 6v12M11 6v12M3 12h8M16 10l3-2v10"/>"#);
pub const QI_HEADING2: &[u8] =
    line_icon!(r#"<path d="M3 6v12M11 6v12M3 12h8M15 10a2.5 2.5 0 0 1 5 0c0 3-5 5-5 8h5"/>"#);
pub const QI_HEADING4: &[u8] = line_icon!(r#"<path d="M3 6v12M11 6v12M3 12h8M15 8v6h5M19 8v10"/>"#);
pub const QI_HEADING3: &[u8] =
    line_icon!(r#"<path d="M3 6v12M11 6v12M3 12h8M15 8h5l-3 4a3 3 0 1 1-2.5 4.5"/>"#);
pub const QI_BULLET: &[u8] = line_icon!(r#"<path d="M9 6h12M9 12h12M9 18h12M4 6h.01M4 12h.01M4 18h.01"/>"#);
pub const QI_NUMBERED: &[u8] = line_icon!(r#"<path d="M10 6h11M10 12h11M10 18h11M4 5l2-1v6M3.5 15h3l-3 4h3"/>"#);
pub const QI_TODO: &[u8] = line_icon!(r#"<rect x="4" y="4" width="16" height="16" rx="3"/><path d="M8 12l3 3 5-6"/>"#);
pub const QI_CODE: &[u8] = line_icon!(r#"<path d="M8 7l-5 5 5 5M16 7l5 5-5 5M14 5l-4 14"/>"#);
pub const QI_QUOTE: &[u8] = line_icon!(
    r#"<path d="M4 18v-5a5 5 0 0 1 4-5M4 13h4v5H4zM14 18v-5a5 5 0 0 1 4-5M14 13h4v5h-4z"/>"#
);
pub const QI_DIVIDER: &[u8] = line_icon!(r#"<path d="M3 12h18M7 6h10M7 18h10"/>"#);
pub const QI_TABLE: &[u8] =
    line_icon!(r#"<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M3 10h18M3 15h18M10 4v16"/>"#);
/// A flowchart: a box feeding a diamond that branches to two boxes.
pub const QI_MERMAID: &[u8] = line_icon!(
    r#"<rect x="9" y="3" width="6" height="5" rx="1"/><rect x="2" y="16" width="6" height="5" rx="1"/><rect x="16" y="16" width="6" height="5" rx="1"/><path d="M12 8v3M12 11l-7 5M12 11l7 5"/>"#
);
pub const QI_LINK: &[u8] =
    line_icon!(
        r#"<path d="M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1"/>"#
    );
pub const QI_DATE: &[u8] =
    line_icon!(r#"<rect x="3" y="5" width="18" height="16" rx="2"/><path d="M3 10h18M8 3v4M16 3v4"/>"#);
/// Status glyphs: Active, On Hold, Completed, Dropped (None has the ring).
const ACTIVE: &[u8] = line_icon!(r#"<path d="M7 4l13 8-13 8z"/>"#);
const ON_HOLD: &[u8] = line_icon!(r#"<path d="M8 5v14M16 5v14"/>"#);
const COMPLETED: &[u8] = line_icon!(r#"<path d="M5 12l5 5 9-10"/>"#);
const NO_STATUS: &[u8] = line_icon!(r#"<circle cx="12" cy="12" r="8"/>"#);

/// A built-in status' glyph by id (1 Active … 4 Dropped); anything else (no status, a custom one) is the ring.
pub fn status_glyph(status_id: i64) -> &'static [u8] {
    match status_id {
        1 => ACTIVE,
        2 => ON_HOLD,
        3 => COMPLETED,
        4 => CLOSE,
        _ => NO_STATUS,
    }
}

/// Blue, amber, green, red for the built-ins; grey for none.
pub fn status_color(status_id: i64) -> Rgba {
    match status_id {
        1 => rgb(0x3b82f6),
        2 => rgb(0xf59e0b),
        3 => rgb(0x22c55e),
        4 => rgb(0xef4444),
        _ => rgb(0x8e8e93),
    }
}
pub const QI_IMAGE: &[u8] = line_icon!(
    r#"<rect x="3" y="3" width="18" height="18" rx="2" ry="2"/><circle cx="9" cy="9" r="2"/><path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"/>"#
);
pub const QI_BOLD: &[u8] =
    line_icon!(r#"<path d="M6 12h9a4 4 0 0 1 0 8H7a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h7a4 4 0 0 1 0 8"/>"#);
pub const QI_ITALIC: &[u8] = line_icon!(r#"<path d="M19 4h-9M14 20H5M15 4 9 20"/>"#);
pub const QI_STRIKE: &[u8] =
    line_icon!(r#"<path d="M16 4H9a3 3 0 0 0-2.83 4M14 12a4 4 0 0 1 0 8H6M4 12h16"/>"#);
pub const QI_INLINE_CODE: &[u8] = line_icon!(r#"<path d="m16 18 6-6-6-6M8 6l-6 6 6 6"/>"#);

/// The alerts' glyphs: info, light bulb, speech bubble with "!", triangle, octagon.
pub fn alert_glyph(kind: cast_notes::AlertKind) -> &'static [u8] {
    use cast_notes::AlertKind;
    match kind {
        AlertKind::Note => line_icon!(r#"<circle cx="12" cy="12" r="10"/><path d="M12 16v-4M12 8h.01"/>"#),
        AlertKind::Tip => line_icon!(
            r#"<path d="M15 14c.2-1 .7-1.7 1.5-2.5 1-.9 1.5-2.2 1.5-3.5A6 6 0 0 0 6 8c0 1 .2 2.2 1.5 3.5.7.7 1.3 1.5 1.5 2.5M9 18h6M10 22h4"/>"#
        ),
        AlertKind::Important => line_icon!(
            r#"<path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2zM12 7v2M12 13h.01"/>"#
        ),
        AlertKind::Warning => line_icon!(
            r#"<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3M12 9v4M12 17h.01"/>"#
        ),
        AlertKind::Caution => line_icon!(
            r#"<path d="M12 16h.01M12 8v4M15.312 2a2 2 0 0 1 1.414.586l4.688 4.688A2 2 0 0 1 22 8.688v6.624a2 2 0 0 1-.586 1.414l-4.688 4.688a2 2 0 0 1-1.414.586H8.688a2 2 0 0 1-1.414-.586l-4.688-4.688A2 2 0 0 1 2 15.312V8.688a2 2 0 0 1 .586-1.414l4.688-4.688A2 2 0 0 1 8.688 2z"/>"#
        ),
    }
}

/// An alert's colour (GitHub's), for the dark or the light theme.
pub fn alert_color(kind: cast_notes::AlertKind, is_dark: bool) -> Rgba {
    use cast_notes::AlertKind;
    let (dark, light) = match kind {
        AlertKind::Note => (0x4493f8, 0x0969da),
        AlertKind::Tip => (0x3fb950, 0x1a7f37),
        AlertKind::Important => (0xab7df8, 0x8250df),
        AlertKind::Warning => (0xd29922, 0x9a6700),
        AlertKind::Caution => (0xf85149, 0xd1242f),
    };
    rgb(if is_dark { dark } else { light })
}
