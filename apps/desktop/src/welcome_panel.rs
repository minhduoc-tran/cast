//! What the welcome window shows (see `welcome_window`), step by step:
//! hello and language, the hotkeys, permissions, then the keys to know.
//! Settings it changes go through the launcher, which saves them.

use std::sync::{Arc, LazyLock};

use cast_config::{Language, LauncherSettings};
use gpui::{
    ClickEvent, Context, Div, FontWeight, Image, ImageFormat, SharedString, Stateful, WeakEntity, div, img, prelude::*,
    px, rgb,
};

use crate::global_hotkey_registration::HotkeyTarget;
use crate::hotkey_accelerator::display_accelerator;
use crate::launcher_theme::LauncherTheme;
use crate::launcher_view::LauncherView;
use crate::settings_general_tab::{render_hotkey_control, render_language_choices};
use crate::settings_panel::{SettingsNotice, choice_chip};
use crate::system_permissions::LoginItemStatus;
use crate::ui_strings::UiStrings;
use crate::welcome_strings::WelcomeStrings;
use crate::welcome_window::WelcomeWindow;

static APP_ICON: LazyLock<Arc<Image>> = LazyLock::new(|| {
    Arc::new(Image::from_bytes(ImageFormat::Png, include_bytes!("../assets/cast-icon-512.png").to_vec()))
});
/// "Allowed" / "On".
const GREEN: u32 = 0x34c27a;
const LABEL_WIDTH: f32 = 170.;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WelcomeStep {
    Welcome,
    Shortcuts,
    Permissions,
    Ready,
}

impl WelcomeStep {
    const ALL: [Self; 4] = [Self::Welcome, Self::Shortcuts, Self::Permissions, Self::Ready];

    fn index(self) -> usize {
        Self::ALL.iter().position(|step| *step == self).unwrap_or(0)
    }

    pub fn next(self) -> Option<Self> {
        Self::ALL.get(self.index() + 1).copied()
    }

    pub fn previous(self) -> Option<Self> {
        self.index().checked_sub(1).map(|index| Self::ALL[index])
    }
}

pub struct WelcomePanelProps<'a> {
    pub step: WelcomeStep,
    pub settings: &'a LauncherSettings,
    pub recording_hotkey: Option<HotkeyTarget>,
    pub notice: Option<SettingsNotice>,
    pub is_accessibility_granted: bool,
    pub login_item: LoginItemStatus,
    pub theme: &'a LauncherTheme,
    pub strings: &'static UiStrings,
    /// Holds the settings and the hotkey recorder.
    pub launcher: WeakEntity<LauncherView>,
}

/// The step, a notice if a hotkey was refused, and the buttons.
pub fn render_welcome_panel(props: WelcomePanelProps<'_>, cx: &mut Context<WelcomeWindow>) -> Div {
    let theme = props.theme;
    let welcome = WelcomeStrings::for_language(props.settings.language);
    let body = match props.step {
        WelcomeStep::Welcome => render_welcome_step(&props, welcome),
        WelcomeStep::Shortcuts => render_shortcuts_step(&props, welcome),
        WelcomeStep::Permissions => render_permissions_step(&props, welcome, cx),
        WelcomeStep::Ready => render_ready_step(&props, welcome),
    };

    div()
        .size_full()
        .flex()
        .flex_col()
        .child(div().flex_1().min_h_0().flex().flex_col().justify_center().child(body))
        .when_some(props.notice, |card, notice| {
            card.child(div().pb_2().text_color(theme.danger).child(notice.text(props.strings)))
        })
        .child(render_footer(props.step, welcome, theme, cx))
}

/// The big title and the line under it, at the top of every step.
fn heading(title: &'static str, body: &'static str, theme: &LauncherTheme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(div().text_size(theme.text_large() * 1.3).font_weight(FontWeight::BOLD).child(title))
        .child(div().text_color(theme.text_muted).child(body))
}

