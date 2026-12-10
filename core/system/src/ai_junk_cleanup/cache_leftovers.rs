//! Caches AI tools fill and fetch again when needed:
//! - `~/.npm/_npx/<hash>`: packages `npx` fetched to start an MCP server (kept while a running server uses one),
//! - `~/.claude/file-history/<session>`: Claude Code's undo copies of edited files, after a month,
//! - `~/Library/Caches/claude-cli-nodejs/<project>/<log folder>`: MCP server logs, after a week,
//! - `~/.claude/plugins/cache/<marketplace>/<plugin>/<version>`: plugin versions no longer installed.

use std::fs;
use std::path::{Path, PathBuf};

use super::{AiJunkKind, DAY, Scan};

pub(super) fn scan(home: &Path, scan: &mut Scan) {
    for dir in children(&home.join(".npm/_npx")) {
        scan.consider(&dir, 7 * DAY, AiJunkKind::Cache);
    }
    for dir in children(&home.join(".claude/file-history")) {
        scan.consider(&dir, 30 * DAY, AiJunkKind::Cache);
    }
    for project in children(&home.join("Library/Caches/claude-cli-nodejs")) {
        for logs in children(&project) {
            scan.consider(&logs, 7 * DAY, AiJunkKind::Cache);
        }
    }
    scan_plugin_versions(&home.join(".claude/plugins"), scan);
}

/// Versions in the plugin cache that `installed_plugins.json` no longer points to. Without that file nothing goes.
fn scan_plugin_versions(plugins: &Path, scan: &mut Scan) {
    let Some(in_use) = installed_plugin_paths(plugins) else { return };
    for marketplace in children(&plugins.join("cache")) {
        for plugin in children(&marketplace) {
            for version in children(&plugin) {
                if !in_use.iter().any(|path| path.starts_with(&version) || version.starts_with(path)) {
                    scan.consider(&version, DAY, AiJunkKind::Cache);
                }
            }
        }
    }
}

/// Whether `path` (a plugin version the scan listed) was installed again since: checked just before removing it.
pub(super) fn is_installed_plugin(home: &Path, path: &Path) -> bool {
    let plugins = home.join(".claude/plugins");
    if !path.starts_with(plugins.join("cache")) {
        return false;
    }
    // The list unreadable now: keep it, as the scan would have.
    installed_plugin_paths(&plugins)
        .is_none_or(|in_use| in_use.iter().any(|installed| installed.starts_with(path) || path.starts_with(installed)))
}

/// The installed plugins' folders; `None` without a readable `installed_plugins.json`.
fn installed_plugin_paths(plugins: &Path) -> Option<Vec<PathBuf>> {
    let installed = fs::read_to_string(plugins.join("installed_plugins.json")).ok()?;
    let installed = serde_json::from_str::<serde_json::Value>(&installed).ok()?;
    Some(install_paths(&installed))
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
    fn without_the_installed_list_no_plugin_is_listed() {
        let plugins = super::super::scratch_dir("plugins");
        let version = plugins.join("cache/m/a/0.9");
        fs::create_dir_all(&version).unwrap();
        let mut scan = super::super::empty_scan();
        scan_plugin_versions(&plugins, &mut scan);
        assert!(scan.items.is_empty());
        fs::remove_dir_all(&plugins).unwrap();
    }

    #[test]
    fn a_version_installed_again_since_the_scan_stays() {
        let home = super::super::scratch_dir("plugin-home");
        let version = home.join(".claude/plugins/cache/m/a/1.0");
        fs::create_dir_all(&version).unwrap();
        let list = |path: &Path| serde_json::json!({ "plugins": { "a@m": [{ "installPath": path }] } }).to_string();
        let installed = home.join(".claude/plugins/installed_plugins.json");
        fs::write(&installed, list(&home.join(".claude/plugins/cache/m/a/2.0"))).unwrap();
        assert!(!is_installed_plugin(&home, &version));
        fs::write(&installed, list(&version)).unwrap();
        assert!(is_installed_plugin(&home, &version));
        assert!(!is_installed_plugin(&home, Path::new("/private/tmp/x")), "not a plugin");
        fs::remove_dir_all(&home).unwrap();
    }
}
