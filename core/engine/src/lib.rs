//! Search engine: holds the indexed apps and the built-in commands, and
//! answers queries with one ranked list of both, headed by the answer when
//! the query is arithmetic (`2+2`). The UI only calls `search`; it never
//! filters or ranks on its own.

pub use cast_calc::Calculation;
use cast_commands::{COMMANDS, CommandId, CommandLanguage, CommandSpec};
use cast_indexing::AppEntry;
use cast_matching::{SCORE_WORD_PREFIX, match_score};

/// A hit on a keyword or on the name in the other UI language is a weaker
/// signal than a hit on the name shown: it counts as at most a word-prefix
/// match, minus this. So "settings" still opens System Settings, and an
/// English query like "man" doesn't put "Khoá màn hình" first.
const SECONDARY_PENALTY: u32 = 50;

#[derive(Debug, Clone, PartialEq)]
pub enum SearchHit {
    App(AppEntry),
    Command(CommandId),
    /// The query worked out: always the first hit when there is one.
    Calculation(Calculation),
}

impl SearchHit {
    pub fn as_app(&self) -> Option<&AppEntry> {
        match self {
            Self::App(app) => Some(app),
            Self::Command(_) | Self::Calculation(_) => None,
        }
    }
}

pub struct SearchEngine {
    apps: Vec<AppEntry>,
}

impl SearchEngine {
    pub fn new(apps: Vec<AppEntry>) -> Self {
        Self { apps }
    }

    /// Scans the standard macOS app folders and builds an engine from them.
    pub fn from_installed_apps() -> Self {
        Self::new(cast_indexing::scan_applications(&cast_indexing::default_app_directories()))
    }

    pub fn app_count(&self) -> usize {
        self.apps.len()
    }

    /// Best matches first, at most `limit`. Ties go to the shorter name, then
    /// alphabetical, so "Notes" ranks above "Notes Helper" for "no".
    /// On equal scores an app beats a command: an installed app is the more
    /// specific thing to have typed. `language` is the UI's, whose command
    /// names count fully (see `SECONDARY_PENALTY`). An answer to an
    /// arithmetic query comes first, then the matches as usual.
    pub fn search(&self, query: &str, limit: usize, language: CommandLanguage) -> Vec<SearchHit> {
        let calculation = cast_calc::eval_query(query).map(SearchHit::Calculation);
        let apps = self.apps.iter().filter_map(|app| {
            match_score(query, &app.name).map(|score| (score, app.name.as_str(), Candidate::App(app)))
        });
        let commands = COMMANDS.iter().filter_map(|spec| {
            command_score(query, spec, language)
                .map(|score| (score, spec.text(language).name, Candidate::Command(spec.id)))
        });
        let mut scored: Vec<(u32, &str, Candidate<'_>)> = apps.chain(commands).collect();

        scored.sort_by(|(score_a, name_a, candidate_a), (score_b, name_b, candidate_b)| {
            score_b
                .cmp(score_a)
                .then_with(|| candidate_a.is_command().cmp(&candidate_b.is_command()))
                .then_with(|| name_a.len().cmp(&name_b.len()))
                .then_with(|| name_a.to_lowercase().cmp(&name_b.to_lowercase()))
        });
        let matches = scored.into_iter().map(|(_, _, candidate)| match candidate {
            Candidate::App(app) => SearchHit::App(app.clone()),
            Candidate::Command(id) => SearchHit::Command(id),
        });
        calculation.into_iter().chain(matches).take(limit).collect()
    }
}

/// Borrowed while ranking; only the `limit` winners get cloned.
enum Candidate<'a> {
    App(&'a AppEntry),
    Command(CommandId),
}

impl Candidate<'_> {
    fn is_command(&self) -> bool {
        matches!(self, Self::Command(_))
    }
}

