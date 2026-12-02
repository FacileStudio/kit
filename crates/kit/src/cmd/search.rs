use anyhow::Result;
use kit_core::catalog::Manifest;
use kit_core::facile::installed_tool;
use kit_core::flathub::Flatpak;
use kit_core::listfile::Source;
use kit_core::nix::{Nix, State as NixState};
use kit_core::paths;
use serde::Serialize;
use serde_json::json;

use super::backends::{self, hint_for};
use super::Ctx;
use crate::ui::style::Tone;
use crate::ui::Failure;

/// One package that matches the query.
#[derive(Debug, Clone, Serialize)]
pub struct Hit {
    /// The backend name.
    pub source: &'static str,
    /// The ID `kit add` takes after `source:`.
    pub id: String,
    /// What the package is, when the backend says.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub summary: String,
    /// Whether it is on this machine.
    pub installed: bool,
}

/// `kit search`: the Facile catalog by name and summary, Flathub by its own search, nixpkgs by exact attribute.
pub fn run(ctx: &Ctx, args: &crate::cli::SearchArgs) -> Result<()> {
    let query = args.query.join(" ");
    let mut hits = facile(ctx, &ctx.catalog()?, &query);
    let mut skipped = Vec::new();
    match backends::flatpak() {
        Some(flatpak) => hits.extend(flathub(ctx, &flatpak, &query)),
        None => skipped.push(Source::Flathub),
    }
    match backends::nix()? {
        Some(nix) => hits.extend(nix_hit(ctx, &nix, &query)),
        None => skipped.push(Source::Nix),
    }
    if hits.is_empty() {
        let hints = skipped
            .iter()
            .map(|s| format!("{s} was not searched: {}", hint_for(*s)))
            .collect();
        return Err(Failure::new(format!("nothing matches `{query}`"), hints).into());
    }
    if ctx.ui.json() {
        let names: Vec<&str> = skipped.iter().map(|s| s.as_str()).collect();
        ctx.ui
            .emit(&json!({ "query": query, "results": hits, "skipped": names }));
    } else {
        render(ctx, &hits);
    }
    Ok(())
}

fn facile(ctx: &Ctx, manifest: &Manifest, query: &str) -> Vec<Hit> {
    let needle = query.to_lowercase();
    let matches = |text: &str| text.to_lowercase().contains(&needle);
    manifest
        .tools
        .iter()
        .filter(|t| matches(&t.name) || matches(&t.summary))
        .map(|t| Hit {
            source: Source::Facile.as_str(),
            id: t.name.clone(),
            summary: t.summary.clone(),
            installed: installed_tool(t, &ctx.bin_dir).is_some(),
        })
        .collect()
}

fn flathub(ctx: &Ctx, flatpak: &Flatpak, query: &str) -> Vec<Hit> {
    let found = flatpak.ensure_remote().and_then(|()| flatpak.search(query));
    let found = match found {
        Ok(found) => found,
        Err(e) => {
            ctx.ui.warn(&format!("cannot search Flathub: {e}"));
            return Vec::new();
        }
    };
    let have = flatpak.list_installed().unwrap_or_default();
    found
        .into_iter()
        .map(|(id, name)| Hit {
            source: Source::Flathub.as_str(),
            installed: have.contains(&id),
            id,
            summary: name,
        })
        .collect()
}

fn nix_hit(ctx: &Ctx, nix: &Nix, query: &str) -> Option<Hit> {
    match nix.exists(query) {
        Ok(true) => Some(Hit {
            source: Source::Nix.as_str(),
            id: query.to_string(),
            summary: String::new(),
            installed: nix_installed(query),
        }),
        Ok(false) => None,
        Err(e) => {
            ctx.ui.debug(&format!("nixpkgs not searched: {e}"));
            None
        }
    }
}

fn nix_installed(attr: &str) -> bool {
    let Ok(dir) = paths::state_dir() else {
        return false;
    };
    let recorded = NixState::load(&dir).ok().flatten();
    recorded.is_some_and(|s| !s.stale && s.attrs.iter().any(|a| a == attr))
}

fn render(ctx: &Ctx, hits: &[Hit]) {
    let width = hits.iter().map(|h| h.id.len()).max().unwrap_or(0);
    for source in Source::ALL {
        let rows: Vec<&Hit> = hits
            .iter()
            .filter(|h| h.source == source.as_str())
            .collect();
        if rows.is_empty() {
            continue;
        }
        ctx.ui.out(&ctx.ui.tint(Tone::Accent, source.as_str()));
        for hit in rows {
            let mark = if hit.installed {
                ctx.ui.tint(Tone::Good, "  installed")
            } else {
                String::new()
            };
            let line = format!("  {:<width$}  {}{mark}", hit.id, ctx.ui.dim(&hit.summary));
            ctx.ui.out(line.trim_end());
        }
    }
    ctx.ui
        .out(&ctx.ui.dim("run `kit add <source>:<id>` to install one"));
}
