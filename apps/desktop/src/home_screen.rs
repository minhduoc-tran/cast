//! The home screen: a grid of tiles under the search bar while the query is
//! empty (look's "super actions"). Each tile sits at the rectangle
//! `launcher_layout::home_tile_rect` gives, the same one its glass uses.
//! Tile contents are drawn by `home_tile_views`; the live state they show
//! and what clicks do live in `launcher_view::home_actions`.

use cast_config::Language;
use cast_home::{HomeLayout, PlacedTile, TileId};
use cast_system::{SystemSnapshot, WeatherReport};
use gpui::{ClickEvent, Context, MouseButton, div, prelude::*, px, relative};

use crate::home_strings::HomeStrings;
use crate::home_tile_views::render_tile_content;
use crate::launcher_layout::{
    CARD_CORNER_RADIUS, HOME_ROW_HEIGHT, LAUNCHER_PADDING, LAUNCHER_WIDTH, SEARCH_BAR_HEIGHT, home_tile_rect,
};
use crate::launcher_theme::LauncherTheme;
use crate::launcher_view::LauncherView;

/// The same inset on all four sides of every tile.
const TILE_PADDING: f32 = 12.;
const TILE_LINE_HEIGHT: f32 = 1.25;

/// Live values the tiles show.
#[derive(Default)]
pub struct HomeStatus {
    pub snapshot: SystemSnapshot,
    pub keep_awake_on: bool,
    pub weather: WeatherState,
    /// Shut down / restart waiting for the confirming second press.
    pub armed: Option<TileId>,
}

#[derive(Debug, Clone, Default)]
pub enum WeatherState {
    #[default]
    NoCity,
    Loading,
    Ready(WeatherReport),
    Failed,
}

pub struct HomeScreenProps<'a> {
    /// Visible tiles only (hidden ones already removed).
    pub layout: &'a HomeLayout,
    pub status: &'a HomeStatus,
    pub theme: &'a LauncherTheme,
    pub language: Language,
}

/// Toggles and actions respond to clicks; the rest are readouts.
pub fn is_pressable(tile: TileId) -> bool {
    matches!(
        tile,
        TileId::Bluetooth
            | TileId::Wifi
            | TileId::Theme
            | TileId::KeepAwake
            | TileId::Restart
            | TileId::Shutdown
            | TileId::Lock
    )
}

/// Whether a toggle tile is on, as the tile shows it (`None` = unknown).
pub fn toggle_state(tile: TileId, status: &HomeStatus) -> Option<bool> {
    match tile {
        TileId::Bluetooth => status.snapshot.bluetooth_on,
        TileId::Wifi => status.snapshot.wifi_on,
        TileId::Theme => status.snapshot.dark_mode,
        TileId::KeepAwake => Some(status.keep_awake_on),
        _ => None,
    }
}

pub fn home_grid_height(rows: u8, inner_gap: f32) -> f32 {
    let rows = f32::from(rows.max(1));
    rows * HOME_ROW_HEIGHT + (rows - 1.) * inner_gap
}

pub fn render_home_screen(props: HomeScreenProps<'_>, cx: &mut Context<LauncherView>) -> impl IntoElement {
    let HomeScreenProps { layout, theme, .. } = props;
    let strings = HomeStrings::for_language(props.language);
    // The grid container starts where the first tile row does.
    let origin_x = LAUNCHER_PADDING;
    let origin_y = LAUNCHER_PADDING + SEARCH_BAR_HEIGHT + theme.inner_gap;

    div()
        .relative()
        .flex_none()
        .w_full()
        .h(px(home_grid_height(layout.rows, theme.inner_gap)))
        .children(layout.tiles.iter().enumerate().map(|(index, placed)| {
            let rect = home_tile_rect(
                layout.columns,
                (placed.col, placed.row, placed.col_span, placed.row_span),
                LAUNCHER_WIDTH,
                theme.inner_gap,
            );
            div()
                .absolute()
                .left(px(rect.x - origin_x))
                .top(px(rect.y - origin_y))
                .w(px(rect.width))
                .h(px(rect.height))
                .child(render_tile(index, placed, &props, strings, cx))
        }))
}

fn render_tile(
    index: usize,
    placed: &PlacedTile,
    props: &HomeScreenProps<'_>,
    strings: &'static HomeStrings,
    cx: &mut Context<LauncherView>,
) -> impl IntoElement {
    let theme = props.theme;
    let tile = placed.id;
    let is_active = toggle_state(tile, props.status) == Some(true);
    let is_armed = props.status.armed == Some(tile);
    let border = if is_armed { theme.danger } else { theme.panel_border };

    div()
        .id(("home-tile", index))
        .size_full()
        .overflow_hidden()
        .p(px(TILE_PADDING))
        // Tighter than GPUI's default 1.618: a one-row tile holds an icon and
        // two text lines inside its padding only at this line height.
        .line_height(relative(TILE_LINE_HEIGHT))
        .rounded(px(CARD_CORNER_RADIUS))
        .border_1()
        .border_color(border)
        .bg(if is_active { theme.row_selected_bg } else { theme.panel_bg })
        // A click on a tile is not a click "outside" (which hides the launcher).
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .when(is_pressable(tile), |frame| {
            frame
                .cursor_pointer()
                .hover(|frame| frame.border_color(theme.accent))
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.press_home_tile(tile, window, cx)))
        })
        .child(render_tile_content(placed, props.status, theme, strings))
}
