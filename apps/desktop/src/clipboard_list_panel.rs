//! Left panel in clipboard mode: one row per clip (a thumbnail, a copied
//! color or a text glyph, the first line, how long ago, and a trash button while the
//! pointer is over it), newest first, plus the shortcuts.

use std::rc::Rc;
use std::time::SystemTime;

use cast_clipboard::{ClipContent, ClipEntry, ClipId, ClipboardHistory};
use gpui::{AnyElement, App, FontWeight, MouseButton, SharedString, Window, div, prelude::*, px, svg};

use crate::clip_thumbnail_cache::ClipThumbnailCache;
use crate::clipboard_strings::ClipboardStrings;
use crate::command_icons::{CLIPBOARD, TRASH};
use crate::alias_strings::AliasStrings;
use crate::keycap_hint::{KEY_ENTER, KEY_ESCAPE, render_key_hint};
use crate::launcher_theme::LauncherTheme;
use crate::result_icon::{render_glyph_icon, render_text_icon, render_thumbnail_icon};
use crate::list_wheel_scroll::OnListScroll;
use crate::result_list_panel::{OnRowClick, clickable_row, list_card, render_shortcut_footer, scrollable_rows};
use crate::result_row::row_icon_size;
use crate::ui_strings::UiStrings;

/// Background of the text-clip glyph.
pub const TEXT_CLIP_COLOR: u32 = 0x6b7280;

/// Called with the clip whose trash button was clicked.
pub type OnDeleteClip = Rc<dyn Fn(ClipId, &mut Window, &mut App)>;

pub struct ClipboardListProps<'a> {
    pub history: &'a ClipboardHistory,
    pub results: &'a [ClipId],
    pub selection: crate::selection_motion::SelectionFrame,
    pub scroll_offset: usize,
    pub visible_rows: usize,
    pub thumbnails: &'a ClipThumbnailCache,
    /// `false` when Enter can only copy (no hotkey: the app quits on hide).
    pub can_paste: bool,
    /// A row's trash button was clicked.
    pub on_delete: OnDeleteClip,
    /// A row was clicked: picks it and does what Enter does.
    pub on_click: OnRowClick,
    /// The wheel or trackpad scrolled over the rows.
    pub on_scroll: OnListScroll,
    /// A bookmark's name is being typed (⌘⇧D): Enter saves, Esc cancels.
    pub is_typing_name: bool,
    pub now: SystemTime,
    pub theme: &'a LauncherTheme,
    pub strings: &'static UiStrings,
    pub clip_strings: &'static ClipboardStrings,
}

pub fn render_clipboard_list_panel(props: ClipboardListProps<'_>) -> impl IntoElement {
    let ClipboardListProps { history, results, theme, clip_strings, .. } = props;
    let rows = scrollable_rows(props.on_scroll.clone(), props.selection, results.len(), theme);
    let rows = if results.is_empty() {
        let message = if history.is_empty() { clip_strings.empty } else { clip_strings.no_match };
        rows.child(div().px_3().py_2().text_color(theme.text_muted).child(message))
    } else {
        let visible = results.iter().enumerate().skip(props.scroll_offset).take(props.visible_rows);
        rows.children(visible.filter_map(|(index, id)| {
            let entry = history.get(*id)?;
            let is_selected = index == props.selection.index;
            let row = render_clip_row(entry, &props);
            Some(clickable_row("clip-row", index, is_selected, &props.on_click, theme, row))
        }))
    };
    // ⌘Enter (copy only) and ⌃⇧X (delete all) are in the ⌘K menu.
    let enter_hint = if props.can_paste { clip_strings.hint_paste } else { clip_strings.hint_copy };
    let alias_strings = AliasStrings::for_language(props.strings.language);
    let hints = if props.is_typing_name {
        vec![
            render_key_hint(&[KEY_ENTER], alias_strings.hint_save, theme),
            render_key_hint(&[KEY_ESCAPE], alias_strings.hint_cancel, theme),
        ]
    } else {
        vec![
            render_key_hint(&[KEY_ENTER], enter_hint, theme),
            render_key_hint(&["⌃", "X"], clip_strings.hint_delete, theme),
            render_key_hint(&["⌘", "K"], clip_strings.hint_actions, theme),
        ]
    };

    list_card(theme).child(rows).child(render_shortcut_footer(results.len(), hints, theme, props.strings))
}

fn render_clip_row(entry: &ClipEntry, props: &ClipboardListProps<'_>) -> impl IntoElement {
    let (theme, clip_strings) = (props.theme, props.clip_strings);
    let icon_size = row_icon_size(theme.font_size);
    let ago = props.now.duration_since(entry.copied_at).unwrap_or_default();
    let (id, on_delete) = (entry.id, props.on_delete.clone());
    let trash = div()
        .id(("delete-clip", id as usize))
        .flex_none()
        .p(px(3.))
        .rounded(px(4.))
        .opacity(0.)
        .group_hover(ROW_GROUP, |trash| trash.opacity(1.))
        .hover(|trash| trash.bg(theme.badge_bg))
        .child(svg().data(TRASH).size(theme.text_small()).text_color(theme.danger))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, window, cx| on_delete(id, window, cx));

    div()
        .group(ROW_GROUP)
        .flex()
        .items_center()
        .gap_3()
        .px_3()
        .h_full()
        .rounded_lg()
        .child(render_clip_icon(entry, props.thumbnails, icon_size))
        .child(div().flex_1().truncate().font_weight(FontWeight::MEDIUM).child(clip_title(entry, clip_strings)))
        .child(div().flex_none().text_size(theme.text_small()).text_color(theme.text_muted).child(clip_strings.ago(ago)))
        .child(trash)
}

/// Each row: hovering it shows its trash button.
const ROW_GROUP: &str = "clip-row";

/// The first line of a text clip, or "Ảnh 1920×1080".
pub fn clip_title(entry: &ClipEntry, clip_strings: &ClipboardStrings) -> SharedString {
    match &entry.content {
        ClipContent::Text(_) => entry.text_title().unwrap_or_default().into(),
        ClipContent::Image(image) => clip_strings.image_title(image.width, image.height).into(),
    }
}

/// An image clip's own thumbnail (once decoded), a color code's color, else the clipboard glyph.
pub fn render_clip_icon(entry: &ClipEntry, thumbnails: &ClipThumbnailCache, size: f32) -> AnyElement {
    match (thumbnails.get(entry.id), &entry.content) {
        (Some(preview), _) => render_thumbnail_icon(preview, size).into_any_element(),
        (None, ClipContent::Text(text)) => render_text_icon(text, TEXT_CLIP_COLOR, size),
        (None, ClipContent::Image(_)) => render_glyph_icon(CLIPBOARD, TEXT_CLIP_COLOR, size).into_any_element(),
    }
}
