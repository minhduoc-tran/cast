//! Launcher geometry, shared by the GPUI layout and the native glass behind it.
//!
//! The window itself is transparent. The Glass theme shares a single native
//! backdrop across the search field and panels. Other themes place separate
//! cards with transparent gaps at `card_rects`.

use cast_config::LauncherSize;

pub const LAUNCHER_PADDING: f32 = 8.;
pub const CARD_CORNER_RADIUS: f32 = 12.;

/// The window's and the search bar's size, for the user's launcher size
/// (Settings → Appearance): all three grow together. The window is always
/// full size; with an empty query only the bar is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LauncherGeometry {
    pub width: f32,
    pub height: f32,
    pub bar_height: f32,
    /// Independent of the extra vertical padding in the Glass search field.
    pub running_app_icon_size: f32,
    /// Added to the query's text size, to fill the taller or shorter bar.
    pub query_text_boost: f32,
}

impl LauncherGeometry {
    pub const MEDIUM: Self = Self {
        width: 760., height: 500., bar_height: 46., running_app_icon_size: 32., query_text_boost: 0.,
    };

    pub fn for_size(size: LauncherSize) -> Self {
        match size {
            // Tall enough for the home grid's 4 rows at the widest card gap.
            LauncherSize::Small => Self {
                width: 660., height: 470., bar_height: 40., running_app_icon_size: 24., query_text_boost: -1.,
            },
            LauncherSize::Medium => Self::MEDIUM,
            LauncherSize::Large => Self {
                width: 880., height: 580., bar_height: 56., running_app_icon_size: 40., query_text_boost: 4.,
            },
        }
    }

    /// Give Glass a taller search field while preserving the space below
    /// it for the home grid, settings and keyboard-navigable results.
    pub fn with_glass_bar(mut self) -> Self {
        self.bar_height += 12.;
        self.height += 12.;
        self.query_text_boost += 4.;
        self
    }

    /// The search pill becomes one sheet when results or settings open.
    /// Home widgets retain their individual frames under the pill.
    pub fn glass_frame(&self, surface: CardSurface) -> CardRect {
        let height = match surface {
            CardSurface::BarOnly | CardSurface::Home => self.bar_height,
            CardSurface::ResultPanels | CardSurface::FullPanel => self.height - 2. * LAUNCHER_PADDING,
        };
        CardRect {
            x: LAUNCHER_PADDING,
            y: LAUNCHER_PADDING,
            width: self.width - 2. * LAUNCHER_PADDING,
            height,
        }
    }

    /// Where the cards under the bar start.
    pub fn content_top(&self, inner_gap: f32) -> f32 {
        LAUNCHER_PADDING + self.bar_height + inner_gap
    }

    /// The height of a card under the bar that reaches the bottom padding.
    pub fn content_height(&self, inner_gap: f32) -> f32 {
        self.height - self.content_top(inner_gap) - LAUNCHER_PADDING
    }

