//! The languages the "/" menu offers a fenced code block for.

/// A language for a code block: `/rust` inserts a ```` ```rust ```` fence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeLanguage {
    Bash,
    JavaScript,
    TypeScript,
    Python,
    Rust,
    Go,
    Swift,
    Java,
    Json,
    Yaml,
    Sql,
    Html,
    Css,
}

impl CodeLanguage {
    pub const ALL: [CodeLanguage; 13] = [
        Self::Bash,
        Self::JavaScript,
        Self::TypeScript,
        Self::Python,
        Self::Rust,
        Self::Go,
        Self::Swift,
        Self::Java,
        Self::Json,
        Self::Yaml,
        Self::Sql,
        Self::Html,
        Self::Css,
    ];

    /// The info string after the opening fence.
    pub fn tag(self) -> &'static str {
        match self {
            Self::Bash => "bash",
            Self::JavaScript => "javascript",
            Self::TypeScript => "typescript",
            Self::Python => "python",
            Self::Rust => "rust",
            Self::Go => "go",
            Self::Swift => "swift",
            Self::Java => "java",
            Self::Json => "json",
            Self::Yaml => "yaml",
            Self::Sql => "sql",
            Self::Html => "html",
            Self::Css => "css",
        }
    }

    /// Its name, as the menu shows it (the same in every language).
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
            Self::Json => "JSON",
            Self::Yaml => "YAML",
            Self::Sql => "SQL",
            Self::Html => "HTML",
            Self::Css => "CSS",
        }
    }

    /// What finds it after a "/": the short name first; every one also answers to "code".
    pub(super) fn keywords(self) -> &'static [&'static str] {
        match self {
            Self::Bash => &["bash", "sh", "shell", "zsh", "terminal", "code"],
            Self::JavaScript => &["js", "javascript", "code"],
            Self::TypeScript => &["ts", "typescript", "code"],
            Self::Python => &["py", "python", "code"],
            Self::Rust => &["rust", "rs", "code"],
            Self::Go => &["go", "golang", "code"],
            Self::Swift => &["swift", "code"],
            Self::Java => &["java", "code"],
            Self::Json => &["json", "code"],
            Self::Yaml => &["yaml", "yml", "code"],
            Self::Sql => &["sql", "database", "code"],
            Self::Html => &["html", "code"],
            Self::Css => &["css", "style", "code"],
        }
    }
}
