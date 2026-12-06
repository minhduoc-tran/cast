//! The ⌘K menu for a file or folder, drawn in the right card in place of
//! its details: the file at the top, then every action with its shortcut,
//! or the apps that can open it ("Open With"). ↑↓ move, Enter runs, Esc
//! goes back (or closes), ⌘K closes.

use std::sync::Arc;

use cast_config::Language;
use cast_engine::SearchHit;
use gpui::{AnyElement, Div, FontWeight, RenderImage, SharedString, div, img, prelude::*, px};

use crate::file_actions::{FileAction, FileActionMenu, FileActionStrings};
use crate::keycap_hint::render_keycap;
use crate::launcher_theme::LauncherTheme;
use crate::result_detail_panel::{detail_card, render_detail_header};

/// Apps listed at once; the window follows the selection past them.
const VISIBLE_APPS: usize = 9;

pub struct FileActionMenuProps<'a> {
    pub hit: &'a SearchHit,
    pub menu: &'a FileActionMenu,
    /// The file's icon, already drawn at the detail header's size.
    pub icon: AnyElement,
    /// One per `menu.apps`, while the "Open With" list shows.
    pub app_icons: Vec<Option<Arc<RenderImage>>>,
    /// ⌃X was pressed once on this file: Move to Trash waits for a second.
    pub is_trash_armed: bool,
    pub language: Language,
    pub theme: &'a LauncherTheme,
}

pub fn render_file_action_menu(props: FileActionMenuProps<'_>) -> impl IntoElement {
    let FileActionMenuProps { hit, menu, icon, app_icons, is_trash_armed, language, theme } = props;
    let strings = FileActionStrings::for_language(language);
    let name: SharedString = hit.as_file().map(|file| file.name.clone()).unwrap_or_default().into();

    let (badge, rows): (&'static str, Vec<Div>) = match menu.app_selected {
        Some(selected) => (strings.open_with_title, render_app_rows(menu, selected, app_icons, strings, theme)),
        None => (strings.menu_title, render_action_rows(menu, is_trash_armed, language, strings, theme)),
    };
    detail_card(theme)
        .gap_3()
        .child(render_detail_header(icon, name, badge, theme))
        .child(div().flex().flex_col().gap(px(2.)).text_size(theme.text_small()).children(rows))
}

fn render_action_rows(
    menu: &FileActionMenu,
    is_trash_armed: bool,
    language: Language,
    strings: &'static FileActionStrings,
    theme: &LauncherTheme,
) -> Vec<Div> {
    FileAction::ALL
        .iter()
        .enumerate()
        .map(|(index, &action)| {
            let label: SharedString = match action {
                FileAction::Open => menu.open_label(language).into(),
                FileAction::MoveToTrash if is_trash_armed => strings.confirm_trash.into(),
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

/// The apps, each with its icon; the default one tagged.
fn render_app_rows(
    menu: &FileActionMenu,
    selected: usize,
    app_icons: Vec<Option<Arc<RenderImage>>>,
    strings: &'static FileActionStrings,
    theme: &LauncherTheme,
) -> Vec<Div> {
    if menu.apps.is_empty() {
        return vec![div().px_3().py(px(6.)).text_color(theme.text_muted).child(strings.no_apps)];
    }
    let icon_size = theme.font_size * 1.4;
    let first = selected.saturating_sub(VISIBLE_APPS - 1);
    menu.apps
        .iter()
        .zip(app_icons.into_iter().chain(std::iter::repeat(None)))
        .enumerate()
        .skip(first)
        .take(VISIBLE_APPS)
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
