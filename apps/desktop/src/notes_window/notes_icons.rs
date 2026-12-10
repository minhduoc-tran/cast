//! Line glyphs for the notes window's navigation (24×24, see
//! `home_tile_icons`); the trash and compose glyphs come from `command_icons`.

use gpui::{Rgba, rgb};

use crate::home_tile_icons::line_icon;

/// Stacked sheets: All Notes.
pub const ALL_NOTES: &[u8] =
    line_icon!(r#"<rect x="6" y="3" width="13" height="15" rx="2"/><path d="M3 7v11a3 3 0 0 0 3 3h10"/>"#);
/// An in-tray: the Inbox.
pub const INBOX: &[u8] =
    line_icon!(r#"<path d="M3 13l3-8h12l3 8v5a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zM3 13h5l1 3h6l1-3h5"/>"#);
/// A closed book: a notebook.
pub const NOTEBOOK: &[u8] =
    line_icon!(r#"<path d="M5 4a2 2 0 0 1 2-2h12v18H7a2 2 0 0 0-2 2zM5 4v18M9 7h6"/>"#);
pub const PLUS: &[u8] = line_icon!(r#"<path d="M12 5v14M5 12h14"/>"#);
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
/// The "/" menu's entries: H1-H3, lists, to-do, code, quote, divider, table, link, date.
pub const QI_HEADING1: &[u8] = line_icon!(r#"<path d="M3 6v12M11 6v12M3 12h8M16 10l3-2v10"/>"#);
pub const QI_HEADING2: &[u8] =
    line_icon!(r#"<path d="M3 6v12M11 6v12M3 12h8M15 10a2.5 2.5 0 0 1 5 0c0 3-5 5-5 8h5"/>"#);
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
