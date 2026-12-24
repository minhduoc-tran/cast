//! The theme the launcher draws with: the chosen preset with the user's
//! `[appearance]` overrides applied. Cards are translucent so the native glass
//! under each one shows through; the glass itself gets the tint (a wash layered
//! *over* the glass would cancel its refraction, so the tint goes into the
//! glass, as look does).

use std::ops::RangeInclusive;

use cast_config::{LauncherSettings, ThemeId};
use gpui::{Pixels, Rgba, SharedString, px};

use crate::launcher_layout::LauncherGeometry;
use crate::launcher_theme_presets::theme_preset;

/// Allowed ranges; hand-edited values outside them are clamped.
pub const INNER_GAP_RANGE: RangeInclusive<f32> = 0.0..=24.0;
pub const FONT_SIZE_RANGE: RangeInclusive<f32> = 11.0..=18.0;
pub const UNIT_RANGE: RangeInclusive<f32> = 0.0..=1.0;
pub const DEFAULT_INNER_GAP: f32 = 8.;
pub const DEFAULT_FONT_SIZE: f32 = 14.;
/// Muted text when the text colour is overridden: the same colour, fainter.
const MUTED_TEXT_ALPHA: f32 = 0.6;
/// The least card fill a preset gets where there is no Liquid Glass behind the cards.
const MIN_OPACITY_WITHOUT_GLASS: f32 = 0.7;

#[derive(Clone, PartialEq)]
pub struct LauncherTheme {
    pub is_dark: bool,
    pub is_glass: bool,
    pub panel_bg: Rgba,
    pub panel_border: Rgba,
    pub text_primary: Rgba,
    pub text_muted: Rgba,
    pub row_selected_bg: Rgba,
    pub accent: Rgba,
    pub badge_bg: Rgba,
    /// Error / warning text in the settings panel.
    pub danger: Rgba,
    /// sRGB `(red, green, blue, alpha)` handed to the macOS glass.
    pub glass_tint: (f64, f64, f64, f64),

    /// The values the Appearance sliders show (override, else preset).
    pub tint: [f32; 3],
    pub tint_opacity: f32,
    pub text_color: [f32; 3],
    pub inner_gap: f32,
    /// `None` = the system UI font.
    pub font_family: Option<SharedString>,
    /// Result text size; the rest of the type scale derives from it.
    pub font_size: f32,
    /// The window's and the search bar's size (Settings → Appearance).
    pub geometry: LauncherGeometry,
}

impl LauncherTheme {
    pub fn resolve(settings: &LauncherSettings) -> Self {
        let preset = theme_preset(settings.theme);
        let overrides = &settings.appearance;
        let unit = |value: f32| value.clamp(*UNIT_RANGE.start(), *UNIT_RANGE.end());
        let unit3 = |[r, g, b]: [f32; 3]| [unit(r), unit(g), unit(b)];

        let tint = overrides.tint.map(unit3).unwrap_or(preset.tint);
        // Without native glass under it (before macOS 26) a near-clear card (Glass) would leave its text on the bare
        // desktop: the presets' see-through is capped there.
        let preset_opacity = if has_native_glass() {
            preset.tint_opacity
        } else {
            preset.tint_opacity.max(MIN_OPACITY_WITHOUT_GLASS)
        };
        let tint_opacity = overrides.tint_opacity.map(unit).unwrap_or(preset_opacity);
        let text_color = overrides.text_color.map(unit3).unwrap_or(preset.text);
        let text_muted = match overrides.text_color {
            Some(_) => color(text_color, MUTED_TEXT_ALPHA),
            None => preset.text_muted,
        };
        let font_family = overrides
            .font_name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty() && *name != "system-ui")
            .map(|name| SharedString::from(name.to_owned()));

