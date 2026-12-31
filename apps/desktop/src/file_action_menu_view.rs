//! The ⌘K menu for a file, folder, app or command, drawn in the right card
//! in place of its details: the item at the top, then every action with its
//! shortcut, or the apps that can open a file ("Open With"). ↑↓ move, Enter
//! runs, Esc goes back (or closes), ⌘K closes.

use std::sync::Arc;

use cast_config::Language;
use cast_engine::SearchHit;
use gpui::{AnyElement, Div, FontWeight, RenderImage, SharedString, div, img, prelude::*, px};

use crate::extension_strings::ExtensionStrings;
use crate::file_actions::{FileAction, FileActionMenu, FileActionStrings};
use crate::keycap_hint::render_keycap;
use crate::launcher_theme::LauncherTheme;
use crate::result_detail_panel::{detail_card, detail_icon_size, render_detail_header};
use crate::clipboard_strings::ClipboardStrings;
use crate::ui_strings::UiStrings;

/// Apps listed at once (fewer if they don't fit); the window follows the
/// selection past them.
const VISIBLE_APPS: usize = 9;
// The spacing below, in points (`menu_row`, the rows' gap, `detail_card`'s
// `p_4` and the header's `gap_3`), and gpui's default line height.
const ROW_PADDING_Y: f32 = 6.;
const ROW_GAP: f32 = 2.;
const CARD_PADDING: f32 = 16.;
const CARD_BORDERS: f32 = 2.;
const HEADER_GAP: f32 = 12.;
const LINE_HEIGHT: f32 = 1.618;

/// How many menu rows fit under the header for this text size and card
/// gap: a file has 11 actions, one more than the default size holds.
fn visible_menu_rows(theme: &LauncherTheme) -> usize {
    let card = theme.geometry.content_height(theme.inner_gap);
    let available = card - CARD_BORDERS - 2. * CARD_PADDING - detail_icon_size(theme) - HEADER_GAP;
    let row = (theme.font_size - 2.) * LINE_HEIGHT + 2. * ROW_PADDING_Y;
    // n rows have n - 1 gaps between them.
    (((available + ROW_GAP) / (row + ROW_GAP)).floor() as usize).max(1)
}

/// The first of `visible` rows shown so that `selected` is among them.
fn first_visible_row(selected: usize, visible: usize) -> usize {
    selected.saturating_sub(visible.saturating_sub(1))
}

pub struct FileActionMenuProps<'a> {
    pub hit: &'a SearchHit,
    /// Its name as the row shows it.
    pub title: SharedString,
    pub menu: &'a FileActionMenu,
    /// The file's icon, already drawn at the detail header's size.
    pub icon: AnyElement,
    /// One per `menu.apps`, while the "Open With" list shows.
    pub app_icons: Vec<Option<Arc<RenderImage>>>,
    /// ⌃X was pressed once on this file or extension: Move to Trash / Uninstall waits for a second.
    pub is_trash_armed: bool,
    /// The Bookmark row removes it instead.
    pub is_bookmarked: bool,
    /// Open on a bookmarked text pastes it (else only copies).
    pub can_paste: bool,
    pub language: Language,
    pub theme: &'a LauncherTheme,
}

pub fn render_file_action_menu(props: FileActionMenuProps<'_>) -> impl IntoElement {
    let FileActionMenuProps { hit, title, menu, icon, app_icons, is_trash_armed, is_bookmarked, can_paste, language, theme } =
        props;
    let strings = FileActionStrings::for_language(language);
    let clip_strings = ClipboardStrings::for_language(language);
    let open_label = match hit {
        SearchHit::Command(_) => Some(UiStrings::for_language(language).hint_run),
        SearchHit::Update(_) => Some(ExtensionStrings::for_language(language).update),
        SearchHit::Text(_) if can_paste => Some(clip_strings.hint_paste),
        SearchHit::Text(_) => Some(clip_strings.hint_copy),
        _ => None,
    };
    let state = RowState { is_trash_armed, is_bookmarked, open_label };

    let visible = visible_menu_rows(theme);
    let (badge, rows): (&'static str, Vec<Div>) = match menu.app_selected {
        Some(selected) => {
            let visible = visible.min(VISIBLE_APPS);
            (strings.open_with_title, render_app_rows(menu, selected, visible, app_icons, strings, theme))
        }
        None => (strings.menu_title, render_action_rows(hit, menu, state, visible, language, strings, theme)),
    };
    detail_card(theme)
        .gap_3()
        .child(render_detail_header(icon, title, badge, theme))
        .child(div().flex().flex_col().gap(px(2.)).text_size(theme.text_small()).children(rows))
}

