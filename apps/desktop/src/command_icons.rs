//! Icons for the built-in command results: a white line glyph on a coloured
//! rounded square (the same shape as an app icon, so rows line up). Glyphs
//! the home tiles already have are reused.

use cast_commands::CommandId;

use crate::home_tile_icons::{BLUETOOTH, COFFEE, LOCK, MOON, POWER, RESTART, WIFI, line_icon};

const SLEEP: &[u8] = line_icon!(r#"<path d="M4 5h6l-6 7h6M14 12h6l-6 7h6"/>"#);
const DISPLAY: &[u8] = line_icon!(r#"<rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 20h8M12 16v4"/>"#);
const SCREEN_SAVER: &[u8] = line_icon!(
    r#"<rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 20h8M12 16v4M12 7l1 2 2 1-2 1-1 2-1-2-2-1 2-1z"/>"#
);
const LOG_OUT: &[u8] = line_icon!(r#"<path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4M16 17l5-5-5-5M21 12H9"/>"#);
const TRASH: &[u8] =
    line_icon!(r#"<path d="M4 7h16M10 11v6M14 11v6M6 7l1 13a1 1 0 0 0 1 1h8a1 1 0 0 0 1-1l1-13M9 7V4h6v3"/>"#);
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
        CommandId::EjectDisks => (EJECT, GRAY),
        CommandId::ToggleDarkMode => (MOON, GRAY),
        CommandId::ToggleBluetooth => (BLUETOOTH, BLUE),
        CommandId::ToggleWifi => (WIFI, BLUE),
        CommandId::ToggleKeepAwake => (COFFEE, BROWN),
        CommandId::ToggleMute => (MUTE, TEAL),
        CommandId::ClipboardHistory => (CLIPBOARD, INDIGO),
        CommandId::SearchEmoji => (SMILEY, YELLOW),
        CommandId::OpenSettings => (SLIDERS, GRAY),
        CommandId::QuitCast => (QUIT, GRAY),
    }
}