        let is_glass = settings.theme == ThemeId::Glass;
        let geometry = LauncherGeometry::for_size(overrides.size.unwrap_or_default());
        Self {
            is_dark: preset.is_dark,
            is_glass,
            panel_bg: color(tint, tint_opacity),
            panel_border: preset.panel_border,
            text_primary: color(text_color, 1.),
            text_muted,
            row_selected_bg: preset.row_selected_bg,
            accent: preset.accent,
            badge_bg: preset.badge_bg,
            danger: preset.danger,
            glass_tint: (tint[0].into(), tint[1].into(), tint[2].into(), preset.glass_alpha.into()),
            tint,
            tint_opacity,
            text_color,
            inner_gap: clamp_to(overrides.inner_gap.unwrap_or(DEFAULT_INNER_GAP), INNER_GAP_RANGE),
            font_family,
            font_size: clamp_to(overrides.font_size.unwrap_or(DEFAULT_FONT_SIZE), FONT_SIZE_RANGE),
            geometry: if is_glass { geometry.with_glass_bar() } else { geometry },
        }
    }

    /// What is typed in the search bar: larger in a larger launcher.
    pub fn text_query(&self) -> Pixels {
        self.text_large() + px(self.geometry.query_text_boost)
    }

    /// Query input and card titles.
    pub fn text_large(&self) -> Pixels {
        px(self.font_size + 4.)
    }

    /// Result names, settings labels.
    pub fn text_body(&self) -> Pixels {
        px(self.font_size)
    }

    /// Secondary text: kinds, metadata, footers.
    pub fn text_small(&self) -> Pixels {
        px(self.font_size - 2.)
    }

    /// Tags like the APP badge.
    pub fn text_tiny(&self) -> Pixels {
        px((self.font_size - 4.).max(9.))
    }

    /// `color` without its see-through: the launcher's cards sit on glass,
    /// the welcome and notes windows on nothing.
    pub fn solid(&self, color: Rgba) -> Rgba {
        let base = if self.is_dark { 0.11 } else { 0.96 };
        let mix = |channel: f32| channel * color.alpha + base * (1. - color.alpha);
        Rgba::new(mix(color.color.red), mix(color.color.green), mix(color.color.blue), 1.)
    }
}

fn has_native_glass() -> bool {
    #[cfg(target_os = "macos")]
    return crate::macos_glass_backdrop::is_liquid_glass_supported();
    #[cfg(not(target_os = "macos"))]
    false
}

fn color([red, green, blue]: [f32; 3], alpha: f32) -> Rgba {
    Rgba::new(red, green, blue, alpha)
}

fn clamp_to(value: f32, range: RangeInclusive<f32>) -> f32 {
    value.clamp(*range.start(), *range.end())
}

#[cfg(test)]
mod tests {
    use super::*;
    use cast_config::AppearanceOverrides;

    #[test]
    fn no_overrides_means_the_preset() {
        let theme = LauncherTheme::resolve(&LauncherSettings::default());
        let preset = theme_preset(ThemeId::Midnight);
        assert_eq!(theme.tint, preset.tint);
        assert_eq!(theme.inner_gap, DEFAULT_INNER_GAP);
        assert_eq!(theme.font_family, None);
    }

    #[test]
    fn overrides_win_and_out_of_range_values_are_clamped() {
        let settings = LauncherSettings {
            appearance: AppearanceOverrides {
                tint: Some([2.0, 0.5, -1.0]),
                font_size: Some(99.),
                inner_gap: Some(3.),
                font_name: Some("  Menlo ".into()),
                ..Default::default()
            },
            ..Default::default()
        };
        let theme = LauncherTheme::resolve(&settings);
        assert_eq!(theme.tint, [1.0, 0.5, 0.0]);
        assert_eq!(theme.font_size, *FONT_SIZE_RANGE.end());
        assert_eq!(theme.inner_gap, 3.);
        assert_eq!(theme.font_family.as_deref(), Some("Menlo"));
    }

    #[test]
    fn glass_preserves_custom_tint_and_uses_a_pill_only_for_glass() {
        for id in ThemeId::ALL {
            let settings = LauncherSettings {
                theme: id,
                appearance: AppearanceOverrides {
                    tint: Some([0.1, 0.3, 0.5]),
                    tint_opacity: Some(0.65),
                    ..Default::default()
                },
                ..Default::default()
            };
            let theme = LauncherTheme::resolve(&settings);
            assert_eq!(theme.panel_bg, Rgba::new(0.1, 0.3, 0.5, 0.65));
            if id == ThemeId::Glass {
                assert_eq!(theme.search_radius() * 2., theme.geometry.bar_height);
                assert_eq!(theme.geometry.running_app_icon_size, 32.);
            } else {
                assert_eq!(theme.geometry, LauncherGeometry::MEDIUM);
                assert_eq!(theme.search_radius(), crate::launcher_layout::CARD_CORNER_RADIUS);
            }
        }
    }

    #[test]
    fn system_ui_font_name_means_default_font() {
        let settings = LauncherSettings {
            appearance: AppearanceOverrides { font_name: Some("system-ui".into()), ..Default::default() },
            ..Default::default()
        };
        assert_eq!(LauncherTheme::resolve(&settings).font_family, None);
    }
}
