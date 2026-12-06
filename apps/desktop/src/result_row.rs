//! One row of the result list: icon, name, and a kind label on the right
//! ("App" / "Command" / "Calculator", or the confirm prompt on an armed
//! command).

use cast_commands::CommandId;
use cast_engine::SearchHit;
use gpui::{FontWeight, SharedString, div, prelude::*};

use crate::app_icon_cache::AppIconCache;
use crate::launcher_theme::LauncherTheme;
use crate::result_icon::render_hit_icon;
use crate::ui_strings::UiStrings;

/// Icons track the text size: 22pt next to the default 14pt names.
pub fn row_icon_size(font_size: f32) -> f32 {
    (font_size * 1.6).round()
}

pub struct ResultRowProps<'a> {
    pub hit: &'a SearchHit,
    pub is_selected: bool,
    /// The command waiting for its confirming second Enter, if any.
    pub armed_command: Option<CommandId>,
    pub icons: &'a AppIconCache,
    pub theme: &'a LauncherTheme,
    pub strings: &'static UiStrings,
}

pub fn render_result_row(props: ResultRowProps<'_>) -> impl IntoElement {
    let ResultRowProps { hit, is_selected, armed_command, icons, theme, strings } = props;
    let (name, kind): (SharedString, _) = match hit {
        SearchHit::App(app) => (app.name.clone().into(), strings.row_kind_app),
        SearchHit::Command(command) => (strings.command_text(*command).name.into(), strings.row_kind_command),
        SearchHit::Calculation(calc) => {
            (format!("{} = {}", calc.expression, calc.display).into(), strings.row_kind_calculator)
        }
    };
    let is_armed = matches!(hit, SearchHit::Command(command) if armed_command == Some(*command));
    let kind_label = div().flex_none().text_size(theme.text_small());
    let kind_label = if is_armed {
        kind_label.font_weight(FontWeight::SEMIBOLD).text_color(theme.danger).child(strings.confirm_again)
    } else {
        kind_label.text_color(theme.text_muted).child(kind)
    };

    div()
        .flex()
        .items_center()
        .gap_3()
        .px_3()
        .py_2()
        .rounded_lg()
        .when(is_selected, |row| row.bg(theme.row_selected_bg))
        .child(render_hit_icon(hit, icons, row_icon_size(theme.font_size)))
        .child(div().flex_1().truncate().font_weight(FontWeight::MEDIUM).child(name))
        .child(kind_label)
}
