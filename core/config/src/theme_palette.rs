//! The colours and font a front-end draws with: the theme's preset with the user's overrides on top.

use std::ops::RangeInclusive;

use crate::LauncherSettings;
use crate::theme_presets::{Color, theme_preset};

pub const FONT_SIZE_RANGE: RangeInclusive<f32> = 11.0..=18.0;
pub const UNIT_RANGE: RangeInclusive<f32> = 0.0..=1.0;
pub const DEFAULT_FONT_SIZE: f32 = 14.;

/// Muted text derives from a custom text colour at this alpha.
const MUTED_TEXT_ALPHA: f32 = 0.6;
/// Without the native glass a see-through panel is hard to read, so presets are at least this opaque.
const MIN_OPACITY_WITHOUT_GLASS: f32 = 0.7;

#[derive(Debug, Clone, PartialEq)]
pub struct ThemePalette {
    pub is_dark: bool,
    pub is_glass: bool,
    pub panel_bg: Color,
    pub panel_border: Color,
    pub text_primary: Color,
    pub text_muted: Color,
    pub row_selected_bg: Color,
    pub accent: Color,
    pub badge_bg: Color,
    pub danger: Color,
    /// Tint inside the native glass.
    pub glass_tint: Color,
    /// `None`: the system font.
    pub font_family: Option<String>,
    pub font_size: f32,
}

impl ThemePalette {
    /// `native_glass`: whether this macOS draws Liquid Glass behind the window.
    pub fn resolve(settings: &LauncherSettings, native_glass: bool) -> Self {
        let preset = theme_preset(settings.theme);
        let overrides = &settings.appearance;
        let unit = |value: f32| clamp_to(value, UNIT_RANGE);
        let unit3 = |[r, g, b]: [f32; 3]| [unit(r), unit(g), unit(b)];
        let with_alpha = |[r, g, b]: [f32; 3], alpha: f32| [r, g, b, alpha];

        let tint = overrides.tint.map(unit3).unwrap_or(preset.tint);
        let least = if native_glass { 0. } else { MIN_OPACITY_WITHOUT_GLASS };
        let tint_opacity = overrides.tint_opacity.map(unit).unwrap_or(preset.tint_opacity.max(least));
        let text = overrides.text_color.map(unit3).unwrap_or(preset.text);
        let text_muted = match overrides.text_color {
            Some(_) => with_alpha(text, MUTED_TEXT_ALPHA),
            None => preset.text_muted,
        };
        let font_family = overrides.font_name.as_deref().map(str::trim);
        Self {
            is_dark: preset.is_dark,
            is_glass: settings.theme.is_glass(),
            panel_bg: with_alpha(tint, tint_opacity),
            panel_border: preset.panel_border,
            text_primary: with_alpha(text, 1.),
            text_muted,
            row_selected_bg: preset.row_selected_bg,
            accent: preset.accent,
            badge_bg: preset.badge_bg,
            danger: preset.danger,
            glass_tint: with_alpha(tint, preset.glass_alpha),
            font_family: font_family.filter(|name| !name.is_empty() && *name != "system-ui").map(str::to_owned),
            font_size: clamp_to(overrides.font_size.unwrap_or(DEFAULT_FONT_SIZE), FONT_SIZE_RANGE),
        }
    }
}

fn clamp_to(value: f32, range: RangeInclusive<f32>) -> f32 {
    value.clamp(*range.start(), *range.end())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AppearanceOverrides, ThemeId};

    #[test]
    fn presets_are_more_opaque_without_glass_unless_the_user_picked_an_opacity() {
        let mut settings = LauncherSettings { theme: ThemeId::Glass, ..Default::default() };
        assert_eq!(ThemePalette::resolve(&settings, true).panel_bg[3], 0.38);
        assert_eq!(ThemePalette::resolve(&settings, false).panel_bg[3], 0.7);
        settings.appearance = AppearanceOverrides { tint_opacity: Some(0.2), ..Default::default() };
        assert_eq!(ThemePalette::resolve(&settings, false).panel_bg[3], 0.2);
    }
}
