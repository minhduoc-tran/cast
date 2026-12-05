//! Settings → Home: the home screen switch, its layout (each preset with a
//! thumbnail of its grid), which tiles show, and the weather city.

use cast_config::CUSTOM_HOME_LAYOUT;
use cast_home::{HomeLayout, LayoutPreset};
use gpui::{ClickEvent, Context, Div, Stateful, div, prelude::*, px, rgb_to_hsla};
use gpui_ce_elements::editable_text::text_input;

use crate::home_strings::HomeStrings;
use crate::launcher_theme::LauncherTheme;
use crate::launcher_view::LauncherView;
use crate::settings_panel::{SettingsPanelProps, choice_chip, setting_row};
use crate::ui_strings::UiStrings;

const LABEL_WIDTH: f32 = 180.;
const THUMB_WIDTH: f32 = 54.;
const THUMB_HEIGHT: f32 = 22.;
const THUMB_GAP: f32 = 2.;

pub fn render_home_settings_tab(props: &SettingsPanelProps<'_>, cx: &mut Context<LauncherView>) -> impl IntoElement {
    let (theme, strings) = (props.theme, props.strings);
    let home = &props.settings.home;
    let home_strings = HomeStrings::for_language(props.settings.language);

    let enabled = home.enabled;
    let switch = render_switch("home-enabled", enabled, theme)
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_home_enabled(!enabled, cx)));

    let mut layouts: Vec<(&'static str, &'static str, HomeLayout)> = LayoutPreset::ALL
        .into_iter()
        .map(|preset| (preset.key(), preset_name(preset, strings), preset.layout()))
        .collect();
    if home.custom_layout.is_some() && home.layout.eq_ignore_ascii_case(CUSTOM_HOME_LAYOUT) {
        layouts.push((CUSTOM_HOME_LAYOUT, strings.home_layout_custom, props.home.full.clone()));
    } else if let Some(drawing) = &home.custom_layout
        && let Ok(layout) = cast_home::parse_layout(drawing)
    {
        layouts.push((CUSTOM_HOME_LAYOUT, strings.home_layout_custom, layout));
    }
    let layout_choices = div().flex().flex_wrap().gap_2().children(layouts.into_iter().enumerate().map(
        |(index, (key, name, layout))| {
            let selected = home.layout.eq_ignore_ascii_case(key);
            choice_chip(("home-layout", index), selected, theme)
                .flex_col()
                .gap_1()
                .py_2()
                .child(render_thumbnail(&layout, theme))
                .child(div().text_size(theme.text_small()).child(name))
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.set_home_layout(key, window, cx)))
        },
    ));

    let tile_choices = div().flex().flex_wrap().gap_2().children(props.home.full.tiles.iter().enumerate().map(
        |(index, tile)| {
            let tile_id = tile.id;
            choice_chip(("home-tile-toggle", index), !home.is_hidden(tile_id.key()), theme)
                .text_size(theme.text_small())
                .child(home_strings.title(tile_id))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle_home_tile(tile_id, cx)))
        },
    ));

    let city_field = div()
        .flex_1()
        .px_3()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(theme.panel_border)
        .bg(theme.badge_bg)
        .child(
            text_input("weather-city")
                .state(props.weather_city_input.downgrade())
                .placeholder(strings.home_weather_city_placeholder)
                .placeholder_color(theme.text_muted)
                .caret_color(rgb_to_hsla(theme.accent))
                .min_h_auto()
                .max_h_auto()
                .whitespace_nowrap(),
        );

    let note = match &props.home.issue {
        Some(issue) => div().text_color(theme.danger).child(format!("custom_layout: {issue}")),
        None => div().text_color(theme.text_muted).child(format!("{} config.toml", strings.home_custom_layout_hint)),
    };

    div()
        .flex()
        .flex_col()
        .gap_4()
        .pt_1()
        .child(setting_row(strings.home_enabled, LABEL_WIDTH, switch, theme))
        .child(setting_row(strings.home_layout, LABEL_WIDTH, layout_choices, theme))
        .child(setting_row(strings.home_tiles, LABEL_WIDTH, tile_choices, theme))
        .child(setting_row(strings.home_weather_city, LABEL_WIDTH, city_field, theme))
        .child(note.text_size(theme.text_small()))
}

fn preset_name(preset: LayoutPreset, strings: &UiStrings) -> &'static str {
    match preset {
        LayoutPreset::Classic => strings.home_layout_classic,
        LayoutPreset::System => strings.home_layout_system,
        LayoutPreset::Compact => strings.home_layout_compact,
    }
}

/// A pill switch: accent track with the knob right when on.
fn render_switch(id: &'static str, on: bool, theme: &LauncherTheme) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .w(px(38.))
        .h(px(22.))
        .p(px(2.))
        .rounded_full()
        .cursor_pointer()
        .flex()
        .when(on, |track| track.justify_end())
        .bg(if on { theme.accent } else { theme.panel_border })
        .child(div().size(px(18.)).rounded_full().bg(theme.text_primary))
}

/// The layout's grid in miniature, one block per tile.
fn render_thumbnail(layout: &HomeLayout, theme: &LauncherTheme) -> impl IntoElement {
    let columns = f32::from(layout.columns.max(1));
    let rows = f32::from(layout.rows.max(1));
    let cell_width = (THUMB_WIDTH - (columns - 1.) * THUMB_GAP) / columns;
    let cell_height = (THUMB_HEIGHT - (rows - 1.) * THUMB_GAP) / rows;
    let extent = |cells: u8, size: f32| f32::from(cells) * size + f32::from(cells.saturating_sub(1)) * THUMB_GAP;
    div().relative().w(px(THUMB_WIDTH)).h(px(THUMB_HEIGHT)).children(layout.tiles.iter().map(|tile| {
        div()
            .absolute()
            .left(px(f32::from(tile.col) * (cell_width + THUMB_GAP)))
            .top(px(f32::from(tile.row) * (cell_height + THUMB_GAP)))
            .w(px(extent(tile.col_span, cell_width)))
            .h(px(extent(tile.row_span, cell_height)))
            .rounded(px(2.))
            .bg(theme.accent)
            .opacity(0.75)
    }))
}
