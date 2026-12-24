//! The running apps at the right end of the search bar (see
//! `running_apps`): each icon with its ⌘ digit as a badge on its top-right
//! corner; a click switches to it too, and a pause over it names it.

use std::rc::Rc;

use cast_engine::SearchHit;
use gpui::{App, FontWeight, SharedString, Window, div, prelude::*, px, rgb};

use crate::app_icon_cache::AppIconCache;
use crate::launcher_theme::LauncherTheme;
use crate::result_icon::render_hit_icon;
use crate::text_tooltip::TextTooltip;

const BADGE_SIZE: f32 = 15.;

pub fn render_running_app_strip(
    apps: &[SearchHit],
    icons: &AppIconCache,
    theme: &LauncherTheme,
    on_click: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let on_click = Rc::new(on_click);
    let icon_size = theme.geometry.running_app_icon_size;
    div().flex_none().flex().items_center().gap(px(4.)).children(apps.iter().enumerate().map(|(index, app)| {
        let on_click = on_click.clone();
        let name = app.as_app().map(|app| app.name.clone()).unwrap_or_default();
        let tooltip = TextTooltip::new(name, Some(format!("⌘{}", index + 1).into()), theme);
        div()
            .id(("running-app", index))
            .relative()
            .p(px(3.))
            .rounded_md()
            .cursor_pointer()
            .hover(|item| item.bg(theme.row_selected_bg))
            .on_click(move |_, window, cx| on_click(index, window, cx))
            .tooltip(move |_, cx| cx.new(|_| tooltip.clone()).into())
            .child(render_hit_icon(app, icons, icon_size))
            .child(render_digit_badge(index + 1, theme))
    }))
}

/// The digit ⌘ goes with, over the icon's top-right corner.
fn render_digit_badge(digit: usize, theme: &LauncherTheme) -> impl IntoElement {
    div()
        .absolute()
        .top(px(-2.))
        .right(px(-2.))
        .size(px(BADGE_SIZE))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(theme.solid(theme.panel_bg))
        .bg(theme.accent)
        .text_color(if theme.is_dark { rgb(0x070b15) } else { rgb(0xffffff) })
        .when(theme.is_glass, |badge| badge.bg(rgb(0xe7ebf2)).text_color(rgb(0x17191e)))
        .text_size(px(10.))
        .line_height(px(BADGE_SIZE))
        .font_weight(FontWeight::BOLD)
        .child(SharedString::from(digit.to_string()))
}
