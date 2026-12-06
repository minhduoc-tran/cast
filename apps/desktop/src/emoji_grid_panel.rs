//! The emoji picker card: section headers and rows of big emoji tiles, then
//! a footer with the selected emoji, its name and shortcode, and the keys.
//! Full width, in place of the two result panels.
//!
//! The lines are a gpui `list`: it scrolls by the pixel (with the trackpad's
//! momentum) and only renders the lines on screen.

use cast_emoji::EmojiCatalog;
use gpui::{
    AnyElement, Bounds, ClickEvent, ContentMask, Context, FontWeight, Hsla, ListState, MouseButton, SharedString,
    TextRun, canvas, div, font, list, prelude::*, px, rgb_to_hsla, transparent_black,
};

use crate::clipboard_strings::ClipboardStrings;
use crate::emoji_grid_layout::{EMOJI_COLUMNS, EmojiGrid, GridLine, HEADER_HEIGHT, LINE_GAP, ROW_HEIGHT};
use crate::emoji_strings::EmojiStrings;
use crate::keycap_hint::{KEY_ENTER, render_key_hint};
use crate::launcher_layout::CARD_CORNER_RADIUS;
use crate::launcher_theme::LauncherTheme;
use crate::launcher_view::LauncherView;

/// The system's colour emoji font (the user's UI font may have no emoji).
const EMOJI_FONT: &str = "Apple Color Emoji";
const TILE_EMOJI_SIZE: f32 = 34.;
const FOOTER_EMOJI_SIZE: f32 = 22.;
const GRID_PADDING: f32 = 8.;
const FOOTER_HEIGHT: f32 = 44.;

pub struct EmojiGridProps<'a> {
    pub catalog: &'a EmojiCatalog,
    pub grid: &'a EmojiGrid,
    pub selected_cell: usize,
    /// `false` when Enter can only copy (no hotkey: the app quits on hide).
    pub can_paste: bool,
    pub theme: &'a LauncherTheme,
    pub emoji_strings: &'static EmojiStrings,
    pub clip_strings: &'static ClipboardStrings,
}

/// The card; `lines` is the picker's list state and `render_line` draws
/// line `ix` (see [`render_grid_line`]).
pub fn render_emoji_grid_panel(
    props: EmojiGridProps<'_>,
    lines: ListState,
    render_line: impl FnMut(usize, &mut gpui::Window, &mut gpui::App) -> AnyElement + 'static,
) -> impl IntoElement {
    let theme = props.theme;
    let body = if props.grid.cells.is_empty() {
        div()
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .text_color(theme.text_muted)
            .child(props.emoji_strings.no_match)
            .into_any_element()
    } else {
        div()
            .flex_1()
            .min_h_0()
            .px(px(GRID_PADDING))
            .pt(px(GRID_PADDING))
            .child(list(lines, render_line).size_full())
            .into_any_element()
    };

    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .text_size(theme.text_body())
        .rounded(px(CARD_CORNER_RADIUS))
        .border_1()
        .border_color(theme.panel_border)
        .bg(theme.panel_bg)
        // A click on the card is not a click "outside" (which hides the launcher).
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(body)
        .child(render_footer(&props))
}

/// Rasterizes `emojis` into the glyph atlas without showing them, so a row
/// scrolling in later finds its glyphs ready. Drawing a colour emoji the
/// first time costs ~1 ms (CoreText), i.e. ~12 ms for a row of ten: over a
/// 120 Hz frame. Same font, size and colour as the tiles, so the atlas keys
/// match. (Text painting skips glyphs outside the clip, so the glyphs are
/// painted directly, into an empty clip.) Asks for another frame while there
/// is more to warm.
pub fn render_glyph_warmer(emojis: Vec<SharedString>, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            if emojis.is_empty() {
                return;
            }
            let nothing_visible =
                ContentMask { bounds: Bounds::new(bounds.origin, Default::default()), ..Default::default() };
            window.with_content_mask(Some(nothing_visible), |window| {
                for emoji in emojis {
                    let run = TextRun { len: emoji.len(), font: font(EMOJI_FONT), color, ..Default::default() };
                    let line = window.text_system().shape_line(emoji, px(TILE_EMOJI_SIZE), &[run]);
                    for fragment in &line.paint_fragments {
                        for glyph in fragment.glyphs.iter().filter(|glyph| glyph.is_emoji) {
                            let _ = window.paint_emoji_with_color(
                                bounds.origin,
                                fragment.font_id,
                                glyph.id,
                                fragment.font_size,
                                fragment.style.color,
                            );
                        }
                    }
                }
            });
            window.request_animation_frame();
        },
    )
    .absolute()
    .size_0()
}

