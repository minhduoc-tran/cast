//! One row of the result list: icon, name (a file's folder after it, dimmed),
//! and a kind label on the right ("App" / "Command" / "Calculator" / "File",
//! or the confirm prompt on an armed command).

use cast_commands::CommandId;
use cast_engine::SearchHit;
use gpui::{FontWeight, SharedString, div, prelude::*, px};

use crate::app_icon_cache::AppIconCache;
use crate::clipboard_strings::ClipboardStrings;
use crate::extension_strings::ExtensionStrings;
use crate::plugin_install::{InstallProgress, InstallState, installed_offer};
use crate::file_actions::FileActionStrings;
use crate::file_search_strings::{FileSearchStrings, parent_folder};
use crate::launcher_theme::LauncherTheme;
use crate::result_icon::render_hit_icon;
use crate::search_scope_strings::ScopeStrings;
use crate::web_search_strings::WebSearchStrings;
use crate::ui_strings::UiStrings;

/// Icons track the text size: 24pt next to the default 14pt names.
pub fn row_icon_size(font_size: f32) -> f32 {
    (font_size * 1.7).round()
}

pub struct ResultRowProps<'a> {
    pub plugin_install: InstallProgress,
    pub hit: &'a SearchHit,
    /// The command waiting for its confirming second Enter, if any.
    pub armed_command: Option<CommandId>,
    /// The file waiting for its confirming second ⌃X (to the Trash), if any.
    pub armed_trash: Option<&'a std::path::Path>,
    /// Named in the web row: "Search Google for …".
    pub web_engine: &'a str,
    /// The app's or command's alias, drawn as a tag after its name.
    pub alias: Option<&'a str>,
    /// Under `@bookmark`, the name its bookmark was given: shown in place
    /// of its own, which moves to the dimmed note.
    pub bookmark_name: Option<&'a str>,
    /// An app that is open: a dot under its icon, as in the Dock.
    pub is_running: bool,
    pub icons: &'a AppIconCache,
    pub theme: &'a LauncherTheme,
    pub strings: &'static UiStrings,
}

