//! User settings for the launcher (hotkey, language, theme and appearance
//! overrides) and where they
//! live on disk. Front-ends read these at startup and write them back from
//! the settings panel.

mod file_search_settings;
mod launcher_settings;
mod settings_document;
mod settings_file;
mod theme_palette;
mod theme_presets;
mod web_search_settings;

pub use file_search_settings::{DEFAULT_FILE_SCAN_DEPTH, FILE_SCAN_DEPTHS, FileSearchSettings, ScanFolder};
pub use launcher_settings::{
    AppearanceOverrides, CUSTOM_HOME_LAYOUT, DEFAULT_CLIPBOARD_HOTKEY, DEFAULT_HOME_LAYOUT, DEFAULT_HOTKEY, HomeSettings, Language, LauncherSettings,
    LauncherSize, ThemeId,
};
pub use settings_file::{
    SettingsFileError, backup_settings_file, default_settings_path, load_settings, save_settings,
};
pub use theme_palette::{DEFAULT_FONT_SIZE, FONT_SIZE_RANGE, ThemePalette, UNIT_RANGE};
pub use theme_presets::{Color, ThemePreset, theme_preset};
pub use web_search_settings::{
    BROWSER_SEARCH_ENGINE, QUERY_PLACEHOLDER, SearchTarget, WebSearchSettings, known_engine,
};
