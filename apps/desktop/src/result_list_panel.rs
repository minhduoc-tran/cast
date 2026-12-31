//! Left panel: the result rows plus a footer listing the keyboard shortcuts.
//! Only `visible_row_count` rows fit (fewer with bigger text); the window of
//! visible rows follows the selection (see `scroll_offset_to_show`).

use cast_commands::CommandId;
use cast_engine::{Aliases, Bookmarks, SearchHit};
use std::rc::Rc;

use gpui::{App, Div, Rgba, Window, div, prelude::*, px, svg};

use crate::launcher_layout::LauncherGeometry;
use crate::launcher_theme::LauncherTheme;
use crate::list_wheel_scroll::OnListScroll;
use crate::alias_strings::AliasStrings;
use crate::app_icon_cache::AppIconCache;
use crate::clipboard_strings::ClipboardStrings;
use crate::file_actions::FileActionStrings;
use crate::keycap_hint::{KEY_DOWN, KEY_ENTER, KEY_ESCAPE, KEY_UP, render_key_hint};
use crate::result_row::{ResultRowProps, render_result_row};
use crate::search_scope_strings::ScopeStrings;
use crate::web_search_strings::WebSearchStrings;
use crate::ui_strings::UiStrings;

/// Three bullet lines: "a list of results".
const LIST_ICON_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M4 5h3v3H4zm5 .5h11v2H9zM4 10.5h3v3H4zm5 .5h11v2H9zM4 16h3v3H4zm5 .5h11v2H9z"/></svg>"#;
/// GPUI's default line height, relative to the font size.
const LINE_HEIGHT: f32 = 1.618;
// The spacing below, in points (gpui's `gap_1`, `p_2` at 16pt rem).
const ROW_PADDING_Y: f32 = 8.;
const ROW_GAP: f32 = 4.;
const LIST_PADDING: f32 = 8.;
const FOOTER_PADDING_Y: f32 = 8.;
const CARD_BORDERS: f32 = 2.;

/// A row's height for this text size.
fn row_height(font_size: f32) -> f32 {
    // Use whole points for both children and highlight. Rounding only the
    // final highlight position otherwise accumulates an error on lower rows.
    // The centred icon can use part of the padding without changing the row pitch.
    (font_size * LINE_HEIGHT).round() + 2. * ROW_PADDING_Y
}

/// From one row's top to the next one's: what a wheel scroll of one row covers.
pub fn row_pitch(font_size: f32) -> f32 {
    row_height(font_size) + ROW_GAP
}

/// How many rows fit above the footer for this text size, card gap and
/// launcher size.
pub fn visible_row_count(font_size: f32, inner_gap: f32, geometry: &LauncherGeometry) -> usize {
    let row = row_height(font_size);
    // + 1: the footer's top border.
    let footer = (font_size - 2.) * LINE_HEIGHT + 2. * FOOTER_PADDING_Y + 1.;
    let panel = geometry.content_height(inner_gap) - CARD_BORDERS;
    let available = panel - footer - LIST_PADDING;
    // n rows have n - 1 gaps between them.
    (((available + ROW_GAP) / (row + ROW_GAP)).floor() as usize).max(1)
}

pub struct ResultListProps<'a> {
    pub plugin_install: crate::plugin_install::InstallProgress,
    pub results: &'a [SearchHit],
    pub selection: crate::selection_motion::SelectionFrame,
    pub scroll_offset: usize,
    pub visible_rows: usize,
    pub armed_command: Option<CommandId>,
    pub armed_trash: Option<&'a std::path::Path>,
    /// `false` when Enter can only copy an answer (no hotkey: the app quits on hide).
    pub can_paste: bool,
    /// Shown instead of rows when there are none.
    pub empty_message: gpui::SharedString,
    /// The web row's engine ("Google").
    pub web_engine: &'a str,
    /// Shown on the rows of apps and commands that have one.
    pub aliases: &'a Aliases,
    /// Under `@bookmark` only: the names the rows' bookmarks were given.
    pub bookmarks: Option<&'a Bookmarks>,
    /// Their rows get a dot under the icon.
    pub running_apps: &'a crate::running_apps::RunningApps,
    /// An alias is being typed (⌘⇧A): Enter saves it, Esc cancels.
    pub is_typing_alias: bool,
    /// `Manage Aliases`: Enter sets an alias, ⌃X removes it.
    pub is_alias_mode: bool,
    pub icons: &'a AppIconCache,
    /// A row was clicked: picks it and does what Enter does.
    pub on_click: OnRowClick,
    /// The wheel or trackpad scrolled over the rows.
    pub on_scroll: OnListScroll,
    pub theme: &'a LauncherTheme,
    pub strings: &'static UiStrings,
}

