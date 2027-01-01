//! Launcher geometry, shared by the GPUI layout and the native glass behind it.
//!
//! All palettes share the same pill and expanded sheet. The window itself
//! stays transparent outside that frame and the individual home tiles.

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
    pub running_app_icon_size: f32,
    /// Added to the query's text size, to fill the taller or shorter bar.
    pub query_text_boost: f32,
}

impl LauncherGeometry {
    pub const MEDIUM: Self = Self {
        width: 760., height: 512., bar_height: 58., running_app_icon_size: 32., query_text_boost: 4.,
    };

    pub fn for_size(size: LauncherSize) -> Self {
        match size {
            // Tall enough for the home grid's 4 rows at the widest card gap.
            LauncherSize::Small => Self {
                width: 660., height: 482., bar_height: 52., running_app_icon_size: 24., query_text_boost: 3.,
            },
            LauncherSize::Medium => Self::MEDIUM,
            LauncherSize::Large => Self {
                width: 880., height: 592., bar_height: 68., running_app_icon_size: 40., query_text_boost: 8.,
            },
        }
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
    /// unpadded one and drift off the centre divider.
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

#[cfg(test)]
mod tests {
    use super::*;

    const MEDIUM: LauncherGeometry = LauncherGeometry::MEDIUM;

    #[test]
    fn glass_pill_and_sheet_match_the_visible_content_at_every_size() {
        for (size, bar_height, icon_size, boost, content_height) in [
            (LauncherSize::Small, 52., 24., 3., 414.),
            (LauncherSize::Medium, 58., 32., 4., 438.),
            (LauncherSize::Large, 68., 40., 8., 508.),
        ] {
            let geometry = LauncherGeometry::for_size(size);
            let pill = geometry.glass_frame(CardSurface::BarOnly);
            let sheet = geometry.glass_frame(CardSurface::ResultPanels);
            assert_eq!(pill.height, bar_height);
            assert_eq!(geometry.running_app_icon_size, icon_size);
            assert_eq!(geometry.query_text_boost, boost);
            assert_eq!(pill, geometry.glass_frame(CardSurface::Home));
            assert_eq!(sheet, geometry.glass_frame(CardSurface::FullPanel));
            assert_eq!(pill, CardRect { height: bar_height, ..sheet });
            assert_eq!(sheet.x, LAUNCHER_PADDING);
            assert_eq!(sheet.y, LAUNCHER_PADDING);
            assert_eq!(sheet.width, geometry.width - 2. * LAUNCHER_PADDING);
            assert_eq!(sheet.height, geometry.height - 2. * LAUNCHER_PADDING);
            for gap in [0., 8., 24.] {
                assert_eq!(geometry.content_top(gap), pill.y + pill.height + gap);
                assert_eq!(geometry.content_height(gap), content_height - gap);
                assert_eq!(sheet.width, 2. * geometry.result_panel_width(gap) + gap);
                assert_eq!(sheet.y + sheet.height, geometry.content_top(gap) + geometry.content_height(gap));
            }
        }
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
    fn expanded_window_splits_two_equal_panels_below_the_bar() {
        assert_eq!(MEDIUM.content_top(8.), 74.);
        assert_eq!(MEDIUM.content_height(8.), 430.);
        assert_eq!(MEDIUM.result_panel_width(8.), 368.);
        assert_eq!(MEDIUM.result_panel_width(20.), 362.);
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
    }
}
