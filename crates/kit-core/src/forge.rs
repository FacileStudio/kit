//! The one forge kit talks to: catalog, releases, source clones and skills all come from it.

/// The Facile Forgejo instance.
pub const FORGE_URL: &str = "https://forge.facile.studio";

/// The URL of `file` on `branch` of `owner/repo`, as plain text.
pub fn raw_url(repo: &str, branch: &str, file: &str) -> String {
    format!("{FORGE_URL}/{repo}/raw/branch/{branch}/{file}")
}

/// The URL `git clone` takes for `owner/repo`.
pub fn clone_url(repo: &str) -> String {
    format!("{FORGE_URL}/{repo}.git")
}
