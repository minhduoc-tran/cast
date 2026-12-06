//! Launcher geometry, shared by the GPUI layout and the native glass behind it.
//!
//! The window has no background of its own: it is floating cards (search bar,
//! then either the results + detail panels or the full-width settings panel)
//! with transparent gaps. GPUI draws the card contents; on macOS one glass view
//! sits under each visible card at `card_rects`.

pub const LAUNCHER_WIDTH: f32 = 760.;
pub const LAUNCHER_PADDING: f32 = 8.;
pub const SEARCH_BAR_HEIGHT: f32 = 46.;
pub const CARD_CORNER_RADIUS: f32 = 12.;
/// Each of the two result panels, for the user's `inner_gap` between cards.
/// Set explicitly instead of `flex_1`: flex-basis 0 is floored at a card's
/// padding + border, so a padded card would end up wider than an unpadded one
/// and drift off its glass.
pub fn result_panel_width(inner_gap: f32) -> f32 {
    (LAUNCHER_WIDTH - 2. * LAUNCHER_PADDING - inner_gap) / 2.
}
/// The window is always this tall; with an empty query only the bar is drawn.
pub const LAUNCHER_EXPANDED_HEIGHT: f32 = 500.;

/// A card's frame in window points, origin at the window's top-left corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CardRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Which cards are on screen below the search bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardSurface {
    /// Empty query: just the bar.
    BarOnly,
    /// Results list + detail panel.
    ResultPanels,
    /// One full-width card: the settings or the emoji picker.
    FullPanel,
    /// Empty query with the home screen on: the tile grid.
    Home,
}

/// Height of one home-grid row; a tile spanning n rows is n rows plus the gaps.
pub const HOME_ROW_HEIGHT: f32 = 78.;

