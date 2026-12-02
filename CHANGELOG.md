# Changelog

All notable changes to this project are documented here. The format is
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project
follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html). While on
`0.x`, a breaking change bumps the minor.

## [Unreleased]

## [0.4.1] - 2026-12-02

### Changed

- The `widgets` catalog entry points at `yann/widgets` on the forge, and the configuration docs
  use `yann/palette` and `yann/pres`.

### Removed

- kit no longer reads extra tool sources from the retired `facile` config: `~/.facile.yml`,
  `~/.facile.yaml` and `~/.config/facile/` (`config.yml`, `config.yaml`, `sources.yml`,
  `sources.yaml`). Move them to `~/.config/kit/config.yml`.

### Fixed

- A sources entry such as `palette: yann/palette` installs from the repo it names. Before, kit
  cloned the `repo` written in that repo's `facile.toml` or `mise.toml` `[facile]` block, which
  breaks once a repo moves owner. Repos found through a list source get the same fix.

## [0.4.0] - 2026-12-02

### Changed

- kit fetches everything from https://forge.facile.studio instead of GitHub: the catalog,
  release archives, the latest-release lookup, source clones and agent skills. `install.sh`
  downloads kit from the forge too.
- The latest release is the highest version among a repo's published releases, not the forge's
  newest-by-date, so imported releases sharing one date no longer pick an old tag.
- The release API token is `KIT_FORGE_TOKEN`, then `FORGE_TOKEN`. `GH_TOKEN`, `GITHUB_TOKEN`
  and `gh auth token` are no longer read.
- A failed download is retried on server errors and then reported. The GitHub API fallback is
  gone.

### Fixed

- Unfree Nix packages such as `claude-code` install. kit imports nixpkgs with
  `allowUnfree = true`: naming a package in `kit add` is the consent.
- kit warns after building its Nix profile, and `kit doctor` reports, when
  `~/.local/state/kit/nix-profile/bin` holds programs and is not on PATH. Before, only `kit setup nix` said so.

### Added

- `scripts/forge-release.sh` publishes a release on the forge. The GitHub release job runs it.

## [0.3.0] - 2026-12-02

### Added

- `kit search <query>`: matches Facile catalog names and summaries, searches Flathub, and checks
  nixpkgs for an exact attribute.
- `kit list --all`: lists every Facile catalog tool, with the unlisted ones marked `available`.
- `kit upgrade`: installs newer releases, as `kit update` did before.

### Changed

- `kit upgrade kit` upgrades kit alone. Hints that said `kit self-update` now say this.
- `kit update` now refreshes the catalog and the latest-release cache and prints what
  `kit upgrade` would install. It installs nothing. `kit update --check` is gone.

### Removed

- `kit self-update`. `kit upgrade` already upgrades kit last, and `kit upgrade kit` upgrades it
  alone.

### Fixed

- Nix works when the `nixpkgs` registry points at a store path, as nix-darwin and Determinate
  Nix set it up. kit no longer fails with `nix flake metadata nixpkgs has no locked revision`:
  it falls back to the locked NAR hash.

## [0.2.0] - 2026-12-02

### Changed

- An install prints one line before the work and one after. The `Installing <tool>` and
  `Updating kit` lines are gone: the `Downloading <tool> <version>` line already names the tool.
- A source build prints `Fetching the <tool> source`.
- A missing requirement names the tool once: `gare: needs podman on your PATH`.
- A run over one package no longer ends with `1 of 1 packages failed`. The package's own error
  line is the report.

### Removed

- The `auth:` blocks in the catalog and the `auth` field on a catalog tool. They existed for
  `facile login`, and `facile` is retired. Each tool signs in with its own `login` command.

## [0.1.0] - 2026-11-17

### Added

- The list file `~/.config/kit/kit.yml` with `facile`, `nix` and `flathub` sections. kit edits
  it under an exclusive lock and replaces it atomically. `--file` and `KIT_FILE` pick another
  path, and `/etc/kit/kit.yml` seeds it when it is missing.
- `kit add`, `kit del` (aliases `rm`, `remove`, `uninstall`), `kit sync`, `kit list`,
  `kit check`, `kit dump`, `kit clean`, `kit update`, `kit undo`, `kit doctor`,
  `kit setup nix`, `kit self-update` and `kit version`.
- `--json` on every command, printing one JSON document to stdout.
- Name resolution: a bare name tries the Facile catalog, then Flathub, then nixpkgs.
  `facile:`, `flathub:` and `nix:` prefixes pick the source. Several matches open a picker on a
  terminal and fail with the candidates elsewhere.
- The Facile backend, ported from the Go `facile` installer: release download with retries and
  the GitHub API fallback, checksum verification that aborts on a mismatch, atomic install,
  source builds, agent skill registration and MCP registration.
- The Facile catalog, moved here from `FacileStudio/facile` unchanged, refreshed daily from
  `main`. The user sources files that `facile` read still work.
- The Flathub backend: Flatpak apps at user scope, with the Flathub remote added on first use.
- The Nix backend: one per-user `buildEnv` profile at `~/.local/state/kit/nix-profile`, built
  with `nix build --profile`, pruned to 10 generations and rolled back with `kit undo`.
- `install.sh` bootstrap with `--bin-dir`, `--version`, `--source` and `--no-path`.
- Release archives for Linux (static musl) and macOS on amd64 and arm64, `checksums.txt`, and a
  Homebrew cask in `FacileStudio/tap`.
