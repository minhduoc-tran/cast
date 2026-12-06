//! Draws a `FilePreview` in the right card, between the file's header and
//! its details: text in a monospace box, a folder's entries, or Quick
//! Look's picture.

use gpui::{AnyElement, FontWeight, ObjectFit, div, img, prelude::*, px, svg};

use crate::command_icons::{DOCUMENT, FOLDER};
use crate::file_preview::FilePreview;
use crate::launcher_theme::LauncherTheme;

/// The monospace face for text previews.
const MONOSPACE: &str = "Menlo";

/// `None` when there is nothing to show (the card then has only details).
pub fn render_file_preview(preview: &FilePreview, more_items: &str, theme: &LauncherTheme) -> Option<AnyElement> {
    let frame = div()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .rounded_md()
        .border_1()
        .border_color(theme.panel_border)
        .bg(theme.badge_bg);
    Some(match preview {
        FilePreview::Nothing => return None,
        FilePreview::Text { text, is_cut } => frame
            .p_2()
            .font_family(MONOSPACE)
            .text_size(theme.text_tiny())
            .line_height(theme.text_tiny() + px(5.))
            .whitespace_nowrap()
            .text_color(theme.text_primary)
            .child(if *is_cut { format!("{text}\n…") } else { text.clone() })
            .into_any_element(),
        FilePreview::Picture(picture) => frame
            .flex()
            .items_center()
            .justify_center()
            .p_1()
            .child(img(picture.clone()).size_full().object_fit(ObjectFit::Contain))
            .into_any_element(),
        FilePreview::Folder { items, total } => {
            let glyph_size = theme.text_small();
            let rows = items.iter().map(|item| {
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        svg()
                            .data(if item.is_folder { FOLDER } else { DOCUMENT })
                            .flex_none()
                            .size(glyph_size)
                            .text_color(if item.is_folder { theme.accent } else { theme.text_muted }),
                    )
                    .child(div().min_w_0().truncate().child(item.name.clone()))
            });
            let hidden = total.saturating_sub(items.len());
            let more = (hidden > 0).then(|| div().text_color(theme.text_muted).child(format!("+{hidden} {more_items}")));
            frame
                .p_2()
                .flex()
                .flex_col()
                .gap(px(3.))
                .text_size(theme.text_small())
                .font_weight(FontWeight::NORMAL)
                .children(rows)
                .children(more)
                .into_any_element()
        }
    })
}
