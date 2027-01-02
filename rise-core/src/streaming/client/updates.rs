//! Whether there is a newer version of the app.

use serde::{Deserialize, Serialize};

use super::net::Request;
use super::Client;
use crate::files::{version_numbers, version_stage, Stage};

const RELEASES: &str =
    "https://api.github.com/repos/raynedotstudio/rise-player-windows/releases?per_page=20";

/// A version of the app, and the page to get it from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub version: String,
    pub page_url: String,
}

#[derive(Deserialize)]
struct Listed {
    tag_name: String,
    html_url: String,
    draft: bool,
    prerelease: bool,
}

fn is_early(version: &str) -> bool {
    version_stage(version).is_some_and(|stage| stage != Stage::Release)
}

/// The newest release after `current`. Who has a finished version is only told of finished ones. The version
/// says which those are, as GitHub has previews as full releases.
fn newest(releases: &[u8], current: &str) -> Option<Release> {
    let releases: Vec<Listed> = serde_json::from_slice(releases).ok()?;
    let old = version_numbers(current)?;
    let takes_early = is_early(current);
    releases
        .into_iter()
        .filter(|release| !release.draft && (takes_early || !release.prerelease))
        .filter(|release| release.html_url.starts_with("https://github.com/"))
        .filter_map(|release| {
            let version = release.tag_name.trim_start_matches(['v', 'V']).to_owned();
            if !takes_early && is_early(&version) {
                return None;
            }
            let numbers = version_numbers(&version).filter(|new| *new > old)?;
            let page_url = release.html_url;
            Some((numbers, Release { version, page_url }))
        })
        .max_by_key(|(numbers, _)| *numbers)
        .map(|(_, release)| release)
}

impl Client {
    /// The newest release when it is newer than `current`; `None` too when nobody could be asked.
    pub async fn newer_release(&self, current: &str) -> Option<Release> {
        let mut request = Request::get(RELEASES)
            .header("User-Agent", "RiseMediaPlayer")
            .header("Accept", "application/vnd.github+json")
            .at_most(4 * 1024 * 1024);
        request.is_extra = true;
        newest(&self.net.public(request).await?, current)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(tag: &str, draft: bool, prerelease: bool) -> serde_json::Value {
        serde_json::json!({ "tag_name": tag, "html_url": format!("https://github.com/r/{tag}"),
            "draft": draft, "prerelease": prerelease, "assets": [] })
    }

    fn found(releases: &[serde_json::Value], current: &str) -> Option<String> {
        let json = serde_json::to_vec(releases).expect("JSON");
        newest(&json, current).map(|release| release.version)
    }

    #[test]
    fn who_has_an_early_version_hears_of_all() {
        let releases = [
            listed("v27.2.301", true, false),
            listed("v27.1.202", false, true),
            listed("v27.1.201", false, false),
        ];
        assert_eq!(found(&releases, "27.1.201.0").as_deref(), Some("27.1.202"));
        assert_eq!(found(&releases, "27.1.101.0").as_deref(), Some("27.1.202"));
        assert_eq!(found(&releases, "27.1.202.0"), None);
        let finished = [
            listed("v27.1.202", false, true),
            listed("v27.1.300", false, false),
        ];
        assert_eq!(found(&finished, "27.1.202.0").as_deref(), Some("27.1.300"));
    }

    #[test]
    fn who_has_a_finished_version_only_hears_of_those() {
        let releases = [
            listed("v27.2.201", false, false),
            listed("v27.2.101", false, true),
            listed("v27.1.301", false, false),
            listed("v27.1.300", false, false),
        ];
        assert_eq!(found(&releases, "27.1.300.0").as_deref(), Some("27.1.301"));
        assert_eq!(found(&releases, "27.1.301.0"), None);
        // Betas were numbered in another way.
        assert_eq!(found(&releases, "0.2.4.0").as_deref(), Some("27.1.301"));
    }

    #[test]
    fn what_is_not_a_release_is_passed_over() {
        let mut elsewhere = listed("v27.1.301", false, false);
        elsewhere["html_url"] = "https://example.com/".into();
        let releases = [elsewhere, listed("v0.2.0.0-beta", false, false)];
        assert_eq!(found(&releases, "27.1.300.0"), None);
        assert_eq!(newest(b"{}", "27.1.300.0"), None);
    }
}
