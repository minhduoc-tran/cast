//! The newest Cast on GitHub Releases: which version it is, where its
//! Apple Silicon zip is, and whether it is newer than the running one.

use serde::Deserialize;

/// Releases of this repository; `latest` skips drafts and pre-releases.
const LATEST_RELEASE_URL: &str = "https://api.github.com/repos/minhduoc-tran/cast/releases/latest";
/// Assets are only taken from this repository's own downloads.
const DOWNLOAD_PREFIX: &str = "https://github.com/minhduoc-tran/cast/releases/download/";

/// A published release with a zip this Mac can install.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppRelease {
    /// Without the tag's `v`: `0.1.27`.
    pub version: String,
    /// `Cast-0.1.27-arm64.zip` (Cast.app, signed, made by `ditto`).
    pub zip_url: String,
    /// The release's page, for its notes.
    pub page_url: String,
    pub notes: String,
    pub size: u64,
}

#[derive(Deserialize)]
struct ReleaseJson {
    tag_name: String,
    body: Option<String>,
    #[serde(default)]
    assets: Vec<AssetJson>,
}

#[derive(Deserialize)]
struct AssetJson {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

/// Asks GitHub for the latest release. Blocking; a few seconds at most.
pub fn fetch_latest_release() -> Result<AppRelease, String> {
    let body = crate::command::run(
        "/usr/bin/curl",
        &[
            "--silent",
            "--show-error",
            "--fail",
            "--location",
            "--max-time",
            "15",
            "--header",
            "Accept: application/vnd.github+json",
            LATEST_RELEASE_URL,
        ],
    )
    .map_err(|error| format!("network error: {error}"))?;
    parse_latest_release(&body)
}

/// The release in GitHub's JSON, if it has this Mac's zip.
pub(crate) fn parse_latest_release(json: &str) -> Result<AppRelease, String> {
    let release: ReleaseJson =
        serde_json::from_str(json).map_err(|error| format!("unexpected release data: {error}"))?;
    let version = release.tag_name.trim().trim_start_matches('v').to_owned();
    if parse_version(&version).is_none() {
        return Err(format!("unexpected release tag {:?}", release.tag_name));
    }
    let zip_name = format!("Cast-{version}-arm64.zip");
    let asset = release
        .assets
        .into_iter()
        .find(|asset| asset.name == zip_name)
        .filter(|asset| asset.browser_download_url.starts_with(DOWNLOAD_PREFIX))
        .ok_or_else(|| format!("release {version} has no {zip_name}"))?;
    Ok(AppRelease {
        page_url: format!("https://github.com/minhduoc-tran/cast/releases/tag/{}", release.tag_name.trim()),
        version,
        zip_url: asset.browser_download_url,
        size: asset.size,
        notes: release.body.unwrap_or_default(),
    })
}

/// `1.2.10` > `1.2.9`; a version that isn't plain numbers is never newer.
pub fn is_newer_version(candidate: &str, current: &str) -> bool {
    match (parse_version(candidate), parse_version(current)) {
        (Some(candidate), Some(current)) => candidate > current,
        _ => false,
    }
}

/// `0.1.26` → `[0, 1, 26]`, padded to three parts so `0.2` equals `0.2.0`.
fn parse_version(version: &str) -> Option<Vec<u64>> {
    let mut parts = version.split('.').map(|part| part.parse::<u64>().ok()).collect::<Option<Vec<_>>>()?;
    if parts.is_empty() || parts.len() > 4 {
        return None;
    }
    parts.resize(parts.len().max(3), 0);
    Some(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_by_number() {
        assert!(is_newer_version("0.1.27", "0.1.26"));
        assert!(is_newer_version("0.1.10", "0.1.9"));
        assert!(is_newer_version("1.0.0", "0.99.99"));
        assert!(is_newer_version("0.2", "0.1.26"));
        assert!(!is_newer_version("0.1.26", "0.1.26"));
        assert!(!is_newer_version("0.2", "0.2.0"));
        assert!(!is_newer_version("0.1.25", "0.1.26"));
    }

    #[test]
    fn odd_versions_are_never_newer() {
        assert!(!is_newer_version("0.1.27-beta", "0.1.26"));
        assert!(!is_newer_version("", "0.1.26"));
        assert!(!is_newer_version("latest", "0.1.26"));
        assert!(!is_newer_version("0.1.27", "dev"));
    }

    #[test]
    fn reads_the_zip_of_the_release() {
        let json = r#"{"tag_name":"v0.1.27","html_url":"https://github.com/minhduoc-tran/cast/releases/tag/v0.1.27",
            "body":"- Fixed search","assets":[{"name":"notes.txt","browser_download_url":"https://github.com/minhduoc-tran/cast/releases/download/v0.1.27/notes.txt"},
            {"name":"Cast-0.1.27-arm64.zip","size":8910,"browser_download_url":"https://github.com/minhduoc-tran/cast/releases/download/v0.1.27/Cast-0.1.27-arm64.zip"}]}"#;
        let release = parse_latest_release(json).unwrap();
        assert_eq!(release.version, "0.1.27");
        assert_eq!(release.notes, "- Fixed search");
        assert_eq!(release.size, 8910);
        let legacy =
            parse_latest_release(&json.replace(r#""body":"- Fixed search","#, "").replace(r#""size":8910,"#, ""))
                .unwrap();
        assert!(legacy.notes.is_empty());
        assert_eq!(legacy.size, 0);
        assert!(release.zip_url.ends_with("/v0.1.27/Cast-0.1.27-arm64.zip"));
        assert!(release.page_url.ends_with("/tag/v0.1.27"));
    }

    #[test]
    fn refuses_a_release_without_our_zip() {
        let missing = r#"{"tag_name":"v0.1.27","html_url":"x","assets":[]}"#;
        assert!(parse_latest_release(missing).is_err());
        let elsewhere = r#"{"tag_name":"v0.1.27","html_url":"x","assets":[{"name":"Cast-0.1.27-arm64.zip","browser_download_url":"https://example.com/Cast-0.1.27-arm64.zip"}]}"#;
        assert!(parse_latest_release(elsewhere).is_err());
        let bad_tag = r#"{"tag_name":"nightly","html_url":"x","assets":[]}"#;
        assert!(parse_latest_release(bad_tag).is_err());
    }
}
