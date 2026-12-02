use anyhow::Result;
use kit_core::catalog::Manifest;
use kit_core::facile::{SelfOptions, UpdateOptions};
use kit_core::listfile::Source;
use serde_json::json;

use super::apply::{self, Done, State};
use super::names::split_self;
use super::selfupdate::update_self;
use super::update_parts::{self, targets, Targets};
use super::Ctx;
use crate::cli::UpgradeArgs;

/// `kit upgrade`: Facile tools, Flathub apps, the Nix profile, then kit itself last.
pub fn run(ctx: &Ctx, args: &UpgradeArgs) -> Result<()> {
    let (want_self, rest, named) = split_self(&args.names);
    let file = ctx.list()?;
    let manifest = ctx.catalog()?;
    let todo = targets(&file, &manifest, &rest, named)?;
    let mut done = facile(ctx, &manifest, &todo, args)?;
    if todo.flathub {
        done.extend(update_parts::flathub(ctx, file.flathub.len()));
    }
    if todo.nix {
        done.extend(update_parts::nix(ctx, &file.nix, args.force)?);
    }
    if want_self {
        done.extend(self_step(ctx, args));
    }
    if ctx.ui.json() {
        ctx.ui.emit(&json!({ "upgraded": done }));
    }
    apply::finish(ctx, &done)
}

fn self_step(ctx: &Ctx, args: &UpgradeArgs) -> Option<Done> {
    let opts = SelfOptions {
        force: args.force,
        source: args.source,
    };
    let err = update_self(ctx, opts).err()?;
    ctx.ui.error(&format!("{err:#}"));
    Some(Done::new(
        Source::Facile,
        "kit",
        State::Failed,
        err.to_string(),
    ))
}

fn facile(ctx: &Ctx, manifest: &Manifest, todo: &Targets, args: &UpgradeArgs) -> Result<Vec<Done>> {
    if todo.facile.is_empty() {
        return Ok(Vec::new());
    }
    let opts = UpdateOptions {
        force: args.force,
        source: args.source,
        no_skill: args.no_skill,
        bin_dir: ctx.bin_dir.clone(),
        mcp_tools: manifest.mcp.clone(),
        ..UpdateOptions::default()
    };
    let done = update_parts::facile(ctx, &ctx.backend()?, &todo.facile, &opts);
    apply::report_path(ctx);
    Ok(done)
}
