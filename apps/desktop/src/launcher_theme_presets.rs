//! The built-in palettes, one per `ThemeId`. The tint, its opacity and the
//! text colour are what the Appearance sliders start from and override.

use cast_config::ThemeId;
use gpui::{Rgba, rgb, rgba};

pub struct ThemePreset {
    /// Dark presets pin the window to Dark Aqua, light ones to Aqua.
    pub is_dark: bool,
    /// Card colour (sRGB 0..=1), also the hue of the macOS glass.
    pub tint: [f32; 3],
    pub tint_opacity: f32,
    pub text: [f32; 3],
    pub text_muted: Rgba,
    pub panel_border: Rgba,
    pub row_selected_bg: Rgba,
    pub accent: Rgba,
    pub badge_bg: Rgba,
    pub danger: Rgba,
    /// Alpha of the tint inside the native glass.
    pub glass_alpha: f32,
}

/// Card fill ≈ 70% opaque: readable over busy desktops, glass still shows.
const DEFAULT_TINT_OPACITY: f32 = 0.70;

pub fn theme_preset(theme: ThemeId) -> ThemePreset {
    match theme {
        // Dark navy with a periwinkle accent, modeled on look's default theme.
        ThemeId::Midnight => ThemePreset {
            is_dark: true,
            tint: [0.118, 0.133, 0.212],
            tint_opacity: DEFAULT_TINT_OPACITY,
            text: [0.894, 0.910, 0.957],
            text_muted: rgb(0x8b93ab),
            panel_border: rgba(0xffffff17),
            row_selected_bg: rgba(0x4a5894b3),
            accent: rgb(0x7aa2f7),
            badge_bg: rgba(0x0f1424cc),
            danger: rgb(0xf7768e),
            glass_alpha: 0.55,
        },
        // Neovim's tokyonight, "moon" style (folke/tokyonight.nvim): its bg, fg, blue, red, and its
        // selection colour (blue0 blended 40% into bg) for the selected row.
        ThemeId::TokyoNight => ThemePreset {
            is_dark: true,
            tint: [0x22 as f32 / 255., 0x24 as f32 / 255., 0x36 as f32 / 255.],
            tint_opacity: DEFAULT_TINT_OPACITY,
            text: [0xc8 as f32 / 255., 0xd3 as f32 / 255., 0xf5 as f32 / 255.],
            text_muted: rgb(0x828bb8),
            panel_border: rgba(0x3b4261b3),
            row_selected_bg: rgba(0x2d3f76e6),
            accent: rgb(0x82aaff),
            badge_bg: rgba(0x1e2030cc),
            danger: rgb(0xff757f),
            glass_alpha: 0.55,
        },
        // Neutral greys with an amber accent.
        ThemeId::Graphite => ThemePreset {
            is_dark: true,
            tint: [0.137, 0.137, 0.149],
            tint_opacity: DEFAULT_TINT_OPACITY,
            text: [0.910, 0.910, 0.918],
            text_muted: rgb(0x9a9aa2),
            panel_border: rgba(0xffffff17),
            row_selected_bg: rgba(0x5a5a64b3),
            accent: rgb(0xf5a524),
            badge_bg: rgba(0x141416cc),
            danger: rgb(0xff6b6b),
            glass_alpha: 0.55,
        },
        // Deep teal with a mint accent.
        ThemeId::Aurora => ThemePreset {
            is_dark: true,
            tint: [0.078, 0.149, 0.165],
            tint_opacity: DEFAULT_TINT_OPACITY,
            text: [0.886, 0.945, 0.937],
            text_muted: rgb(0x86a3a0),
            panel_border: rgba(0xffffff17),
            row_selected_bg: rgba(0x2f6f6ab3),
            accent: rgb(0x5eead4),
            badge_bg: rgba(0x0b1a1dcc),
            danger: rgb(0xff8a80),
            glass_alpha: 0.55,
        },
        // Frosted white with dark text and a blue accent.
        ThemeId::Light => ThemePreset {
            is_dark: false,
            tint: [0.965, 0.969, 0.980],
            tint_opacity: DEFAULT_TINT_OPACITY,
            text: [0.122, 0.137, 0.188],
            text_muted: rgb(0x6b7280),
            panel_border: rgba(0x0000001a),
            row_selected_bg: rgba(0x2563eb2e),
            accent: rgb(0x2563eb),
            badge_bg: rgba(0xdbe4f5cc),
            danger: rgb(0xdc2626),
            glass_alpha: 0.45,
        },
        // macOS's own Liquid Glass: the glass is left untinted and the cards are only a faint smoke over it, so
        // the desktop shows through as in Spotlight. White rims and washes stand in for coloured ones; the
        // accent and red are the system's dark-mode blue and red.
        ThemeId::Glass => ThemePreset {
            is_dark: true,
            tint: [0.08, 0.08, 0.10],
            tint_opacity: 0.18,
            text: [0.98, 0.98, 0.99],
            text_muted: rgba(0xffffffa6),
            panel_border: rgba(0xffffff2e),
            row_selected_bg: rgba(0xffffff29),
            accent: rgb(0x0a84ff),
            badge_bg: rgba(0xffffff1f),
            danger: rgb(0xff453a),
            glass_alpha: 0.0,
        },
    }
}
