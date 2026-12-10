//! Frameworks a code block can be written for: a block's info string names one after its language
//! (```` ```py django ````) or through the language alias itself (```` ```tsx ```` is React, ```` ```vue ````
//! Vue). The language still decides the colours (GitHub reads only the first word); the framework adds
//! its own words to completion.

use super::CodeLanguage;
use super::code_framework_words as words;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CodeFramework {
    React,
    NextJs,
    Vue,
    Svelte,
    Angular,
    Express,
    NestJs,
    Django,
    Flask,
    FastApi,
    Laravel,
    Rails,
    SpringBoot,
    Flutter,
    SwiftUi,
}

impl CodeFramework {
    pub const ALL: [CodeFramework; 15] = [
        Self::React,
        Self::NextJs,
        Self::Vue,
        Self::Svelte,
        Self::Angular,
        Self::Express,
        Self::NestJs,
        Self::Django,
        Self::Flask,
        Self::FastApi,
        Self::Laravel,
        Self::Rails,
        Self::SpringBoot,
        Self::Flutter,
        Self::SwiftUi,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::React => "React",
            Self::NextJs => "Next.js",
            Self::Vue => "Vue",
            Self::Svelte => "Svelte",
            Self::Angular => "Angular",
            Self::Express => "Express",
            Self::NestJs => "NestJS",
            Self::Django => "Django",
            Self::Flask => "Flask",
            Self::FastApi => "FastAPI",
            Self::Laravel => "Laravel",
            Self::Rails => "Ruby on Rails",
            Self::SpringBoot => "Spring Boot",
            Self::Flutter => "Flutter",
            Self::SwiftUi => "SwiftUI",
        }
    }

    /// The names that find it, lowercase, the main one first.
    pub fn aliases(self) -> &'static [&'static str] {
        match self {
            Self::React => &["react", "reactjs"],
            Self::NextJs => &["nextjs", "next", "next.js"],
            Self::Vue => &["vue", "vuejs", "nuxt"],
            Self::Svelte => &["svelte", "sveltekit"],
            Self::Angular => &["angular", "ng"],
            Self::Express => &["express", "expressjs"],
            Self::NestJs => &["nestjs", "nest"],
            Self::Django => &["django"],
            Self::Flask => &["flask"],
            Self::FastApi => &["fastapi"],
            Self::Laravel => &["laravel", "blade"],
            Self::Rails => &["rails", "ror"],
            Self::SpringBoot => &["spring", "springboot", "spring-boot"],
            Self::Flutter => &["flutter"],
            Self::SwiftUi => &["swiftui"],
        }
    }

    /// The language its code is written in.
    pub fn language(self) -> CodeLanguage {
        match self {
            Self::React | Self::NextJs | Self::Angular | Self::NestJs => CodeLanguage::TypeScript,
            Self::Express => CodeLanguage::JavaScript,
            Self::Vue | Self::Svelte => CodeLanguage::Html,
            Self::Django | Self::Flask | Self::FastApi => CodeLanguage::Python,
            Self::Laravel => CodeLanguage::Php,
            Self::Rails => CodeLanguage::Ruby,
            Self::SpringBoot => CodeLanguage::Java,
            Self::Flutter => CodeLanguage::Dart,
            Self::SwiftUi => CodeLanguage::Swift,
        }
    }

    /// The info string a new block for it gets: the language first, so every Markdown tool colours it.
    pub fn info(self) -> String {
        match self {
            Self::React => "tsx".to_owned(),
            Self::Vue => "vue".to_owned(),
            Self::Svelte => "svelte".to_owned(),
            framework => format!("{} {}", framework.language().tag(), framework.aliases()[0]),
        }
    }

    /// The framework an info string names: a word after the language, or a language alias that implies
    /// one (`tsx`, `jsx`, `vue`, `svelte`).
    pub fn from_info(info: &str) -> Option<Self> {
        let mut words = info.split([' ', '\t', ',']).filter(|word| !word.is_empty()).map(str::to_ascii_lowercase);
        let first = words.next()?;
        let implied = match first.as_str() {
            "tsx" | "jsx" => Some(Self::React),
            "vue" => Some(Self::Vue),
            "svelte" => Some(Self::Svelte),
            _ => None,
        };
        let named = |word: &str| Self::ALL.into_iter().find(|framework| framework.aliases().contains(&word));
        words.find_map(|word| named(&word)).or(implied).or_else(|| named(&first))
    }

    /// The frameworks whose name or an alias starts with `query` (any case), best first; every one for
    /// an empty query.
    pub fn matching(query: &str) -> Vec<Self> {
        let query = query.trim().to_ascii_lowercase();
        let rank = |framework: Self| -> Option<u8> {
            let aliases = framework.aliases();
            if aliases.contains(&query.as_str()) {
                Some(0)
            } else if aliases.iter().any(|alias| alias.starts_with(&query)) {
                Some(1)
            } else {
                framework.label().to_ascii_lowercase().starts_with(&query).then_some(2)
            }
        };
        let mut found: Vec<(u8, Self)> =
            Self::ALL.into_iter().filter_map(|framework| rank(framework).map(|rank| (rank, framework))).collect();
        found.sort_by_key(|(rank, _)| *rank);
        found.into_iter().map(|(_, framework)| framework).collect()
    }

    /// Its API words that completion offers: hooks, decorators, helpers.
    pub(crate) fn words(self) -> &'static [&'static str] {
        match self {
            Self::React => words::REACT,
            Self::NextJs => words::NEXT_JS,
            Self::Vue => words::VUE,
            Self::Svelte => words::SVELTE,
            Self::Angular => words::ANGULAR,
            Self::Express => words::EXPRESS,
            Self::NestJs => words::NEST_JS,
            Self::Django => words::DJANGO,
            Self::Flask => words::FLASK,
            Self::FastApi => words::FAST_API,
            Self::Laravel => words::LARAVEL,
            Self::Rails => words::RAILS,
            Self::SpringBoot => words::SPRING_BOOT,
            Self::Flutter => words::FLUTTER,
            Self::SwiftUi => words::SWIFT_UI,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_strings_name_frameworks() {
        assert_eq!(CodeFramework::from_info("tsx"), Some(CodeFramework::React));
        assert_eq!(CodeFramework::from_info("py django"), Some(CodeFramework::Django));
        assert_eq!(CodeFramework::from_info("ts nextjs"), Some(CodeFramework::NextJs));
        assert_eq!(CodeFramework::from_info("vue"), Some(CodeFramework::Vue));
        assert_eq!(CodeFramework::from_info("ts"), None);
        assert_eq!(CodeFramework::from_info(""), None);
    }

    #[test]
    fn every_framework_round_trips_and_its_language_is_read() {
        for framework in CodeFramework::ALL {
            let info = framework.info();
            assert_eq!(CodeFramework::from_info(&info), Some(framework), "{info}");
            assert_eq!(CodeLanguage::from_info(&info), Some(framework.language()), "{info}");
            assert!(!framework.words().is_empty());
        }
    }

    #[test]
    fn matching_finds_by_prefix() {
        assert_eq!(CodeFramework::matching("re")[0], CodeFramework::React);
        assert_eq!(CodeFramework::matching("dj"), [CodeFramework::Django]);
        assert_eq!(CodeFramework::matching("").len(), CodeFramework::ALL.len());
    }
}
