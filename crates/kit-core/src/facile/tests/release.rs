use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use super::super::runlog::ignore_repo_mise;
use super::{forge, list_path, releases};

#[test]
fn release_asset_retries_server_errors_then_gives_up() {
    let (fg, calls) = forge(|_, _, _| (504, Vec::new()));
    assert!(fg.release_asset("o/tool", "v1.0.0", "tool.tar.gz").is_err());
    assert_eq!(calls.lock().unwrap().len(), 3, "three download attempts");
}

#[test]
fn release_asset_does_not_retry_a_missing_asset() {
    let (fg, calls) = forge(|_, _, _| (404, Vec::new()));
    assert!(fg.release_asset("o/tool", "v1.0.0", "tool.tar.gz").is_err());
    assert_eq!(calls.lock().unwrap().len(), 1, "a 404 must not be retried");
}

#[test]
fn latest_tag_picks_the_highest_version_not_the_newest_date() {
    let (fg, _) = forge(|_, path, _| match path {
        p if p == list_path("o/tool") => (200, releases(&["v0.58.1", "v3.66.1", "v3.9.0"])),
        _ => (404, Vec::new()),
    });
    assert_eq!(fg.latest_tag("o/tool").unwrap(), "v3.66.1");
}

#[test]
fn latest_tag_skips_drafts_and_prereleases() {
    let (fg, _) = forge(|_, path, _| match path {
        p if p == list_path("o/tool") => (
            200,
            br#"[{"tag_name":"v2.0.0","draft":true},{"tag_name":"v1.5.0-rc.1","prerelease":true},
                {"tag_name":"v1.4.0"}]"#
                .to_vec(),
        ),
        _ => (404, Vec::new()),
    });
    assert_eq!(fg.latest_tag("o/tool").unwrap(), "v1.4.0");
}

#[test]
fn latest_tag_retries_a_server_error_and_names_a_missing_release() {
    let tries = Arc::new(AtomicUsize::new(0));
    let seen = tries.clone();
    let (fg, _) = forge(move |_, path, _| match path {
        p if p == list_path("o/tool") && seen.fetch_add(1, Ordering::SeqCst) == 0 => {
            (502, Vec::new())
        }
        p if p == list_path("o/tool") => (200, releases(&["v1.4.0"])),
        p if p == list_path("o/none") => (200, b"[]".to_vec()),
        _ => (404, Vec::new()),
    });
    assert_eq!(fg.latest_tag("o/tool").unwrap(), "v1.4.0");
    let err = fg.latest_tag("o/none").unwrap_err().to_string();
    assert!(
        err.contains("public") && err.contains("release"),
        "got {err}"
    );
}

#[test]
fn ignore_repo_mise_adds_the_checkout() {
    let env = ignore_repo_mise(Some("/already".into()), Path::new("/work/src"));
    assert_eq!(env, std::ffi::OsString::from("/already:/work/src"));
    assert_eq!(
        ignore_repo_mise(None, Path::new("/work/src")),
        std::ffi::OsString::from("/work/src")
    );
}

#[test]
fn api_headers_send_the_token_only_when_present() {
    let (fg, _) = forge(|_, _, _| (404, Vec::new()));
    assert!(!fg.api_headers().iter().any(|(k, _)| *k == "Authorization"));
    let mut fg = fg;
    fg = super::super::Forge::new(fg.net, Box::new(|| "t0k".to_string()));
    assert!(fg
        .api_headers()
        .contains(&("Authorization", "token t0k".to_string())));
}

#[test]
fn latest_resolves_tags_concurrently() {
    let (fg, _) = forge(|_, path, _| match path {
        p if p == list_path("FacileStudio/filet") => (200, releases(&["v1.2.3"])),
        p if p == list_path("FacileStudio/sonar") => (200, releases(&["v0.10.0"])),
        _ => (404, Vec::new()),
    });
    let got = fg.latest(&["FacileStudio/filet".into(), "FacileStudio/sonar".into()]);
    assert_eq!(got["FacileStudio/filet"], "v1.2.3");
    assert_eq!(got["FacileStudio/sonar"], "v0.10.0");
    assert_eq!(got.len(), 2);
}

#[test]
fn latest_handles_an_empty_repo_list() {
    let hits = Arc::new(AtomicUsize::new(0));
    let seen = hits.clone();
    let (fg, _) = forge(move |_, _, _| {
        seen.fetch_add(1, Ordering::SeqCst);
        (404, Vec::new())
    });
    assert!(fg.latest(&[]).is_empty());
    assert_eq!(hits.load(Ordering::SeqCst), 0);
}
