//! The launcher panels share one background in Glass. Keep the same border
//! insets for layout in every theme, including panels with transparent edges.

use gpui::{Div, MouseButton, div, linear_color_stop, linear_gradient, prelude::*, px, rgba};

use crate::launcher_layout::{CARD_CORNER_RADIUS, CardSurface};
use crate::launcher_theme::LauncherTheme;

impl LauncherTheme {
    pub fn launcher_panel(&self) -> Div {
        div()
            .border_1()
            .border_color(if self.is_glass { rgba(0) } else { self.panel_border })
            .when(!self.is_glass, |panel| panel.rounded(px(CARD_CORNER_RADIUS)).bg(self.panel_bg))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
    }

    pub fn search_radius(&self) -> f32 {
        if self.is_glass { self.geometry.bar_height / 2. } else { CARD_CORNER_RADIUS }
    }

    /// Draw directly above the native glass, behind the query and results.
    /// Dividers sit in the gaps, so the spacing slider still works and a
    /// click between panels stays inside the launcher.
    pub fn glass_background(&self, surface: CardSurface) -> Div {
        let frame = self.geometry.glass_frame(surface);
        let radius = px(self.search_radius());
        let divider_y = (self.geometry.bar_height + self.inner_gap / 2.).round();
        let inset = px(18.);
        let sheen = linear_gradient(
            180.,
            linear_color_stop(rgba(0xffffff12), 0.),
            linear_color_stop(rgba(0xffffff00), 1.),
        );
        div()
            .absolute()
            .left(px(frame.x))
            .top(px(frame.y))
            .w(px(frame.width))
            .h(px(frame.height))
            .rounded(radius)
            .shadow_sm()
            .bg(self.panel_bg)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(div().absolute().inset_0().rounded(radius).bg(sheen).border_1().border_color(self.panel_border))
            .when(frame.height > self.geometry.bar_height, |panel| {
                panel.child(div().absolute().left(inset).right(inset).top(px(divider_y)).h(px(1.)).bg(self.panel_border))
            })
            .when(surface == CardSurface::ResultPanels, |panel| {
                panel.child(
                    div()
                        .absolute()
                        .left(px(frame.width / 2.))
                        .top(px(divider_y + 10.))
                        .bottom(inset)
                        .w(px(1.))
                        .bg(self.panel_border),
                )
            })
    }
}
