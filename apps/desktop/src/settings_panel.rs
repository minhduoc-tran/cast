//! The settings card (⌘, or the slider button in the search bar): a General
//! tab (hotkey, language) and an Appearance tab (theme and its fine-tuning).
//! Every change applies at once and is saved; the logic lives in
//! `launcher_view::settings_actions`.

use crate::global_hotkey_registration::HotkeyTarget;
use std::path::Path;

use cast_config::LauncherSettings;
use gpui::{
    ClickEvent, Context, Div, ElementId, Entity, FocusHandle, FontWeight, MouseButton, SharedString, Stateful, div,
    prelude::*, px,
};
use gpui_ce_elements::editable_text::EditableTextState;

use crate::appearance_sliders::AppearanceSlider;
use crate::keycap_hint::{KEY_ESCAPE, render_key_hint};
use crate::launcher_layout::CARD_CORNER_RADIUS;
use crate::launcher_theme::LauncherTheme;
use crate::launcher_view::LauncherView;
use crate::settings_appearance_tab::render_appearance_tab;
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
}

impl SettingsNotice {
    fn text(self, strings: &UiStrings) -> &'static str {
        match self {
            Self::HotkeyNeedsModifier => strings.notice_hotkey_needs_modifier,
            Self::HotkeyUnsupportedKey => strings.notice_hotkey_unsupported_key,
            Self::HotkeyUnavailable => strings.notice_hotkey_unavailable,
            Self::HotkeyReserved => strings.notice_hotkey_reserved,
            Self::SaveFailed => strings.notice_save_failed,
            Self::SettingsFileInvalid => strings.notice_settings_file_invalid,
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
                .child(div().min_w_0().truncate().child(autosave_note(strings, props.settings_path)))
                .child(render_key_hint(&[KEY_ESCAPE], strings.settings_back_hint, theme)),
        );

    div()
        .track_focus(props.focus)
        .text_size(theme.text_body())
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .gap_4()
        .p_5()
        .rounded(px(CARD_CORNER_RADIUS))
        .border_1()
        .border_color(theme.panel_border)
        .bg(theme.panel_bg)
        // A click on the card is not a click "outside" (which hides the launcher).
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(tabs)
        .child(body)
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