/// Best of: the shown name at full score, or the other language's name or a
/// keyword at a reduced one.
fn command_score(query: &str, spec: &CommandSpec, language: CommandLanguage) -> Option<u32> {
    let shown = match_score(query, spec.text(language).name);
    let secondary = std::iter::once(spec.other_name(language))
        .chain(spec.keywords.iter().copied())
        .filter_map(|text| match_score(query, text))
        .map(|score| score.min(SCORE_WORD_PREFIX) - SECONDARY_PENALTY);
    shown.into_iter().chain(secondary).max()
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

    /// Apps by name, commands by their English name (English UI).
    fn names(engine: &SearchEngine, query: &str) -> Vec<String> {
        names_in(engine, query, CommandLanguage::En)
    }

    fn names_in(engine: &SearchEngine, query: &str, language: CommandLanguage) -> Vec<String> {
        engine
            .search(query, 10, language)
            .into_iter()
            .map(|hit| match hit {
                SearchHit::App(app) => app.name,
                SearchHit::Command(id) => id.spec().en.name.to_owned(),
                SearchHit::Calculation(calc) => format!("= {}", calc.display),
            })
            .collect()
    }

    #[test]
    fn better_match_tier_ranks_first() {
        let engine = SearchEngine::new(vec![app("Visual Studio Code"), app("Codex"), app("Xcode")]);
        // prefix "Codex" > word-prefix "...Code" > substring "Xcode"
        assert_eq!(names(&engine, "code"), vec!["Codex", "Visual Studio Code", "Xcode"]);
    }

    #[test]
    fn ties_prefer_shorter_names() {
        let engine = SearchEngine::new(vec![app("Notes Helper"), app("Notes")]);
        assert_eq!(names(&engine, "no"), vec!["Notes", "Notes Helper"]);
    }

    #[test]
    fn limit_caps_the_result_count() {
        let engine = SearchEngine::new(vec![app("Safari"), app("Safe Exam"), app("Safety")]);
        assert_eq!(engine.search("saf", 2, CommandLanguage::En).len(), 2);
    }

    #[test]
    fn commands_rank_alongside_apps() {
        let engine = SearchEngine::new(vec![app("Clock")]);
        assert_eq!(names(&engine, "lock"), ["Lock Screen", "Clock"]);
    }

    #[test]
    fn apps_win_ties_with_commands() {
        let engine = SearchEngine::new(vec![app("System Settings")]);
        assert_eq!(names(&engine, "settings")[..2], ["System Settings", "cast Settings"]);
    }

    #[test]
    fn vietnamese_ui_matches_names_without_marks() {
        let engine = SearchEngine::new(Vec::new());
        assert_eq!(names_in(&engine, "khoa", CommandLanguage::Vi)[0], "Lock Screen");
        assert_eq!(names_in(&engine, "tat may", CommandLanguage::Vi)[0], "Shut Down");
    }

    #[test]
    fn the_other_language_and_keywords_rank_below_apps() {
        let engine = SearchEngine::new(vec![app("Battery Toolkit"), app("Caffeinated")]);
        // Still found: English UI, Vietnamese name; Vietnamese UI, English name.
        assert_eq!(names_in(&engine, "khoa", CommandLanguage::En), ["Lock Screen"]);
        assert_eq!(names_in(&engine, "lock", CommandLanguage::Vi), ["Lock Screen"]);
        // But below an app that matches as well: "bat" is "Bật/tắt…" in Vietnamese.
        assert_eq!(names(&engine, "bat")[0], "Battery Toolkit");
        assert_eq!(names(&engine, "caffeinate"), ["Caffeinated", "Toggle Keep Awake"]);
        assert_eq!(names(&engine, "reboot"), ["Restart"]);
    }

    #[test]
    fn arithmetic_puts_the_answer_first() {
        let engine = SearchEngine::new(vec![app("2048"), app("Calculator")]);
        assert_eq!(names(&engine, "2+2"), ["= 4"]);
        assert_eq!(names(&engine, "2048"), ["2048"]);
        assert_eq!(engine.search("6*7", 1, CommandLanguage::En).len(), 1);
    }

    #[test]
    fn empty_query_returns_nothing() {
        let engine = SearchEngine::new(vec![app("Safari")]);
        assert!(engine.search("", 10, CommandLanguage::En).is_empty());
    }
}
