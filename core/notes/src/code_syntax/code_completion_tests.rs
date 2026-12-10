use super::*;

/// The text with `|` as the caret, and the caret's offset.
fn at_caret(marked: &str) -> (String, usize) {
    let caret = marked.find('|').unwrap();
    (marked.replacen('|', "", 1), caret)
}

fn words(marked: &str) -> Vec<String> {
    let (text, caret) = at_caret(marked);
    let word = find_code_word(&text, caret).expect("a word");
    code_completions(&text, &word).into_iter().map(|completion| completion.word).collect()
}

#[test]
fn a_word_in_a_tagged_block_is_found() {
    let (text, caret) = at_caret("text\n```ts\nconst us|\n```\n");
    let word = find_code_word(&text, caret).unwrap();
    assert_eq!(word.language, CodeLanguage::TypeScript);
    assert_eq!(word.token.query, "us");
    assert_eq!(&text[word.token.range], "us");
}

#[test]
fn no_word_outside_code_untagged_blocks_comments_strings_or_short_words() {
    for marked in [
        "plain co|",
        "```\ncons|\n```",
        "```ts\n// cons|\n```",
        "```ts\nlet s = \"cons|\n```",
        "```ts\nc|\n```",
        "```ts\ncons|t\n```",
        "```ts\nx\n```\ncons|",
        "```ts|",
    ] {
        let (text, caret) = at_caret(marked);
        assert_eq!(find_code_word(&text, caret), None, "{marked:?}");
    }
}

#[test]
fn keywords_and_the_notes_own_names_complete() {
    let all = words("```ts\nconst userName = 1;\nfunction loadUser() {}\nus|\n```");
    assert!(all.contains(&"userName".to_owned()));
    let keywords = words("```ts\nfu|\n```");
    assert_eq!(keywords[0], "function");
    let names = words("```ts\nloadUser();\n```\n\nText\n\n```ts\nlo|\n```");
    assert!(names.contains(&"loadUser".to_owned()), "{names:?}");
}

#[test]
fn names_from_other_languages_and_comments_are_not_offered() {
    let all = words("```py\nsecret_value = 1\n```\n```ts\n// hiddenName\nse|\n```");
    assert!(!all.contains(&"secret_value".to_owned()));
    assert!(!all.iter().any(|word| word == "hiddenName"));
}

#[test]
fn a_finished_word_hides_the_list_and_sql_keeps_capitals() {
    let (text, caret) = at_caret("```ts\nconst|\n```");
    let word = find_code_word(&text, caret).unwrap();
    assert!(code_completions(&text, &word).is_empty());
    assert_eq!(words("```sql\nSEL|\n```")[0], "SELECT");
    assert_eq!(words("```sql\nsel|\n```")[0], "select");
}

#[test]
fn same_case_prefixes_come_first_then_shorter() {
    let all = words("```ts\nconst Foo = 1; const footer = 2;\nfo|\n```");
    assert_eq!(all[0], "for");
    assert!(all.iter().position(|w| w == "footer") < all.iter().position(|w| w == "Foo"));
}

#[test]
fn tab_width_follows_the_blocks_language() {
    assert_eq!(code_indent_at("```py\nx\n```", 6), Some(4));
    assert_eq!(code_indent_at("```ts\nx\n```", 6), Some(2));
    assert_eq!(code_indent_at("text", 2), None);
}

#[test]
fn a_frameworks_words_are_offered_in_its_blocks() {
    let (text, caret) = at_caret("```tsx\nconst [a, setA] = useS|\n```");
    let word = find_code_word(&text, caret).unwrap();
    let found = code_completions(&text, &word);
    assert_eq!(found[0], Completion { word: "useState".into(), kind: CompletionKind::Framework(CodeFramework::React) });
    let (text, caret) = at_caret("```py django\nclass Note(models.Mo|\n```");
    let word = find_code_word(&text, caret).unwrap();
    assert_eq!(word.framework, Some(CodeFramework::Django));
    let found = code_completions(&text, &word);
    assert_eq!(found[0], Completion { word: "Model".into(), kind: CompletionKind::Framework(CodeFramework::Django) });
    assert!(words("```vue\n<div v-|\n```").is_empty() || words("```vue\n<div v-i|\n```").contains(&"v-if".to_owned()));
}
