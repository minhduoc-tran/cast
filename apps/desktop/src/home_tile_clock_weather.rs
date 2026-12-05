//! The two richest home tiles: the clock (with the Vietnamese lunar date)
//! and the weather. Both have a roomy two-row and a compact one-row form.

use cast_home::TileId;
use cast_lunar::{VIETNAM_UTC_OFFSET_HOURS, solar_to_lunar};
use gpui::{Div, div, prelude::*};

use crate::home_screen::WeatherState;
use crate::home_strings::HomeStrings;
use crate::home_tile_icons as icons;
use crate::home_tile_views::{detail_text, hero_text, icon, sized_icon, title_text, value_text};
use crate::launcher_theme::LauncherTheme;
use crate::local_clock::local_now;

pub(crate) fn render_clock(is_tall: bool, theme: &LauncherTheme, strings: &HomeStrings) -> Div {
    let now = local_now();
    let lunar = solar_to_lunar(now.day, now.month, now.year, VIETNAM_UTC_OFFSET_HOURS);
    let time = format!("{:02}:{:02}", now.hour, now.minute);
    let date = strings.date(now.weekday, now.day, now.month);
    let lunar_label = if lunar.is_leap_month { strings.lunar_leap } else { strings.lunar };
    let lunar_block = div()
        .flex()
        .flex_col()
        .items_end()
        .child(title_text(format!("{}/{}", lunar.day, lunar.month), theme))
        .child(detail_text(lunar_label, theme));

    if !is_tall {
        return div()
            .size_full()
            .flex()
            .items_center()
            .justify_between()
            .child(div().flex().flex_col().child(value_text(time, theme)).child(detail_text(date, theme)))
            .child(lunar_block);
    }
    let badge = icon(icons::CLOCK, theme.text_muted);
    div()
        .size_full()
        .flex()
        .flex_col()
        .justify_between()
        .child(div().flex().justify_between().items_start().child(badge).child(lunar_block))
        .child(div().flex().flex_col().gap_1().child(hero_text(time, theme)).child(detail_text(date, theme)))
}

pub(crate) fn render_weather(weather: &WeatherState, is_tall: bool, theme: &LauncherTheme, strings: &HomeStrings) -> Div {
    let frame = div().size_full().flex().flex_col().justify_between();
    let report = match weather {
        WeatherState::Ready(report) => report,
        other => {
            let message = match other {
                WeatherState::Loading => strings.weather_loading,
                WeatherState::Failed => strings.weather_failed,
                _ => strings.weather_no_city,
            };
            return frame
                .child(icon(icons::tile_icon(TileId::Weather), theme.text_muted))
                .child(detail_text(message, theme));
        }
    };
    let temperature = format!("{:.0}°", report.temperature_c);
    let condition = detail_text(strings.weather_kind(report.kind), theme);
    if !is_tall {
        return frame
            .child(div().flex().items_center().justify_between().child(icon(icons::weather_icon(report.kind), theme.accent)).child(value_text(temperature, theme)))
            .child(condition);
    }
    let high_low = format!("{} {:.0}°   {} {:.0}°", strings.high, report.high_c, strings.low, report.low_c);
    frame
        .child(icon(icons::weather_icon(report.kind), theme.accent))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(hero_text(temperature, theme))
                .child(condition)
                .child(detail_text(high_low, theme))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(sized_icon(icons::DROPLET, 12., theme.text_muted))
                        .child(detail_text(format!("{}%", report.humidity_percent), theme)),
                ),
        )
}
