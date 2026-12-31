//! Opt-in native commands. Cast only reads a bundled property list at discovery time.
//! The user explicitly launches the owning app, never a shell command from the manifest.
use crate::AppEntry;
use std::{io::Read, path::Path};

const MAX_COMMAND_BYTES: u64 = 32 * 1024;

/// Other words an extension's app is found by: its Info.plist's `CastKeywords`.
pub fn plugin_keywords(app: &Path) -> Vec<String> {
    let Ok(plist::Value::Dictionary(info)) = plist::Value::from_file(app.join("Contents/Info.plist")) else {
        return Vec::new();
    };
    let words = info.get("CastKeywords").and_then(plist::Value::as_array).into_iter().flatten();
    words
        .filter_map(|word| word.as_string().map(str::trim))
        .filter(|word| !word.is_empty() && word.len() <= 80 && !word.contains(char::is_control))
        .take(32)
        .map(str::to_owned)
        .collect()
}

pub fn plugin_directory() -> Option<std::path::PathBuf> {
    std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(|home| std::path::PathBuf::from(home).join("Applications/Cast Plugins"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginCommand {
    pub app: AppEntry,
    pub name: String,
    pub id: String,
}

impl PluginCommand {
    pub fn url(&self) -> String {
        format!("cast-plugin://command/{}", self.id)
    }
}

/// Only apps installed directly in the user's Cast Plugins directory can add commands.
pub fn plugin_commands(apps: &[AppEntry], directory: &Path) -> Vec<PluginCommand> {
    let mut result = Vec::new();
    for app in apps
        .iter()
        .filter(|app| app.path.parent() == Some(directory))
    {
        let path = app.path.join("Contents/Resources/CastCommands.plist");
        let Ok(meta) = path.symlink_metadata() else {
            continue;
        };
        if !meta.is_file() || meta.len() > MAX_COMMAND_BYTES {
            continue;
        }
        let Ok(file) = std::fs::File::open(path) else {
            continue;
        };
        let mut bytes = Vec::new();
        if file
            .take(MAX_COMMAND_BYTES + 1)
            .read_to_end(&mut bytes)
            .is_err()
            || bytes.len() as u64 > MAX_COMMAND_BYTES
        {
            continue;
        }
        let Ok(plist::Value::Dictionary(commands)) = plist::from_bytes(&bytes) else {
            continue;
        };
        for (id, value) in commands.into_iter().take(32) {
            let Some(name) = value.as_string().map(str::trim) else {
                continue;
            };
            if id.is_empty()
                || id.len() > 64
                || !id
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
                || name.is_empty()
                || name.len() > 120
                || name.contains(char::is_control)
            {
                continue;
            }
            result.push(PluginCommand {
                app: app.clone(),
                id,
                name: name.to_owned(),
            });
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_valid_commands_from_the_install_directory_are_loaded() {
        let root = std::env::temp_dir().join(format!("cast-plugin-test-{}", std::process::id()));
        let app = root.join("Test.app");
        let resources = app.join("Contents/Resources");
        std::fs::create_dir_all(&resources).unwrap();
        std::fs::write(
            resources.join("CastCommands.plist"),
            r#"<plist version="1.0"><dict>
          <key>pick</key><string>Pick Color</string>
          <key>bad/../../id</key><string>Unsafe</string>
          <key>empty</key><string> </string>
        </dict></plist>"#,
        )
        .unwrap();
        let apps = [crate::app_entry_from_bundle(&app).unwrap()];
        assert!(plugin_commands(&apps, &root.join("other")).is_empty());
        let commands = plugin_commands(&apps, &root);
        assert_eq!(commands.len(), 1);
        assert_eq!(commands[0].url(), "cast-plugin://command/pick");
        assert_eq!(commands[0].app.path, app);
        std::fs::remove_dir_all(root).unwrap();
    }
}
