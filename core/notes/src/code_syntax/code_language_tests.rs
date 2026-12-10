use super::*;

#[test]
fn info_strings_name_languages_by_any_alias_and_case() {
    assert_eq!(CodeLanguage::from_info("ts"), Some(CodeLanguage::TypeScript));
    assert_eq!(CodeLanguage::from_info("TypeScript"), Some(CodeLanguage::TypeScript));
    assert_eq!(CodeLanguage::from_info("rust title=\"main.rs\""), Some(CodeLanguage::Rust));
    assert_eq!(CodeLanguage::from_info("c++"), Some(CodeLanguage::Cpp));
    assert_eq!(CodeLanguage::from_info("language-py"), Some(CodeLanguage::Python));
    assert_eq!(CodeLanguage::from_info(""), None);
    assert_eq!(CodeLanguage::from_info("mermaid"), None);
}

#[test]
fn aliases_are_unique_lowercase_and_tags_round_trip() {
    let mut seen = std::collections::HashSet::new();
    for language in CodeLanguage::ALL {
        assert_eq!(CodeLanguage::from_info(language.tag()), Some(language));
        for alias in language.aliases() {
            assert_eq!(*alias, alias.to_ascii_lowercase());
            assert!(seen.insert(*alias), "{alias} names two languages");
        }
    }
}

#[test]
fn matching_puts_exact_aliases_first() {
    assert_eq!(CodeLanguage::matching("ts")[0], CodeLanguage::TypeScript);
    assert_eq!(CodeLanguage::matching("py")[0], CodeLanguage::Python);
    // "t" starts TypeScript's tag before Bash's "terminal".
    assert_eq!(CodeLanguage::matching("t")[0], CodeLanguage::TypeScript);
    assert_eq!(CodeLanguage::matching("java")[0], CodeLanguage::Java);
    assert!(CodeLanguage::matching("java").contains(&CodeLanguage::JavaScript));
    assert_eq!(CodeLanguage::matching("").len(), CodeLanguage::ALL.len());
    assert!(CodeLanguage::matching("zzz").is_empty());
}
