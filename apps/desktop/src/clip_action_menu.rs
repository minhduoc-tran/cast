//! The ⌘K menu of a clip (like Raycast's action panel), drawn in the right
//! card in place of the clip: the clip at the top, then each action with
//! its shortcut. ↑↓ move, Enter runs, Esc or ⌘K closes. Delete All asks
//! for a second press first.

use cast_clipboard::ClipEntry;
use gpui::{AnyElement, Div, FontWeight, SharedString, div, prelude::*, px};

use crate::clipboard_list_panel::clip_title;
use crate::clipboard_strings::ClipboardStrings;
use crate::keycap_hint::{KEY_ENTER, render_keycap};
use crate::launcher_theme::LauncherTheme;
use crate::result_detail_panel::{detail_card, render_detail_header};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipAction {
    /// Into the app that was in front (only with a hotkey; else Copy is Enter's).
    Paste,
    Copy,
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
    /// The menu's rows, Enter's first.
    pub fn all(can_paste: bool) -> &'static [ClipAction] {
        if can_paste {
            &[ClipAction::Paste, ClipAction::Copy, ClipAction::Delete, ClipAction::DeleteAll]
        } else {
            &[ClipAction::Copy, ClipAction::Delete, ClipAction::DeleteAll]
        }
    }

    fn keys(self, can_paste: bool) -> &'static [&'static str] {
        match self {
            ClipAction::Paste => &[KEY_ENTER],
            ClipAction::Copy if can_paste => &["⌘", KEY_ENTER],
            ClipAction::Copy => &[KEY_ENTER],
            ClipAction::Delete => &["⌃", "X"],
            ClipAction::DeleteAll => &["⌃", "⇧", "X"],
        }
    }

    fn label(self, menu: &ClipActionMenu, strings: &ClipboardStrings) -> &'static str {
        match self {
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
    pub theme: &'a LauncherTheme,
    pub clip_strings: &'static ClipboardStrings,
}

pub fn render_clip_action_menu(props: ClipActionMenuProps<'_>) -> impl IntoElement {
    let ClipActionMenuProps { entry, menu, icon, can_paste, theme, clip_strings } = props;
    let rows: Vec<Div> = ClipAction::all(can_paste)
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
                .child(div().min_w_0().truncate().font_weight(FontWeight::MEDIUM).child(action.label(menu, clip_strings)))
                .child(div().flex().items_center().gap(px(3.)).children(keys))
        })
        .collect();
    let title: SharedString = clip_title(entry, clip_strings);
    detail_card(theme)
        .gap_3()
        .child(render_detail_header(icon, title, clip_strings.hint_actions, theme))
        .child(div().flex().flex_col().gap(px(2.)).text_size(theme.text_small()).children(rows))
}