/// One list item: a section header or a row of tiles, with the gap below.
pub fn render_grid_line(props: &EmojiGridProps<'_>, ix: usize, cx: &mut Context<LauncherView>) -> AnyElement {
    let theme = props.theme;
    let line = match props.grid.lines.get(ix) {
        Some(&GridLine::Header(section)) => div()
            .h(px(HEADER_HEIGHT))
            .px_1()
            .flex()
            .items_end()
            .text_size(theme.text_small())
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme.text_muted)
            .child(props.emoji_strings.section(section))
            .into_any_element(),
        Some(&GridLine::Row { first, len }) => render_row(first, len, props, cx).into_any_element(),
        None => div().into_any_element(),
    };
    div().pb(px(LINE_GAP)).child(line).into_any_element()
}

fn render_row(
    first: usize,
    len: usize,
    props: &EmojiGridProps<'_>,
    cx: &mut Context<LauncherView>,
) -> impl IntoElement {
    let theme = props.theme;
    let tiles = (first..first + len).map(|cell| {
        let emoji = props.grid.cells.get(cell).and_then(|&index| props.catalog.get(index)).map(|entry| entry.as_str());
        let is_selected = cell == props.selected_cell;
        div()
            .id(("emoji", cell))
            .flex_1()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .rounded_lg()
            .border_2()
            .border_color(if is_selected { rgb_to_hsla(theme.accent) } else { transparent_black() })
            .when(is_selected, |tile| tile.bg(theme.row_selected_bg))
            .hover(|tile| tile.bg(theme.row_selected_bg))
            .cursor_pointer()
            .font_family(EMOJI_FONT)
            .text_size(px(TILE_EMOJI_SIZE))
            .children(emoji)
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.pick_emoji_cell(cell, window, cx)))
            .into_any_element()
    });
    // Empty spacers keep a short last row's tiles in their columns.
    let spacers = (len..EMOJI_COLUMNS).map(|_| div().flex_1().into_any_element());
    div().h(px(ROW_HEIGHT)).flex().gap(px(LINE_GAP)).children(tiles).children(spacers)
}

/// The selected emoji big, its name and `:shortcode:`, then the key hints.
fn render_footer(props: &EmojiGridProps<'_>) -> impl IntoElement {
    let theme = props.theme;
    let selected = props.grid.cells.get(props.selected_cell).and_then(|&index| props.catalog.get(index));
    let about = selected.map(|entry| {
        div()
            .min_w_0()
            .flex()
            .items_center()
            .gap_2()
            .child(div().flex_none().font_family(EMOJI_FONT).text_size(px(FOOTER_EMOJI_SIZE)).child(entry.as_str()))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.text_primary)
                    .child(props.emoji_strings.emoji_name(entry)),
            )
            .children(entry.shortcode().map(|code| div().flex_none().child(format!(":{code}:"))))
    });

    let clip_strings = props.clip_strings;
    let enter_hint = if props.can_paste { clip_strings.hint_paste } else { clip_strings.hint_copy };
    let mut hints = vec![render_key_hint(&["←", "↑", "→", "↓"], props.emoji_strings.hint_select, theme)];
    hints.push(render_key_hint(&[KEY_ENTER], enter_hint, theme));
    if props.can_paste {
        hints.push(render_key_hint(&["⌘", KEY_ENTER], clip_strings.hint_copy, theme));
    }

    div()
        .flex_none()
        .h(px(FOOTER_HEIGHT))
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .px_3()
        .border_t_1()
        .border_color(theme.panel_border)
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(theme.text_small())
        .text_color(theme.text_muted)
        .child(div().flex_1().min_w_0().children(about))
        .child(div().flex_none().flex().items_center().gap_3().children(hints))
}
