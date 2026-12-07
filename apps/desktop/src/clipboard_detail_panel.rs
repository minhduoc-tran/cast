//! Right panel in clipboard mode: the selected clip itself (its text, or the
//! image), then where and when it was copied.

use std::time::SystemTime;

use cast_clipboard::{ClipContent, ClipEntry};
use cast_engine::Bookmark;
use gpui::{ObjectFit, div, img, prelude::*, px};

use crate::clip_thumbnail_cache::ClipThumbnailCache;
use crate::clipboard_strings::ClipboardStrings;
use crate::launcher_theme::LauncherTheme;
use crate::result_detail_panel::{detail_card, render_bookmark_row, render_property_row};

/// Only the start of a long text is laid out; the box shows a dozen lines.
const TEXT_PREVIEW_MAX_CHARS: usize = 2_000;
const IMAGE_PREVIEW_HEIGHT: f32 = 220.;

pub struct ClipboardDetailProps<'a> {
    pub selected: Option<&'a ClipEntry>,
    /// The selected clip's bookmark (text only), if it has one.
    pub bookmark: Option<&'a Bookmark>,
    pub thumbnails: &'a ClipThumbnailCache,
    pub now: SystemTime,
    pub theme: &'a LauncherTheme,
    pub clip_strings: &'static ClipboardStrings,
}

pub fn render_clipboard_detail_panel(props: ClipboardDetailProps<'_>) -> impl IntoElement {
    let ClipboardDetailProps { selected, bookmark, thumbnails, now, theme, clip_strings } = props;
    let panel = detail_card(theme);
    let Some(entry) = selected else {
        return panel.child(div().text_color(theme.text_muted).child(clip_strings.no_match));
    };

    let (preview, kind, measure_label, measure) = match &entry.content {
        ClipContent::Text(text) => (
            render_text_preview(text, theme).into_any_element(),
            clip_strings.kind_text,
            clip_strings.detail_length,
            clip_strings.text_length(text.chars().count(), text.lines().count().max(1)),
        ),
        ClipContent::Image(image) => (
            render_image_preview(entry, thumbnails, theme).into_any_element(),
            clip_strings.kind_image,
            clip_strings.detail_size,
            format!("{} × {}", image.width, image.height),
        ),
    };
    let ago = now.duration_since(entry.copied_at).unwrap_or_default();
    let source = entry.source_app.clone().unwrap_or_else(|| clip_strings.unknown_source.to_owned());

    panel.child(preview).child(
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(render_property_row(clip_strings.detail_kind, kind.into(), theme))
            .child(render_property_row(clip_strings.detail_source, source.into(), theme))
            .child(render_property_row(clip_strings.detail_copied, clip_strings.ago(ago).into(), theme))
            .child(render_property_row(measure_label, measure.into(), theme))
            .children(bookmark.map(|bookmark| render_bookmark_row(bookmark, clip_strings.language, theme))),
    )
}

/// The text as copied (line breaks kept), cut to what fits. Also a
/// bookmarked text's, under `@bookmark`.
pub fn render_text_preview(text: &str, theme: &LauncherTheme) -> impl IntoElement {
    let shown: String = text.chars().take(TEXT_PREVIEW_MAX_CHARS).collect();
    div()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .p_3()
        .rounded_lg()
        .bg(theme.badge_bg)
        .text_size(theme.text_small())
        .child(shown)
}

fn render_image_preview(entry: &ClipEntry, thumbnails: &ClipThumbnailCache, theme: &LauncherTheme) -> impl IntoElement {
    let frame = div()
        .flex_none()
        .h(px(IMAGE_PREVIEW_HEIGHT))
        .w_full()
        .flex()
        .items_center()
        .justify_center()
        .rounded_lg()
        .bg(theme.badge_bg)
        .overflow_hidden();
    match thumbnails.get(entry.id) {
        Some(preview) => frame.child(img(preview).size_full().object_fit(ObjectFit::Contain)),
        None => frame,
    }
}
