//! Recognize a single browser address in the main launcher. Validate it
//! locally without rewriting its path, query string or fragment.
use url::{Host, Url};

pub(super) fn web_link(input: &str) -> Option<String> {
    let text = input.trim();
    if !text.contains(['.', ':']) || text.contains(|c: char| c.is_whitespace() || c.is_control() || c == '\\') {
        return None;
    }
    if let Some((scheme, rest)) = text.split_once("://")
        && (scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http"))
    {
        // The URL parser recovers from an extra slash after the scheme.
        // Require an actual authority before handing the original to macOS.
        if rest.starts_with('/') || !Url::parse(text).ok()?.has_host() {
            return None;
        }
        return Some(text.to_owned());
    }

    // Without a scheme, be conservative: names such as Cargo.toml, README.md
    // and main.rs are file queries. A path, port, www or common web suffix
    // makes a dotted host a much stronger signal.
    let authority = text.split(['/', '?', '#']).next()?;
    if authority.is_empty() || authority.contains('@') || (!authority.contains('.') && !authority.contains(':')) {
        return None;
    }
    let candidate = format!("https://{text}");
    let parsed = Url::parse(&candidate).ok()?;
    let host = match parsed.host()? {
        Host::Domain("localhost") | Host::Ipv6(_) => return Some(format!("http://{text}")),
        Host::Ipv4(address) => {
            // URL parsing also interprets decimals and abbreviated numbers
            // as IPv4. Keep those available to the calculator.
            let host = authority.split(':').next()?;
            if host != address.to_string() {
                return None;
            }
            return Some(if address.is_loopback() || address.is_private() {
                format!("http://{text}")
            } else {
                candidate
            });
        }
        Host::Domain(host) => host,
    };
    let (_, suffix) = host.rsplit_once('.')?;
    if suffix.len() < 2 || host.split('.').any(str::is_empty) {
        return None;
    }
    let looks_like_link = authority.len() < text.len()
        || authority.contains(':')
        || host.starts_with("www.")
        || matches!(
            suffix,
            "com" | "org" | "net" | "vn" | "io" | "dev" | "ai" | "co" | "edu" | "gov"
        );
    looks_like_link.then_some(candidate)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CommandLanguage, SearchEngine, SearchHit};

    #[test]
    fn links_are_opened_verbatim_instead_of_becoming_search_terms() {
        let engine = SearchEngine::new(Vec::new());
        for url in [
            "https://example.com/docs/42?item=1&item=2#details",
            "https://www.google.com/search?q=caf%C3%A9+%26+tea&lang=vi",
            "https://example.com/p%2Fq?q=a%20b&next=https%3A%2F%2Ftest.dev%2F#part",
            "https://example.org/@user/video/42?t=31",
            "https://example.com/bài-viết#nội-dung",
            "http://localhost:5173/page?open=yes",
            "HTTPS://Example.com/a/B",
        ] {
            let hits = engine.search(&format!("  {url}\n"), 50, CommandLanguage::Vi);
            assert_eq!(hits, [SearchHit::OpenUrl(url.to_owned())]);
        }
    }

    #[test]
    fn recognizes_addresses_without_a_scheme() {
        for (input, expected) in [
            ("www.example.com", "https://www.example.com"),
            ("example.vn", "https://example.vn"),
            (
                "docs.example.tech/path?x=1#top",
                "https://docs.example.tech/path?x=1#top",
            ),
            ("localhost:3000/posts/1", "http://localhost:3000/posts/1"),
            ("127.0.0.1:8080/a", "http://127.0.0.1:8080/a"),
            ("[::1]:8080/a", "http://[::1]:8080/a"),
        ] {
            assert_eq!(web_link(input).as_deref(), Some(expected), "{input}");
        }
    }

    #[test]
    fn file_names_math_and_other_schemes_are_not_opened_as_links() {
        for query in [
            "phở bò",
            "README.md",
            "Cargo.toml",
            "main.rs",
            "/tmp/test.txt",
            "0.5",
            "1.2+3",
            "user@example.com",
            "search https://example.com",
            "https://example.com more",
            "https://",
            "http:///no-host",
            "https://bad:99999/a",
            "ftp://example.com",
            "file:///tmp/notes",
            "javascript:alert(1)",
            "mailto:person@example.com",
        ] {
            assert_eq!(web_link(query), None, "{query}");
        }
    }

    #[test]
    fn links_respect_scopes_and_result_limit() {
        let engine = SearchEngine::new(Vec::new());
        let url = "https://example.com/test";
        assert!(engine.search(url, 0, CommandLanguage::En).is_empty());
        assert_eq!(
            engine.search(url, 1, CommandLanguage::En),
            [SearchHit::OpenUrl(url.into())]
        );
        assert!(
            engine
                .search(&format!("@app {url}"), 50, CommandLanguage::En)
                .is_empty()
        );
    }
}
