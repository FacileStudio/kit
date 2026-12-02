use std::collections::HashMap;

use serde::Deserialize;

use super::forge::Forge;
use super::version::outdated;
use super::FacileError;

const PAGE: usize = 50;

#[derive(Deserialize)]
struct Release {
    #[serde(default)]
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
}

impl Forge {
    /// The newest published release tag of `owner/repo`, by version order.
    ///
    /// The forge's own `releases/latest` orders by date, and releases imported from GitHub all carry
    /// the same date, so it can name an old tag. Comparing versions does not. A server error is retried once.
    pub fn latest_tag(&self, repo: &str) -> Result<String, FacileError> {
        let releases = match self.releases(repo) {
            Err(e) if server_error(&e) => self.releases(repo)?,
            other => other?,
        };
        newest(&releases).ok_or_else(|| {
            FacileError::NoRelease(format!(
                "{repo} has no published release on the forge: check that the repository is public \
                 and has a release published"
            ))
        })
    }

    /// Every repo mapped to its latest tag, resolved in parallel. A failed lookup maps to an empty tag.
    pub fn latest(&self, repos: &[String]) -> HashMap<String, String> {
        std::thread::scope(|scope| {
            let handles: Vec<_> = repos
                .iter()
                .map(|repo| scope.spawn(move || self.latest_tag(repo).unwrap_or_default()))
                .collect();
            repos
                .iter()
                .zip(handles)
                .map(|(repo, h)| (repo.clone(), h.join().unwrap_or_default()))
                .collect()
        })
    }

    fn releases(&self, repo: &str) -> Result<Vec<Release>, FacileError> {
        let url = format!("{}/api/v1/repos/{repo}/releases?limit={PAGE}", self.web);
        let body = self.net.get(&url, &self.api_headers())?;
        serde_json::from_slice(&body)
            .map_err(|e| FacileError::Download(format!("cannot read the releases of {repo}: {e}")))
    }
}

fn server_error(e: &FacileError) -> bool {
    matches!(e, FacileError::Http(h) if h.code().is_some_and(|c| c >= 500))
}

fn newest(releases: &[Release]) -> Option<String> {
    releases
        .iter()
        .filter(|r| !r.draft && !r.prerelease && !r.tag_name.is_empty())
        .map(|r| r.tag_name.clone())
        .reduce(|best, tag| {
            let (b, t) = (best.trim_start_matches('v'), tag.trim_start_matches('v'));
            if outdated(b, t) {
                tag
            } else {
                best
            }
        })
}
