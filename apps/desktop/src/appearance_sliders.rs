//! The Appearance sliders: what each one edits, its range and step, and how
//! it reads its value (override, else preset) and writes an override.

use cast_config::AppearanceOverrides;

use crate::launcher_theme::{FONT_SIZE_RANGE, INNER_GAP_RANGE, LauncherTheme, UNIT_RANGE};
use crate::settings_slider::SliderScale;
use crate::ui_strings::UiStrings;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppearanceSlider {
    InnerGap,
    Tint(Channel),
    TintOpacity,
    FontSize,
    Text(Channel),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Red = 0,
    Green = 1,
    Blue = 2,
}

pub const CHANNELS: [Channel; 3] = [Channel::Red, Channel::Green, Channel::Blue];

impl AppearanceSlider {
    pub fn scale(self) -> SliderScale {
        match self {
            Self::InnerGap => SliderScale { range: INNER_GAP_RANGE, step: 1. },
            Self::FontSize => SliderScale { range: FONT_SIZE_RANGE, step: 1. },
            Self::Tint(_) | Self::TintOpacity | Self::Text(_) => SliderScale { range: UNIT_RANGE, step: 0.01 },
        }
    }

    /// `"12"` for points, `"0.70"` for colour channels and opacity.
    pub fn format(self, value: f32) -> String {
        match self {
            Self::InnerGap | Self::FontSize => format!("{value:.0}"),
            _ => format!("{value:.2}"),
        }
    }

    pub fn label(self, strings: &UiStrings) -> &'static str {
        match self {
            Self::InnerGap => strings.appearance_inner_gap,
            Self::TintOpacity => strings.appearance_tint_opacity,
            Self::FontSize => strings.appearance_font_size,
            Self::Tint(channel) | Self::Text(channel) => match channel {
                Channel::Red => strings.channel_red,
                Channel::Green => strings.channel_green,
                Channel::Blue => strings.channel_blue,
            },
        }
    }

    /// What the slider shows: the theme already merges overrides over the preset.
    pub fn current(self, theme: &LauncherTheme) -> f32 {
        match self {
            Self::InnerGap => theme.inner_gap,
            Self::Tint(channel) => theme.tint[channel as usize],
            Self::TintOpacity => theme.tint_opacity,
            Self::FontSize => theme.font_size,
            Self::Text(channel) => theme.text_color[channel as usize],
        }
    }

    /// Stores `value` as an override. A colour channel keeps the other two
    /// channels at what is on screen now (`theme`).
    pub fn apply(self, value: f32, theme: &LauncherTheme, overrides: &mut AppearanceOverrides) {
        match self {
            Self::InnerGap => overrides.inner_gap = Some(value),
            Self::TintOpacity => overrides.tint_opacity = Some(value),
            Self::FontSize => overrides.font_size = Some(value),
            Self::Tint(channel) => {
                let mut tint = theme.tint;
                tint[channel as usize] = value;
                overrides.tint = Some(tint);
            }
            Self::Text(channel) => {
                let mut text = theme.text_color;
                text[channel as usize] = value;
                overrides.text_color = Some(text);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cast_config::LauncherSettings;

    #[test]
    fn moving_one_channel_keeps_the_others_from_the_preset() {
        let settings = LauncherSettings::default();
        let theme = LauncherTheme::resolve(&settings);
        let mut overrides = AppearanceOverrides::default();

        AppearanceSlider::Tint(Channel::Green).apply(0.5, &theme, &mut overrides);
        let [red, green, blue] = overrides.tint.unwrap();
        assert_eq!((red, green, blue), (theme.tint[0], 0.5, theme.tint[2]));
    }

    #[test]
    fn current_reads_back_what_apply_wrote() {
        let mut settings = LauncherSettings::default();
        let theme = LauncherTheme::resolve(&settings);
        AppearanceSlider::FontSize.apply(16., &theme, &mut settings.appearance);
        AppearanceSlider::InnerGap.apply(3., &theme, &mut settings.appearance);

        let theme = LauncherTheme::resolve(&settings);
        assert_eq!(AppearanceSlider::FontSize.current(&theme), 16.);
        assert_eq!(AppearanceSlider::InnerGap.current(&theme), 3.);
    }

    #[test]
    fn formats_points_as_integers_and_channels_with_two_decimals() {
        assert_eq!(AppearanceSlider::InnerGap.format(7.), "7");
        assert_eq!(AppearanceSlider::TintOpacity.format(0.7), "0.70");
    }
}
