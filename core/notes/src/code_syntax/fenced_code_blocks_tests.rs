use super::*;

#[test]
fn blocks_are_found_with_their_language_and_body() {
    let text = "a\n```ts\nlet x;\n```\n~~~\nraw\n~~~\n````md\n```\ninner\n```\n````\n```rs\nopen";
    let blocks = fenced_blocks(text);
    assert_eq!(blocks.len(), 4);
    assert_eq!(blocks[0].language, Some(CodeLanguage::TypeScript));
    assert_eq!(&text[blocks[0].body.clone()], "let x;\n");
    assert_eq!(blocks[1].language, None);
    assert_eq!(&text[blocks[2].body.clone()], "```\ninner\n```\n");
    assert!(!blocks[3].closed);
    assert_eq!(&text[blocks[3].body.clone()], "open");
}

#[test]
fn a_fence_being_typed_opens_the_language_menu() {
    let token = |text: &str| find_fence_token(text, text.len()).map(|token| (token.range, token.query));
    assert_eq!(token("```"), Some((0..3, String::new())));
    assert_eq!(token("text\n```ty"), Some((5..10, "ty".to_owned())));
    assert_eq!(token("> ~~~py"), Some((2..7, "py".to_owned())));
    assert_eq!(token("``"), None);
    assert_eq!(token("a ```ts"), None);
    assert_eq!(token("```ts "), None);
    assert_eq!(token("```ts title"), None);
    // Inside an open block, ``` closes it.
    assert_eq!(token("```ts\ncode\n```"), None);
    assert_eq!(token("```ts\ncode\n```\n```"), Some((15..18, String::new())));
}

#[test]
fn choosing_a_language_writes_the_fence_and_closes_it() {
    let text = "Intro\n```ty";
    let token = find_fence_token(text, text.len()).unwrap();
    let (range, inserted, caret) = fence_insertion(text, &token, FenceChoice::Language(CodeLanguage::TypeScript));
    assert_eq!((range, inserted.as_str()), (6..11, "```ts\n\n```"));
    assert_eq!(caret, 6 + "```ts\n".len());
    let (_, plain, _) = fence_insertion(text, &token, FenceChoice::Plain);
    assert_eq!(plain, "```\n\n```");
}

#[test]
fn a_full_name_stays_and_an_existing_closing_fence_is_reused() {
    let text = "```typescript\nlet x;\n```";
    let token = find_fence_token(text, 13).unwrap();
    let (range, inserted, caret) = fence_insertion(text, &token, FenceChoice::Language(CodeLanguage::TypeScript));
    assert_eq!((range, inserted.as_str(), caret), (0..13, "```typescript\n", 14));
}

#[test]
fn quoted_fences_keep_their_prefix() {
    let text = "> ```js";
    let token = find_fence_token(text, text.len()).unwrap();
    let (_, inserted, _) = fence_insertion(text, &token, FenceChoice::Language(CodeLanguage::JavaScript));
    assert_eq!(inserted, "```js\n> \n> ```");
}

#[test]
fn a_bare_block_further_down_does_not_close_the_new_one() {
    let text = "```\nnotes\n\n```\nold code\n```\n";
    let token = find_fence_token(text, 3).unwrap();
    let (_, inserted, _) = fence_insertion(text, &token, FenceChoice::Language(CodeLanguage::Rust));
    assert_eq!(inserted, "```rs\n\n```".replace("rs", "rust"));
}

#[test]
fn a_fence_in_a_list_item_opens_a_block_indented_under_it() {
    let text = "- ```py";
    let token = find_fence_token(text, text.len()).unwrap();
    assert_eq!(token.range, 2..7);
    let (_, inserted, _) = fence_insertion(text, &token, FenceChoice::Language(CodeLanguage::Python));
    assert_eq!(inserted, "```py\n  \n  ```");
}

#[test]
fn frameworks_are_offered_and_write_their_info_string() {
    assert_eq!(fence_choices("react")[0], FenceChoice::Framework(CodeFramework::React));
    assert_eq!(fence_choices("ts")[0], FenceChoice::Language(CodeLanguage::TypeScript));
    assert_eq!(fence_choices("")[0], FenceChoice::Plain);
    let text = "```dj";
    let token = find_fence_token(text, text.len()).unwrap();
    let (_, inserted, _) = fence_insertion(text, &token, FenceChoice::Framework(CodeFramework::Django));
    assert_eq!(inserted, "```py django\n\n```");
}
