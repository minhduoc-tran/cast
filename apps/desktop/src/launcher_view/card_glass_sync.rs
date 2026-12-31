//! Keeps the native glass (AppKit) in step with the cards GPUI draws (Metal).
//!
//! The window never resizes while in use (only for a new launcher size): it
//! is always full size and transparent, and only the visible cards are drawn. (Resizing per keystroke flashed squashed and
//! stretched frames while typing fast.) Glass and cards are separate layers,
//! so for separate cards we avoid showing empty glass: hide the panel glass
//! right away, and show the new glass from a next-frame callback, which runs
//! just before the frame that draws its cards (verified frame by frame in a
//! screen recording: at worst a card shows one frame before its glass).

use gpui::{Context, Window};

use super::LauncherView;
use crate::launcher_layout::{CardRect, CardSurface, card_rects, home_tile_rect};

impl LauncherView {
    pub(super) fn card_surface(&self) -> CardSurface {
        if self.is_settings_open || self.is_emoji_mode() || self.cast_update().is_some() {
            CardSurface::FullPanel
        } else if self.is_expanded {
            CardSurface::ResultPanels
        } else if self.is_home_enabled() {
            CardSurface::Home
        } else {
            CardSurface::BarOnly
        }
    }

    /// The card rectangles of `surface`, search bar first (what the glass
    /// pool lays out). Same geometry the GPUI layout uses.
    pub(super) fn card_rects_for(&self, surface: CardSurface) -> Vec<CardRect> {
        let theme = self.theme();
        let (gap, geometry) = (theme.inner_gap, theme.geometry);
        if theme.is_glass && surface != CardSurface::Home {
            return vec![geometry.glass_frame(surface)];
        }
        let rects = card_rects(&geometry, gap);
        let mut cards = vec![rects.search_bar];
        match surface {
            CardSurface::BarOnly => {}
            CardSurface::ResultPanels => cards.extend(rects.panels.into_iter().flatten()),
            CardSurface::FullPanel => cards.extend(rects.settings_panel),
            CardSurface::Home => {
                let layout = self.home_layout().visible;
                cards.extend(layout.tiles.iter().map(|tile| {
                    home_tile_rect(layout.columns, (tile.col, tile.row, tile.col_span, tile.row_span), &geometry, gap)
                }));
            }
        }
        cards
    }

    /// No glass at all (while hidden).
    pub(super) fn hide_all_glass(&self) {
        #[cfg(target_os = "macos")]
        if let Some(glass_cards) = &self.glass_cards {
            glass_cards.layout(&[]);
        }
    }

    /// Call after anything that may change [`LauncherView::card_surface`].
    pub(super) fn sync_card_glass(&self, window: &mut Window, cx: &mut Context<Self>) {
        #[cfg(target_os = "macos")]
        {
            let target = self.card_surface();
            // A query or mode change can arrive before the pill has finished
            // opening. Never hide new results under the bar-height mask.
            if target != CardSurface::BarOnly {
                crate::macos_window_motion::finish_bar_reveal(window);
            }
            // Out of the bare bar (or the home grid) into a panel: let it drop open from the bar.
            let previous = self.shown_surface.replace(target);
            if self.is_visible
                && matches!(previous, CardSurface::BarOnly | CardSurface::Home)
                && matches!(target, CardSurface::ResultPanels | CardSurface::FullPanel)
            {
                let theme = self.theme();
                let (bar_height, radius) = (theme.geometry.bar_height.into(), theme.search_radius().into());
                crate::macos_window_motion::reveal_down(window, bar_height, radius, cx.reduce_motion());
            }
            let Some(glass_cards) = self.glass_cards.clone() else {
                return;
            };
            // Glass reuses the search view. Do not collapse it for a frame
            // when moving between results, settings and the emoji picker.
            if self.theme().is_glass && target != CardSurface::Home {
                glass_cards.layout(&self.card_rects_for(target));
                return;
            }
            glass_cards.layout(&self.card_rects_for(CardSurface::BarOnly));
            if target == CardSurface::BarOnly {
                return;
            }
            let view = cx.weak_entity();
            window.on_next_frame(move |_, cx| {
                // Typing fast can change the surface again before this frame; re-check.
                let Some(view) = view.upgrade() else { return };
                let view = view.read(cx);
                if view.is_visible && view.card_surface() == target {
                    glass_cards.reveal_panels(&view.card_rects_for(target), cx.reduce_motion());
                }
            });
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (window, cx);
    }

    #[cfg(target_os = "macos")]
    pub fn attach_glass_cards(&mut self, glass_cards: std::rc::Rc<crate::macos_glass_backdrop::GlassCards>) {
        self.glass_cards = Some(glass_cards);
    }

    /// Window appearance (light/dark), glass tint and glass positions for the
    /// current theme; call after any appearance change.
    pub fn apply_native_theme(&self, window: &Window) {
        #[cfg(target_os = "macos")]
        {
            let theme = self.theme();
            if let Err(error) = crate::macos_native_window::set_window_appearance(window, theme.is_dark) {
                eprintln!("cast: could not set window appearance: {error}");
            }
            if let Some(glass_cards) = &self.glass_cards {
                glass_cards.set_style(theme.glass_tint, theme.search_radius().into());
                // The card gap (or the home layout) may have changed.
                glass_cards.layout(&self.card_rects_for(self.card_surface()));
            }
        }
        #[cfg(not(target_os = "macos"))]
        let _ = window;
    }
}
