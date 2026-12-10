use super::*;
use CodeTokenKind as K;

/// The tokens of `code` as (text, kind) pairs.
fn tokens(language: CodeLanguage, code: &str) -> Vec<(&str, CodeTokenKind)> {
    code_tokens(language, code).into_iter().map(|token| (&code[token.range], token.kind)).collect()
}

fn kind_of(language: CodeLanguage, code: &str, word: &str) -> Option<CodeTokenKind> {
    tokens(language, code).into_iter().find(|(text, _)| *text == word).map(|(_, kind)| kind)
}

#[test]
fn typescript_keywords_types_strings_comments_and_calls() {
    let code = "const user: User = await fetchUser(\"id\", 42); // load\nuser.name = `hi ${x}`;";
    assert_eq!(kind_of(CodeLanguage::TypeScript, code, "const"), Some(K::Keyword));
    assert_eq!(kind_of(CodeLanguage::TypeScript, code, "User"), Some(K::Type));
    assert_eq!(kind_of(CodeLanguage::TypeScript, code, "await"), Some(K::Keyword));
    assert_eq!(kind_of(CodeLanguage::TypeScript, code, "fetchUser"), Some(K::Function));
    assert_eq!(kind_of(CodeLanguage::TypeScript, code, "\"id\""), Some(K::String));
    assert_eq!(kind_of(CodeLanguage::TypeScript, code, "42"), Some(K::Number));
    assert_eq!(kind_of(CodeLanguage::TypeScript, code, "// load"), Some(K::Comment));
    assert_eq!(kind_of(CodeLanguage::TypeScript, code, "name"), Some(K::Property));
    assert_eq!(kind_of(CodeLanguage::TypeScript, code, "`hi ${x}`"), Some(K::String));
}

#[test]
fn python_triple_quotes_decorators_and_hash_comments() {
    let code = "@dataclass\ndef run(self):\n    \"\"\"Doc\n    more\"\"\"\n    return None  # done";
    assert_eq!(kind_of(CodeLanguage::Python, code, "@dataclass"), Some(K::Function));
    assert_eq!(kind_of(CodeLanguage::Python, code, "def"), Some(K::Keyword));
    assert_eq!(kind_of(CodeLanguage::Python, code, "\"\"\"Doc\n    more\"\"\""), Some(K::String));
    assert_eq!(kind_of(CodeLanguage::Python, code, "None"), Some(K::Constant));
    assert_eq!(kind_of(CodeLanguage::Python, code, "# done"), Some(K::Comment));
}

#[test]
fn rust_lifetimes_chars_and_macros() {
    let code = "fn f<'a>(c: char) -> &'a str { let x = 'x'; println!(\"{}\", x); }";
    assert_eq!(kind_of(CodeLanguage::Rust, code, "'a"), Some(K::Type));
    assert_eq!(kind_of(CodeLanguage::Rust, code, "'x'"), Some(K::String));
    assert_eq!(kind_of(CodeLanguage::Rust, code, "println!"), Some(K::Function));
    assert_eq!(kind_of(CodeLanguage::Rust, code, "char"), Some(K::Type));
}

#[test]
fn shell_variables_and_hashes_that_are_not_comments() {
    let code = "echo $HOME ${#list} # note";
    assert_eq!(kind_of(CodeLanguage::Bash, code, "$HOME"), Some(K::Property));
    assert_eq!(kind_of(CodeLanguage::Bash, code, "# note"), Some(K::Comment));
    assert!(tokens(CodeLanguage::Bash, code).iter().all(|(text, _)| !text.starts_with("#list")));
}

#[test]
fn sql_keywords_match_any_case() {
    let code = "SELECT id FROM users WHERE name = 'a' -- why";
    assert_eq!(kind_of(CodeLanguage::Sql, code, "SELECT"), Some(K::Keyword));
    assert_eq!(kind_of(CodeLanguage::Sql, code, "FROM"), Some(K::Keyword));
    assert_eq!(kind_of(CodeLanguage::Sql, code, "'a'"), Some(K::String));
    assert_eq!(kind_of(CodeLanguage::Sql, code, "-- why"), Some(K::Comment));
}

#[test]
fn c_directives_and_block_comments() {
    let code = "#include <stdio.h>\n/* a\nb */ int main() { return 0; }";
    assert_eq!(kind_of(CodeLanguage::C, code, "#include"), Some(K::Keyword));
    assert_eq!(kind_of(CodeLanguage::C, code, "/* a\nb */"), Some(K::Comment));
    assert_eq!(kind_of(CodeLanguage::C, code, "int"), Some(K::Type));
}

#[test]
fn markup_tags_attributes_and_comments() {
    let code = "<!-- c --><div class=\"a\">&amp; hi</div>";
    assert_eq!(kind_of(CodeLanguage::Html, code, "<!-- c -->"), Some(K::Comment));
    assert_eq!(kind_of(CodeLanguage::Html, code, "div"), Some(K::Tag));
    assert_eq!(kind_of(CodeLanguage::Html, code, "class"), Some(K::Property));
    assert_eq!(kind_of(CodeLanguage::Html, code, "\"a\""), Some(K::String));
    assert_eq!(kind_of(CodeLanguage::Html, code, "&amp;"), Some(K::Constant));
}

