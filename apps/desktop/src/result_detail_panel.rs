//! Right panel: large icon, name, kind badge and a key/value table for the
//! selected result (an app's path and version, what a command does, a file's
//! folder, size and date), or the answer to an arithmetic query (see
//! `calculation_detail_view`).

use cast_commands::CommandId;
use cast_config::Language;
use cast_engine::{Bookmark, SearchHit, SearchScope};
use cast_indexing::{AppEntry, FileEntry};
use gpui::{AnyElement, FontWeight, SharedString, div, prelude::*, px};

use crate::alias_strings::AliasStrings;
use crate::app_icon_cache::AppIconCache;
use crate::app_update_strings::AppUpdateStrings;
use crate::bookmark_strings::BookmarkStrings;
use crate::calculation_detail_view::render_calculation_detail;
use crate::clipboard_detail_panel::render_text_preview;
use crate::clipboard_strings::ClipboardStrings;
use crate::file_preview::FilePreview;
use crate::file_preview_view::render_file_preview;
use crate::file_search_strings::{FileSearchStrings, parent_folder};
use crate::extension_strings::ExtensionStrings;
use crate::launcher_theme::LauncherTheme;
use crate::result_icon::render_hit_icon;
use crate::search_scope_strings::ScopeStrings;
use crate::update_detail_view::{impact, render_update_detail};
use crate::web_search_strings::WebSearchStrings;
use crate::ui_strings::UiStrings;

/// 48pt next to the default 14pt text.
pub fn detail_icon_size(theme: &LauncherTheme) -> f32 {
    (theme.font_size * 3.4).round()
}
const MISSING_VALUE: &str = "—";

pub struct ResultDetailProps<'a> {
    pub selected: Option<&'a SearchHit>,
    /// The selected file's preview, once loaded.
    pub file_preview: Option<&'a FilePreview>,
    pub armed_command: Option<CommandId>,
    /// The web row's engine ("Google").
    pub web_engine: &'a str,
    /// The selected app's or command's alias.
    pub alias: Option<&'a str>,
    /// In `Manage Aliases` (Enter adds an alias there, not ⌘⇧A).
    pub is_alias_mode: bool,
    /// The selected row's bookmark, if it has one.
    pub bookmark: Option<&'a Bookmark>,
    pub icons: &'a AppIconCache,
    pub theme: &'a LauncherTheme,
    pub strings: &'static UiStrings,
}

pub fn render_result_detail_panel(props: ResultDetailProps<'_>) -> gpui::Div {
    let ResultDetailProps {
        selected, file_preview, armed_command, web_engine, alias, is_alias_mode, bookmark, icons, theme, strings,
    } = props;
    let bookmark_row = || bookmark.map(|bookmark| render_bookmark_row(bookmark, strings.language, theme));
    let alias_row = || render_alias_row(alias, is_alias_mode, theme, strings);
    let panel = detail_card(theme);

    let Some(hit) = selected else {
        return panel.child(div().text_color(theme.text_muted).child(strings.no_matching_app));
    };

    let extension_strings = ExtensionStrings::for_language(strings.language);
    let (name, badge, properties) = match hit {
        SearchHit::App(app) => {
            let is_extension = crate::plugin_install::installed_offer(hit).is_some();
            let badge = if is_extension { extension_strings.badge } else { strings.badge_app };
            let properties = app_properties(app, theme, strings).child(alias_row()).children(bookmark_row());
            (app.name.clone().into(), badge, properties.into_any_element())
        }
        SearchHit::InstallPlugin(offer) => {
            let version = offer.version.clone();
            let properties = div().flex().flex_col().gap_4()
                .child(extension_strings.description(offer))
                .child(render_property_row(strings.detail_version, version.into(), theme));
            (offer.name.clone().into(), extension_strings.badge, properties.into_any_element())
        }
        SearchHit::Update(update) => {
            let update_strings = AppUpdateStrings::for_language(strings.language);
            let badge = update_strings.impact(impact(update));
            (update.name.clone().into(), badge, render_update_detail(update, theme, strings, update_strings))
        }
        SearchHit::Plugin(cmd) => (
            cmd.name.clone().into(),
            extension_strings.badge,
            div().text_color(theme.text_muted).child(cmd.app.name.clone()).into_any_element(),
        ),
        SearchHit::Command(command) => (
            strings.command_text(*command).name.into(),
            strings.badge_command,
            command_properties(*command, armed_command == Some(*command), theme, strings)
                .child(alias_row())
                .children(bookmark_row())
                .into_any_element(),
        ),
        SearchHit::Calculation(calc) => (
            strings.row_kind_calculator.into(),
            strings.badge_calculator,
            render_calculation_detail(calc, theme, strings).into_any_element(),
        ),
        SearchHit::File(file) => {
            let file_strings = FileSearchStrings::for_language(strings.language);
            let preview = file_preview.and_then(|preview| render_file_preview(preview, file_strings.preview_more, theme));
            // The preview takes the room the details leave.
            let properties = div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .gap_4()
                .children(preview)
                .child(file_properties(file, theme, file_strings).children(bookmark_row()))
                .into_any_element();
            (file.name.clone().into(), file_strings.kind(file), properties)
        }
        SearchHit::Scope(scope) => {
            let scope_strings = ScopeStrings::for_language(strings.language);
            let properties = scope_properties(*scope, theme, scope_strings).into_any_element();
            (scope.keyword().into(), scope_strings.badge, properties)
        }
        SearchHit::Text(text) => {
            let clip_strings = ClipboardStrings::for_language(strings.language);
            let length = clip_strings.text_length(text.chars().count(), text.lines().count().max(1));
            let properties = div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .gap_4()
                .child(render_text_preview(text, theme))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(render_property_row(clip_strings.detail_length, length.into(), theme))
                        .children(bookmark_row()),
                )
                .into_any_element();
            let badge = BookmarkStrings::for_language(strings.language).badge_text;
            (cast_engine::text_title(text).into(), badge, properties)
        }
        SearchHit::OpenUrl(url) => {
            let web = WebSearchStrings::for_language(strings.language);
            let properties = div()
                .flex()
                .flex_col()
                .gap_3()
                .child(render_property_row(web.detail_opens_in, web.default_browser.into(), theme))
                .child(div().text_size(theme.text_small()).overflow_hidden().child(url.clone()));
            (web.open_link.into(), "URL", properties.into_any_element())
        }
        SearchHit::WebSearch(query) => {
            let web_strings = WebSearchStrings::for_language(strings.language);
            let properties = web_search_properties(web_engine, theme, web_strings).into_any_element();
            (web_strings.row_title(web_engine, query).into(), web_strings.badge, properties)
        }
    };
    let icon = render_hit_icon(hit, icons, detail_icon_size(theme));
    panel.child(render_detail_header(icon, name, badge, theme)).child(properties)
}

