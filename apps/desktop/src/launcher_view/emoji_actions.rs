//! Emoji picker mode: opening and leaving it, searching, moving through the
//! grid with the arrows, and pasting or copying an emoji. (Wheel and
//! trackpad scrolling is the grid list's own.)
//!
//! The catalog (~1,900 emojis with their keywords) is built when the picker
//! opens and dropped when it closes; only the recent emojis stay.

use cast_emoji::EmojiCatalog;
use gpui::{Context, ListAlignment, ListState, Window, px};

use super::{LauncherMode, LauncherView};
use crate::emoji_grid_layout::{EmojiGrid, GridLine, LINE_GAP, ROW_HEIGHT};

/// The open picker's data.
pub(super) struct EmojiPicker {
    pub catalog: EmojiCatalog,
    pub grid: EmojiGrid,
    /// Scroll position and measured heights of the grid's lines.
    pub lines: ListState,
    /// Cells whose glyph is already in the atlas (see `render_glyph_warmer`).
    pub warmed: Vec<bool>,
}

impl LauncherView {
    pub(crate) fn is_emoji_mode(&self) -> bool {
        self.mode == LauncherMode::Emoji
    }

    /// The "Search Emoji" command.
    pub(super) fn open_emoji_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_settings(window, cx);
        self.disarm_command();
        self.leave_every_mode(cx);
        self.mode = LauncherMode::Emoji;
        // Overdraw: a couple of rows past each edge are ready before they scroll in.
        let lines = ListState::new(0, ListAlignment::Top, px(2. * ROW_HEIGHT));
        let (catalog, grid, warmed) = (EmojiCatalog::load(), EmojiGrid::default(), Vec::new());
        self.emoji_picker = Some(EmojiPicker { catalog, grid, lines, warmed });
        self.clear_query(cx);
        self.on_emoji_query_changed("", cx);
        self.is_expanded = true;
        self.sync_card_glass(window, cx);
    }

    /// Back to app search (Esc with an empty query).
    pub(super) fn close_emoji_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.leave_emoji_mode(cx);
        self.list_updates(window, cx);
        self.sync_card_glass(window, cx);
        cx.notify();
    }

    pub(super) fn leave_emoji_mode(&mut self, cx: &mut Context<Self>) {
        if !self.is_emoji_mode() {
            return;
        }
        self.mode = LauncherMode::Search;
        self.emoji_picker = None;
        self.selected_index = 0;
        self.is_expanded = !self.query_input.read(cx).as_str().trim().is_empty();
    }

    pub(super) fn on_emoji_query_changed(&mut self, query: &str, cx: &mut Context<Self>) {
        let Some(picker) = &mut self.emoji_picker else {
            return;
        };
        picker.grid = if query.trim().is_empty() {
            EmojiGrid::browse(&picker.catalog, &self.recent_emojis)
        } else {
            EmojiGrid::results(&picker.catalog.search(query))
        };
        // Back to the top. Lines are measured as they render; until then a
        // row's height stands in, so ↓ can reveal a row not yet on screen.
        picker.lines.reset_with_uniform_height(picker.grid.lines.len(), px(ROW_HEIGHT + LINE_GAP));
        picker.warmed = vec![false; picker.grid.cells.len()];
        self.selected_index = 0;
        cx.notify();
    }

    /// Arrows: ←/→ step through the cells, ↑/↓ go a row up or down.
    pub(super) fn move_emoji_selection(&mut self, by_row: bool, delta: isize, cx: &mut Context<Self>) {
        let Some(picker) = &self.emoji_picker else {
            return;
        };
        let grid = &picker.grid;
        self.selected_index =
            if by_row { grid.step_row(self.selected_index, delta) } else { grid.step(self.selected_index, delta) };
        // Bring the row into view; at the top edge, its section header too.
        let line = grid.line_of(self.selected_index);
        picker.lines.scroll_to_reveal_item(line);
        let has_header_above = line > 0 && matches!(grid.lines[line - 1], GridLine::Header(_));
        if has_header_above && picker.lines.logical_scroll_top().item_ix == line {
            picker.lines.scroll_to_reveal_item(line - 1);
        }
        cx.notify();
    }

    /// A click on a tile: paste that emoji.
    pub(crate) fn pick_emoji_cell(&mut self, cell: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.selected_index = cell;
        self.use_selected_emoji(true, window, cx);
    }

    /// Enter (`paste`) or ⌘Enter: put the emoji on the pasteboard, hide, then
    /// type ⌘V into the app in front when pasting.
    pub(super) fn use_selected_emoji(&mut self, paste: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(picker) = &self.emoji_picker else {
            return;
        };
        let Some(emoji) = picker.grid.cells.get(self.selected_index).and_then(|&index| picker.catalog.get(index))
        else {
            return;
        };
        let emoji = emoji.as_str();
        if self.put_text_then_paste(emoji, paste, window, cx) {
            self.recent_emojis.record(emoji);
        }
    }
}