fn render_welcome_step(props: &WelcomePanelProps<'_>, welcome: &'static WelcomeStrings) -> Div {
    let theme = props.theme;
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_4()
        .text_center()
        .child(img(APP_ICON.clone()).size(px(112.)))
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap_2()
                .child(div().text_size(theme.text_large() * 1.4).font_weight(FontWeight::BOLD).child(welcome.welcome_title))
                .children(welcome.welcome_body.lines().map(|line| div().text_color(theme.text_muted).child(line))),
        )
        .child(
            div()
                .pt_2()
                .flex()
                .items_center()
                .gap_3()
                .child(div().text_color(theme.text_muted).child(welcome.language))
                .child(render_language_choices(props.settings.language, theme, props.launcher.clone())),
        )
}

fn render_shortcuts_step(props: &WelcomePanelProps<'_>, welcome: &'static WelcomeStrings) -> Div {
    let (theme, strings) = (props.theme, props.strings);
    let row = |label: &'static str, control: gpui::AnyElement| {
        div()
            .flex()
            .items_center()
            .gap_4()
            .child(div().flex_none().w(px(LABEL_WIDTH)).child(label))
            .child(control)
    };
    let launcher = render_hotkey_control(
        HotkeyTarget::Launcher,
        &props.settings.hotkey,
        props.recording_hotkey,
        theme,
        strings,
        props.launcher.clone(),
    );
    let clipboard = render_hotkey_control(
        HotkeyTarget::Clipboard,
        &props.settings.clipboard_hotkey,
        props.recording_hotkey,
        theme,
        strings,
        props.launcher.clone(),
    );
    div()
        .flex()
        .flex_col()
        .gap_5()
        .child(heading(welcome.shortcuts_title, welcome.shortcuts_body, theme))
        .child(div().flex().flex_col().gap_3().child(row(welcome.open_cast, launcher)).child(row(welcome.clipboard_history, clipboard)))
        .child(note(welcome.spotlight_tip, theme))
}

fn render_permissions_step(
    props: &WelcomePanelProps<'_>,
    welcome: &'static WelcomeStrings,
    cx: &mut Context<WelcomeWindow>,
) -> Div {
    let theme = props.theme;
    let accessibility = if props.is_accessibility_granted {
        status_pill(welcome.allowed, theme).into_any_element()
    } else {
        choice_chip("welcome-allow-accessibility", false, theme)
            .text_color(theme.accent)
            .child(welcome.allow)
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.ask_for_accessibility(cx)))
            .into_any_element()
    };
    let login = render_login_item_control(props.login_item, theme, props.settings.language, props.launcher.clone());
    div()
        .flex()
        .flex_col()
        .gap_5()
        .child(heading(welcome.permissions_title, welcome.permissions_body, theme))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_4()
                .child(permission_row(welcome.accessibility, welcome.accessibility_note, accessibility, theme))
                .child(permission_row(welcome.open_at_login, welcome.open_at_login_note, login.into_any_element(), theme)),
        )
        .child(note(welcome.asked_later, theme))
}

fn render_ready_step(props: &WelcomePanelProps<'_>, welcome: &'static WelcomeStrings) -> Div {
    let theme = props.theme;
    let clipboard_hotkey = props.settings.clipboard_hotkey.trim();
    let tips: Vec<(SharedString, &'static str)> = [
        Some((display_accelerator(&props.settings.hotkey).into(), welcome.tip_toggle)),
        (!clipboard_hotkey.is_empty()).then(|| (display_accelerator(clipboard_hotkey).into(), welcome.tip_clipboard)),
        Some(("⌘ K".into(), welcome.tip_actions)),
        Some(("@".into(), welcome.tip_prefixes)),
        Some(("⌘ ,".into(), welcome.tip_settings)),
        Some(("esc".into(), welcome.tip_back)),
    ]
    .into_iter()
    .flatten()
    .collect();
    div()
        .flex()
        .flex_col()
        .gap_5()
        .child(heading(welcome.ready_title, welcome.ready_body, theme))
        .child(div().flex().flex_col().gap_3().children(tips.into_iter().map(|(keys, label)| {
            div()
                .flex()
                .items_center()
                .gap_4()
                .child(div().flex_none().w(px(LABEL_WIDTH)).flex().child(keycap(keys, theme)))
                .child(label)
        })))
}

