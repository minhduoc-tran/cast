//! Opens the user's notes library, the same file the desktop app uses.

use std::path::PathBuf;

use cast_config::{Language, default_settings_path, load_settings};
use cast_storage::NoteStore;

/// Beside `config.toml` (or `$CAST_CONFIG_PATH`), as in the desktop app.
const NOTES_FILE_NAME: &str = "notes-library.db";
const LEGACY_NOTES_FILE_NAME: &str = "notes.db";

/// A freshly opened store and the user's language (for the built-in status names).
pub struct Library {
    pub store: NoteStore,
    pub language: Language,
}

/// Opened for one tool call and dropped after it; nothing is held between calls.
pub fn open() -> Result<Library, String> {
    let settings_path = default_settings_path().ok_or("cannot find the cast config folder (no $HOME)")?;
    let folder: PathBuf = settings_path.parent().map(PathBuf::from).unwrap_or_default();
    let library = folder.join(NOTES_FILE_NAME);
    let store = NoteStore::open_importing(&library, &folder.join(LEGACY_NOTES_FILE_NAME))
        .map_err(|error| format!("could not open the notes library {}: {error}", library.display()))?;
    // A missing or broken settings file just means the default language.
    let language = load_settings(&settings_path).map(|settings| settings.language).unwrap_or_default();
    Ok(Library { store, language })
}

/// A storage error as the model reads it.
pub fn db(error: impl std::fmt::Display) -> String {
    format!("database error: {error}")
}