    /// Each of the two result panels, for the user's `inner_gap` between
    /// cards. Set explicitly instead of `flex_1`: flex-basis 0 is floored at
    /// a card's padding + border, so a padded card would end up wider than an
    /// unpadded one and drift off its glass.
    pub fn result_panel_width(&self, inner_gap: f32) -> f32 {
        (self.width - 2. * LAUNCHER_PADDING - inner_gap) / 2.
    }
}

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
    geometry: &LauncherGeometry,
    inner_gap: f32,
) -> CardRect {
    let columns = f32::from(columns.max(1));
    let inner_width = geometry.width - 2. * LAUNCHER_PADDING;
    let cell_width = (inner_width - (columns - 1.) * inner_gap) / columns;
    let span = |cells: u8, cell: f32| f32::from(cells) * cell + f32::from(cells.saturating_sub(1)) * inner_gap;
    CardRect {
        x: LAUNCHER_PADDING + f32::from(col) * (cell_width + inner_gap),
        y: geometry.content_top(inner_gap) + f32::from(row) * (HOME_ROW_HEIGHT + inner_gap),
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
pub fn card_rects(geometry: &LauncherGeometry, inner_gap: f32) -> CardRects {
    let inner_width = geometry.width - 2. * LAUNCHER_PADDING;
    let search_bar = CardRect {
        x: LAUNCHER_PADDING,
        y: LAUNCHER_PADDING,
        width: inner_width,
        height: geometry.bar_height,
    };

    let panels_top = geometry.content_top(inner_gap);
    let panels_height = geometry.content_height(inner_gap);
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

    const MEDIUM: LauncherGeometry = LauncherGeometry::MEDIUM;

    #[test]
    fn glass_pill_and_sheet_match_the_visible_content_at_every_size() {
        for size in LauncherSize::ALL {
            let base = LauncherGeometry::for_size(size);
            let glass = base.with_glass_bar();
            assert_eq!(glass.running_app_icon_size, base.running_app_icon_size);
            let pill = glass.glass_frame(CardSurface::BarOnly);
            let sheet = glass.glass_frame(CardSurface::ResultPanels);
            assert_eq!(pill, glass.glass_frame(CardSurface::Home));
            assert_eq!(sheet, glass.glass_frame(CardSurface::FullPanel));
            for gap in [0., 8., 24.] {
                let rects = card_rects(&glass, gap);
                assert_eq!(pill, rects.search_bar);
                assert_eq!(base.content_height(gap), glass.content_height(gap));
                let [left, right] = rects.panels.unwrap();
                assert_eq!(sheet.x, left.x);
                assert_eq!(sheet.y, pill.y);
                assert_eq!(sheet.x + sheet.width, right.x + right.width);
                assert_eq!(sheet.y + sheet.height, right.y + right.height);
            }
        }
    }

    #[test]
    fn window_too_short_for_panels_has_only_the_search_bar() {
        let short = LauncherGeometry { height: MEDIUM.bar_height + 2. * LAUNCHER_PADDING, ..MEDIUM };
        let rects = card_rects(&short, 8.);
        assert_eq!(rects.search_bar, CardRect { x: 8., y: 8., width: 744., height: 46. });
        assert_eq!(rects.panels, None);
        assert_eq!(rects.settings_panel, None);
    }

    #[test]
    fn home_tiles_fill_the_width_and_stack_under_the_bar() {
        let gap = 8.;
        let first = home_tile_rect(6, (0, 0, 2, 2), &MEDIUM, gap);
        let last = home_tile_rect(6, (5, 0, 1, 1), &MEDIUM, gap);
        assert_eq!(first.x, LAUNCHER_PADDING);
        assert_eq!(first.y, LAUNCHER_PADDING + MEDIUM.bar_height + gap);
        assert_eq!(first.height, 2. * HOME_ROW_HEIGHT + gap);
        assert!((last.x + last.width - (MEDIUM.width - LAUNCHER_PADDING)).abs() < 1e-3);
        let below = home_tile_rect(6, (2, 1, 1, 1), &MEDIUM, gap);
        assert_eq!(below.y, first.y + HOME_ROW_HEIGHT + gap);
    }

    #[test]
    fn settings_panel_spans_both_result_panels() {
        let rects = card_rects(&MEDIUM, 8.);
        let [results, detail] = rects.panels.unwrap();
        let settings = rects.settings_panel.unwrap();
        assert_eq!(settings.x, results.x);
        assert_eq!(settings.x + settings.width, detail.x + detail.width);
        assert_eq!((settings.y, settings.height), (results.y, results.height));
    }

    #[test]
    fn expanded_window_splits_two_equal_panels_below_the_bar() {
        let rects = card_rects(&MEDIUM, 8.);
        let [results, detail] = rects.panels.expect("panels visible when expanded");
        assert_eq!(results, CardRect { x: 8., y: 62., width: 368., height: 430. });
        assert_eq!(detail, CardRect { x: 384., y: 62., width: 368., height: 430. });
    }

    #[test]
    fn gpui_panel_width_matches_glass_panel_width() {
        let [results, detail] = card_rects(&MEDIUM, 8.).panels.unwrap();
        assert_eq!(results.width, MEDIUM.result_panel_width(8.));
        assert_eq!(detail.width, MEDIUM.result_panel_width(8.));
    }

    #[test]
    fn a_wider_gap_narrows_both_panels_and_lowers_them() {
        let [results, detail] = card_rects(&MEDIUM, 20.).panels.unwrap();
        assert_eq!(results.width, MEDIUM.result_panel_width(20.));
        assert_eq!(detail.x - (results.x + results.width), 20.);
        assert_eq!(results.y, LAUNCHER_PADDING + MEDIUM.bar_height + 20.);
    }

    #[test]
    fn panels_end_at_the_bottom_padding() {
        let [results, _] = card_rects(&MEDIUM, 8.).panels.unwrap();
        assert_eq!(results.y + results.height, MEDIUM.height - LAUNCHER_PADDING);
    }

    #[test]
    fn bigger_sizes_are_wider_taller_and_have_a_taller_bar() {
        let [small, medium, large] = LauncherSize::ALL.map(LauncherGeometry::for_size);
        assert_eq!(medium, MEDIUM);
        for (smaller, bigger) in [(small, medium), (medium, large)] {
            assert!(smaller.width < bigger.width && smaller.height < bigger.height);
            assert!(smaller.bar_height < bigger.bar_height && smaller.query_text_boost < bigger.query_text_boost);
        }
        // The home grid's most rows (4), at the widest card gap, fit them all.
        let gap = *crate::launcher_theme::INNER_GAP_RANGE.end();
        for geometry in [small, medium, large] {
            let bottom_row = home_tile_rect(4, (0, 3, 1, 1), &geometry, gap);
            assert!(bottom_row.y + bottom_row.height <= geometry.height - LAUNCHER_PADDING, "{geometry:?}");
        }
        let [results, detail] = card_rects(&large, 8.).panels.unwrap();
        assert_eq!(results.width, large.result_panel_width(8.));
        assert_eq!(detail.y + detail.height, large.height - LAUNCHER_PADDING);
    }
}
