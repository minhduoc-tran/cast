//! The languages a fenced code block can be tagged with: what the "/" and "```" menus offer, which
//! info strings name each one, and how it is highlighted.

use super::CodeFramework;

/// A language for a code block: `/rust` inserts a ```` ```rust ```` fence, and ```` ```rs ```` is Rust too.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CodeLanguage {
    Bash,
    JavaScript,
    TypeScript,
    Python,
    Rust,
    Go,
    Swift,
    Java,
    Kotlin,
    C,
    Cpp,
    CSharp,
    ObjectiveC,
    Php,
    Ruby,
    Dart,
    Scala,
    Lua,
    Elixir,
    Haskell,
    R,
    Zig,
    PowerShell,
    Sql,
    GraphQL,
    Json,
    Yaml,
    Toml,
    Ini,
    Xml,
    Html,
    Css,
    Markdown,
    Dockerfile,
    Makefile,
    Diff,
}

impl CodeLanguage {
    pub const ALL: [CodeLanguage; 36] = [
        Self::Bash,
        Self::JavaScript,
        Self::TypeScript,
        Self::Python,
        Self::Rust,
        Self::Go,
        Self::Swift,
        Self::Java,
        Self::Kotlin,
        Self::C,
        Self::Cpp,
        Self::CSharp,
        Self::ObjectiveC,
        Self::Php,
        Self::Ruby,
        Self::Dart,
        Self::Scala,
        Self::Lua,
        Self::Elixir,
        Self::Haskell,
        Self::R,
        Self::Zig,
        Self::PowerShell,
        Self::Sql,
        Self::GraphQL,
        Self::Json,
        Self::Yaml,
        Self::Toml,
        Self::Ini,
        Self::Xml,
        Self::Html,
        Self::Css,
        Self::Markdown,
        Self::Dockerfile,
        Self::Makefile,
        Self::Diff,
    ];

    /// The info string written after the opening fence: the first of its aliases, also what the "/"
    /// menu shows for it.
    pub fn tag(self) -> &'static str {
        self.aliases()[0]
    }

    /// Its name, as the menus show it (the same in every language).
    pub fn label(self) -> &'static str {
        match self {
            Self::Bash => "Bash / Shell",
            Self::JavaScript => "JavaScript",
            Self::TypeScript => "TypeScript",
            Self::Python => "Python",
            Self::Rust => "Rust",
            Self::Go => "Go",
            Self::Swift => "Swift",
            Self::Java => "Java",
            Self::Kotlin => "Kotlin",
            Self::C => "C",
            Self::Cpp => "C++",
            Self::CSharp => "C#",
            Self::ObjectiveC => "Objective-C",
            Self::Php => "PHP",
            Self::Ruby => "Ruby",
            Self::Dart => "Dart",
            Self::Scala => "Scala",
            Self::Lua => "Lua",
            Self::Elixir => "Elixir",
            Self::Haskell => "Haskell",
            Self::R => "R",
            Self::Zig => "Zig",
            Self::PowerShell => "PowerShell",
            Self::Sql => "SQL",
            Self::GraphQL => "GraphQL",
            Self::Json => "JSON",
            Self::Yaml => "YAML",
            Self::Toml => "TOML",
            Self::Ini => "INI / .env",
            Self::Xml => "XML",
            Self::Html => "HTML",
            Self::Css => "CSS / SCSS",
            Self::Markdown => "Markdown",
            Self::Dockerfile => "Dockerfile",
            Self::Makefile => "Makefile",
            Self::Diff => "Diff",
        }
    }

    /// The info strings that name it, lowercase, the tag first.
    pub fn aliases(self) -> &'static [&'static str] {
        match self {
            Self::Bash => &["bash", "sh", "shell", "zsh", "console", "terminal"],
            Self::JavaScript => &["js", "javascript", "jsx", "mjs", "cjs", "node"],
            Self::TypeScript => &["ts", "typescript", "tsx", "mts"],
            Self::Python => &["py", "python", "python3"],
            Self::Rust => &["rust", "rs"],
            Self::Go => &["go", "golang"],
            Self::Swift => &["swift"],
            Self::Java => &["java"],
            Self::Kotlin => &["kotlin", "kt", "kts"],
            Self::C => &["c", "h"],
            Self::Cpp => &["cpp", "c++", "cc", "cxx", "hpp"],
            Self::CSharp => &["csharp", "cs", "c#", "dotnet"],
            Self::ObjectiveC => &["objectivec", "objc", "objective-c", "mm"],
            Self::Php => &["php"],
            Self::Ruby => &["ruby", "rb"],
            Self::Dart => &["dart", "flutter"],
            Self::Scala => &["scala", "sc"],
            Self::Lua => &["lua"],
            Self::Elixir => &["elixir", "ex", "exs"],
            Self::Haskell => &["haskell", "hs"],
            Self::R => &["r"],
            Self::Zig => &["zig"],
            Self::PowerShell => &["powershell", "ps1", "pwsh"],
            Self::Sql => &["sql", "mysql", "postgres", "postgresql", "sqlite", "plsql", "database"],
            Self::GraphQL => &["graphql", "gql"],
            Self::Json => &["json", "jsonc", "json5"],
            Self::Yaml => &["yaml", "yml"],
            Self::Toml => &["toml"],
            Self::Ini => &["ini", "env", "dotenv", "conf", "properties", "cfg"],
            Self::Xml => &["xml", "svg", "plist", "xsd"],
            Self::Html => &["html", "htm", "xhtml"],
            Self::Css => &["css", "scss", "sass", "less", "style"],
            Self::Markdown => &["markdown", "md"],
            Self::Dockerfile => &["dockerfile", "docker", "containerfile"],
            Self::Makefile => &["makefile", "make", "mk"],
            Self::Diff => &["diff", "patch"],
        }
    }

    /// The language an info string names (its first word, any case): ```` ```ts title="a.ts" ```` is
    /// TypeScript, and a framework's block is in its language (```` ```vue ```` is HTML). `None` for an
    /// empty or unknown one.
    pub fn from_info(info: &str) -> Option<Self> {
        let word = info.split([' ', '\t', ',', '{']).next()?.trim().to_ascii_lowercase();
        let word = word.strip_prefix("language-").unwrap_or(&word);
        Self::ALL
            .into_iter()
            .find(|language| language.aliases().contains(&word))
            .or_else(|| CodeFramework::from_info(info).map(CodeFramework::language))
    }

    /// The languages whose name or an alias starts with `query` (any case), best first: an exact alias,
    /// then a tag prefix, another alias prefix, a name prefix; ties keep menu order. Every one for an empty query.
    pub fn matching(query: &str) -> Vec<Self> {
        let query = query.trim().to_ascii_lowercase();
        let rank = |language: Self| -> Option<u8> {
            let aliases = language.aliases();
            if aliases.contains(&query.as_str()) {
                Some(0)
            } else if aliases[0].starts_with(&query) {
                Some(1)
            } else if aliases.iter().any(|alias| alias.starts_with(&query)) {
                Some(2)
            } else if language.label().to_ascii_lowercase().starts_with(&query) {
                Some(3)
            } else {
                None
            }
        };
        let mut found: Vec<(u8, Self)> =
            Self::ALL.into_iter().filter_map(|language| rank(language).map(|rank| (rank, language))).collect();
        found.sort_by_key(|(rank, _)| *rank);
        found.into_iter().map(|(_, language)| language).collect()
    }
}

#[cfg(test)]
#[path = "code_language_tests.rs"]
mod tests;
