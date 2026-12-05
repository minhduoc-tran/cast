//! User settings for the launcher (hotkey, language, theme and appearance
//! overrides) and where they
//! live on disk. Front-ends read these at startup and write them back from
//! the settings panel.

mod launcher_settings;
mod settings_file;

pub use launcher_settings::{
    AppearanceOverrides, CUSTOM_HOME_LAYOUT, DEFAULT_CLIPBOARD_HOTKEY, DEFAULT_HOME_LAYOUT, DEFAULT_HOTKEY, HomeSettings, Language, LauncherSettings,
    ThemeId,
};
pub use settings_file::{
    SettingsFileError, backup_settings_file, default_settings_path, load_settings, save_settings,
};
