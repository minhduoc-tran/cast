//! What each home tile shows. Tall tiles (two rows) get the roomy layout,
//! one-row tiles a compact one. Sizes derive from the theme's font size.

use cast_home::{PlacedTile, TileId};
use gpui::{AnyElement, Div, FontWeight, Rgba, SharedString, div, prelude::*, px, svg};

use crate::home_screen::{HomeStatus, toggle_state};
use crate::home_tile_clock_weather::{render_clock, render_weather};
use crate::home_strings::HomeStrings;
use crate::home_tile_icons as icons;
use crate::launcher_theme::LauncherTheme;

pub fn render_tile_content(
    placed: &PlacedTile,
    status: &HomeStatus,
    theme: &LauncherTheme,
    strings: &'static HomeStrings,
) -> AnyElement {
    let is_tall = placed.row_span >= 2;
    match placed.id {
        TileId::Clock => render_clock(is_tall, theme, strings),
        TileId::Bluetooth | TileId::Wifi | TileId::Theme | TileId::KeepAwake => {
            render_toggle(placed.id, status, theme, strings)
        }
        TileId::Battery => render_battery(status, is_tall, theme, strings),
        TileId::Disk => {
            let disk = status.snapshot.disk;
            let free = disk.map(|disk| disk.total_bytes.saturating_sub(disk.used_bytes));
            let detail = disk.map(|disk| format!("{}{}", strings.free_of, format_gigabytes(disk.total_bytes)));
            render_info(icons::DISK, strings.title(TileId::Disk), free, detail.filter(|_| is_tall), theme, strings)
        }
        TileId::Ram => {
            let memory = status.snapshot.memory;
            let detail = memory.map(|memory| format!("{}{}", strings.used_of, format_gigabytes(memory.total_bytes)));
            let used = memory.map(|memory| memory.used_bytes);
            render_info(icons::MEMORY, strings.title(TileId::Ram), used, detail.filter(|_| is_tall), theme, strings)
        }
        TileId::Weather => render_weather(&status.weather, is_tall, theme, strings),
        TileId::Restart | TileId::Shutdown | TileId::Lock => {
            render_action(placed.id, status.armed == Some(placed.id), theme, strings)
        }
    }
    .into_any_element()
}

/// Every tile icon is this size, so the grid reads as one set.
const TILE_ICON_SIZE: f32 = 20.;

pub(crate) fn icon(data: &'static [u8], color: Rgba) -> impl IntoElement {
    sized_icon(data, TILE_ICON_SIZE, color)
}

/// For glyphs inside a line of text (e.g. the humidity drop).
pub(crate) fn sized_icon(data: &'static [u8], size: f32, color: Rgba) -> impl IntoElement {
    svg().data(data).flex_none().size(px(size)).text_color(color)
}

// The tiles' whole type scale: four styles, shared by every tile.

/// Tile names and other labels ("Bluetooth", "Ổ đĩa", the lunar date).
pub(crate) fn title_text(text: impl Into<SharedString>, theme: &LauncherTheme) -> Div {
    div().text_size(theme.text_body()).font_weight(FontWeight::SEMIBOLD).truncate().child(text.into())
}

/// Secondary lines: states, dates, units, weather details.
pub(crate) fn detail_text(text: impl Into<SharedString>, theme: &LauncherTheme) -> Div {
    div().text_size(theme.text_small()).text_color(theme.text_muted).truncate().child(text.into())
}

/// A tile's reading: "45G", "35%", "27°" on one-row tiles.
pub(crate) fn value_text(text: impl Into<SharedString>, theme: &LauncherTheme) -> Div {
    display_text(text, VALUE_SCALE, theme)
}

/// The one big number of a two-row tile: the time, the temperature.
pub(crate) fn hero_text(text: impl Into<SharedString>, theme: &LauncherTheme) -> Div {
    display_text(text, HERO_SCALE, theme)
}

const VALUE_SCALE: f32 = 1.6;
const HERO_SCALE: f32 = 2.4;

fn display_text(text: impl Into<SharedString>, scale: f32, theme: &LauncherTheme) -> Div {
    let size = theme.font_size * scale;
    div().text_size(px(size)).line_height(px(size * 1.15)).font_weight(FontWeight::BOLD).child(text.into())
}