pub fn render_result_row(props: ResultRowProps<'_>) -> impl IntoElement {
    let ResultRowProps {
        hit,
        plugin_install,
        armed_command,
        armed_trash,
        web_engine,
        alias,
        bookmark_name,
        is_running,
        icons,
        theme,
        strings,
    } = props;
    let extension_strings = ExtensionStrings::for_language(strings.language);
    let extension = installed_offer(hit);
    let is_extension = extension.is_some();
    let (name, kind): (SharedString, _) = match hit {
        SearchHit::InstallPlugin(offer) => (offer.name.clone().into(), plugin_install.of(offer).label(strings.language)),
        SearchHit::Update(update) => (update.name.clone().into(), plugin_install.update_label(update, strings.language)),
        SearchHit::Plugin(cmd) => (cmd.name.clone().into(), extension_strings.row_kind),
        SearchHit::App(app) if is_extension => {
            let state = extension.map_or(InstallState::Ready, |offer| plugin_install.of(&offer));
            (app.name.clone().into(), if state == InstallState::Removing { state.label(strings.language) } else { extension_strings.row_kind })
        }
        SearchHit::App(app) => (app.name.clone().into(), strings.row_kind_app),
        SearchHit::Command(command) => (strings.command_text(*command).name.into(), strings.row_kind_command),
        SearchHit::Calculation(calc) => {
            (format!("{} = {}", calc.expression, calc.display).into(), strings.row_kind_calculator)
        }
        SearchHit::File(file) => (file.name.clone().into(), FileSearchStrings::for_language(strings.language).kind(file)),
        SearchHit::Scope(scope) => (scope.keyword().into(), ScopeStrings::for_language(strings.language).row_kind),
        SearchHit::Text(text) => {
            (cast_engine::text_title(text).into(), ClipboardStrings::for_language(strings.language).kind_text)
        }
        SearchHit::OpenUrl(url) => (url.clone().into(), WebSearchStrings::for_language(strings.language).open_link),
        SearchHit::WebSearch(query) => {
            let web_strings = WebSearchStrings::for_language(strings.language);
            (web_strings.row_title(web_engine, query).into(), web_strings.row_kind)
        }
    };
    // Same-named files ("README.md") are told apart by where they are; a
    // prefix says what it keeps.
    let note: Option<SharedString> = match hit {
        SearchHit::InstallPlugin(_) => Some(extension_strings.row_kind.into()),
        SearchHit::Update(update) => Some(format!("{} → {}", update.installed, update.version).into()),
        SearchHit::Plugin(cmd) => Some(cmd.app.name.clone().into()),
        SearchHit::File(file) => Some(parent_folder(&file.path).into()),
        SearchHit::Scope(scope) => Some(ScopeStrings::for_language(strings.language).description(*scope).into()),
        _ => None,
    };
    let (name, note) = match bookmark_name {
        Some(given) => {
            let own = match note {
                Some(folder) => format!("{name} · {folder}").into(),
                None => name,
            };
            (SharedString::from(given.to_owned()), Some(own))
        }
        None => (name, note),
    };
    let folder = note.map(|note| {
        // Basis 0: the name takes the room it needs, the note what is left.
        div().flex_1().min_w_0().truncate().text_size(theme.text_small()).text_color(theme.text_muted).child(note)
    });
    let is_armed = matches!(hit, SearchHit::Command(command) if armed_command == Some(*command));
    let is_trash_armed = crate::plugin_install::is_removal_armed(hit, armed_trash);
    let kind_label = div().flex_none().text_size(theme.text_small());
    let kind_label = if matches!(hit, SearchHit::InstallPlugin(_) | SearchHit::Update(_)) {
        // The containing clickable row dispatches this action, just like Enter.
        kind_label
            .px(px(12.))
            .py(px(2.))
            .rounded_full()
            .bg(gpui::rgb(0x1768d9))
            .text_color(gpui::rgb(0xffffff))
            .font_weight(FontWeight::SEMIBOLD)
            .when(plugin_install.is_busy() || plugin_install.updates_cast, |button| button.opacity(0.7))
            .hover(|button| button.bg(gpui::rgb(0x1255b6)))
            .child(kind)
    } else if is_armed {
        kind_label.font_weight(FontWeight::SEMIBOLD).text_color(theme.danger).child(strings.confirm_again)
    } else if is_trash_armed {
        let confirm = if is_extension {
            extension_strings.confirm_key
        } else {
            FileActionStrings::for_language(strings.language).confirm_trash
        };
        kind_label.font_weight(FontWeight::SEMIBOLD).text_color(theme.danger).child(confirm)
    } else {
        kind_label.text_color(theme.text_muted).child(kind)
    };

    div()
        .flex()
        .items_center()
        .gap_3()
        .px_3()
        .h_full()
        .rounded_lg()
        .child(render_icon_with_running_dot(hit, is_running, icons, theme))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_baseline()
                .gap_2()
                .child(div().min_w_0().truncate().font_weight(FontWeight::MEDIUM).child(name))
                .children(alias.map(|alias| render_alias_tag(alias, theme)))
                .children(folder),
        )
        .child(kind_label)
}

/// The row's icon; for a running app, a dot just under it (in the row's
/// padding, so rows keep their height).
fn render_icon_with_running_dot(
    hit: &SearchHit,
    is_running: bool,
    icons: &AppIconCache,
    theme: &LauncherTheme,
) -> impl IntoElement {
    const DOT_SIZE: f32 = 4.;
    let size = row_icon_size(theme.font_size);
    div().flex_none().relative().child(render_hit_icon(hit, icons, size)).when(is_running, |icon| {
        icon.child(
            div()
                .absolute()
                .bottom(px(-DOT_SIZE - 1.))
                .left(px((size - DOT_SIZE) / 2.))
                .size(px(DOT_SIZE))
                .rounded_full()
                .bg(theme.text_primary),
        )
    })
}

/// The alias after a name, in the look of the search bar's chip.
fn render_alias_tag(alias: &str, theme: &LauncherTheme) -> impl IntoElement {
    div()
        .flex_none()
        .px(px(6.))
        .rounded(px(5.))
        .bg(theme.badge_bg)
        .text_color(theme.accent)
        .text_size(theme.text_small())
        .font_weight(FontWeight::SEMIBOLD)
        .child(SharedString::from(alias.to_owned()))
}
