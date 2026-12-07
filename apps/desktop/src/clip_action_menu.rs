//! The ⌘K menu of a clip (like Raycast's action panel), drawn in the right
//! card in place of the clip: the clip at the top, then each action with
//! its shortcut. ↑↓ move, Enter runs, Esc or ⌘K closes. Delete All asks
//! for a second press first.

use cast_clipboard::ClipEntry;
use gpui::{AnyElement, Div, FontWeight, SharedString, div, prelude::*, px};

use crate::clipboard_list_panel::clip_title;
use crate::clipboard_strings::ClipboardStrings;
use crate::file_actions::{FileAction, FileActionStrings};
use crate::keycap_hint::{KEY_ENTER, render_keycap};
use crate::launcher_theme::LauncherTheme;
use crate::result_detail_panel::{detail_card, render_detail_header};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipAction {
    /// Into the app that was in front (only with a hotkey; else Copy is Enter's).
    Paste,
    Copy,
    /// A text clip: bookmark it (kept after a restart), or not any more.
    Bookmark,
    /// A text clip: type the name its bookmark is found by.
    NameBookmark,
    Delete,
    DeleteAll,
}

/// The open menu: its selected row, and whether Delete All waits for its
/// second press.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ClipActionMenu {
    pub selected: usize,
    pub is_delete_all_armed: bool,
}

impl ClipAction {
    /// The menu's rows, Enter's first; the bookmark ones on a text only.
    pub fn all(can_paste: bool, is_text: bool) -> &'static [ClipAction] {
        use ClipAction::*;
        match (can_paste, is_text) {
            (true, true) => &[Paste, Copy, Bookmark, NameBookmark, Delete, DeleteAll],
            (true, false) => &[Paste, Copy, Delete, DeleteAll],
            (false, true) => &[Copy, Bookmark, NameBookmark, Delete, DeleteAll],
            (false, false) => &[Copy, Delete, DeleteAll],
        }
    }

    fn keys(self, can_paste: bool) -> &'static [&'static str] {
        match self {
            ClipAction::Paste => &[KEY_ENTER],
            ClipAction::Copy if can_paste => &["⌘", KEY_ENTER],
            ClipAction::Copy => &[KEY_ENTER],
            ClipAction::Bookmark => &["⌘", "D"],
            ClipAction::NameBookmark => &["⌘", "⇧", "D"],
            ClipAction::Delete => &["⌃", "X"],
            ClipAction::DeleteAll => &["⌃", "⇧", "X"],
        }
    }

    fn label(self, menu: &ClipActionMenu, is_bookmarked: bool, strings: &ClipboardStrings) -> &'static str {
        let file_strings = FileActionStrings::for_language(strings.language);
        match self {
            ClipAction::Bookmark if is_bookmarked => file_strings.remove_bookmark,
            ClipAction::Bookmark => FileAction::Bookmark.label(strings.language),
            ClipAction::NameBookmark => FileAction::NameBookmark.label(strings.language),
            ClipAction::Paste => strings.hint_paste,
            ClipAction::Copy => strings.hint_copy,
            ClipAction::Delete => strings.hint_delete,
            ClipAction::DeleteAll if menu.is_delete_all_armed => strings.confirm_delete_all,
            ClipAction::DeleteAll => strings.delete_all,
        }
    }

    fn is_destructive(self) -> bool {
        matches!(self, ClipAction::Delete | ClipAction::DeleteAll)
    }
}

pub struct ClipActionMenuProps<'a> {
    pub entry: &'a ClipEntry,
    pub menu: &'a ClipActionMenu,
    /// The clip's icon, already drawn at the detail header's size.
    pub icon: AnyElement,
    pub can_paste: bool,
    /// The Bookmark row removes it instead.
    pub is_bookmarked: bool,
    pub theme: &'a LauncherTheme,
    pub clip_strings: &'static ClipboardStrings,
}

pub fn render_clip_action_menu(props: ClipActionMenuProps<'_>) -> impl IntoElement {
    let ClipActionMenuProps { entry, menu, icon, can_paste, is_bookmarked, theme, clip_strings } = props;
    let rows: Vec<Div> = ClipAction::all(can_paste, !entry.content.is_image())
        .iter()
        .enumerate()
        .map(|(index, &action)| {
            let keys = action.keys(can_paste).iter().map(|key| render_keycap(key, theme));
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .px_3()
                .py(px(6.))
                .rounded_md()
                .when(index == menu.selected, |row| row.bg(theme.row_selected_bg))
                .when(action.is_destructive(), |row| row.text_color(theme.danger))
                .child(div().min_w_0().truncate().font_weight(FontWeight::MEDIUM).child(action.label(menu, is_bookmarked, clip_strings)))
                .child(div().flex().items_center().gap(px(3.)).children(keys))
        })
        .collect();
    let title: SharedString = clip_title(entry, clip_strings);
    detail_card(theme)
        .gap_3()
        .child(render_detail_header(icon, title, clip_strings.hint_actions, theme))
        .child(div().flex().flex_col().gap(px(2.)).text_size(theme.text_small()).children(rows))
}
