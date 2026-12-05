//! Right panel: large icon, name, kind badge and a key/value table for the
//! currently selected app.

use cast_indexing::AppEntry;
use gpui::{FontWeight, MouseButton, SharedString, div, prelude::*, px};

use crate::launcher_layout::{CARD_CORNER_RADIUS, result_panel_width};
use crate::launcher_theme::LauncherTheme;
use crate::app_icon_cache::AppIconCache;
use crate::result_icon::render_app_icon;
use crate::ui_strings::UiStrings;

/// 48pt next to the default 14pt text.
fn detail_icon_size(theme: &LauncherTheme) -> f32 {
    (theme.font_size * 3.4).round()
}
const MISSING_VALUE: &str = "—";

pub fn render_result_detail_panel(
    selected: Option<&AppEntry>,
    icons: &AppIconCache,
    theme: &LauncherTheme,
    strings: &'static UiStrings,
) -> impl IntoElement {
    let panel = div()
        .flex_none()
        .w(px(result_panel_width(theme.inner_gap)))
        .flex()
        .flex_col()
        .text_size(theme.text_body())
        .gap_5()
        .p_4()
        .rounded(px(CARD_CORNER_RADIUS))
        .border_1()
        .border_color(theme.panel_border)
        .bg(theme.panel_bg)
        // A click on the card is not a click "outside" (which hides the launcher).
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

    let Some(app) = selected else {
        return panel.child(div().text_color(theme.text_muted).child(strings.no_matching_app));
    };

    let optional = |value: &Option<String>| value.clone().unwrap_or_else(|| MISSING_VALUE.to_owned());
    panel.child(render_header(app, icons, theme)).child(
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(render_property_row(strings.detail_kind, strings.detail_kind_application.into(), theme))
            .child(render_property_row(strings.detail_path, app.path.display().to_string().into(), theme))
            .child(render_property_row(strings.detail_version, optional(&app.version).into(), theme))
            .child(render_property_row(strings.detail_bundle_id, optional(&app.bundle_id).into(), theme)),
    )
}

fn render_header(app: &AppEntry, icons: &AppIconCache, theme: &LauncherTheme) -> impl IntoElement {
    // A small tag under the name, not a button: 10pt caps on a tight line.
    let kind_badge = div()
        .px(px(6.))
        .py(px(1.))
        .rounded(px(4.))
        .bg(theme.badge_bg)
        .text_size(theme.text_tiny())
        .line_height(theme.text_tiny() + px(4.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.accent)
        .child("APP");

    div()
        .flex()
        .items_center()
        .gap_3()
        .child(render_app_icon(app, icons, detail_icon_size(theme)))
        .child(
            div()
                .min_w_0()
                .flex()
                .flex_col()
                .items_start()
                .gap_1()
                .child(div().text_size(theme.text_large() - px(2.)).font_weight(FontWeight::SEMIBOLD).truncate().child(app.name.clone()))
                .child(kind_badge),
        )
}

fn render_property_row(label: &'static str, value: SharedString, theme: &LauncherTheme) -> impl IntoElement {
    div()
        .flex()
        .justify_between()
        .gap_4()
        .text_size(theme.text_small())
        .child(div().flex_none().text_color(theme.text_muted).child(label))
        // Long paths are cut from the start so the app name stays visible.
        .child(div().min_w_0().text_ellipsis_start().whitespace_nowrap().overflow_hidden().child(value))
}
