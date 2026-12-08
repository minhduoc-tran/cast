//! Settings → Appearance, modeled on look's: a theme preset, then sliders
//! that fine-tune it (launcher size, card gap, tint colour and opacity, font,
//! text colour).
//! Sliders show the preset's value until moved; picking a preset resets the
//! colours, Reset clears every override.

use cast_config::{LauncherSize, ThemeId};
use gpui::{ClickEvent, Context, Div, FontWeight, Rgba, SharedString, div, prelude::*, px};

use crate::appearance_sliders::{AppearanceSlider, CHANNELS};
use crate::font_picker::{FontSelectProps, render_font_select};
use crate::launcher_theme::LauncherTheme;
use crate::launcher_theme_presets::theme_preset;
use crate::launcher_view::LauncherView;
use crate::settings_panel::{SettingsPanelProps, choice_chip, setting_row};
use crate::settings_slider::{SliderColors, SliderEvent, render_slider};
use crate::ui_strings::UiStrings;

const LABEL_WIDTH: f32 = 150.;
const VALUE_WIDTH: f32 = 44.;
const SWATCH_SIZE: f32 = 14.;

pub fn render_appearance_tab(props: &SettingsPanelProps<'_>, cx: &mut Context<LauncherView>) -> impl IntoElement {
    let (theme, strings) = (props.theme, props.strings);
    let slider = |slider: AppearanceSlider, cx: &mut Context<LauncherView>| {
        render_slider_row(slider, props.dragging_slider == Some(slider), theme, strings, cx)
    };

    let reset = choice_chip("appearance-reset", false, theme)
        .text_size(theme.text_small())
        .child(strings.appearance_reset)
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.reset_appearance(window, cx)));
    let theme_row = setting_row(strings.settings_theme, LABEL_WIDTH, render_theme_choices(props.settings.theme, theme, strings, cx), theme)
        .child(div().flex_none().child(reset));

    let font_select = render_font_select(
        FontSelectProps {
            current: props.settings.appearance.font_name.as_deref(),
            is_open: props.is_font_picker_open,
            match_count: props.font_match_count,
            filter_input: props.font_filter_input,
            theme,
            strings,
        },
        cx,
    )
    .into_any_element();

    div()
        .flex()
        .flex_col()
        .gap_2()
        .pt_1()
        .child(theme_row)
        .child(section_title(strings.appearance_section_layout, None, theme))
        .child(setting_row(
            strings.appearance_launcher_size,
            LABEL_WIDTH,
            render_size_choices(props.settings.appearance.size.unwrap_or_default(), theme, strings, cx),
            theme,
        ))
        .child(slider(AppearanceSlider::InnerGap, cx))
        .child(section_title(strings.appearance_section_tint, Some(theme.panel_bg), theme))
        .children(CHANNELS.map(|channel| slider(AppearanceSlider::Tint(channel), cx)))
        .child(slider(AppearanceSlider::TintOpacity, cx))
        .child(section_title(strings.appearance_section_font, None, theme))
        .child(setting_row(strings.appearance_font_name, LABEL_WIDTH, font_select, theme))
        .child(slider(AppearanceSlider::FontSize, cx))
        .child(section_title(strings.appearance_section_text_color, Some(theme.text_primary), theme))
        .children(CHANNELS.map(|channel| slider(AppearanceSlider::Text(channel), cx)))
}

/// Bold section heading, with a swatch of the colour it edits.
fn section_title(title: &'static str, swatch: Option<Rgba>, theme: &LauncherTheme) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .pt_3()
        .font_weight(FontWeight::SEMIBOLD)
        .child(title)
        .when_some(swatch, |row, color| {
            row.child(
                div()
                    .size(px(SWATCH_SIZE))
                    .rounded_full()
                    .border_1()
                    .border_color(theme.panel_border)
                    .bg(color),
            )
        })
}

fn render_slider_row(
    slider: AppearanceSlider,
    is_dragging: bool,
    theme: &LauncherTheme,
    strings: &UiStrings,
    cx: &mut Context<LauncherView>,
) -> Div {
    let value = slider.current(theme);
    let colors = SliderColors {
        track: theme.panel_border,
        filled: theme.accent,
        thumb: if is_dragging { theme.text_primary } else { theme.accent },
    };
    let control = render_slider(
        value,
        slider.scale(),
        is_dragging,
        colors,
        cx.listener(move |this, event: &SliderEvent, window, cx| this.on_appearance_slider(slider, event, window, cx)),
    );
    let value_label = div()
        .flex_none()
        .w(px(VALUE_WIDTH))
        .flex()
        .justify_end()
        .text_size(theme.text_small())
        .text_color(theme.text_muted)
        .child(SharedString::from(slider.format(value)));

    setting_row(slider.label(strings), LABEL_WIDTH, control, theme)
        .text_color(theme.text_muted)
        .child(value_label)
}

/// Small, medium, large: the window and its search bar together.
fn render_size_choices(
    current: LauncherSize,
    theme: &LauncherTheme,
    strings: &'static UiStrings,
    cx: &mut Context<LauncherView>,
) -> impl IntoElement {
    div().flex().gap_2().children(LauncherSize::ALL.into_iter().enumerate().map(|(index, size)| {
        choice_chip(("launcher-size", index), size == current, theme)
            .child(strings.launcher_size_name(size))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.set_launcher_size(size, window, cx)))
    }))
}

fn render_theme_choices(
    current: ThemeId,
    theme: &LauncherTheme,
    strings: &'static UiStrings,
    cx: &mut Context<LauncherView>,
) -> impl IntoElement {
    div().flex().flex_wrap().gap_2().children(ThemeId::ALL.into_iter().enumerate().map(|(index, theme_id)| {
        let preview = theme_preset(theme_id);
        let swatch = div()
            .flex_none()
            .size(px(SWATCH_SIZE))
            .rounded_full()
            .border_3()
            .border_color(preview.badge_bg)
            .bg(preview.accent);
        choice_chip(("theme", index), theme_id == current, theme)
            .child(swatch)
            .child(strings.theme_name(theme_id))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.set_theme(theme_id, window, cx)))
    }))
}
