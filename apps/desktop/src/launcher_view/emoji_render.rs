//! Drawing emoji picker mode: the grid card, whose lines the list renders
//! one at a time as they scroll into view.

use gpui::{AnyElement, Context, SharedString, div, prelude::*, rgb_to_hsla};

use super::LauncherView;
use super::emoji_actions::EmojiPicker;
use crate::clipboard_strings::ClipboardStrings;
use crate::emoji_grid_layout::GridLine;
use crate::emoji_grid_panel::{EmojiGridProps, render_emoji_grid_panel, render_glyph_warmer, render_grid_line};
use crate::emoji_strings::EmojiStrings;
use crate::launcher_theme::LauncherTheme;

/// How far ahead of the view emojis are rasterized, in grid lines (about
/// three screens below, one above), and how many per frame (~1 ms each).
const WARM_LINES_BELOW: usize = 16;
const WARM_LINES_ABOVE: usize = 6;
const WARM_PER_FRAME: usize = 3;

fn warm_per_frame() -> usize {
    #[cfg(feature = "scroll-bench")]
    if let Some(n) = std::env::var("CAST_BENCH_WARM").ok().and_then(|v| v.parse().ok()) {
        return n;
    }
    WARM_PER_FRAME
}

impl LauncherView {
    fn emoji_grid_props<'a>(&self, picker: &'a EmojiPicker, theme: &'a LauncherTheme) -> EmojiGridProps<'a> {
        EmojiGridProps {
            catalog: &picker.catalog,
            grid: &picker.grid,
            selected_cell: self.selected_index,
            can_paste: self.has_global_hotkey(),
            theme,
            emoji_strings: EmojiStrings::for_language(self.settings.language),
            clip_strings: ClipboardStrings::for_language(self.settings.language),
        }
    }

    /// `None` unless the picker is open.
    pub(super) fn render_emoji_picker(&mut self, theme: &LauncherTheme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let warm = self.next_emojis_to_warm();
        let picker = self.emoji_picker.as_ref()?;
        let render_line = cx.processor(|this: &mut Self, ix: usize, _, cx| this.render_emoji_line(ix, cx));
        let props = self.emoji_grid_props(picker, theme);
        let card = render_emoji_grid_panel(props, picker.lines.clone(), render_line);
        Some(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .child(card)
                .child(render_glyph_warmer(warm, rgb_to_hsla(theme.text_primary)))
                .into_any_element(),
        )
    }

    /// The next few emojis to rasterize ahead of scrolling: those of the
    /// lines below the top of the view first, then those above it. Marked
    /// as warmed now; the warmer paints them this frame.
    fn next_emojis_to_warm(&mut self) -> Vec<SharedString> {
        let Some(picker) = &mut self.emoji_picker else {
            return Vec::new();
        };
        let top = picker.lines.logical_scroll_top().item_ix;
        let below = top..(top + WARM_LINES_BELOW).min(picker.grid.lines.len());
        let above = (top.saturating_sub(WARM_LINES_ABOVE)..top).rev();
        let mut batch = Vec::new();
        for line in below.chain(above) {
            let GridLine::Row { first, len } = picker.grid.lines[line] else {
                continue;
            };
            for cell in first..first + len {
                if batch.len() == warm_per_frame() {
                    return batch;
                }
                if !std::mem::replace(&mut picker.warmed[cell], true)
                    && let Some(entry) = picker.catalog.get(picker.grid.cells[cell])
                {
                    batch.push(SharedString::new_static(entry.as_str()));
                }
            }
        }
        batch
    }

    /// Grid line `ix`, called by the list while it lays out.
    fn render_emoji_line(&mut self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(picker) = &self.emoji_picker else {
            return div().into_any_element();
        };
        let theme = self.theme();
        render_grid_line(&self.emoji_grid_props(picker, &theme), ix, cx)
    }
}
