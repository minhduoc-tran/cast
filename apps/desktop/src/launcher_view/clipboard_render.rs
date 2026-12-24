//! Drawing clipboard mode: the clip list beside the selected clip (or its
//! ⌘K menu).

use std::rc::Rc;
use std::time::SystemTime;

use cast_clipboard::ClipContent;
use gpui::{Context, div, prelude::*, px};

use super::LauncherView;
use crate::clip_action_menu::{ClipActionMenuProps, render_clip_action_menu};
use crate::clipboard_detail_panel::{ClipboardDetailProps, render_clipboard_detail_panel};
use crate::clipboard_list_panel::{ClipboardListProps, render_clip_icon, render_clipboard_list_panel};
use crate::result_detail_panel::detail_icon_size;
use crate::clipboard_strings::ClipboardStrings;
use crate::launcher_theme::LauncherTheme;
use crate::result_list_panel::{scroll_offset_to_show, visible_row_count};
use crate::ui_strings::UiStrings;

impl LauncherView {
    pub(super) fn render_clipboard_panels(
        &mut self,
        theme: &LauncherTheme,
        strings: &'static UiStrings,
        window: &gpui::Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let visible_rows = visible_row_count(theme.font_size, theme.inner_gap, &theme.geometry);
        // A bigger font can leave the selection below the (now shorter) list.
        self.scroll_offset = scroll_offset_to_show(self.selected_index, self.scroll_offset, visible_rows);
        let selection = self.selection_frame(window, cx);
        // Only the rows on screen need previews; the selection is always one of them.
        let on_screen = self.clip_results.iter().skip(self.scroll_offset).take(visible_rows).copied();
        self.clip_thumbnails.preload(on_screen, &self.clip_history);

        let clip_strings = ClipboardStrings::for_language(self.settings.language);
        let now = SystemTime::now();
        let selected = self.clip_results.get(self.selected_index).and_then(|id| self.clip_history.get(*id));
        let view = cx.weak_entity();
        let on_delete = Rc::new(move |id, _: &mut gpui::Window, cx: &mut gpui::App| {
            let _ = view.update(cx, |this, cx| this.delete_clip(id, cx));
        });
        let can_paste = self.can_paste();
        let bookmark = selected.and_then(|entry| match &entry.content {
            ClipContent::Text(text) => self.engine.bookmarks().get_text(text),
            ClipContent::Image(_) => None,
        });
        let right = match (self.clip_action_menu.as_ref(), selected) {
            (Some(menu), Some(entry)) => render_clip_action_menu(ClipActionMenuProps {
                entry,
                menu,
                icon: render_clip_icon(entry, &self.clip_thumbnails, detail_icon_size(theme)),
                can_paste,
                is_bookmarked: bookmark.is_some(),
                theme,
                clip_strings,
            })
            .into_any_element(),
            _ => render_clipboard_detail_panel(ClipboardDetailProps {
                selected,
                bookmark,
                thumbnails: &self.clip_thumbnails,
                now,
                theme,
                clip_strings,
            })
            .opacity(selection.detail_opacity)
            .into_any_element(),
        };

        div()
            .flex_1()
            .min_h_0()
            .flex()
            .gap(px(theme.inner_gap))
            .child(render_clipboard_list_panel(ClipboardListProps {
                history: &self.clip_history,
                results: &self.clip_results,
                selection,
                scroll_offset: self.scroll_offset,
                visible_rows,
                thumbnails: &self.clip_thumbnails,
                can_paste,
                on_delete,
                on_click: Self::row_click_handler(cx),
                on_scroll: Self::list_scroll_handler(cx),
                is_typing_name: self.name_edit.is_some(),
                now,
                theme,
                strings,
                clip_strings,
            }))
            .child(right)
    }
}
