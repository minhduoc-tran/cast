//! The theme the launcher draws with: the chosen preset with the user's
//! `[appearance]` overrides applied. Cards are translucent so the native glass
//! under each one shows through; the glass itself gets the tint (a wash layered
//! *over* the glass would cancel its refraction, so the tint goes into the
//! glass, as look does).

use std::ops::RangeInclusive;

use cast_config::{Color, LauncherSettings, ThemePalette};
pub use cast_config::{FONT_SIZE_RANGE, UNIT_RANGE};
use gpui::{Pixels, Rgba, SharedString, px};

use crate::launcher_layout::LauncherGeometry;

/// Allowed ranges; hand-edited values outside them are clamped.
pub const INNER_GAP_RANGE: RangeInclusive<f32> = 0.0..=24.0;
pub const DEFAULT_INNER_GAP: f32 = 8.;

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
        // Without native glass under it (before macOS 26) a near-clear card (Glass) would leave its text on the bare
        // desktop: the presets' see-through is capped there.
        let palette = ThemePalette::resolve(settings, has_native_glass());
        let overrides = &settings.appearance;
        let [red, green, blue, tint_opacity] = palette.panel_bg;
        let [text_red, text_green, text_blue, _] = palette.text_primary;
        let [glass_red, glass_green, glass_blue, glass_alpha] = palette.glass_tint.map(f64::from);
        Self {
            is_dark: palette.is_dark,
            is_glass: palette.is_glass,
            panel_bg: color(palette.panel_bg),
            panel_border: color(palette.panel_border),
            text_primary: color(palette.text_primary),
            text_muted: color(palette.text_muted),
            row_selected_bg: color(palette.row_selected_bg),
            accent: color(palette.accent),
            badge_bg: color(palette.badge_bg),
            danger: color(palette.danger),
            glass_tint: (glass_red, glass_green, glass_blue, glass_alpha),
            tint: [red, green, blue],
            tint_opacity,
            text_color: [text_red, text_green, text_blue],
            inner_gap: overrides
                .inner_gap
                .unwrap_or(DEFAULT_INNER_GAP)
                .clamp(*INNER_GAP_RANGE.start(), *INNER_GAP_RANGE.end()),
            font_family: palette.font_family.map(SharedString::from),
            font_size: palette.font_size,
            geometry: LauncherGeometry::for_size(overrides.size.unwrap_or_default()),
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

pub(crate) fn color([red, green, blue, alpha]: Color) -> Rgba {
    Rgba::new(red, green, blue, alpha)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cast_config::{AppearanceOverrides, ThemeId, theme_preset};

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
    fn every_preset_preserves_custom_tint() {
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
        }
    }

    #[test]
    fn switching_presets_keeps_the_glass_layout_at_every_launcher_size() {
        for size in cast_config::LauncherSize::ALL {
            let mut settings = LauncherSettings {
                theme: ThemeId::Glass,
                appearance: AppearanceOverrides {
                    size: Some(size),
                    font_size: Some(16.),
                    font_name: Some("Menlo".into()),
                    inner_gap: Some(14.),
                    ..Default::default()
                },
                ..Default::default()
            };
            let glass = LauncherTheme::resolve(&settings);
            for id in ThemeId::ALL {
                settings.theme = id;
                settings.appearance.clear_colors();
                let theme = LauncherTheme::resolve(&settings);
                assert_eq!(theme.tint, theme_preset(id).tint);
                assert_eq!(theme.geometry, glass.geometry);
                assert_eq!(theme.search_radius() * 2., glass.geometry.bar_height);
                assert_eq!(theme.text_query(), glass.text_query());
                assert_eq!(theme.font_family, glass.font_family);
                assert_eq!(theme.inner_gap, glass.inner_gap);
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
