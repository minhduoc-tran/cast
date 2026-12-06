//! Reading and writing the settings file (TOML). Writing edits the file in
//! place, keeping the user's comments (see `settings_document`).
//!
//! Location: `$CAST_CONFIG_PATH` if set, otherwise `~/.config/cast/config.toml`.

use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::LauncherSettings;
use crate::settings_document::render_settings;

const CONFIG_PATH_ENV: &str = "CAST_CONFIG_PATH";

#[derive(Debug)]
pub enum SettingsFileError {
    Io(io::Error),
    Parse(toml::de::Error),
    Serialize(toml::ser::Error),
}

impl fmt::Display for SettingsFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "{error}"),
            Self::Parse(error) => write!(f, "invalid settings file: {error}"),
            Self::Serialize(error) => write!(f, "could not encode settings: {error}"),
        }
    }
}

impl std::error::Error for SettingsFileError {}

/// `None` only when neither `$CAST_CONFIG_PATH` nor `$HOME` is set.
pub fn default_settings_path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os(CONFIG_PATH_ENV).filter(|path| !path.is_empty()) {
        return Some(PathBuf::from(path));
    }
    let home = std::env::var_os("HOME").filter(|home| !home.is_empty())?;
    Some(PathBuf::from(home).join(".config/cast/config.toml"))
}

/// A missing file is not an error: it means "all defaults".
pub fn load_settings(path: &Path) -> Result<LauncherSettings, SettingsFileError> {
    match fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text).map_err(SettingsFileError::Parse),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(LauncherSettings::default()),
        Err(error) => Err(SettingsFileError::Io(error)),
    }
}

/// Writes to a sibling temp file, flushes it to disk and renames it over the
/// target, so a crash mid-write never leaves a half-written (unparseable)
/// file. A symlinked config (dotfile managers) is written through, not
/// replaced by a regular file.
pub fn save_settings(path: &Path, settings: &LauncherSettings) -> Result<(), SettingsFileError> {
    let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let existing = fs::read_to_string(&path).ok();
    let text = render_settings(existing.as_deref(), settings).map_err(SettingsFileError::Serialize)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(SettingsFileError::Io)?;
    }
    let temp_path = path.with_extension("toml.tmp");
    let write_temp = || -> io::Result<()> {
        let mut file = fs::File::create(&temp_path)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()
    };
    write_temp().map_err(SettingsFileError::Io)?;
    fs::rename(&temp_path, &path).map_err(SettingsFileError::Io)
}

/// Copies an unparseable settings file to `<name>.bak` before the launcher's
/// next save overwrites it with defaults. Returns the backup's path.
pub fn backup_settings_file(path: &Path) -> Result<PathBuf, SettingsFileError> {
    let mut backup = path.as_os_str().to_owned();
    backup.push(".bak");
    let backup = PathBuf::from(backup);
    fs::copy(path, &backup).map_err(SettingsFileError::Io)?;
    Ok(backup)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Language, ThemeId};

    /// Fresh directory per test, removed on drop.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("cast-config-test-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn missing_file_loads_defaults() {
        let dir = TempDir::new("missing");
        let settings = load_settings(&dir.0.join("nope.toml")).unwrap();
        assert_eq!(settings, LauncherSettings::default());
    }

    #[test]
    fn save_then_load_round_trips_and_creates_parent_dirs() {
        let dir = TempDir::new("roundtrip");
        let path = dir.0.join("nested/config.toml");
        let settings = LauncherSettings {
            hotkey: "ctrl+space".into(),
            language: Language::En,
            theme: ThemeId::Light,
            ..Default::default()
        };

        save_settings(&path, &settings).unwrap();
        assert_eq!(load_settings(&path).unwrap(), settings);
        assert!(!path.with_extension("toml.tmp").exists());
    }

    #[test]
    fn saving_through_a_symlink_keeps_the_link() {
        let dir = TempDir::new("symlink");
        let real = dir.0.join("real.toml");
        let link = dir.0.join("config.toml");
        fs::write(&real, "").unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();

        save_settings(&link, &LauncherSettings { theme: ThemeId::Graphite, ..Default::default() }).unwrap();
        assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
        assert_eq!(load_settings(&real).unwrap().theme, ThemeId::Graphite);
    }

    #[test]
    fn backup_copies_the_file_next_to_it() {
        let dir = TempDir::new("backup");
        let path = dir.0.join("config.toml");
        fs::write(&path, "theme = \"neon\"").unwrap();
        let backup = backup_settings_file(&path).unwrap();
        assert_eq!(backup, dir.0.join("config.toml.bak"));
        assert_eq!(fs::read_to_string(backup).unwrap(), "theme = \"neon\"");
    }

    #[test]
    fn malformed_file_is_a_parse_error() {
        let dir = TempDir::new("malformed");
        let path = dir.0.join("config.toml");
        fs::write(&path, "language = 42").unwrap();
        assert!(matches!(load_settings(&path), Err(SettingsFileError::Parse(_))));
    }
}