/// Called with the index (in the whole list, not just the rows on screen) of the clicked row.
pub type OnRowClick = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// The column the rows sit in; it takes the wheel and trackpad scrolls over them.
pub fn scrollable_rows(
    on_scroll: OnListScroll,
    selection: crate::selection_motion::SelectionFrame,
    count: usize,
    theme: &LauncherTheme,
) -> Div {
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .relative()
        .gap(px(ROW_GAP))
        .p(px(LIST_PADDING))
        // Paint behind every row, including the one the highlight is leaving.
        // This child has no listeners and never changes row layout or hitboxes.
        .when(selection.index < count, |rows| rows.child(
            div()
                .absolute()
                .top(px(LIST_PADDING + selection.row * row_pitch(theme.font_size)))
                .left(px(LIST_PADDING))
                .right(px(LIST_PADDING))
                .h(px(row_height(theme.font_size)))
                .rounded_lg()
                .bg(theme.row_selected_bg)
                .opacity(selection.opacity),
        ))
        .on_scroll_wheel(move |event, window, cx| on_scroll(event, window, cx))
}

/// A list row the mouse can pick: a pointer, a faint highlight under it, and a click that reports
/// `index`.
pub fn clickable_row(
    name: &'static str,
    index: usize,
    is_selected: bool,
    on_click: &OnRowClick,
    theme: &LauncherTheme,
    row: impl IntoElement,
) -> impl IntoElement {
    let on_click = on_click.clone();
    let hover = Rgba { alpha: theme.row_selected_bg.alpha * 0.5, ..theme.row_selected_bg };
    div()
        .id((name, index))
        .flex_none()
        .h(px(row_height(theme.font_size)))
        .rounded_lg()
        .cursor_pointer()
        .when(!is_selected, |row| row.hover(move |row| row.bg(hover)))
        .on_click(move |_, window, cx| on_click(index, window, cx))
        .child(row)
}

pub fn render_result_list_panel(props: ResultListProps<'_>) -> impl IntoElement {
    let ResultListProps {
        results,
        plugin_install,
        selection,
        scroll_offset,
        visible_rows,
        armed_command,
        armed_trash,
        can_paste,
        empty_message,
        web_engine,
        aliases,
        bookmarks,
        running_apps,
        is_typing_alias,
        is_alias_mode,
        icons,
        on_click,
        on_scroll,
        theme,
        strings,
    } = props;
    let selected_index = selection.index;
    let rows = scrollable_rows(on_scroll, selection, results.len(), theme);
    let rows = if results.is_empty() {
        rows.child(div().px_3().py_2().text_color(theme.text_muted).child(empty_message))
    } else {
        let visible = results.iter().enumerate().skip(scroll_offset).take(visible_rows);
        rows.children(visible.map(|(index, hit)| {
            let is_selected = index == selected_index;
            let row = render_result_row(ResultRowProps {
                hit,
                plugin_install: plugin_install.clone(),
                armed_command,
                armed_trash,
                web_engine,
                alias: aliases.of(hit),
                bookmark_name: bookmarks.and_then(|bookmarks| bookmarks.name_of(hit)),
                is_running: matches!(hit, SearchHit::App(app) if running_apps.contains(app)),
                icons,
                theme,
                strings,
            });
            clickable_row("result-row", index, is_selected, &on_click, theme, row)
        }))
    };
    // Enter opens an app or a file, runs a command, pastes (or copies) an answer.
    let clip_strings = ClipboardStrings::for_language(strings.language);
    let selected = results.get(selected_index);
    let enter_hint = match selected {
        Some(SearchHit::InstallPlugin(offer)) => plugin_install.of(offer).label(strings.language),
        Some(SearchHit::Update(update)) => plugin_install.update_label(update, strings.language),
        Some(SearchHit::Command(_) | SearchHit::Plugin(_)) => strings.hint_run,
        Some(SearchHit::Calculation(_) | SearchHit::Text(_)) if can_paste => clip_strings.hint_paste,
        Some(SearchHit::Calculation(_) | SearchHit::Text(_)) => clip_strings.hint_copy,
        Some(SearchHit::Scope(_)) => ScopeStrings::for_language(strings.language).hint_use,
        Some(SearchHit::WebSearch(_)) => WebSearchStrings::for_language(strings.language).hint_search,
        _ => strings.hint_open,
    };
    let enter = render_key_hint(&[KEY_ENTER], enter_hint, theme);
    let close = render_key_hint(&[KEY_ESCAPE], strings.hint_close, theme);
    // ↑↓'s place goes to what is worth knowing there: ⌘Enter copies only an
    // answer that Enter pastes; ⌘K lists a file's actions.
    let second = match selected {
        Some(SearchHit::Calculation(_)) if can_paste => Some((&["⌘", KEY_ENTER][..], clip_strings.hint_copy)),
        Some(SearchHit::Update(_)) => {
            Some((&["⌘", "K"][..], crate::app_update_strings::AppUpdateStrings::for_language(strings.language).later))
        }
        Some(SearchHit::File(_) | SearchHit::App(_) | SearchHit::Command(_) | SearchHit::Text(_)) => {
            Some((&["⌘", "K"][..], FileActionStrings::for_language(strings.language).hint_actions))
        }
        _ => None,
    };
    let alias_strings = AliasStrings::for_language(strings.language);
    let hints = match second {
        _ if is_typing_alias => vec![
            render_key_hint(&[KEY_ENTER], alias_strings.hint_save, theme),
            render_key_hint(&[KEY_ESCAPE], alias_strings.hint_cancel, theme),
        ],
        _ if is_alias_mode => vec![
            render_key_hint(&[KEY_ENTER], alias_strings.hint_set, theme),
            render_key_hint(&["⌃", "X"], alias_strings.hint_remove, theme),
            render_key_hint(&[KEY_ESCAPE], strings.settings_back_hint, theme),
        ],
        // No room for a third in Vietnamese on Glass.
        Some((keys, hint)) if matches!(selected, Some(SearchHit::Update(_))) => {
            vec![enter, render_key_hint(keys, hint, theme)]
        }
        Some((keys, hint)) => vec![enter, render_key_hint(keys, hint, theme), close],
        None => vec![render_key_hint(&[KEY_UP, KEY_DOWN], strings.hint_select, theme), enter, close],
    };
    list_card(theme).child(rows).child(render_shortcut_footer(results.len(), hints, theme, strings))
}

