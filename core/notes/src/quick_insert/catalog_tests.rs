use super::*;

#[test]
fn an_empty_query_lists_every_entry_by_section() {
    let all = matching("");
    assert_eq!(all.len(), QuickInsert::all().count());
    assert_eq!(all[..4], [QuickInsert::Heading1, QuickInsert::Heading2, QuickInsert::Heading3, QuickInsert::Heading4]);
    let sections: Vec<Section> = all.iter().map(|entry| entry.section()).collect();
    assert!(sections.is_sorted());
    assert_eq!(all.last(), Some(&QuickInsert::Alert(AlertKind::Caution)));
}

#[test]
fn h_finds_the_headings_first() {
    let found = matching("h");
    let headings = [QuickInsert::Heading1, QuickInsert::Heading2, QuickInsert::Heading3, QuickInsert::Heading4];
    assert_eq!(found[..4], headings);
    assert_eq!(found[4], QuickInsert::Divider);
}

#[test]
fn exact_and_prefix_keywords() {
    assert_eq!(matching("h2"), [QuickInsert::Heading2]);
    assert_eq!(matching("TODO"), [QuickInsert::Todo]);
    assert_eq!(matching("check"), [QuickInsert::Todo]);
    assert_eq!(matching("tab")[0], QuickInsert::Table);
    assert_eq!(matching("num"), [QuickInsert::Numbered]);
}

#[test]
fn mermaid_is_found_by_its_aliases() {
    assert_eq!(matching("mermaid"), [QuickInsert::Mermaid]);
    assert_eq!(matching("flow"), [QuickInsert::Mermaid]);
    assert_eq!(matching("diag"), [QuickInsert::Mermaid]);
}

#[test]
fn languages_are_found_by_short_and_long_names() {
    assert_eq!(matching("rust")[0], QuickInsert::CodeIn(CodeLanguage::Rust));
    assert_eq!(matching("js")[0], QuickInsert::CodeIn(CodeLanguage::JavaScript));
    assert_eq!(matching("python")[0], QuickInsert::CodeIn(CodeLanguage::Python));
    assert_eq!(matching("sh")[0], QuickInsert::CodeIn(CodeLanguage::Bash));
    // "java" is Java first, JavaScript (by its long name) after.
    let java = [QuickInsert::CodeIn(CodeLanguage::Java), QuickInsert::CodeIn(CodeLanguage::JavaScript)];
    assert_eq!(matching("java")[..2], java);
}

#[test]
fn code_lists_the_plain_block_then_every_language() {
    let found = matching("code");
    assert_eq!(found[0], QuickInsert::Code);
    for language in CodeLanguage::ALL {
        assert!(found.contains(&QuickInsert::CodeIn(language)), "{language:?}");
    }
    assert!(found.contains(&QuickInsert::InlineCode));
}

#[test]
fn alert_lists_the_five_alerts() {
    let found = matching("alert");
    assert_eq!(found, AlertKind::ALL.map(QuickInsert::Alert));
    assert_eq!(matching("warn")[0], QuickInsert::Alert(AlertKind::Warning));
}

#[test]
fn the_section_with_the_best_match_comes_first() {
    // "caution" is a main keyword; "callout" only an alias.
    assert_eq!(matching("ca")[0], QuickInsert::Alert(AlertKind::Caution));
    // "c": code and css (main keywords) put the Code section first.
    assert_eq!(matching("c")[0].section(), Section::Code);
}

#[test]
fn letters_in_order_still_match() {
    assert_eq!(matching("chk"), [QuickInsert::Todo]);
    assert_eq!(matching("dvd"), [QuickInsert::Divider]);
}

#[test]
fn a_main_keyword_prefix_beats_an_alias() {
    // "t": todo, table (main keywords) before title/task/today (aliases).
    let found = matching("t");
    assert_eq!(found[..2], [QuickInsert::Todo, QuickInsert::Table]);
    assert!(found.contains(&QuickInsert::Heading1));
}

#[test]
fn an_unknown_query_finds_nothing() {
    assert!(matching("zzz").is_empty());
    assert!(matching("h1x").is_empty());
}

#[test]
fn every_entry_is_reachable_by_its_main_keyword() {
    for entry in QuickInsert::all() {
        // "note" is both the Note alert and the start of "notelink".
        let top = &matching(entry.keywords()[0])[..2.min(matching(entry.keywords()[0]).len())];
        assert!(top.contains(&entry), "{entry:?}");
    }
    assert_eq!(matching("notel"), [QuickInsert::NoteLink]);
    assert_eq!(matching("rule")[0], QuickInsert::Divider);
}

#[test]
fn plain_indexes_follow_the_plain_list() {
    for (index, entry) in QuickInsert::PLAIN.into_iter().enumerate() {
        assert_eq!(entry.plain_index(), Some(index));
    }
    assert_eq!(QuickInsert::Alert(AlertKind::Tip).plain_index(), None);
}
