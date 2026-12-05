//! Left panel: the result rows plus a footer listing the keyboard shortcuts.
//! Only `visible_row_count` rows fit (fewer with bigger text); the window of
//! visible rows follows the selection (see `scroll_offset_to_show`).

use cast_indexing::AppEntry;
use gpui::{FontWeight, MouseButton, div, prelude::*, px, svg};

use crate::launcher_layout::{
    CARD_CORNER_RADIUS, LAUNCHER_EXPANDED_HEIGHT, LAUNCHER_PADDING, SEARCH_BAR_HEIGHT, result_panel_width,
};
use crate::launcher_theme::LauncherTheme;
use crate::app_icon_cache::AppIconCache;
use crate::keycap_hint::{KEY_DOWN, KEY_ENTER, KEY_ESCAPE, KEY_UP, render_key_hint};
use crate::result_icon::render_app_icon;
use crate::ui_strings::UiStrings;

/// Three bullet lines: "a list of results".
const LIST_ICON_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M4 5h3v3H4zm5 .5h11v2H9zM4 10.5h3v3H4zm5 .5h11v2H9zM4 16h3v3H4zm5 .5h11v2H9z"/></svg>"#;
/// GPUI's default line height, relative to the font size.
const LINE_HEIGHT: f32 = 1.618;
// The spacing below, in points (gpui's `py_2`, `gap_1`, `p_2` at 16pt rem).
const ROW_PADDING_Y: f32 = 8.;
const ROW_GAP: f32 = 4.;
const LIST_PADDING: f32 = 8.;
const FOOTER_PADDING_Y: f32 = 8.;
const CARD_BORDERS: f32 = 2.;

/// Icons track the text size: 22pt next to the default 14pt names.
fn row_icon_size(font_size: f32) -> f32 {
    (font_size * 1.6).round()
}

/// How many rows fit above the footer for this text size and card gap.
pub fn visible_row_count(font_size: f32, inner_gap: f32) -> usize {
    let row = (font_size * LINE_HEIGHT).max(row_icon_size(font_size)) + 2. * ROW_PADDING_Y;
    // + 1: the footer's top border.
    let footer = (font_size - 2.) * LINE_HEIGHT + 2. * FOOTER_PADDING_Y + 1.;
    let panel = LAUNCHER_EXPANDED_HEIGHT - 2. * LAUNCHER_PADDING - SEARCH_BAR_HEIGHT - inner_gap - CARD_BORDERS;
    let available = panel - footer - LIST_PADDING;
    // n rows have n - 1 gaps between them.
    (((available + ROW_GAP) / (row + ROW_GAP)).floor() as usize).max(1)
}

pub fn render_result_list_panel(
    results: &[AppEntry],
    selected_index: usize,
    scroll_offset: usize,
    visible_rows: usize,
    icons: &AppIconCache,
    theme: &LauncherTheme,
    strings: &'static UiStrings,
) -> impl IntoElement {
    let rows = div().flex_1().min_h_0().flex().flex_col().gap_1().p_2();
    let rows = if results.is_empty() {
        rows.child(div().px_3().py_2().text_color(theme.text_muted).child(strings.no_results))
    } else {
        let visible = results.iter().enumerate().skip(scroll_offset).take(visible_rows);
        rows.children(
            visible.map(|(index, app)| render_result_row(app, index == selected_index, icons, theme, strings)),
        )
    };

    div()
        .flex_none()
        .w(px(result_panel_width(theme.inner_gap)))
        .flex()
        .flex_col()
        .text_size(theme.text_body())
        .rounded(px(CARD_CORNER_RADIUS))
        .border_1()
        .border_color(theme.panel_border)
        .bg(theme.panel_bg)
        // A click on the card is not a click "outside" (which hides the launcher).
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(rows)
        .child(render_shortcut_footer(results.len(), theme, strings))
}

/// Smallest change to `current_offset` that keeps `selected_index` on screen.
pub fn scroll_offset_to_show(selected_index: usize, current_offset: usize, visible_rows: usize) -> usize {
    if selected_index < current_offset {
        selected_index
    } else if selected_index >= current_offset + visible_rows {
        selected_index + 1 - visible_rows
    } else {
        current_offset
    }
}

fn render_result_row(
    app: &AppEntry,
    is_selected: bool,
    icons: &AppIconCache,
    theme: &LauncherTheme,
    strings: &'static UiStrings,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_3()
        .px_3()
        .py_2()
        .rounded_lg()
        .when(is_selected, |row| row.bg(theme.row_selected_bg))
        .child(render_app_icon(app, icons, row_icon_size(theme.font_size)))
        .child(
            div()
                .flex_1()
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .child(app.name.clone()),
        )
        .child(div().flex_none().text_size(theme.text_small()).text_color(theme.text_muted).child(strings.row_kind_app))
}

/// Result count on the left (with a list glyph), keycap hints on the right.
fn render_shortcut_footer(result_count: usize, theme: &LauncherTheme, strings: &'static UiStrings) -> impl IntoElement {
    let icon_size = theme.text_small();
    let count = div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(svg().data(LIST_ICON_SVG).flex_none().size(icon_size).text_color(theme.text_muted))
        .child(format!("{result_count} {}", strings.results_suffix));
    let hints = div()
        .flex()
        .items_center()
        .gap_3()
        .child(render_key_hint(&[KEY_UP, KEY_DOWN], strings.hint_select, theme))
        .child(render_key_hint(&[KEY_ENTER], strings.hint_open, theme))
        .child(render_key_hint(&[KEY_ESCAPE], strings.hint_close, theme));

    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .px_3()
        .py_2()
        .border_t_1()
        .border_color(theme.panel_border)
        // Big or wide fonts: clip the hints inside the card rather than overflow it.
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(theme.text_small())
        .text_color(theme.text_muted)
        .child(count)
        .child(hints)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROWS: usize = 9;

    #[test]
    fn default_text_and_gap_fit_nine_rows() {
        assert_eq!(visible_row_count(14., 8.), 9);
    }

    #[test]
    fn bigger_text_fits_fewer_rows() {
        assert!(visible_row_count(18., 8.) < visible_row_count(14., 8.));
        assert!(visible_row_count(11., 8.) > visible_row_count(14., 8.));
    }

    #[test]
    fn offset_unchanged_while_selection_is_visible() {
        assert_eq!(scroll_offset_to_show(3, 0, ROWS), 0);
        assert_eq!(scroll_offset_to_show(ROWS - 1, 0, ROWS), 0);
    }

    #[test]
    fn moving_below_the_window_scrolls_down_by_one() {
        assert_eq!(scroll_offset_to_show(ROWS, 0, ROWS), 1);
    }

    #[test]
    fn moving_above_the_window_scrolls_up_to_selection() {
        assert_eq!(scroll_offset_to_show(2, 5, ROWS), 2);
    }

    #[test]
    fn wrapping_to_the_last_row_shows_the_final_page() {
        assert_eq!(scroll_offset_to_show(19, 0, ROWS), 19 + 1 - ROWS);
    }
}
