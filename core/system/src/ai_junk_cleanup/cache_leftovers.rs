//! Caches AI tools fill and fetch again when needed:
//! - `~/.npm/_npx/<hash>`: packages `npx` fetched to start an MCP server (kept while a running server uses one),
//! - `~/.claude/file-history/<session>`: Claude Code's undo copies of edited files, after a month,
//! - `~/Library/Caches/claude-cli-nodejs/<project>/<log folder>`: MCP server logs, after a week,
//! - `~/.claude/plugins/cache/<marketplace>/<plugin>/<version>`: plugin versions no longer installed.

use std::fs;
use std::path::{Path, PathBuf};

use super::{AiCleanupReport, DAY, Guard};

pub(super) fn clean(home: &Path, guard: &Guard, report: &mut AiCleanupReport) {
    for dir in children(&home.join(".npm/_npx")) {
        guard.remove_if_stale(&dir, 7 * DAY, report);
    }
    for dir in children(&home.join(".claude/file-history")) {
        guard.remove_if_stale(&dir, 30 * DAY, report);
    }
    for project in children(&home.join("Library/Caches/claude-cli-nodejs")) {
        for logs in children(&project) {
            guard.remove_if_stale(&logs, 7 * DAY, report);
        }
    }
    clean_plugin_versions(&home.join(".claude/plugins"), guard, report);
}

/// Versions in the plugin cache that `installed_plugins.json` no longer points to. Without that file nothing goes.
fn clean_plugin_versions(plugins: &Path, guard: &Guard, report: &mut AiCleanupReport) {
    let Ok(installed) = fs::read_to_string(plugins.join("installed_plugins.json")) else { return };
    let Ok(installed) = serde_json::from_str::<serde_json::Value>(&installed) else { return };
    let in_use = install_paths(&installed);
    for marketplace in children(&plugins.join("cache")) {
        for plugin in children(&marketplace) {
            for version in children(&plugin) {
                if !in_use.iter().any(|path| path.starts_with(&version) || version.starts_with(path)) {
                    guard.remove_if_stale(&version, DAY, report);
                }
            }
        }
    }
}

/// Every `installPath` in the installed-plugins file, wherever it sits.
fn install_paths(value: &serde_json::Value) -> Vec<PathBuf> {
    match value {
        serde_json::Value::Object(map) => map
            .iter()
            .flat_map(|(key, value)| match (key.as_str(), value) {
                ("installPath", serde_json::Value::String(path)) => vec![PathBuf::from(path)],
                _ => install_paths(value),
            })
            .collect(),
        serde_json::Value::Array(items) => items.iter().flat_map(install_paths).collect(),
        _ => Vec::new(),
    }
}

/// The entries of `dir` (none if it can't be read).
fn children(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir).into_iter().flatten().flatten().map(|entry| entry.path()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_paths_are_found_at_any_depth() {
        let json = serde_json::json!({
            "version": 2,
            "plugins": { "a@m": [{ "installPath": "/p/cache/m/a/1.0", "version": "1.0" }] }
        });
        assert_eq!(install_paths(&json), vec![PathBuf::from("/p/cache/m/a/1.0")]);
    }

    #[test]
    fn without_the_installed_list_no_plugin_goes() {
        let plugins = super::super::scratch_dir("plugins");
        let version = plugins.join("cache/m/a/0.9");
        fs::create_dir_all(&version).unwrap();
        let mut report = AiCleanupReport::default();
        clean_plugin_versions(&plugins, &Guard { in_use: Vec::new(), dry_run: false }, &mut report);
        assert!(version.exists());
        fs::remove_dir_all(&plugins).unwrap();
    }
}
