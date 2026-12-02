use super::state::ENV_RECORD;
use super::NixError;

/// nixpkgs from the registry, with unfree packages allowed: naming a package in `kit add` is the consent.
const PKGS: &str = "let pkgs = import (builtins.getFlake \"nixpkgs\").outPath \
    { system = builtins.currentSystem; config.allowUnfree = true; }; in";
const MAX_LEN: usize = 200;

/// Checks that `attr` is a dotted attribute path safe to splice into a Nix expression.
///
/// Each dot-separated name starts with a letter or `_` and holds only letters, digits, `-` and `_`.
pub fn validate_attr(attr: &str) -> Result<(), NixError> {
    let name_ok = |name: &str| {
        let mut chars = name.chars();
        chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && chars.all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    };
    if attr.len() <= MAX_LEN && attr.split('.').all(name_ok) {
        return Ok(());
    }
    Err(NixError::InvalidAttr(attr.to_string()))
}

/// Validates every attribute, then sorts and deduplicates the list.
pub fn normalize(attrs: &[String]) -> Result<Vec<String>, NixError> {
    attrs.iter().try_for_each(|a| validate_attr(a))?;
    let mut out = attrs.to_vec();
    out.sort();
    out.dedup();
    Ok(out)
}

/// Reads what pins the registry nixpkgs from `nix flake metadata --json` output.
///
/// A git revision when there is one. A registry that points at a store path, as nix-darwin and
/// Determinate Nix set it up, has no revision, so its locked NAR hash identifies the content instead.
pub fn parse_rev(json: &str) -> Result<String, NixError> {
    let meta: serde_json::Value = serde_json::from_str(json)?;
    let rev = ["/locked/rev", "/revision", "/locked/narHash"]
        .iter()
        .find_map(|p| meta.pointer(p).and_then(|v| v.as_str()));
    match rev {
        Some(r) if valid_rev(r) => Ok(r.to_string()),
        _ => Err(NixError::BadOutput(
            "nix flake metadata nixpkgs has no locked revision or NAR hash".to_string(),
        )),
    }
}

fn valid_rev(rev: &str) -> bool {
    let allowed = |c: char| c.is_ascii_alphanumeric() || "-+/=".contains(c);
    !rev.is_empty() && rev.len() <= 128 && rev.chars().all(allowed)
}

/// The `buildEnv` expression for `attrs`, with a record of `rev` and `attrs` inside the environment.
pub fn env_expr(rev: &str, attrs: &[String]) -> Result<String, NixError> {
    attrs.iter().try_for_each(|a| validate_attr(a))?;
    if !valid_rev(rev) {
        return Err(NixError::BadOutput(format!("bad revision {rev:?}")));
    }
    let paths: String = attrs.iter().map(|a| format!("pkgs.{a} ")).collect();
    let names: String = attrs.iter().map(|a| format!("\"{a}\" ")).collect();
    let record = format!("builtins.toJSON {{ rev = \"{rev}\"; attrs = [ {names}]; }}");
    Ok(format!(
        "{PKGS} pkgs.buildEnv {{ name = \"kit-env\"; paths = [ {paths}(pkgs.writeTextDir \"{ENV_RECORD}\" ({record})) ]; }}"
    ))
}

/// The expression that evaluates to `true` when `attr` exists in the registry nixpkgs.
pub fn exists_expr(attr: &str) -> Result<String, NixError> {
    validate_attr(attr)?;
    Ok(format!("{PKGS} pkgs ? {attr}"))
}
