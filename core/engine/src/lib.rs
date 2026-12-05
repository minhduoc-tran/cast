//! Search engine: holds the indexed apps and answers queries with ranked results.
//! The UI only calls `search`; it never filters or ranks on its own.

use cast_indexing::AppEntry;
use cast_matching::match_score;

pub struct AppSearchEngine {
    apps: Vec<AppEntry>,
}

impl AppSearchEngine {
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
    pub fn search(&self, query: &str, limit: usize) -> Vec<&AppEntry> {
        let mut scored: Vec<(u32, &AppEntry)> = self
            .apps
            .iter()
            .filter_map(|app| match_score(query, &app.name).map(|score| (score, app)))
            .collect();

        scored.sort_by(|(score_a, app_a), (score_b, app_b)| {
            score_b
                .cmp(score_a)
                .then_with(|| app_a.name.len().cmp(&app_b.name.len()))
                .then_with(|| app_a.name.to_lowercase().cmp(&app_b.name.to_lowercase()))
        });
        scored.into_iter().take(limit).map(|(_, app)| app).collect()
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

    fn names(engine: &AppSearchEngine, query: &str) -> Vec<String> {
        engine.search(query, 10).into_iter().map(|app| app.name.clone()).collect()
    }

    #[test]
    fn better_match_tier_ranks_first() {
        let engine = AppSearchEngine::new(vec![app("Visual Studio Code"), app("Codex"), app("Xcode")]);
        // prefix "Codex" > word-prefix "...Code" > substring "Xcode"
        assert_eq!(names(&engine, "code"), vec!["Codex", "Visual Studio Code", "Xcode"]);
    }

    #[test]
    fn ties_prefer_shorter_names() {
        let engine = AppSearchEngine::new(vec![app("Notes Helper"), app("Notes")]);
        assert_eq!(names(&engine, "no"), vec!["Notes", "Notes Helper"]);
    }

    #[test]
    fn limit_caps_the_result_count() {
        let engine = AppSearchEngine::new(vec![app("Safari"), app("Safe Exam"), app("Safety")]);
        assert_eq!(engine.search("saf", 2).len(), 2);
    }

    #[test]
    fn empty_query_returns_nothing() {
        let engine = AppSearchEngine::new(vec![app("Safari")]);
        assert!(engine.search("", 10).is_empty());
    }
}
