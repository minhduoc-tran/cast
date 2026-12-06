//! Aliases: short names the user gives an app or a command (`vs` → Visual
//! Studio Code), from `[aliases]` in the settings file. Typing the whole
//! alias puts its target first, above any name match; typing the start of
//! one ranks it like the start of a name.
//!
//! A target is an app's name (or its `.app` path), or a command's name in
//! either language, compared without case or Vietnamese marks. One that
//! names nothing installed is ignored.

use std::path::Path;

use cast_commands::CommandId;
use cast_indexing::AppEntry;
use cast_matching::{SCORE_EXACT, SCORE_PREFIX, fold};

use crate::SearchHit;

/// The whole alias typed: above even an app named exactly like the query.
pub const SCORE_ALIAS: u32 = SCORE_EXACT + 100;

struct Alias {
    alias: String,
    folded_alias: String,
    target: Target,
}

/// What an alias points at, folded once.
struct Target {
    path: String,
    /// "Visual Studio Code.app" → "visual studio code".
    folded_name: String,
}

impl Target {
    fn new(target: &str) -> Self {
        let target = target.trim();
        Self { path: target.to_owned(), folded_name: fold(target.strip_suffix(".app").unwrap_or(target)) }
    }

    fn names_app(&self, app: &AppEntry) -> bool {
        fold(&app.name) == self.folded_name || Path::new(&self.path) == app.path
    }

    fn names_command(&self, id: CommandId) -> bool {
        let spec = id.spec();
        fold(spec.en.name) == self.folded_name || fold(spec.vi.name) == self.folded_name
    }

    fn names(&self, hit: &SearchHit) -> bool {
        match hit {
            SearchHit::App(app) => self.names_app(app),
            SearchHit::Command(id) => self.names_command(*id),
            _ => false,
        }
    }
}

#[derive(Default)]
pub struct Aliases {
    aliases: Vec<Alias>,
}

impl Aliases {
    /// `(alias, target)` pairs; blank ones are skipped.
    pub fn new<'a>(pairs: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        let aliases = pairs
            .into_iter()
            .filter(|(alias, target)| !alias.trim().is_empty() && !target.trim().is_empty())
            .map(|(alias, target)| Alias {
                alias: alias.trim().to_owned(),
                folded_alias: fold(alias.trim()),
                target: Target::new(target),
            })
            .collect();
        Self { aliases }
    }

    /// The first alias written for what `hit` is (shown on its row).
    pub fn of(&self, hit: &SearchHit) -> Option<&str> {
        self.aliases.iter().find(|alias| alias.target.names(hit)).map(|alias| alias.alias.as_str())
    }

    /// What the aliases name, once each, in the order they are written:
    /// the first app by that name, else the command.
    pub(crate) fn targets(&self, apps: &[AppEntry]) -> Vec<SearchHit> {
        let mut hits: Vec<SearchHit> = Vec::new();
        for alias in &self.aliases {
            let app = apps.iter().find(|app| alias.target.names_app(app)).cloned().map(SearchHit::App);
            let command = || cast_commands::COMMANDS.iter().find(|spec| alias.target.names_command(spec.id));
            let hit = app.or_else(|| command().map(|spec| SearchHit::Command(spec.id)));
            if let Some(hit) = hit.filter(|hit| !hits.contains(hit)) {
                hits.push(hit);
            }
        }
        hits
    }

    /// The aliases `query` hits: the whole alias, or its start.
    pub(crate) fn hits(&self, query: &str) -> AliasHits<'_> {
        let query = fold(query.trim());
        let score = |alias: &Alias| match alias.folded_alias.strip_prefix(query.as_str())? {
            "" => Some(SCORE_ALIAS),
            _ => Some(SCORE_PREFIX),
        };
        let hits = if query.is_empty() {
            Vec::new()
        } else {
            self.aliases.iter().filter_map(|alias| score(alias).map(|score| (score, &alias.target))).collect()
        };
        AliasHits(hits)
    }
}

/// Whether `target`, as written in the file, is what `hit` is: to find the
/// entries of an app or command when its alias changes.
pub fn alias_target_names(target: &str, hit: &SearchHit) -> bool {
    Target::new(target).names(hit)
}

/// Whether two aliases are the same to type: case and Vietnamese marks aside.
pub fn same_alias(a: &str, b: &str) -> bool {
    fold(a.trim()) == fold(b.trim())
}

/// The aliases one query hits, with their scores (usually none or one).
pub(crate) struct AliasHits<'a>(Vec<(u32, &'a Target)>);

impl AliasHits<'_> {
    pub(crate) fn app_score(&self, app: &AppEntry) -> Option<u32> {
        self.0.iter().filter(|(_, target)| target.names_app(app)).map(|(score, _)| *score).max()
    }

    pub(crate) fn command_score(&self, id: CommandId) -> Option<u32> {
        self.0.iter().filter(|(_, target)| target.names_command(id)).map(|(score, _)| *score).max()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn app(name: &str) -> AppEntry {
        AppEntry {
            id: format!("/Applications/{name}.app"),
            name: name.to_owned(),
            path: PathBuf::from(format!("/Applications/{name}.app")),
            version: None,
            bundle_id: None,
        }
    }

    #[test]
    fn whole_alias_beats_its_start() {
        let aliases = Aliases::new([("vsc", "Visual Studio Code")]);
        let code = app("Visual Studio Code");
        assert_eq!(aliases.hits("VSC").app_score(&code), Some(SCORE_ALIAS));
        assert_eq!(aliases.hits("vs").app_score(&code), Some(SCORE_PREFIX));
        assert_eq!(aliases.hits("vscx").app_score(&code), None);
        assert_eq!(aliases.hits("  ").app_score(&code), None);
    }

    #[test]
    fn targets_by_name_path_or_either_command_name() {
        let code = SearchHit::App(app("Visual Studio Code"));
        assert!(alias_target_names("visual studio code", &code));
        assert!(alias_target_names("Visual Studio Code.app", &code));
        assert!(alias_target_names("/Applications/Visual Studio Code.app", &code));
        assert!(!alias_target_names("Code", &code));
        let lock = SearchHit::Command(CommandId::LockScreen);
        assert!(alias_target_names("Lock Screen", &lock));
        assert!(alias_target_names("khoa man hinh", &lock));
    }

    #[test]
    fn blank_entries_are_skipped_and_the_first_alias_shows() {
        let aliases = Aliases::new([("", "Safari"), ("ff", " "), ("web", "Safari"), ("sf", "Safari")]);
        assert_eq!(aliases.of(&SearchHit::App(app("Safari"))), Some("web"));
        assert_eq!(aliases.of(&SearchHit::App(app("Firefox"))), None);
    }
}
