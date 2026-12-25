//! The settings model. Every field has a default, so a missing file, a
//! missing key or a key from an older version all still load.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{FileSearchSettings, WebSearchSettings};

/// Option+Space: free by default on macOS (Spotlight owns Cmd+Space).
pub const DEFAULT_HOTKEY: &str = "alt+space";
/// Option+Command+V: opens straight into the clipboard history.
pub const DEFAULT_CLIPBOARD_HOTKEY: &str = "alt+cmd+v";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LauncherSettings {
    /// Global shortcut that shows/hides the launcher, e.g. `"alt+space"`,
    /// `"cmd+shift+k"`: modifiers then one key, joined with `+`.
    pub hotkey: String,
    /// Global shortcut that opens the clipboard history; empty = none.
    pub clipboard_hotkey: String,
    pub language: Language,
    pub theme: ThemeId,
    /// Fine-tuning on top of `theme`. Tables come last: TOML tables follow values.
    pub appearance: AppearanceOverrides,
    /// The tile strip shown under the bar while the query is empty.
    pub home: HomeSettings,
    /// What file search covers besides the home folder.
    pub files: FileSearchSettings,
    /// Where "Search the web for …" goes.
    pub web: WebSearchSettings,
    /// Short names that open an app or run a command: alias → its name
    /// (`vs = "Visual Studio Code"`). Set from the launcher with the
    /// `Manage Aliases` command or ⌘⇧A.
    pub aliases: BTreeMap<String, String>,
}

impl Default for LauncherSettings {
    fn default() -> Self {
        Self {
            hotkey: DEFAULT_HOTKEY.to_owned(),
            clipboard_hotkey: DEFAULT_CLIPBOARD_HOTKEY.to_owned(),
            language: Language::default(),
            theme: ThemeId::default(),
            appearance: AppearanceOverrides::default(),
            home: HomeSettings::default(),
            files: FileSearchSettings::default(),
            web: WebSearchSettings::default(),
            aliases: BTreeMap::new(),
        }
    }
}

/// `[home]` in the file. Layouts and tile names are plain strings here; the
/// launcher resolves them (unknown ones are ignored, not errors).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HomeSettings {
    pub enabled: bool,
    /// A built-in layout ("classic", "system", "compact") or "custom".
    pub layout: String,
    /// The grid drawing used when `layout = "custom"`: one line per row, one
    /// tile name per cell, a name repeated to span, `.` for a gap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_layout: Option<String>,
    /// Tiles switched off in Settings; the remaining tiles grow into their room.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hidden: Vec<String>,
    /// City for the weather tile; nothing is fetched while unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weather_city: Option<String>,
}

pub const DEFAULT_HOME_LAYOUT: &str = "classic";
pub const CUSTOM_HOME_LAYOUT: &str = "custom";

impl Default for HomeSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            layout: DEFAULT_HOME_LAYOUT.to_owned(),
            custom_layout: None,
            hidden: Vec::new(),
            weather_city: None,
        }
    }
}

impl HomeSettings {
    pub fn is_hidden(&self, tile_key: &str) -> bool {
        self.hidden.iter().any(|hidden| hidden.eq_ignore_ascii_case(tile_key))
    }

    /// Shows or hides one tile by its name.
    pub fn set_hidden(&mut self, tile_key: &str, hidden: bool) {
        self.hidden.retain(|key| !key.eq_ignore_ascii_case(tile_key));
        if hidden {
            self.hidden.push(tile_key.to_owned());
        }
    }
}

/// `[appearance]` in the file. Each field left out (`None`) follows the
/// theme preset; front-ends clamp the values to their own ranges.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceOverrides {
    /// Space between the cards, in points.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inner_gap: Option<f32>,
    /// Card colour, sRGB 0.0..=1.0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tint: Option<[f32; 3]>,
    /// Card fill opacity, 0.0..=1.0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tint_opacity: Option<f32>,
    /// Font family; `None` = the system UI font.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_name: Option<String>,
    /// Size of result text in points; other text scales from it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_size: Option<f32>,
    /// Primary text colour, sRGB 0.0..=1.0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_color: Option<[f32; 3]>,
    /// The launcher's size: the search bar's height and the window's width
    /// and height grow together; `None` = medium.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<LauncherSize>,
}

