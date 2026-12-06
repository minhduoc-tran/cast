//! Settings → General: the launcher and clipboard hotkeys (each with its
//! recorder), the language, and opening at login.

use cast_config::Language;
use gpui::{ClickEvent, Context, FontWeight, WeakEntity, div, prelude::*};

use crate::clipboard_strings::ClipboardStrings;
use crate::global_hotkey_registration::HotkeyTarget;
use crate::hotkey_accelerator::display_accelerator;
use crate::launcher_theme::LauncherTheme;
use crate::launcher_view::LauncherView;
use crate::settings_panel::{SettingsPanelProps, choice_chip, setting_row};
use crate::system_permissions::login_item_status;
use crate::ui_strings::UiStrings;
use crate::welcome_panel::render_login_item_control;
use crate::welcome_strings::WelcomeStrings;

const LABEL_WIDTH: f32 = 200.;

pub fn render_general_tab(props: &SettingsPanelProps<'_>, cx: &mut Context<LauncherView>) -> impl IntoElement {
    let (theme, strings) = (props.theme, props.strings);
    let view = cx.weak_entity();
    div()
        .flex()
        .flex_col()
        .gap_5()
        .pt_1()
        .child(setting_row(
            strings.settings_hotkey,
            LABEL_WIDTH,
            render_hotkey_control(HotkeyTarget::Launcher, &props.settings.hotkey, props.recording_hotkey, theme, strings, view.clone()),
            theme,
        ))
        .child(setting_row(
            ClipboardStrings::for_language(props.settings.language).settings_hotkey,
            LABEL_WIDTH,
            render_hotkey_control(
                HotkeyTarget::Clipboard,
                &props.settings.clipboard_hotkey,
                props.recording_hotkey,
                theme,
                strings,
                view.clone(),
            ),
            theme,
        ))
        .child(setting_row(
            strings.settings_language,
            LABEL_WIDTH,
            render_language_choices(props.settings.language, theme, view.clone()),
            theme,
        ))
        .child(setting_row(
            WelcomeStrings::for_language(props.settings.language).open_at_login,
            LABEL_WIDTH,
            render_login_item_control(login_item_status(), theme, props.settings.language, view),
            theme,
        ))
}

/// The hotkey as keycaps and a "Change" button, or the recorder's prompt
/// while `recording` is this one. On the settings card and the welcome
/// window: `launcher` holds the recorder either way.
pub(crate) fn render_hotkey_control(
    target: HotkeyTarget,
    accelerator: &str,
    recording: Option<HotkeyTarget>,
    theme: &LauncherTheme,
    strings: &'static UiStrings,
    launcher: WeakEntity<LauncherView>,
) -> gpui::AnyElement {
    let clip_strings = ClipboardStrings::for_language(strings.language);
    if recording == Some(target) {
        let prompt = match target {
            HotkeyTarget::Launcher => strings.settings_hotkey_recording,
            HotkeyTarget::Clipboard => clip_strings.settings_hotkey_recording,
        };
        return div()
            .px_3()
            .py_1()
            .rounded_md()
            .border_1()
            .border_color(theme.accent)
            .text_color(theme.accent)
            .child(prompt)
            .into_any_element();
    }
    let shown = if accelerator.trim().is_empty() {
        clip_strings.settings_hotkey_none.to_owned()
    } else {
        display_accelerator(accelerator)
    };
    let button_id = match target {
        HotkeyTarget::Launcher => "hotkey-change",
        HotkeyTarget::Clipboard => "clipboard-hotkey-change",
    };

    div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            div()
                .px_3()
                .py_1()
                .rounded_md()
                .bg(theme.badge_bg)
                .font_weight(FontWeight::SEMIBOLD)
                .child(shown),
        )
        .child(
            choice_chip(button_id, false, theme)
                .child(strings.settings_hotkey_change)
                .on_click(move |_: &ClickEvent, _, cx| {
                    let _ = launcher.update(cx, |launcher, cx| launcher.start_hotkey_recording(target, cx));
                }),
        )
        .into_any_element()
}

pub(crate) fn render_language_choices(
    current: Language,
    theme: &LauncherTheme,
    launcher: WeakEntity<LauncherView>,
) -> impl IntoElement {
    div().flex().gap_2().children(Language::ALL.into_iter().enumerate().map(|(index, language)| {
        choice_chip(("language", index), language == current, theme)
            .child(language.native_name())
            .on_click({
                let launcher = launcher.clone();
                move |_: &ClickEvent, _, cx| {
                    let _ = launcher.update(cx, |launcher, cx| launcher.set_language(language, cx));
                }
            })
    }))
}