/// The left card: fixed width, rounded and bordered.
pub fn list_card(theme: &LauncherTheme) -> Div {
    theme.launcher_panel()
        .flex_none()
        .w(px(theme.geometry.result_panel_width(theme.inner_gap)))
        .flex()
        .flex_col()
        .text_size(theme.text_body())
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

/// Result count on the left (with a list glyph), keycap hints on the right.
pub fn render_shortcut_footer(
    result_count: usize,
    hints: Vec<Div>,
    theme: &LauncherTheme,
    strings: &'static UiStrings,
) -> impl IntoElement {
    let icon_size = theme.text_small();
    // Leave room for the actions near the rounded edge of the Glass sheet.
    let compact = theme.is_glass && theme.geometry.result_panel_width(theme.inner_gap) < 30. * (theme.font_size - 2.);
    let counter = if compact {
        result_count.to_string()
    } else {
        format!("{result_count} {}", strings.results_suffix)
    };
    let count = div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(svg().data(LIST_ICON_SVG).flex_none().size(icon_size).text_color(theme.text_muted))
        .child(counter);
    let hints = div().flex().items_center().gap_3().when(compact, |row| row.gap_2()).children(hints);

    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .px_3()
        .py_2()
        .when(theme.is_glass, |footer| footer.ml(px(12.)).pl(px(6.)).pr(px(8.)))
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

    const MEDIUM: LauncherGeometry = LauncherGeometry::MEDIUM;

    #[test]
    fn default_text_and_gap_fit_nine_rows() {
        assert_eq!(visible_row_count(14., 8., &MEDIUM), 9);
    }

    #[test]
    fn selection_and_rows_use_the_same_whole_point_pitch() {
        assert_eq!(row_pitch(14.), 43.);
        for size in [11., 12.5, 14., 16., 18.] {
            assert_eq!(row_pitch(size).fract(), 0.);
        }
    }

    #[test]
    fn bigger_text_fits_fewer_rows() {
        assert!(visible_row_count(18., 8., &MEDIUM) < visible_row_count(14., 8., &MEDIUM));
        assert!(visible_row_count(11., 8., &MEDIUM) > visible_row_count(14., 8., &MEDIUM));
    }

    #[test]
    fn a_bigger_launcher_fits_more_rows() {
        let [small, medium, large] = cast_config::LauncherSize::ALL.map(LauncherGeometry::for_size);
        assert!(visible_row_count(14., 8., &small) < visible_row_count(14., 8., &medium));
        assert!(visible_row_count(14., 8., &large) > visible_row_count(14., 8., &medium));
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