fn render_toggle(tile: TileId, status: &HomeStatus, theme: &LauncherTheme, strings: &HomeStrings) -> Div {
    let state = toggle_state(tile, status);
    let is_on = state == Some(true);
    let (icon_data, state_text) = match (tile, state) {
        (TileId::Theme, Some(true)) => (icons::MOON, strings.dark),
        (TileId::Theme, Some(false)) => (icons::SUN, strings.light),
        (_, Some(true)) => (icons::tile_icon(tile), strings.on),
        (_, Some(false)) => (icons::tile_icon(tile), strings.off),
        (_, None) => (icons::tile_icon(tile), strings.unknown),
    };
    let tint = if is_on { theme.accent } else { theme.text_muted };
    // Icon on top, words below: one column is too narrow for both side by side.
    div()
        .size_full()
        .flex()
        .flex_col()
        .justify_between()
        .child(icon(icon_data, tint))
        .child(
            div()
                .min_w_0()
                .flex()
                .flex_col()
                .child(title_text(strings.title(tile), theme))
                .child(detail_text(state_text, theme).text_color(tint)),
        )
}

/// Caption + big value (+ a detail line on tall tiles).
fn render_info(
    icon_data: &'static [u8],
    title: &str,
    bytes: Option<u64>,
    detail: Option<String>,
    theme: &LauncherTheme,
    strings: &HomeStrings,
) -> Div {
    let value = bytes.map(format_gigabytes).unwrap_or_else(|| strings.unknown.to_owned());
    div()
        .size_full()
        .flex()
        .flex_col()
        .justify_between()
        .child(div().flex().items_center().gap_2().child(icon(icon_data, theme.text_muted)).child(title_text(title.to_owned(), theme)))
        .child(div().flex().flex_col().child(value_text(value, theme)).children(detail.map(|detail| detail_text(detail, theme))))
}

/// One-row tiles show just the percentage (the icon says whether it's charging).
fn render_battery(status: &HomeStatus, is_tall: bool, theme: &LauncherTheme, strings: &HomeStrings) -> Div {
    let battery = status.snapshot.battery;
    let charging = battery.is_some_and(|battery| battery.charging);
    let value = battery.map_or_else(|| strings.unknown.to_owned(), |battery| format!("{}%", battery.percent));
    let state = if charging { strings.charging } else { strings.on_battery };
    div()
        .size_full()
        .flex()
        .flex_col()
        .justify_between()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(icon(if charging { icons::BATTERY_CHARGING } else { icons::BATTERY }, theme.text_muted))
                .child(title_text(strings.title(TileId::Battery), theme)),
        )
        .child(div().flex().flex_col().child(value_text(value, theme)).when(is_tall, |column| column.child(detail_text(state, theme))))
}

fn render_action(tile: TileId, is_armed: bool, theme: &LauncherTheme, strings: &HomeStrings) -> Div {
    let label = if is_armed { strings.press_again } else { strings.title(tile) };
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_1()
        // Power actions are red; locking is harmless, so it takes the accent.
        .child(icon(icons::tile_icon(tile), if tile == TileId::Lock { theme.accent } else { theme.danger }))
        .child(title_text(label, theme).text_color(if is_armed { theme.danger } else { theme.text_primary }))
}


/// Binary gigabytes like Activity Monitor: "169G", "4.3G".
pub fn format_gigabytes(bytes: u64) -> String {
    // Round to one decimal first, so 45.97 shows as "46G", not "46.0G".
    let tenths = (bytes as f64 / (1024. * 1024. * 1024.) * 10.).round();
    if tenths >= 1000. || tenths % 10. == 0. {
        format!("{:.0}G", tenths / 10.)
    } else {
        format!("{:.1}G", tenths / 10.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1024 * 1024 * 1024;

    #[test]
    fn gigabytes_drop_decimals_when_large_or_whole() {
        assert_eq!(format_gigabytes(169 * GIB + GIB / 3), "169G");
        assert_eq!(format_gigabytes(16 * GIB), "16G");
        assert_eq!(format_gigabytes(4 * GIB + 3 * GIB / 10), "4.3G");
        assert_eq!(format_gigabytes(45 * GIB + 97 * GIB / 100), "46G");
    }
}
