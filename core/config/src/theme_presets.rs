//! The built-in palettes, one per `ThemeId`. The tint, its opacity and the
//! text colour are what the Appearance sliders start from and override.

use crate::ThemeId;

/// An sRGB colour with its alpha, each 0..=1.
pub type Color = [f32; 4];

fn rgba(hex: u32) -> Color {
    let channel = |shift: u32| (hex >> shift & 0xff) as f32 / 255.;
    [channel(24), channel(16), channel(8), channel(0)]
}

fn rgb(hex: u32) -> Color {
    rgba(hex << 8 | 0xff)
}

pub struct ThemePreset {
    /// Dark presets pin the window to Dark Aqua, light ones to Aqua.
    pub is_dark: bool,
    /// Card colour (sRGB 0..=1), also the hue of the macOS glass.
    pub tint: [f32; 3],
    pub tint_opacity: f32,
    pub text: [f32; 3],
    pub text_muted: Color,
    pub panel_border: Color,
    pub row_selected_bg: Color,
    pub accent: Color,
    pub badge_bg: Color,
    pub danger: Color,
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
            tint_opacity: 0.86,
            text: [0.957, 0.965, 1.0],
            text_muted: rgb(0xb8c2db),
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
        // Keep the native glass neutral. A cool, dark veil gives white
        // labels and the blue selection a consistent base over bright windows.
        ThemeId::Glass => ThemePreset {
            is_dark: true,
            tint: [0.066, 0.075, 0.102],
            tint_opacity: 0.38,
            text: [1., 1., 1.],
            text_muted: rgba(0xffffffcf),
            panel_border: rgba(0xffffff30),
            row_selected_bg: rgba(0x1265d9ed),
            accent: rgb(0x82c1ff),
            badge_bg: rgba(0x080c1966),
            danger: rgb(0xff8581),
            glass_alpha: 0.0,
        },
        // Glass with a white veil: the native glass stays neutral, a milky white layer over it
        // gives dark labels and a soft blue selection a steady base over dark windows.
        ThemeId::GlassLight => ThemePreset {
            is_dark: false,
            tint: [1., 1., 1.],
            tint_opacity: 0.72,
            text: [0.067, 0.075, 0.094],
            text_muted: rgba(0x1f2330a6),
            panel_border: rgba(0x0000001f),
            row_selected_bg: rgba(0x0a6cff33),
            accent: rgb(0x0a6cff),
            badge_bg: rgba(0xffffffb3),
            danger: rgb(0xd92d20),
            glass_alpha: 0.0,
        },
    }
}
