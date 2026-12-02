use std::collections::HashMap;
use std::time::SystemTime;

use anyhow::Result;
use kit_core::catalog::{catalog_override, Loader, Manifest, Tool};
use kit_core::facile::{installed_tool, outdated, KIT_REPO};
use serde_json::json;

use super::drift::Item;
use super::{Ctx, VERSION};

/// `kit update`: refresh the catalog and the latest-release cache, then show what `kit upgrade` would install.
///
/// It installs nothing. Flathub apps and the Nix profile are checked by `kit upgrade` itself.
pub fn run(ctx: &Ctx) -> Result<()> {
    let manifest = refresh_catalog(ctx)?;
    let file = ctx.list()?;
    let tools: Vec<Tool> = file
        .facile
        .iter()
        .filter_map(|n| manifest.get(n).cloned())
        .collect();
    let mut repos = vec![KIT_REPO.to_string()];
    repos.extend(tools.iter().map(|t| t.repo.clone()));
    let backend = ctx.backend()?;
    let latest = backend
        .latest_cache()
        .refresh(&backend.github, &repos, SystemTime::now());
    let mut stale = vec![kit_item(&latest)];
    stale.extend(tools.iter().map(|t| tool_item(ctx, t, &latest)));
    let stale: Vec<Item> = stale.into_iter().flatten().collect();
    if ctx.ui.json() {
        ctx.ui
            .emit(&json!({ "tools": manifest.tools.len(), "outdated": stale }));
        return Ok(());
    }
    report(ctx, &stale);
    Ok(())
}

/// The line that says how many upgrades wait, and which command installs them.
pub fn available(count: usize) -> String {
    match count {
        1 => "1 upgrade available, run `kit upgrade`".to_string(),
        n => format!("{n} upgrades available, run `kit upgrade`"),
    }
}

fn refresh_catalog(ctx: &Ctx) -> Result<Manifest> {
    let local = catalog_override(
        std::env::var_os("KIT_CATALOG"),
        std::env::var_os("FACILE_CATALOG"),
    );
    if local.is_some() {
        return ctx.catalog();
    }
    match Loader::from_env()?.refresh() {
        Ok(manifest) => {
            ctx.ui.success(&format!(
                "Catalog refreshed, {} tools",
                manifest.tools.len()
            ));
            Ok(manifest)
        }
        Err(e) => {
            ctx.ui.warn(&format!(
                "cannot refresh the catalog, using the cached copy: {e}"
            ));
            ctx.catalog()
        }
    }
}

fn newest(latest: &HashMap<String, String>, repo: &str) -> String {
    let tag = latest.get(repo).map(|t| t.trim_start_matches('v'));
    tag.unwrap_or_default().to_string()
}

fn kit_item(latest: &HashMap<String, String>) -> Option<Item> {
    let tag = newest(latest, KIT_REPO);
    outdated(VERSION, &tag).then(|| Item {
        source: "facile",
        id: "kit".into(),
        version: VERSION.into(),
        latest: tag,
    })
}

fn tool_item(ctx: &Ctx, tool: &Tool, latest: &HashMap<String, String>) -> Option<Item> {
    let have = installed_tool(tool, &ctx.bin_dir)?;
    let tag = newest(latest, &tool.repo);
    outdated(&have.version, &tag).then(|| Item {
        source: "facile",
        id: tool.name.clone(),
        version: have.version,
        latest: tag,
    })
}

fn report(ctx: &Ctx, stale: &[Item]) {
    for item in stale {
        ctx.ui.out(&format!(
            "~ {}:{}  {} → {}",
            item.source, item.id, item.version, item.latest
        ));
    }
    match stale.len() {
        0 => ctx.ui.success("Every listed Facile tool is up to date"),
        n => ctx.ui.out(&ctx.ui.dim(&available(n))),
    }
}