/// "Alias: vs", or how to add one.
fn render_alias_row(
    alias: Option<&str>,
    is_alias_mode: bool,
    theme: &LauncherTheme,
    strings: &'static UiStrings,
) -> impl IntoElement {
    let alias_strings = AliasStrings::for_language(strings.language);
    let none = if is_alias_mode { alias_strings.detail_none_in_manager } else { alias_strings.detail_none };
    let value = alias.unwrap_or(none).to_owned();
    render_property_row(alias_strings.detail_label, value.into(), theme)
}

/// "Bookmark: báo cáo", or that it has no name yet.
pub fn render_bookmark_row(bookmark: &Bookmark, language: Language, theme: &LauncherTheme) -> impl IntoElement {
    let bookmark_strings = BookmarkStrings::for_language(language);
    let value = bookmark.name.clone().unwrap_or_else(|| bookmark_strings.detail_unnamed.to_owned());
    render_property_row(bookmark_strings.detail_label, value.into(), theme)
}

/// The right card: fixed width, rounded and bordered, with roomy padding.
pub fn detail_card(theme: &LauncherTheme) -> gpui::Div {
    theme.launcher_panel()
        .flex_none()
        .w(px(theme.geometry.result_panel_width(theme.inner_gap)))
        .flex()
        .flex_col()
        .text_size(theme.text_body())
        .gap_5()
        .p_4()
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

/// Kind, folder, size (files only) and when it last changed.
fn file_properties(file: &FileEntry, theme: &LauncherTheme, strings: &'static FileSearchStrings) -> gpui::Div {
    // A package (`.pages`) is a folder on disk: its size isn't known.
    let has_size = !file.is_folder && !file.is_package;
    let size = has_size.then(|| render_property_row(strings.detail_size, strings.size(file.size).into(), theme));
    let modified = file.modified.and_then(|time| strings.date(time)).unwrap_or_else(|| MISSING_VALUE.to_owned());
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(render_property_row(strings.detail_kind, strings.kind_detail(file).into(), theme))
        .child(render_property_row(strings.detail_where, parent_folder(&file.path).into(), theme))
        .children(size)
        .child(render_property_row(strings.detail_modified, modified.into(), theme))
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

/// What the row does, the engine, and where it opens.
fn web_search_properties(engine: &str, theme: &LauncherTheme, strings: &'static WebSearchStrings) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(div().text_size(theme.text_small()).child(strings.description))
        .child(render_property_row(strings.detail_engine, engine.to_owned().into(), theme))
        .child(render_property_row(strings.detail_opens_in, strings.default_browser.into(), theme))
}

/// What a prefix keeps, and an example of it typed.
fn scope_properties(scope: SearchScope, theme: &LauncherTheme, strings: &'static ScopeStrings) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(div().text_size(theme.text_small()).child(strings.description(scope)))
        .child(render_property_row(strings.detail_example, strings.example(scope).into(), theme))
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