/// What changes a row's label.
#[derive(Clone, Copy)]
struct RowState {
    is_trash_armed: bool,
    is_bookmarked: bool,
    /// Open's label when it doesn't open: "Run" a command, "Paste" a text.
    open_label: Option<&'static str>,
}

fn render_action_rows(
    hit: &SearchHit,
    menu: &FileActionMenu,
    state: RowState,
    visible: usize,
    language: Language,
    strings: &'static FileActionStrings,
    theme: &LauncherTheme,
) -> Vec<Div> {
    FileAction::rows_for(hit)
        .iter()
        .enumerate()
        .skip(first_visible_row(menu.selected, visible))
        .take(visible)
        .map(|(index, &action)| {
            let label: SharedString = match action {
                FileAction::Open => state.open_label.map_or_else(|| menu.open_label(language).into(), Into::into),
                FileAction::MoveToTrash if state.is_trash_armed => strings.confirm_trash.into(),
                FileAction::Uninstall if state.is_trash_armed => ExtensionStrings::for_language(language).confirm_key.into(),
                FileAction::Bookmark if state.is_bookmarked => strings.remove_bookmark.into(),
                _ => action.label(language).into(),
            };
            let keys = action.keys().iter().map(|key| render_keycap(key, theme));
            let keys = div().flex().items_center().gap(px(3.)).children(keys);
            menu_row(index == menu.selected, theme)
                .when(action.is_destructive(), |row| row.text_color(theme.danger))
                .child(div().min_w_0().truncate().font_weight(FontWeight::MEDIUM).child(label))
                .child(keys)
        })
        .collect()
}

/// An app's icon in the "Open With" list.
pub fn open_with_icon_size(theme: &LauncherTheme) -> f32 {
    theme.font_size * 1.4
}

/// The apps, each with its icon; the default one tagged.
fn render_app_rows(
    menu: &FileActionMenu,
    selected: usize,
    visible: usize,
    app_icons: Vec<Option<Arc<RenderImage>>>,
    strings: &'static FileActionStrings,
    theme: &LauncherTheme,
) -> Vec<Div> {
    if menu.apps.is_empty() {
        return vec![div().px_3().py(px(6.)).text_color(theme.text_muted).child(strings.no_apps)];
    }
    let icon_size = open_with_icon_size(theme);
    menu.apps
        .iter()
        .zip(app_icons.into_iter().chain(std::iter::repeat(None)))
        .enumerate()
        .skip(first_visible_row(selected, visible))
        .take(visible)
        .map(|(index, (app, icon))| {
            let icon = match icon {
                Some(icon) => img(icon).flex_none().size(px(icon_size)).into_any_element(),
                None => div().flex_none().size(px(icon_size)).into_any_element(),
            };
            let tag = app.is_default.then(|| div().flex_none().text_color(theme.text_muted).child(strings.default_app));
            menu_row(index == selected, theme)
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(icon)
                        .child(div().min_w_0().truncate().font_weight(FontWeight::MEDIUM).child(app.name.clone())),
                )
                .children(tag)
        })
        .collect()
}

fn menu_row(is_selected: bool, theme: &LauncherTheme) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .px_3()
        .py(px(6.))
        .rounded_md()
        .when(is_selected, |row| row.bg(theme.row_selected_bg))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_follows_the_selection() {
        assert_eq!(first_visible_row(0, 10), 0);
        assert_eq!(first_visible_row(9, 10), 0);
        assert_eq!(first_visible_row(10, 10), 1);
        assert_eq!(first_visible_row(3, 1), 3);
    }
}
