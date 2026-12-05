//! Line icons for the home tiles (24×24, 2pt round strokes). GPUI draws an
//! SVG as an alpha mask, so each icon takes the colour of its `text_color`.
//! Artwork stays inside roughly 3..21 so every icon has the same optical
//! size (a shape filling the whole box reads bigger than a thin one).

use cast_home::TileId;
use cast_system::WeatherKind;

/// Wraps stroke paths in the shared `<svg>` header.
macro_rules! line_icon {
    ($body:literal) => {
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">"#,
            $body,
            "</svg>"
        )
        .as_bytes()
    };
}
/// Shared with `command_icons`.
pub(crate) use line_icon;

pub const CLOCK: &[u8] = line_icon!(r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>"#);
pub const BLUETOOTH: &[u8] = line_icon!(r#"<path d="M7 7l10 10-5 5V2l5 5L7 17"/>"#);
pub const WIFI: &[u8] = line_icon!(
    r#"<path d="M2 9a15 15 0 0 1 20 0M5 12.5a10 10 0 0 1 14 0M8.5 16a5 5 0 0 1 7 0"/><path d="M12 20h.01"/>"#
);
pub const MOON: &[u8] = line_icon!(r#"<path d="M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z"/>"#);
pub const SUN: &[u8] = line_icon!(
    r#"<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/>"#
);
pub const COFFEE: &[u8] = line_icon!(
    r#"<path d="M4 9h12v5a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5V9zM16 11h1.5a2.5 2.5 0 0 1 0 5H16M8 3v3M12 3v3"/>"#
);
pub const BATTERY: &[u8] = line_icon!(r#"<rect x="3" y="8" width="15" height="8" rx="2"/><path d="M21 11v2"/>"#);
pub const BATTERY_CHARGING: &[u8] =
    line_icon!(r#"<rect x="3" y="8" width="15" height="8" rx="2"/><path d="M21 11v2M11 9.5l-2 2.5h3l-2 2.5"/>"#);
pub const DISK: &[u8] =
    line_icon!(r#"<rect x="4" y="6" width="16" height="12" rx="2"/><path d="M4 13h16M8 15.5h.01M11 15.5h.01"/>"#);
pub const MEMORY: &[u8] = line_icon!(
    r#"<rect x="7" y="7" width="10" height="10" rx="1.5"/><path d="M10 10h4v4h-4zM10 4v3M14 4v3M10 17v3M14 17v3M4 10h3M4 14h3M17 10h3M17 14h3"/>"#
);
pub const POWER: &[u8] = line_icon!(r#"<path d="M12 2v10M18.4 6.6a9 9 0 1 1-12.8 0"/>"#);
pub const RESTART: &[u8] = line_icon!(r#"<path d="M3 12a9 9 0 1 0 3-6.7L3 8M3 3v5h5"/>"#);
pub const LOCK: &[u8] =
    line_icon!(r#"<rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V7.5a4 4 0 0 1 8 0V11"/>"#);
pub const DROPLET: &[u8] = line_icon!(r#"<path d="M12 3s6 6.5 6 11a6 6 0 0 1-12 0c0-4.5 6-11 6-11z"/>"#);

const CLOUD: &[u8] = line_icon!(r#"<path d="M17.5 19H8a5 5 0 1 1 1-9.9A6 6 0 0 1 20 11.5a3.75 3.75 0 0 1-2.5 7.5z"/>"#);
const PARTLY_CLOUDY: &[u8] = line_icon!(
    r#"<path d="M8 2v1.5M3.5 6.5H2M4.4 3.4l1 1M11.6 3.4l-1 1"/><path d="M5.2 10a3.5 3.5 0 0 1 6.2-3.2"/><path d="M17 21H9a4 4 0 1 1 .8-7.9A5 5 0 0 1 19 14.5a3.25 3.25 0 0 1-2 6.5z"/>"#
);
const FOG: &[u8] = line_icon!(r#"<path d="M4 9h16M3 13h18M6 17h12M9 21h6"/>"#);
const DRIZZLE: &[u8] = line_icon!(
    r#"<path d="M16.5 15H8a4.5 4.5 0 1 1 .9-8.9A5.5 5.5 0 0 1 19 8.5a3.25 3.25 0 0 1-2.5 6.5z"/><path d="M8 19v1M12 19v1M16 19v1"/>"#
);
const RAIN: &[u8] = line_icon!(
    r#"<path d="M16.5 15H8a4.5 4.5 0 1 1 .9-8.9A5.5 5.5 0 0 1 19 8.5a3.25 3.25 0 0 1-2.5 6.5z"/><path d="M8 18l-1 3M12 18l-1 3M16 18l-1 3"/>"#
);
const SNOW: &[u8] = line_icon!(
    r#"<path d="M16.5 15H8a4.5 4.5 0 1 1 .9-8.9A5.5 5.5 0 0 1 19 8.5a3.25 3.25 0 0 1-2.5 6.5z"/><path d="M8 19h.01M12 21h.01M16 19h.01M10 22h.01M14 18h.01"/>"#
);
const THUNDER: &[u8] = line_icon!(
    r#"<path d="M16.5 15H8a4.5 4.5 0 1 1 .9-8.9A5.5 5.5 0 0 1 19 8.5a3.25 3.25 0 0 1-2.5 6.5z"/><path d="M13 14l-3 4h4l-3 4"/>"#
);

pub fn weather_icon(kind: WeatherKind) -> &'static [u8] {
    match kind {
        WeatherKind::Clear => SUN,
        WeatherKind::PartlyCloudy => PARTLY_CLOUDY,
        WeatherKind::Cloudy => CLOUD,
        WeatherKind::Fog => FOG,
        WeatherKind::Drizzle => DRIZZLE,
        WeatherKind::Rain => RAIN,
        WeatherKind::Snow => SNOW,
        WeatherKind::Thunderstorm => THUNDER,
    }
}

/// The resting icon of each tile (state-dependent ones pick their own).
pub fn tile_icon(tile: TileId) -> &'static [u8] {
    match tile {
        TileId::Clock => CLOCK,
        TileId::Bluetooth => BLUETOOTH,
        TileId::Wifi => WIFI,
        TileId::Theme => MOON,
        TileId::KeepAwake => COFFEE,
        TileId::Battery => BATTERY,
        TileId::Disk => DISK,
        TileId::Ram => MEMORY,
        TileId::Weather => PARTLY_CLOUDY,
        TileId::Restart => RESTART,
        TileId::Shutdown => POWER,
        TileId::Lock => LOCK,
    }
}
