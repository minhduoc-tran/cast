//! Right panel: large icon, name, kind badge and a key/value table for the
//! selected result (an app's path and version, or what a command does), or
//! the answer to an arithmetic query (see `calculation_detail_view`).

use cast_commands::CommandId;
use cast_engine::SearchHit;
use cast_indexing::AppEntry;
use gpui::{AnyElement, FontWeight, MouseButton, SharedString, div, prelude::*, px};

use crate::app_icon_cache::AppIconCache;
use crate::calculation_detail_view::render_calculation_detail;
use crate::launcher_layout::{CARD_CORNER_RADIUS, result_panel_width};
use crate::launcher_theme::LauncherTheme;
use crate::result_icon::render_hit_icon;
use crate::ui_strings::UiStrings;

/// 48pt next to the default 14pt text.
pub fn detail_icon_size(theme: &LauncherTheme) -> f32 {
    (theme.font_size * 3.4).round()
}
const MISSING_VALUE: &str = "—";

pub struct ResultDetailProps<'a> {
    pub selected: Option<&'a SearchHit>,
    pub armed_command: Option<CommandId>,
    pub icons: &'a AppIconCache,
    pub theme: &'a LauncherTheme,
    pub strings: &'static UiStrings,
}

pub fn render_result_detail_panel(props: ResultDetailProps<'_>) -> impl IntoElement {
    let ResultDetailProps { selected, armed_command, icons, theme, strings } = props;
    let panel = detail_card(theme);

    let Some(hit) = selected else {
        return panel.child(div().text_color(theme.text_muted).child(strings.no_matching_app));
    };

    let (name, badge, properties) = match hit {
        SearchHit::App(app) => {
            (app.name.clone().into(), strings.badge_app, app_properties(app, theme, strings).into_any_element())
        }
        SearchHit::Command(command) => (
            strings.command_text(*command).name.into(),
            strings.badge_command,
            command_properties(*command, armed_command == Some(*command), theme, strings).into_any_element(),
        ),
        SearchHit::Calculation(calc) => (
            strings.row_kind_calculator.into(),
            strings.badge_calculator,
            render_calculation_detail(calc, theme, strings).into_any_element(),
        ),
    };
    let icon = render_hit_icon(hit, icons, detail_icon_size(theme));
    panel.child(render_detail_header(icon, name, badge, theme)).child(properties)
}

/// The right card: fixed width, rounded and bordered, with roomy padding.
pub fn detail_card(theme: &LauncherTheme) -> gpui::Div {
    div()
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
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

fn app_properties(app: &AppEntry, theme: &LauncherTheme, strings: &'static UiStrings) -> gpui::Div {
    let optional = |value: &Option<String>| value.clone().unwrap_or_else(|| MISSING_VALUE.to_owned());
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(render_property_row(strings.detail_kind, strings.detail_kind_application.into(), theme))
        .child(render_property_row(strings.detail_path, app.path.display().to_string().into(), theme))
        .child(render_property_row(strings.detail_version, optional(&app.version).into(), theme))
        .child(render_property_row(strings.detail_bundle_id, optional(&app.bundle_id).into(), theme))
}

/// What the command does, then its kind and whether it asks to confirm.
fn command_properties(
    command: CommandId,
    is_armed: bool,
    theme: &LauncherTheme,
    strings: &'static UiStrings,
) -> gpui::Div {
    let confirm = if command.spec().needs_confirmation { strings.detail_confirm_twice } else { strings.detail_confirm_none };
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(div().text_size(theme.text_small()).child(strings.command_text(command).description))
        .child(render_property_row(strings.detail_kind, strings.detail_kind_command.into(), theme))
        .child(render_property_row(strings.detail_confirm, confirm.into(), theme))
        .when(is_armed, |rows| {
            rows.child(
                div()
                    .text_size(theme.text_small())
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.danger)
                    .child(strings.confirm_again),
            )
        })
}

/// Big icon, then the name over a small kind badge.
pub fn render_detail_header(
    icon: AnyElement,
    name: SharedString,
    badge: &'static str,
    theme: &LauncherTheme,
) -> impl IntoElement {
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
        .child(badge);

    div()
        .flex()
        .items_center()
        .gap_3()
        .child(icon)
        .child(
            div()
                .min_w_0()
                .flex()
                .flex_col()
                .items_start()
                .gap_1()
                .child(div().text_size(theme.text_large() - px(2.)).font_weight(FontWeight::SEMIBOLD).truncate().child(name))
                .child(kind_badge),
        )
}

pub fn render_property_row(label: &'static str, value: SharedString, theme: &LauncherTheme) -> impl IntoElement {
    div()
        .flex()
        .justify_between()
        .gap_4()
        .text_size(theme.text_small())
        .child(div().flex_none().text_color(theme.text_muted).child(label))
        // Long paths are cut from the start so the app name stays visible.
        .child(div().min_w_0().text_ellipsis_start().whitespace_nowrap().overflow_hidden().child(value))
}
