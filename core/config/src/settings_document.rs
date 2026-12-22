//! Turns settings into the text of `config.toml` without trampling what the
//! user wrote there: an existing file is edited in place (comments, blank
//! lines and key order stay), only the values change. A key the file
//! doesn't have yet, and a whole new file, come with a short comment saying
//! what it does (like look's generated config).

use toml_edit::{DocumentMut, Item, Table};

use crate::LauncherSettings;

/// Opens a file cast creates.
const HEADER: &str = "\
# cast configuration
# Settings (⌘,) edits this file too, and keeps your comments.
# After editing it by hand, run the \"Reload Config\" command,
# or press \"Reload from file\" at the bottom of Settings.

";

/// What each key is for, by its dotted path; written above the key when it
/// joins the file.
const COMMENTS: [(&str, &str); 15] = [
    ("hotkey", "Shows and hides the launcher: modifiers, then one key, joined with +."),
    ("clipboard_hotkey", "Opens the clipboard history. Empty: no hotkey."),
    ("language", "\"vi\" or \"en\"."),
    ("theme", "\"midnight\", \"graphite\", \"aurora\", \"tokyo-night\", \"light\" or \"glass\"."),
    (
        "appearance",
        "Fine-tuning on top of the theme (Settings → Appearance): inner_gap, font_name,\n\
         font_size, tint_opacity, and tint / text_color as sRGB 0.0–1.0, e.g. [0.1, 0.2, 0.3].",
    ),
    ("home", "The tiles under the empty search bar (Settings → Home)."),
    (
        "home.layout",
        "\"classic\", \"system\", \"compact\", or \"custom\": then draw custom_layout, one line\n\
         per row, a tile name per cell (repeat it to span), \".\" for a gap.",
    ),
    ("files", "File search. The home folder is always scanned (Settings → Files)."),
    ("files.depth", "Folder levels walked below each scanned folder, 1–16."),
    ("files.extra_folders", "Folders outside the home folder to scan too, e.g. [\"/Volumes/Data\"]."),
    ("files.skipped_folders", "Folders never scanned, e.g. [\"~/working/big-repo\"]."),
    ("files.terminal", "The app \"Open in Terminal\" (⌘T on a file) uses: \"Terminal\", \"iTerm\", \"Ghostty\", \"Warp\"…"),
    ("web", "The last search row, \"Search the web for …\" (Enter opens the browser)."),
    (
        "web.search_engine",
        "\"browser\" (the default browser's own engine), \"google\", \"duckduckgo\", \"bing\", \"brave\",\n\
         \"perplexity\", \"kagi\"…, or a URL with {query}, e.g. \"https://kagi.com/search?q={query}\".",
    ),
    (
        "aliases",
        "Short names that open an app or run a command, put first when typed whole:\n\
         vs = \"Visual Studio Code\" (an app's name or .app path, or a command's name).\n\
         Or from the launcher: the \"Manage Aliases\" command, or ⌘⇧A on an app.",
    ),
];

/// The file's new text: `existing` (when it parses) with `settings`' values,
/// or a fresh commented file.
pub(crate) fn render_settings(existing: Option<&str>, settings: &LauncherSettings) -> Result<String, toml::ser::Error> {
    let fresh: DocumentMut = toml::to_string(settings)?.parse().expect("toml's own output parses");
    match existing.and_then(|text| text.parse::<DocumentMut>().ok()) {
        Some(mut document) => {
            merge_table(document.as_table_mut(), fresh.as_table(), "");
            Ok(document.to_string())
        }
        None => {
            let mut document = DocumentMut::new();
            merge_table(document.as_table_mut(), fresh.as_table(), "");
            Ok(format!("{HEADER}{document}"))
        }
    }
}

/// Makes `target` hold `source`'s keys and values, keeping `target`'s
/// formatting for keys it already has. Keys `source` lacks (an option set
/// back to none, a key from an older version) are dropped.
fn merge_table(target: &mut Table, source: &Table, path: &str) {
    for (key, new_item) in source.iter() {
        let key_path = if path.is_empty() { key.to_owned() } else { format!("{path}.{key}") };
        match (target.get_mut(key), new_item) {
            (Some(Item::Table(old)), Item::Table(new)) => merge_table(old, new, &key_path),
            (Some(Item::Value(old)), Item::Value(new)) => {
                // The comment after a value lives in its decor: keep it.
                let decor = old.decor().clone();
                *old = new.clone();
                *old.decor_mut() = decor;
            }
            (Some(old), _) => *old = new_item.clone(),
            (None, _) => insert_commented(target, key, new_item, &key_path),
        }
    }
    let stale: Vec<String> = target.iter().map(|(key, _)| key.to_owned()).filter(|key| !source.contains_key(key)).collect();
    for key in stale {
        target.remove(&key);
    }
}

