//! Built-in commands the launcher can run (lock screen, sleep, toggles…),
//! searched next to installed apps. This crate is only the catalog: names,
//! descriptions and search keywords. Running a command is the app's job.

mod command_catalog;

pub use command_catalog::COMMANDS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CommandId {
    LockScreen,
    Sleep,
    SleepDisplays,
    ScreenSaver,
    Restart,
    ShutDown,
    LogOut,
    EmptyTrash,
    CleanAiJunk,
    EjectDisks,
    ToggleDarkMode,
    ToggleBluetooth,
    ToggleWifi,
    ToggleKeepAwake,
    ToggleMute,
    ClipboardHistory,
    SearchEmoji,
    SearchFiles,
    OpenCamera,
    OpenNotes,
    ManageAliases,
    Welcome,
    OpenSettings,
    ReloadConfig,
    QuitCast,
}

/// Which of a command's two texts the UI shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandLanguage {
    En,
    Vi,
}

/// A command's name and one-line description in one language.
#[derive(Debug)]
pub struct CommandText {
    pub name: &'static str,
    pub description: &'static str,
}

#[derive(Debug)]
pub struct CommandSpec {
    pub id: CommandId,
    pub en: CommandText,
    pub vi: CommandText,
    /// Other words that should find it ("reboot" → Restart). Both names are
    /// searched already, in either UI language.
    pub keywords: &'static [&'static str],
    /// Can't be undone (or loses work): Enter must be pressed twice.
    pub needs_confirmation: bool,
}

impl CommandSpec {
    pub fn text(&self, language: CommandLanguage) -> &CommandText {
        match language {
            CommandLanguage::En => &self.en,
            CommandLanguage::Vi => &self.vi,
        }
    }

    /// The name in the language the UI doesn't show.
    pub fn other_name(&self, language: CommandLanguage) -> &'static str {
        match language {
            CommandLanguage::En => self.vi.name,
            CommandLanguage::Vi => self.en.name,
        }
    }
}

impl CommandId {
    pub fn spec(self) -> &'static CommandSpec {
        COMMANDS
            .iter()
            .find(|spec| spec.id == self)
            .expect("every CommandId has an entry in COMMANDS")
    }

    /// How it is saved (a bookmark's target): its variant name, which stays
    /// the same whatever the UI language.
    pub fn key(self) -> String {
        format!("{self:?}")
    }

    /// The command `key` saved, if it still exists.
    pub fn from_key(key: &str) -> Option<Self> {
        COMMANDS.iter().map(|spec| spec.id).find(|id| id.key() == key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_is_in_the_catalog_once() {
        for spec in &COMMANDS {
            assert_eq!(COMMANDS.iter().filter(|other| other.id == spec.id).count(), 1, "{:?}", spec.id);
            assert_eq!(spec.id.spec().id, spec.id);
        }
    }

    #[test]
    fn only_irreversible_commands_ask_for_confirmation() {
        let confirmed: Vec<CommandId> = COMMANDS.iter().filter(|spec| spec.needs_confirmation).map(|spec| spec.id).collect();
        assert_eq!(
            confirmed,
            [CommandId::Restart, CommandId::ShutDown, CommandId::LogOut, CommandId::EmptyTrash, CommandId::CleanAiJunk]
        );
    }

    #[test]
    fn a_saved_key_reads_back() {
        for spec in &COMMANDS {
            assert_eq!(CommandId::from_key(&spec.id.key()), Some(spec.id));
        }
        assert_eq!(CommandId::LockScreen.key(), "LockScreen");
        assert_eq!(CommandId::from_key("NoSuchCommand"), None);
    }

    #[test]
    fn every_command_has_text_in_both_languages() {
        for spec in &COMMANDS {
            for text in [&spec.en, &spec.vi] {
                assert!(!text.name.is_empty() && !text.description.is_empty(), "{:?}", spec.id);
            }
        }
    }
}
