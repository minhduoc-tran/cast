//! Icons for the built-in command results: a white line glyph on a coloured
//! rounded square (the same shape as an app icon, so rows line up). Glyphs
//! the home tiles already have are reused.

use cast_commands::CommandId;
use cast_engine::SearchScope;

use crate::home_tile_icons::{BLUETOOTH, COFFEE, LOCK, MOON, POWER, RESTART, WIFI, line_icon};

const SLEEP: &[u8] = line_icon!(r#"<path d="M4 5h6l-6 7h6M14 12h6l-6 7h6"/>"#);
const DISPLAY: &[u8] = line_icon!(r#"<rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 20h8M12 16v4"/>"#);
const SCREEN_SAVER: &[u8] = line_icon!(
    r#"<rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 20h8M12 16v4M12 7l1 2 2 1-2 1-1 2-1-2-2-1 2-1z"/>"#
);
const LOG_OUT: &[u8] = line_icon!(r#"<path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4M16 17l5-5-5-5M21 12H9"/>"#);
/// Also a clip row's delete button.
pub const TRASH: &[u8] =
    line_icon!(r#"<path d="M4 7h16M10 11v6M14 11v6M6 7l1 13a1 1 0 0 0 1 1h8a1 1 0 0 0 1-1l1-13M9 7V4h6v3"/>"#);
/// ‹: back to the launcher (the camera and AI clean-up windows).
pub const BACK: &[u8] = line_icon!(r#"<path d="M15 5l-7 7 7 7"/>"#);
const EJECT: &[u8] = line_icon!(r#"<path d="M12 4l8 9H4zM4 19h16"/>"#);
const MUTE: &[u8] = line_icon!(r#"<path d="M11 5L6 9H3v6h3l5 4V5zM22 9l-6 6M16 9l6 6"/>"#);
const SLIDERS: &[u8] = line_icon!(
    r#"<path d="M4 6h9M17 6h3M4 12h3M11 12h9M4 18h11M19 18h1"/><circle cx="15" cy="6" r="2"/><circle cx="9" cy="12" r="2"/><circle cx="17" cy="18" r="2"/>"#
);
/// Also the clipboard rows' text glyph and the search bar icon in clipboard mode.
pub const CLIPBOARD: &[u8] = line_icon!(
    r#"<rect x="5" y="4" width="14" height="17" rx="2"/><rect x="9" y="2" width="6" height="4" rx="1"/><path d="M9 11h6M9 15h4"/>"#
);
/// A smiling face: the emoji picker (command icon and search bar glyph).
pub const SMILEY: &[u8] =
    line_icon!(r#"<circle cx="12" cy="12" r="9"/><path d="M8 14s1.5 2 4 2 4-2 4-2M9 9.5h.01M15 9.5h.01"/>"#);
/// A calculator: the answer row of an arithmetic query.
pub const CALCULATOR: &[u8] = line_icon!(
    r#"<rect x="5" y="3" width="14" height="18" rx="2"/><rect x="8" y="6" width="8" height="3" rx="0.5"/><path d="M8.5 13h.01M12 13h.01M15.5 13h.01M8.5 17h.01M12 17h.01M15.5 17h.01"/>"#
);
/// Orange keys, like a pocket calculator's.
pub const CALCULATOR_COLOR: u32 = 0xf09a1a;
/// A bookmarked text (from the clipboard history) wears the clipboard's glyph.
pub const TEXT_COLOR: u32 = 0x5856d6;
/// A document under a magnifier: file search (command icon and search bar glyph).
pub const FILE_SEARCH: &[u8] = line_icon!(
    r#"<path d="M13 3H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h5M13 3l5 5v3M13 3v5h5"/><circle cx="16.5" cy="16.5" r="3"/><path d="M18.7 18.7L21 21"/>"#
);
/// Stand-ins while a file's real icon can't be had.
pub const DOCUMENT: &[u8] =
    line_icon!(r#"<path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8zM14 3v5h5"/>"#);
pub const FOLDER: &[u8] = line_icon!(r#"<path d="M3 6a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>"#);
pub const FILE_COLOR: u32 = 0x0a84ff;
const APPS: &[u8] = line_icon!(
    r#"<rect x="4" y="4" width="6" height="6" rx="1.5"/><rect x="14" y="4" width="6" height="6" rx="1.5"/><rect x="4" y="14" width="6" height="6" rx="1.5"/><rect x="14" y="14" width="6" height="6" rx="1.5"/>"#
);
const CLOCK: &[u8] = line_icon!(r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>"#);
/// The "search the web" row.
pub const GLOBE: &[u8] =
    line_icon!(r#"<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/>"#);
pub const WEB_COLOR: u32 = 0x0a84ff;
/// An arrow into a tray (Lucide "download"): Check for Updates.
const DOWNLOAD: &[u8] = line_icon!(r#"<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4M7 10l5 5 5-5M12 15V3"/>"#);
/// A price tag: an alias, a short name stuck on an app.
pub const TAG: &[u8] =
    line_icon!(r#"<path d="M3 12V4a1 1 0 0 1 1-1h8l9 9-9 9z"/><circle cx="7.5" cy="7.5" r="1.5"/>"#);
/// A camera: `Open Camera` (command icon, search bar and card footer).
pub const CAMERA: &[u8] = line_icon!(
    r#"<path d="M3 8a2 2 0 0 1 2-2h2.5l1.5-2h6l1.5 2H19a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><circle cx="12" cy="13" r="3.5"/>"#
);
/// A notepad: `Notes`.
const NOTE: &[u8] = line_icon!(
    r#"<rect x="5" y="3" width="14" height="18" rx="2"/><path d="M5 8h14M9 12h6M9 16h4"/>"#
);
/// A pencil over a page: a new note.
pub const COMPOSE: &[u8] =
    line_icon!(r#"<path d="M12 4H6a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-6M17.5 3.5a2.1 2.1 0 0 1 3 3L12 15l-4 1 1-4z"/>"#);
/// A ribbon bookmark: `@bookmark` and the bookmark name chip.
pub const BOOKMARK: &[u8] = line_icon!(r#"<path d="M6 4a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v17l-6-4-6 4z"/>"#);
/// A four-point star: the welcome card.
const SPARKLE: &[u8] = line_icon!(r#"<path d="M12 3l2.4 6.6L21 12l-6.6 2.4L12 21l-2.4-6.6L3 12l6.6-2.4z"/>"#);
/// A broom: handle, then the brush with its bristles.
const BROOM: &[u8] = line_icon!(r#"<path d="M19 3l-7.5 7.5"/><path d="M9 9l6 6-2 6c-3 0-7-2-9-5l2-1-1-2z"/><path d="M8 17l2-2M11 19l1.5-2"/>"#);
const QUIT: &[u8] = line_icon!(r#"<circle cx="12" cy="12" r="9"/><path d="M15 9l-6 6M9 9l6 6"/>"#);

const INDIGO: u32 = 0x5856d6;
const PURPLE: u32 = 0x8e5cd9;
const BLUE: u32 = 0x0a84ff;
const TEAL: u32 = 0x2b9bb0;
const ORANGE: u32 = 0xe8833a;
const RED: u32 = 0xe5484d;
const GRAY: u32 = 0x6b7280;
const BROWN: u32 = 0xa16207;
const YELLOW: u32 = 0xe0a91b;

/// Glyph and background colour of a command's icon.
pub fn command_icon(command: CommandId) -> (&'static [u8], u32) {
    match command {
        CommandId::LockScreen => (LOCK, INDIGO),
        CommandId::Sleep => (SLEEP, PURPLE),
        CommandId::SleepDisplays => (DISPLAY, PURPLE),
        CommandId::ScreenSaver => (SCREEN_SAVER, TEAL),
        CommandId::Restart => (RESTART, ORANGE),
        CommandId::ShutDown => (POWER, RED),
        CommandId::LogOut => (LOG_OUT, ORANGE),
        CommandId::EmptyTrash => (TRASH, RED),
        CommandId::CleanAiJunk => (BROOM, TEAL),
        CommandId::EjectDisks => (EJECT, GRAY),
        CommandId::ToggleDarkMode => (MOON, GRAY),
        CommandId::ToggleBluetooth => (BLUETOOTH, BLUE),
        CommandId::ToggleWifi => (WIFI, BLUE),
        CommandId::ToggleKeepAwake => (COFFEE, BROWN),
        CommandId::ToggleMute => (MUTE, TEAL),
        CommandId::ClipboardHistory => (CLIPBOARD, INDIGO),
        CommandId::SearchEmoji => (SMILEY, YELLOW),
        CommandId::SearchFiles => (FILE_SEARCH, BLUE),
        CommandId::OpenCamera => (CAMERA, GRAY),
        CommandId::OpenNotes => (NOTE, YELLOW),
        CommandId::ManageAliases => (TAG, PURPLE),
        CommandId::Welcome => (SPARKLE, ORANGE),
        CommandId::OpenSettings => (SLIDERS, GRAY),
        // The circling arrow again, in another colour: "read it again".
        CommandId::ReloadConfig => (RESTART, TEAL),
        CommandId::CheckForUpdates => (DOWNLOAD, BLUE),
        CommandId::QuitCast => (QUIT, GRAY),
    }
}

/// Glyph and colour of a prefix row (`@app`, `@file`, …).
pub fn scope_icon(scope: SearchScope) -> (&'static [u8], u32) {
    match scope {
        SearchScope::Apps => (APPS, INDIGO),
        SearchScope::Files => (DOCUMENT, FILE_COLOR),
        SearchScope::Folders => (FOLDER, FILE_COLOR),
        SearchScope::Recent => (CLOCK, ORANGE),
        SearchScope::Bookmarks => (BOOKMARK, RED),
        SearchScope::Extensions => (APPS, INDIGO),
    }
}
