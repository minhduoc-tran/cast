//! The settings card (⌘, or the slider button in the search bar): General
//! (hotkey, language), Appearance (theme and its fine-tuning), Home (the
//! tiles), Files (what file search covers) and Extensions (install, uninstall).
//! Every change applies at once and is saved; the logic lives in
//! `launcher_view::settings_actions`.

use crate::global_hotkey_registration::HotkeyTarget;
use std::path::Path;

use cast_config::LauncherSettings;
use cast_indexing::FolderProblem;
use gpui::{
    ClickEvent, Context, Div, ElementId, Entity, FocusHandle, FontWeight, SharedString, Stateful, div,
    prelude::*, px,
};
use gpui_ce_elements::editable_text::EditableTextState;

use crate::appearance_sliders::AppearanceSlider;
use crate::file_search_strings::FileSearchStrings;
use crate::keycap_hint::{KEY_ESCAPE, render_key_hint};
use crate::launcher_theme::LauncherTheme;
use crate::launcher_view::LauncherView;
use crate::settings_appearance_tab::render_appearance_tab;
use crate::extension_strings::ExtensionStrings;
use crate::settings_extensions_tab::{ExtensionsStatus, render_extensions_settings_tab};
use crate::settings_files_tab::{FileScanStatus, render_files_settings_tab};
use crate::home_layout_resolution::ResolvedHome;
use crate::settings_general_tab::render_general_tab;
use crate::settings_home_tab::render_home_settings_tab;
use crate::ui_strings::UiStrings;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SettingsTab {
    #[default]
    General,
    Appearance,
    Home,
    Files,
    Extensions,
}

/// A one-line message under the settings rows, until the next change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsNotice {
    HotkeyNeedsModifier,
    HotkeyUnsupportedKey,
    HotkeyUnavailable,
    /// System chords like ⌘Q / ⌘, that would stop working in every app.
    HotkeyReserved,
    SaveFailed,
    /// The file couldn't be read; defaults are in use and it was backed up.
    SettingsFileInvalid,
    /// Settings → Files: the picked folder can't be scanned.
    FolderRefused(FolderProblem),
    /// "Reload from file": the file doesn't parse; nothing changed.
    ConfigReloadFailed,
}

impl SettingsNotice {
    pub(crate) fn text(self, strings: &UiStrings) -> &'static str {
        match self {
            Self::HotkeyNeedsModifier => strings.notice_hotkey_needs_modifier,
            Self::HotkeyUnsupportedKey => strings.notice_hotkey_unsupported_key,
            Self::HotkeyUnavailable => strings.notice_hotkey_unavailable,
            Self::HotkeyReserved => strings.notice_hotkey_reserved,
            Self::SaveFailed => strings.notice_save_failed,
            Self::SettingsFileInvalid => strings.notice_settings_file_invalid,
            Self::FolderRefused(problem) => FileSearchStrings::for_language(strings.language).folder_problem(problem),
            Self::ConfigReloadFailed => crate::command_hud_text::reload_failed_text(strings.language),
        }
    }
}

pub struct SettingsPanelProps<'a> {
    pub settings: &'a LauncherSettings,
    pub settings_path: Option<&'a Path>,
    pub tab: SettingsTab,
    /// Which hotkey the recorder is waiting for, if any.
    pub recording_hotkey: Option<HotkeyTarget>,
    pub dragging_slider: Option<AppearanceSlider>,
    pub font_filter_input: &'a Entity<EditableTextState>,
    pub is_font_picker_open: bool,
    pub font_match_count: usize,
    pub home: &'a ResolvedHome,
    pub weather_city_input: &'a Entity<EditableTextState>,
    pub file_scan: FileScanStatus<'a>,
    pub extensions: ExtensionsStatus<'a>,
    pub notice: Option<SettingsNotice>,
    pub focus: &'a FocusHandle,
    pub theme: &'a LauncherTheme,
    pub strings: &'static UiStrings,
}