fn insert_commented(target: &mut Table, key: &str, item: &Item, key_path: &str) {
    let comment = COMMENTS.iter().find(|(path, _)| *path == key_path).map(|(_, text)| as_comment(text));
    if let Item::Table(source) = item {
        // Filled key by key, so the keys inside get their comments too.
        let mut table = Table::new();
        if let Some(comment) = &comment {
            table.decor_mut().set_prefix(format!("\n{comment}"));
        }
        target.insert(key, Item::Table(table));
        if let Some(Item::Table(table)) = target.get_mut(key) {
            merge_table(table, source, key_path);
        }
        return;
    }
    target.insert(key, item.clone());
    if let (false, Some(comment), Some(mut key)) = (item.is_array_of_tables(), comment, target.key_mut(key)) {
        key.leaf_decor_mut().set_prefix(comment);
    }
}

/// `# line` for each line of `text`, ending in a newline.
fn as_comment(text: &str) -> String {
    text.lines().map(|line| format!("# {}\n", line.trim())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Language, ThemeId};

    fn parse(text: &str) -> LauncherSettings {
        toml::from_str(text).unwrap()
    }

    #[test]
    fn a_new_file_explains_itself_and_reads_back() {
        let text = render_settings(None, &LauncherSettings::default()).unwrap();
        assert!(text.starts_with("# cast configuration"));
        assert!(text.contains("# \"vi\" or \"en\".\nlanguage = \"vi\""));
        assert!(text.contains("# File search."));
        assert!(text.contains("# Folder levels walked below each scanned folder, 1–16.\ndepth = 12"));
        assert!(text.contains("# Short names that open an app or run a command"));
        assert!(text.contains("[aliases]"));
        assert_eq!(parse(&text), LauncherSettings::default());
    }

    #[test]
    fn edits_keep_the_users_comments_and_order() {
        let existing = "# my launcher\ntheme = \"light\" # bright days\n\n# keys I like\nhotkey = \"cmd+k\"\n";
        let settings = LauncherSettings { theme: ThemeId::Aurora, hotkey: "cmd+k".into(), ..parse(existing) };
        let text = render_settings(Some(existing), &settings).unwrap();
        assert!(text.starts_with("# my launcher\ntheme = \"aurora\" # bright days\n\n# keys I like\nhotkey = \"cmd+k\"\n"));
        // Keys the file lacked are added, with their comment.
        assert!(text.contains("# \"vi\" or \"en\".\nlanguage = \"vi\""));
        assert_eq!(parse(&text), settings);
    }

    #[test]
    fn options_set_back_to_none_leave_the_file() {
        let existing = "language = \"en\"\n\n[home]\nweather_city = \"Hanoi\" # home town\n";
        let settings = LauncherSettings { language: Language::En, ..LauncherSettings::default() };
        let text = render_settings(Some(existing), &settings).unwrap();
        assert!(!text.contains("weather_city"));
        assert_eq!(parse(&text), settings);
    }

    #[test]
    fn folder_lists_change_shape_cleanly() {
        let existing = "[files]\ndepth = 3 # shallow\nextra_folders = [\"/Volumes/Data\"]\n";
        let mut settings = parse(existing);
        settings.files.extra_folders[0].bookmark = Some("Ym9v".into());
        let text = render_settings(Some(existing), &settings).unwrap();
        assert!(text.contains("depth = 3 # shallow"));
        assert_eq!(parse(&text), settings);
    }

    #[test]
    fn aliases_change_one_by_one_keeping_comments() {
        let existing = "[aliases]\nvs = \"Visual Studio Code\" # editor\nold = \"Notes\"\n";
        let mut settings = parse(existing);
        settings.aliases.remove("old");
        settings.aliases.insert("ff".into(), "Firefox".into());
        let text = render_settings(Some(existing), &settings).unwrap();
        assert!(text.contains("vs = \"Visual Studio Code\" # editor"));
        assert!(text.contains("ff = \"Firefox\""));
        assert!(!text.contains("old = "));
        assert_eq!(parse(&text), settings);
    }

    #[test]
    fn an_unreadable_file_is_replaced_by_a_fresh_one() {
        let text = render_settings(Some("theme = = broken"), &LauncherSettings::default()).unwrap();
        assert!(text.starts_with("# cast configuration"));
    }
}