impl AppearanceOverrides {
    /// Picking a preset takes its colours; layout and font choices stay.
    pub fn clear_colors(&mut self) {
        self.tint = None;
        self.tint_opacity = None;
        self.text_color = None;
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Language {
    #[default]
    Vi,
    En,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::Vi, Language::En];

    /// Each language is listed in its own name, as language pickers do.
    pub fn native_name(self) -> &'static str {
        match self {
            Language::Vi => "Tiếng Việt",
            Language::En => "English",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LauncherSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl LauncherSize {
    pub const ALL: [LauncherSize; 3] = [LauncherSize::Small, LauncherSize::Medium, LauncherSize::Large];
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeId {
    #[default]
    Midnight,
    Graphite,
    Aurora,
    /// `tokyo-night` in config.toml: Neovim's tokyonight, "moon" style (LazyVim's default).
    TokyoNight,
    Light,
    /// A single translucent search surface over native macOS Liquid Glass.
    Glass,
    /// `glass-light` in config.toml: Glass with a white veil and dark text.
    GlassLight,
}

impl ThemeId {
    pub const ALL: [ThemeId; 7] = [
        ThemeId::Midnight,
        ThemeId::Graphite,
        ThemeId::Aurora,
        ThemeId::TokyoNight,
        ThemeId::Light,
        ThemeId::Glass,
        ThemeId::GlassLight,
    ];

    /// The Liquid Glass themes: one pill-shaped search surface instead of cards.
    pub fn is_glass(self) -> bool {
        matches!(self, ThemeId::Glass | ThemeId::GlassLight)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokyo_night_is_written_in_kebab_case() {
        let settings: LauncherSettings = toml::from_str("theme = \"tokyo-night\"").unwrap();
        assert_eq!(settings.theme, ThemeId::TokyoNight);
    }

    #[test]
    fn glass_theme_is_read_from_toml() {
        let settings: LauncherSettings = toml::from_str("theme = \"glass\"").unwrap();
        assert_eq!(settings.theme, ThemeId::Glass);
        let settings: LauncherSettings = toml::from_str("theme = \"glass-light\"").unwrap();
        assert_eq!(settings.theme, ThemeId::GlassLight);
        assert!(settings.theme.is_glass());
    }

    #[test]
    fn empty_file_gives_defaults() {
        let settings: LauncherSettings = toml::from_str("").unwrap();
        assert_eq!(settings, LauncherSettings::default());
    }

    #[test]
    fn missing_keys_fall_back_to_defaults() {
        let settings: LauncherSettings = toml::from_str("theme = \"light\"").unwrap();
        assert_eq!(settings.theme, ThemeId::Light);
        assert_eq!(settings.hotkey, DEFAULT_HOTKEY);
        assert_eq!(settings.clipboard_hotkey, DEFAULT_CLIPBOARD_HOTKEY);
        assert_eq!(settings.language, Language::Vi);
    }

    #[test]
    fn round_trips_through_toml() {
        let settings = LauncherSettings {
            hotkey: "cmd+shift+k".into(),
            clipboard_hotkey: String::new(),
            language: Language::En,
            theme: ThemeId::Aurora,
            appearance: AppearanceOverrides {
                inner_gap: Some(12.),
                tint: Some([0.1, 0.2, 0.3]),
                font_name: Some("Menlo".into()),
                size: Some(LauncherSize::Large),
                ..Default::default()
            },
            home: HomeSettings { enabled: false, ..Default::default() },
            files: FileSearchSettings {
                extra_folders: vec![crate::ScanFolder::new("~/working", Some("Ym9v".into()))],
                ..Default::default()
            },
            web: WebSearchSettings { search_engine: "duckduckgo".into() },
            aliases: BTreeMap::from([("vs".into(), "Visual Studio Code".into()), ("trình duyệt".into(), "Safari".into())]),
        };
        let text = toml::to_string(&settings).unwrap();
        assert_eq!(toml::from_str::<LauncherSettings>(&text).unwrap(), settings);
    }

    #[test]
    fn appearance_table_parses_and_unset_fields_stay_none() {
        let text = "theme = \"midnight\"\n[appearance]\nfont_size = 15\ntext_color = [1.0, 0.9, 0.8]\n";
        let settings: LauncherSettings = toml::from_str(text).unwrap();
        assert_eq!(settings.appearance.font_size, Some(15.));
        assert_eq!(settings.appearance.text_color, Some([1.0, 0.9, 0.8]));
        assert_eq!(settings.appearance.tint, None);
    }

    #[test]
    fn clear_colors_keeps_layout_and_font() {
        let mut appearance = AppearanceOverrides {
            inner_gap: Some(4.),
            tint: Some([0.; 3]),
            tint_opacity: Some(0.5),
            font_size: Some(13.),
            text_color: Some([1.; 3]),
            size: Some(LauncherSize::Small),
            ..Default::default()
        };
        appearance.clear_colors();
        let kept = AppearanceOverrides {
            inner_gap: Some(4.),
            font_size: Some(13.),
            size: Some(LauncherSize::Small),
            ..Default::default()
        };
        assert_eq!(appearance, kept);
    }

    #[test]
    fn home_table_round_trips_with_a_multiline_custom_layout() {
        let mut settings = LauncherSettings::default();
        settings.home.layout = CUSTOM_HOME_LAYOUT.into();
        settings.home.custom_layout = Some("clock clock wifi\nclock clock disk\n".into());
        settings.home.set_hidden("wifi", true);
        settings.home.weather_city = Some("Hồ Chí Minh".into());

        let text = toml::to_string(&settings).unwrap();
        assert_eq!(toml::from_str::<LauncherSettings>(&text).unwrap(), settings);
    }

    #[test]
    fn set_hidden_toggles_without_duplicates() {
        let mut home = HomeSettings::default();
        home.set_hidden("ram", true);
        home.set_hidden("RAM", true);
        assert_eq!(home.hidden, ["RAM"]);
        assert!(home.is_hidden("ram"));
        home.set_hidden("ram", false);
        assert!(home.hidden.is_empty());
    }

    #[test]
    fn unknown_theme_is_an_error() {
        assert!(toml::from_str::<LauncherSettings>("theme = \"neon\"").is_err());
    }
}
