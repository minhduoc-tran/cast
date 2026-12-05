//! Settings → General: the launcher and clipboard hotkeys (each with its
//! recorder) and the language.

use cast_config::Language;
use gpui::{ClickEvent, Context, FontWeight, div, prelude::*};

use crate::clipboard_strings::ClipboardStrings;
use crate::global_hotkey_registration::HotkeyTarget;
use crate::hotkey_accelerator::display_accelerator;
use crate::launcher_theme::LauncherTheme;
use crate::launcher_view::LauncherView;
use crate::settings_panel::{SettingsPanelProps, choice_chip, setting_row};

const LABEL_WIDTH: f32 = 200.;

pub fn render_general_tab(props: &SettingsPanelProps<'_>, cx: &mut Context<LauncherView>) -> impl IntoElement {
    let (theme, strings) = (props.theme, props.strings);
    div()
        .flex()
        .flex_col()
        .gap_5()
        .pt_1()
        .child(setting_row(
            strings.settings_hotkey,
            LABEL_WIDTH,
            render_hotkey_control(HotkeyTarget::Launcher, &props.settings.hotkey, props, cx),
            theme,
        ))
        .child(setting_row(
            ClipboardStrings::for_language(props.settings.language).settings_hotkey,
            LABEL_WIDTH,
            render_hotkey_control(HotkeyTarget::Clipboard, &props.settings.clipboard_hotkey, props, cx),
            theme,
        ))
        .child(setting_row(
            strings.settings_language,
            LABEL_WIDTH,
            render_language_choices(props.settings.language, theme, cx),
            theme,
        ))
}

fn render_hotkey_control(
    target: HotkeyTarget,
    accelerator: &str,
    props: &SettingsPanelProps<'_>,
    cx: &mut Context<LauncherView>,
) -> impl IntoElement {
    let (theme, strings) = (props.theme, props.strings);
    let clip_strings = ClipboardStrings::for_language(props.settings.language);
    if props.recording_hotkey == Some(target) {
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
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.start_hotkey_recording(target, cx))),
        )
        .into_any_element()
}

fn render_language_choices(current: Language, theme: &LauncherTheme, cx: &mut Context<LauncherView>) -> impl IntoElement {
    div().flex().gap_2().children(Language::ALL.into_iter().enumerate().map(|(index, language)| {
        choice_chip(("language", index), language == current, theme)
            .child(language.native_name())
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_language(language, cx)))
    }))
}