/// Where a home tile covering grid cells `col..col + col_span` ×
/// `row..row + row_span` sits, in a grid `columns` wide that fills the window
/// width under the bar. Shared by the GPUI tiles and their glass.
pub fn home_tile_rect(
    columns: u8,
    (col, row, col_span, row_span): (u8, u8, u8, u8),
    window_width: f32,
    inner_gap: f32,
) -> CardRect {
    let columns = f32::from(columns.max(1));
    let inner_width = window_width - 2. * LAUNCHER_PADDING;
    let cell_width = (inner_width - (columns - 1.) * inner_gap) / columns;
    let span = |cells: u8, cell: f32| f32::from(cells) * cell + f32::from(cells.saturating_sub(1)) * inner_gap;
    CardRect {
        x: LAUNCHER_PADDING + f32::from(col) * (cell_width + inner_gap),
        y: LAUNCHER_PADDING + SEARCH_BAR_HEIGHT + inner_gap + f32::from(row) * (HOME_ROW_HEIGHT + inner_gap),
        width: span(col_span, cell_width),
        height: span(row_span, HOME_ROW_HEIGHT),
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CardRects {
    pub search_bar: CardRect,
    /// `[results, detail]`, or `None` when the window is too short to show them.
    pub panels: Option<[CardRect; 2]>,
    /// The settings card: the same area as both panels plus the gap between them.
    pub settings_panel: Option<CardRect>,
}

/// Mirrors the GPUI layout in `launcher_view`: padding around everything, the
/// bar on top, then two equal-width panels filling the remaining height, with
/// `inner_gap` between cards.
pub fn card_rects(window_width: f32, window_height: f32, inner_gap: f32) -> CardRects {
    let inner_width = window_width - 2. * LAUNCHER_PADDING;
    let search_bar = CardRect {
        x: LAUNCHER_PADDING,
        y: LAUNCHER_PADDING,
        width: inner_width,
        height: SEARCH_BAR_HEIGHT,
    };

    let panels_top = LAUNCHER_PADDING + SEARCH_BAR_HEIGHT + inner_gap;
    let panels_height = window_height - panels_top - LAUNCHER_PADDING;
    let has_room = panels_height > 0.;
    let panels = has_room.then(|| {
        let panel_width = (inner_width - inner_gap) / 2.;
        let panel = |x| CardRect { x, y: panels_top, width: panel_width, height: panels_height };
        [panel(LAUNCHER_PADDING), panel(LAUNCHER_PADDING + panel_width + inner_gap)]
    });
    let settings_panel = has_room.then_some(CardRect {
        x: LAUNCHER_PADDING,
        y: panels_top,
        width: inner_width,
        height: panels_height,
    });

    CardRects { search_bar, panels, settings_panel }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_too_short_for_panels_has_only_the_search_bar() {
        let rects = card_rects(LAUNCHER_WIDTH, SEARCH_BAR_HEIGHT + 2. * LAUNCHER_PADDING, 8.);
        assert_eq!(rects.search_bar, CardRect { x: 8., y: 8., width: 744., height: 46. });
        assert_eq!(rects.panels, None);
        assert_eq!(rects.settings_panel, None);
    }

    #[test]
    fn home_tiles_fill_the_width_and_stack_under_the_bar() {
        let gap = 8.;
        let first = home_tile_rect(6, (0, 0, 2, 2), LAUNCHER_WIDTH, gap);
        let last = home_tile_rect(6, (5, 0, 1, 1), LAUNCHER_WIDTH, gap);
        assert_eq!(first.x, LAUNCHER_PADDING);
        assert_eq!(first.y, LAUNCHER_PADDING + SEARCH_BAR_HEIGHT + gap);
        assert_eq!(first.height, 2. * HOME_ROW_HEIGHT + gap);
        assert!((last.x + last.width - (LAUNCHER_WIDTH - LAUNCHER_PADDING)).abs() < 1e-3);
        let below = home_tile_rect(6, (2, 1, 1, 1), LAUNCHER_WIDTH, gap);
        assert_eq!(below.y, first.y + HOME_ROW_HEIGHT + gap);
    }

    #[test]
    fn settings_panel_spans_both_result_panels() {
        let rects = card_rects(LAUNCHER_WIDTH, LAUNCHER_EXPANDED_HEIGHT, 8.);
        let [results, detail] = rects.panels.unwrap();
        let settings = rects.settings_panel.unwrap();
        assert_eq!(settings.x, results.x);
        assert_eq!(settings.x + settings.width, detail.x + detail.width);
        assert_eq!((settings.y, settings.height), (results.y, results.height));
    }

    #[test]
    fn expanded_window_splits_two_equal_panels_below_the_bar() {
        let rects = card_rects(LAUNCHER_WIDTH, LAUNCHER_EXPANDED_HEIGHT, 8.);
        let [results, detail] = rects.panels.expect("panels visible when expanded");
        assert_eq!(results, CardRect { x: 8., y: 62., width: 368., height: 430. });
        assert_eq!(detail, CardRect { x: 384., y: 62., width: 368., height: 430. });
    }

    #[test]
    fn gpui_panel_width_matches_glass_panel_width() {
        let [results, detail] = card_rects(LAUNCHER_WIDTH, LAUNCHER_EXPANDED_HEIGHT, 8.).panels.unwrap();
        assert_eq!(results.width, result_panel_width(8.));
        assert_eq!(detail.width, result_panel_width(8.));
    }

    #[test]
    fn a_wider_gap_narrows_both_panels_and_lowers_them() {
        let [results, detail] = card_rects(LAUNCHER_WIDTH, LAUNCHER_EXPANDED_HEIGHT, 20.).panels.unwrap();
        assert_eq!(results.width, result_panel_width(20.));
        assert_eq!(detail.x - (results.x + results.width), 20.);
        assert_eq!(results.y, LAUNCHER_PADDING + SEARCH_BAR_HEIGHT + 20.);
    }

    #[test]
    fn panels_end_at_the_bottom_padding() {
        let [results, _] = card_rects(LAUNCHER_WIDTH, LAUNCHER_EXPANDED_HEIGHT, 8.).panels.unwrap();
        assert_eq!(results.y + results.height, LAUNCHER_EXPANDED_HEIGHT - LAUNCHER_PADDING);
    }
}
