//! Statuses: the four built-ins have no stored name (the app shows its localized default); custom
//! ones have a name. The model may use English or Vietnamese names, case-insensitively.

use cast_config::Language;
use cast_storage::StoredStatus;

/// English, Vietnamese defaults of the built-ins with ids 1..=4.
const DEFAULTS: [(&str, &str); 4] =
    [("Active", "Đang làm"), ("On Hold", "Tạm dừng"), ("Completed", "Hoàn thành"), ("Dropped", "Đã bỏ")];
/// "No status" in both languages (id 0, no row).
const NONE_NAMES: [&str; 4] = ["none", "no status", "không có", "khong co"];

fn default_names(status: &StoredStatus) -> Option<(&'static str, &'static str)> {
    let index = usize::try_from(status.id).ok()?.checked_sub(1)?;
    if status.builtin { DEFAULTS.get(index).copied() } else { None }
}

/// The name the user sees: the stored one, or the built-in's default in their language.
pub fn display_name(status: &StoredStatus, language: Language) -> String {
    if !status.name.trim().is_empty() {
        return status.name.clone();
    }
    match (default_names(status), language) {
        (Some((english, _)), Language::En) => english.to_string(),
        (Some((_, vietnamese)), Language::Vi) => vietnamese.to_string(),
        (None, _) => format!("status {}", status.id),
    }
}

/// A note's status id as text ("none" for 0 or an id that no longer exists).
pub fn name_of(statuses: &[StoredStatus], id: i64, language: Language) -> String {
    statuses
        .iter()
        .find(|status| status.id == id)
        .map_or_else(|| "none".to_string(), |status| display_name(status, language))
}

/// The status id a name stands for (0: no status). Errors with the valid names.
pub fn resolve(statuses: &[StoredStatus], name: &str, language: Language) -> Result<i64, String> {
    let wanted = name.trim().to_lowercase();
    if NONE_NAMES.contains(&wanted.as_str()) {
        return Ok(0);
    }
    let matches = |candidate: &str| !candidate.trim().is_empty() && candidate.trim().to_lowercase() == wanted;
    let found = statuses.iter().find(|status| {
        matches(&status.name) || default_names(status).is_some_and(|(en, vi)| matches(en) || matches(vi))
    });
    found.map(|status| status.id).ok_or_else(|| {
        let names: Vec<String> = statuses.iter().map(|status| display_name(status, language)).collect();
        format!("No status \"{name}\". Statuses: {}, or \"none\".", names.join(", "))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cast_storage::NoteStore;

    fn statuses() -> Vec<StoredStatus> {
        let store = NoteStore::open_in_memory().unwrap();
        store.create_status("Waiting", 2).unwrap();
        store.list_statuses().unwrap()
    }

    #[test]
    fn builtins_match_in_both_languages_and_any_case() {
        let statuses = statuses();
        assert_eq!(resolve(&statuses, "active", Language::En), Ok(1));
        assert_eq!(resolve(&statuses, " ON HOLD ", Language::Vi), Ok(2));
        assert_eq!(resolve(&statuses, "hoàn thành", Language::En), Ok(3));
        assert_eq!(resolve(&statuses, "Đã bỏ", Language::En), Ok(4));
    }

    #[test]
    fn custom_and_none() {
        let statuses = statuses();
        let custom = resolve(&statuses, "waiting", Language::En).unwrap();
        assert!(custom > 4);
        assert_eq!(resolve(&statuses, "None", Language::En), Ok(0));
        assert_eq!(name_of(&statuses, custom, Language::En), "Waiting");
        assert_eq!(name_of(&statuses, 0, Language::En), "none");
    }

    #[test]
    fn unknown_lists_the_names_in_the_users_language() {
        let statuses = statuses();
        let error = resolve(&statuses, "later", Language::Vi).unwrap_err();
        assert!(error.contains("Đang làm, Tạm dừng, Hoàn thành, Đã bỏ, Waiting"), "{error}");
        assert_eq!(name_of(&statuses, 1, Language::En), "Active");
    }
}