/// Dots for the steps, Skip; Back and the main button.
fn render_footer(step: WelcomeStep, welcome: &'static WelcomeStrings, theme: &LauncherTheme, cx: &mut Context<WelcomeWindow>) -> Div {
    let dots = div().flex().gap_2().children(WelcomeStep::ALL.into_iter().map(|dot| {
        div()
            .size(px(8.))
            .rounded_full()
            .bg(if dot == step { theme.accent } else { theme.panel_border })
    }));
    let is_last = step.next().is_none();
    div()
        .flex_none()
        .flex()
        .items_center()
        .justify_between()
        .pt_3()
        .child(
            div()
                .flex()
                .items_center()
                .gap_4()
                .child(dots)
                .when(!is_last, |left| {
                    left.child(
                        div()
                            .id("welcome-skip")
                            .cursor_pointer()
                            .text_color(theme.text_muted)
                            .hover(|skip| skip.text_color(theme.text_primary))
                            .child(welcome.skip)
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.finish(window, cx))),
                    )
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .when(step.previous().is_some(), |buttons| {
                    buttons.child(
                        choice_chip("welcome-back", false, theme)
                            .child(welcome.back)
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.back(cx))),
                    )
                })
                .child(
                    primary_button("welcome-next", if is_last { welcome.start } else { welcome.next }, theme)
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.next(window, cx))),
                ),
        )
}

/// On / Off for opening at login (also in Settings → General).
pub(crate) fn render_login_item_control(
    status: LoginItemStatus,
    theme: &LauncherTheme,
    language: Language,
    launcher: WeakEntity<LauncherView>,
) -> Div {
    let welcome = WelcomeStrings::for_language(language);
    let toggle = |on: bool, label: &'static str| {
        choice_chip(if on { "login-item-on" } else { "login-item-off" }, (status == LoginItemStatus::On) == on, theme)
            .child(label)
            .on_click({
                let launcher = launcher.clone();
                move |_: &ClickEvent, _, cx| {
                    let _ = launcher.update(cx, |launcher, cx| launcher.set_open_at_login(on, cx));
                }
            })
    };
    match status {
        LoginItemStatus::Unavailable => div().text_color(theme.text_muted).child(welcome.login_unavailable),
        LoginItemStatus::NeedsApproval => div()
            .flex()
            .items_center()
            .gap_2()
            .child(toggle(false, welcome.off))
            .child(div().text_color(theme.text_muted).child(welcome.needs_approval)),
        LoginItemStatus::On | LoginItemStatus::Off => {
            div().flex().items_center().gap_2().child(toggle(true, welcome.on)).child(toggle(false, welcome.off))
        }
    }
}

fn permission_row(title: &'static str, note: &'static str, control: gpui::AnyElement, theme: &LauncherTheme) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
                .child(div().text_size(theme.text_small()).text_color(theme.text_muted).child(note)),
        )
        .child(div().flex_none().child(control))
}

/// A granted permission: a green tick.
fn status_pill(label: &'static str, theme: &LauncherTheme) -> Div {
    div()
        .px_3()
        .py_1()
        .rounded_md()
        .bg(theme.badge_bg)
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(GREEN))
        .child(format!("✓ {label}"))
}

fn note(text: &'static str, theme: &LauncherTheme) -> Div {
    div().text_size(theme.text_small()).text_color(theme.text_muted).child(text)
}

fn keycap(keys: SharedString, theme: &LauncherTheme) -> Div {
    div()
        .px_2()
        .py(px(2.))
        .rounded(px(5.))
        .border_1()
        .border_color(theme.panel_border)
        .bg(theme.badge_bg)
        .font_weight(FontWeight::SEMIBOLD)
        .child(keys)
}

fn primary_button(id: &'static str, label: &'static str, theme: &LauncherTheme) -> Stateful<Div> {
    div()
        .id(id)
        .px_4()
        .py_1()
        .rounded_md()
        .cursor_pointer()
        .bg(theme.accent)
        .text_color(gpui::white())
        .font_weight(FontWeight::SEMIBOLD)
        .hover(|button| button.opacity(0.9))
        .child(label)
}
