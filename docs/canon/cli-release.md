---
class: canon
tier: 2
scope: [.github/workflows, crates/specengine-cli]
owner: owner
reviewed: 2026-11-29
---

# CLI release: `spec` archives on every version tag

The owner's request of 2026-11-29: a project's CI runs `spec --root . check` and needs a ready `spec` for each version, fetched by a fixed link and checked by its sum. One version, one build (ADR-0015), as the hub's image (`hub-deploy.md`). Code: `.github/workflows/cli-release.yml`; CLI `build.rs` (`release_version`), `src/main.rs`.

## Version

`spec --version` prints `spec X.Y.Z`: plugin.json's `version`, read by the build script from its one `"version": "…"` line as `scripts/deploy/tag-check.sh` reads it, so a binary from tag `vX.Y.Z` prints the tag without `v`. A build with no `plugin/` beside the crate, or no such single line, prints the crate's own version (`0.1.0`).

## Workflow

On a pushed `v*` tag, three jobs:

- `check`: `tag-check.sh` (the tag is `v` + the plugin's version, `.env.example`'s too); the tag's release holds no file yet, else exit 1 before anything builds.
- `build`, one per target, a fork's tag building nothing: `x86_64-unknown-linux-musl` on `ubuntu-24.04` (`musl-tools`, a static binary for any Ubuntu runner) and `aarch64-apple-darwin` on `macos-15`; `cargo build --locked --release -p specengine-cli --bin spec`; the archive `spec-vX.Y.Z-<target>.tar.gz` holds `spec` and `LICENSE` alone. Its smoke, before any upload: the archive lists those two, the unpacked `spec --version` prints `spec X.Y.Z`, the Linux binary is static, and `spec --root fixtures/spec-c check` exits 0.
- `publish`, the one job with `contents: write`: `SHA256SUMS` over the archives (`sha256sum` format), the release checked again, then `gh release create --verify-tag` with the notes; a release that exists with no file gets `gh release upload`. A published version is never replaced: a rerun on the tag fails in `check`.

Windows (`x86_64-pc-windows-msvc`) is not built: the CLI calls unix-only APIs (`std::os::unix`, `libc`) outside any target table; the release notes say so.

Run by hand (`workflow_dispatch`) on a branch, `check` reads the plugin's version, `build` builds and smoke-tests, and nothing is published: a dry run before a tag. Actions are pinned by commit (`stack.md` "Pinned crates", its deployment pins); the runner's own cargo; no secret but `GITHUB_TOKEN`.

## Links

`https://github.com/MoloF/specengine-platform/releases/download/vX.Y.Z/spec-vX.Y.Z-<target>.tar.gz` and `.../vX.Y.Z/SHA256SUMS`. Install: `README.md` "Install the CLI from a release".

## Known limits

- No Windows, Linux arm64 or macOS x86-64 archive.
- An upload failing half-way leaves a release with some files; the next run refuses it, and the owner deletes it by hand.
- The hub's image builds without `plugin/` in its context, so its `spec --version` prints the crate's `0.1.0`.