pub fn render_settings_panel(props: SettingsPanelProps<'_>, cx: &mut Context<LauncherView>) -> impl IntoElement {
    let theme = props.theme;
    let strings = props.strings;

    let tabs = div().flex().gap_2().children([
        (SettingsTab::General, strings.settings_tab_general),
        (SettingsTab::Appearance, strings.settings_tab_appearance),
        (SettingsTab::Home, strings.settings_tab_home),
        (SettingsTab::Files, FileSearchStrings::for_language(strings.language).settings_tab),
        (SettingsTab::Extensions, ExtensionStrings::for_language(strings.language).settings_tab),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (tab, label))| {
        choice_chip(("settings-tab", index), tab == props.tab, theme)
            .font_weight(FontWeight::MEDIUM)
            .child(label)
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.set_settings_tab(tab, window, cx)))
    }));

    let body = match props.tab {
        SettingsTab::General => render_general_tab(&props, cx).into_any_element(),
        SettingsTab::Appearance => render_appearance_tab(&props, cx).into_any_element(),
        SettingsTab::Home => render_home_settings_tab(&props, cx).into_any_element(),
        SettingsTab::Files => render_files_settings_tab(&props, cx).into_any_element(),
        SettingsTab::Extensions => render_extensions_settings_tab(&props, cx).into_any_element(),
    };
    // Appearance has more rows than the card is tall: the body scrolls.
    let body = div().id("settings-body").flex_1().min_h_0().overflow_y_scroll().pr_2().child(body);

    let footer = div()
        .flex()
        .flex_col()
        .gap_2()
        .text_size(theme.text_small())
        .when_some(props.notice, |footer, notice| {
            footer.child(div().text_size(theme.text_body()).text_color(theme.danger).child(notice.text(strings)))
        })
        .child(
            div()
                .flex()
                .justify_between()
                .gap_4()
                .text_color(theme.text_muted)
                .items_center()
                .child(div().min_w_0().truncate().child(autosave_note(strings, props.settings_path)))
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap_3()
                        .when(props.settings_path.is_some(), |actions| {
                            actions.child(
                                choice_chip("reload-config", false, theme)
                                    .text_color(theme.accent)
                                    .child(strings.settings_reload_button)
                                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                        this.reload_settings_from_panel(window, cx)
                                    })),
                            )
                        })
                        .child(render_key_hint(&[KEY_ESCAPE], strings.settings_back_hint, theme)),
                ),
        );

    theme.launcher_panel()
        .track_focus(props.focus)
        .text_size(theme.text_body())
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .gap_4()
        .p_5()
        .child(tabs)
        .child(crate::motion::reveal(body, ("settings-tab-body", props.tab as usize)))
        .child(footer)
}

/// Label on the left (`label_width` wide), control(s) on the right.
pub(crate) fn setting_row(label: &'static str, label_width: f32, control: impl IntoElement, theme: &LauncherTheme) -> Div {
    div()
        .flex()
        .items_center()
        .gap_4()
        .child(div().flex_none().w(px(label_width)).text_color(theme.text_primary).child(label))
        .child(div().flex_1().min_w_0().flex().flex_wrap().items_center().gap_2().child(control))
}

/// A clickable pill; `selected` gets the accent outline.
pub(crate) fn choice_chip(id: impl Into<ElementId>, selected: bool, theme: &LauncherTheme) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap_2()
        .px_3()
        .py_1()
        .rounded_md()
        .border_1()
        .cursor_pointer()
        .border_color(if selected { theme.accent } else { theme.panel_border })
        .when(selected, |chip| chip.bg(theme.row_selected_bg))
        .hover(|chip| chip.bg(theme.row_selected_bg))
}

/// "Changes are saved automatically to ~/.config/cast/config.toml".
fn autosave_note(strings: &UiStrings, settings_path: Option<&Path>) -> SharedString {
    let Some(path) = settings_path else {
        return strings.notice_save_failed.into();
    };
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    let shown = match home.as_deref().and_then(|home| path.strip_prefix(home).ok()) {
        Some(relative) => format!("~/{}", relative.display()),
        None => path.display().to_string(),
    };
    format!("{} {shown}", strings.settings_autosave_note).into()
}