#[test]
fn css_selectors_properties_and_values() {
    let code = ".card:hover, a {\n  color: #fff;\n  width: calc(100% - 2px) !important;\n}";
    assert_eq!(kind_of(CodeLanguage::Css, code, ".card"), Some(K::Type));
    assert_eq!(kind_of(CodeLanguage::Css, code, ":hover"), Some(K::Keyword));
    assert_eq!(kind_of(CodeLanguage::Css, code, "a"), Some(K::Tag));
    assert_eq!(kind_of(CodeLanguage::Css, code, "color"), Some(K::Property));
    assert_eq!(kind_of(CodeLanguage::Css, code, "#fff"), Some(K::Number));
    assert_eq!(kind_of(CodeLanguage::Css, code, "calc"), Some(K::Function));
    assert_eq!(kind_of(CodeLanguage::Css, code, "100%"), Some(K::Number));
    assert_eq!(kind_of(CodeLanguage::Css, code, "!important"), Some(K::Keyword));
}

#[test]
fn json_keys_and_values() {
    let code = "{\"name\": \"cast\", \"n\": -1.5, \"ok\": true}";
    assert_eq!(kind_of(CodeLanguage::Json, code, "\"name\""), Some(K::Property));
    assert_eq!(kind_of(CodeLanguage::Json, code, "\"cast\""), Some(K::String));
    assert_eq!(kind_of(CodeLanguage::Json, code, "-1.5"), Some(K::Number));
    assert_eq!(kind_of(CodeLanguage::Json, code, "true"), Some(K::Constant));
}

#[test]
fn yaml_and_toml_keys_values_comments() {
    let yaml = "name: cast # app\nitems:\n  - port: 8080\n  - \"x # y\"\nenabled: yes";
    assert_eq!(kind_of(CodeLanguage::Yaml, yaml, "name"), Some(K::Property));
    assert_eq!(kind_of(CodeLanguage::Yaml, yaml, "cast"), Some(K::String));
    assert_eq!(kind_of(CodeLanguage::Yaml, yaml, "# app"), Some(K::Comment));
    assert_eq!(kind_of(CodeLanguage::Yaml, yaml, "8080"), Some(K::Number));
    assert_eq!(kind_of(CodeLanguage::Yaml, yaml, "\"x # y\""), Some(K::String));
    assert_eq!(kind_of(CodeLanguage::Yaml, yaml, "yes"), Some(K::Constant));
    let toml = "[package]\nname = \"cast\" # n\nversion = 1";
    assert_eq!(kind_of(CodeLanguage::Toml, toml, "[package]"), Some(K::Type));
    assert_eq!(kind_of(CodeLanguage::Toml, toml, "name"), Some(K::Property));
    assert_eq!(kind_of(CodeLanguage::Toml, toml, "\"cast\""), Some(K::String));
    assert_eq!(kind_of(CodeLanguage::Toml, toml, "# n"), Some(K::Comment));
}

#[test]
fn diff_lines() {
    let code = "--- a\n+++ b\n@@ -1 +1 @@\n-old\n+new\n same";
    assert_eq!(kind_of(CodeLanguage::Diff, code, "-old"), Some(K::Deleted));
    assert_eq!(kind_of(CodeLanguage::Diff, code, "+new"), Some(K::Inserted));
    assert_eq!(kind_of(CodeLanguage::Diff, code, "@@ -1 +1 @@"), Some(K::Type));
}

#[test]
fn every_language_gives_ordered_char_aligned_tokens_on_odd_input() {
    let samples = [
        "let s = \"chưa đóng\nconst ý = 'é'; /* mở\n",
        "<a b='x\" &; <!-- \n}{ #{ $ @ :: '\\",
        "\"\"\" ' ` x!( 0x1F 1..2 .5e-3 ${#x} -- ; ~",
    ];
    for language in CodeLanguage::ALL {
        for code in samples {
            let tokens = code_tokens(language, code);
            let mut last = 0;
            for token in tokens {
                assert!(token.range.start >= last && token.range.start < token.range.end, "{language:?}");
                assert!(code.is_char_boundary(token.range.start) && code.is_char_boundary(token.range.end));
                assert!(token.range.end <= code.len());
                last = token.range.end;
            }
        }
    }
}

#[test]
fn jsx_tags_attributes_and_expressions() {
    let code = "return <Button className=\"x\" onClick={() => setOpen(true)}>Hi</Button>; const a = b < c; f<T>(x);";
    assert_eq!(kind_of(CodeLanguage::TypeScript, code, "Button"), Some(K::Tag));
    assert_eq!(kind_of(CodeLanguage::TypeScript, code, "className"), Some(K::Property));
    assert_eq!(kind_of(CodeLanguage::TypeScript, code, "\"x\""), Some(K::String));
    assert_eq!(kind_of(CodeLanguage::TypeScript, code, "setOpen"), Some(K::Function));
    assert_eq!(kind_of(CodeLanguage::TypeScript, code, "true"), Some(K::Constant));
    assert_eq!(kind_of(CodeLanguage::TypeScript, code, "T"), Some(K::Type));
}

#[test]
fn vue_script_and_style_bodies_are_coloured_as_code() {
    let code = "<template><p>{{ n }}</p></template>\n<script setup>\nconst n = ref(0)\n</script>\n<style>\n.a { color: red; }\n</style>";
    assert_eq!(kind_of(CodeLanguage::Html, code, "const"), Some(K::Keyword));
    assert_eq!(kind_of(CodeLanguage::Html, code, "ref"), Some(K::Function));
    assert_eq!(kind_of(CodeLanguage::Html, code, "color"), Some(K::Property));
    assert_eq!(kind_of(CodeLanguage::Html, code, "setup"), Some(K::Property));
}
