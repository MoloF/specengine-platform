---
class: canon
tier: 2
scope: [crates, scripts/deploy]
owner: owner
reviewed: 2026-11-15
---

# Stack: toolchain and pinned crates

The crates in use. A `=` version is an exact pin of the root `Cargo.toml` `[workspace.dependencies]`, approved by the owner; a member's extra features are in its own `Cargo.toml`. A new dependency or a version change is an owner decision. Planned crates (pinned on adoption) and the prior-art crates read for ideas: 04 s6.

## Toolchain

Edition 2024, `rust-version = 1.90`; `specengine-ra` needs rustc >= 1.98 (the `ra_ap_*` set); no `rust-toolchain.toml`.

## Pinned crates

| Crate | Version | Role / note |
|---|---|---|
| `rmcp` | =3.5.0 | official MCP SDK (`#[tool]`/`#[tool_router]`/`#[prompt]`, MRTR, `request-state`; revision 2026-07-28 and older). Features in use: `server`, `macros`, `transport-io` (the root pin, stdio); `specengine-http` adds `transport-streamable-http-server` in its own manifest, so its Tower service mounts in axum at a hub's `/mcp/<slug>` (`hub-mcp.md`); `request-state` (the sealed-state codec, `hmac`, `zeroize`) dropped with `review-form`'s unsealed `requestState`; no `elicitation` feature (it pulls `url`): `elicitation/create` goes through `send_cancellable_request`. New with the HTTP feature: `rand` 0.10.2, `rand_core` 0.10.1, `chacha20` 0.10.2, `base64` 0.23.1, `sse-stream` 0.2.6, `async-trait` 0.1.92 (a proc macro), all MIT OR Apache-2.0, and `tokio-stream` 0.1.19, MIT; reused: `http-body-util`, `tower-service` (axum's), `getrandom` 0.4.3 gaining `sys_rng`. Recorded under the owner's approval of new dependencies; the seven await the owner's confirmation. Open: the SDK tier |
| `tokio` | =1.53.1 (`rt`, `macros`, `io-std`, `time`; `specengine-http` adds `net`, `sync`) | MCP and HTTP runtime, already in the graph via `rmcp`; `getrandom` (the demo's HMAC key) dropped from the workspace with `review-form` |
| `futures-util` | =0.3.34 (no default features) | the live tail's stream; in the graph via `rmcp` |
| `axum` | =0.8.9 (no default features; `http1`, `tokio`) | `specengine-http`: HTTP, SSE (no `query`, `json`, `tower-http`) |
| `rust-embed` | =8.12.0 (no default features; `debug-embed`) | `specengine-http`: `ui/dist` compiled in (`docs/canon/serve-ui.md`). `rust-embed-impl`, `-utils` held at 8.12.0 in the lock (8.13.0 out). New: `mime_guess` 2.0.5 (MIT), compile time only, through `-impl` (a proc macro), not linked; reused: `walkdir`, `same-file`, `sha2` 0.11, `mime`, `unicase`. Recorded under the owner's approval of new dependencies; `mime_guess` and the hold await the owner's confirmation |
| `tree-sitter` / `tree-sitter-rust` | =0.27.0 / =0.24.2 | compatible (ABI 15); in 0.26+ cancellation is `ParseOptions { progress_callback }` (no `set_timeout_micros`); in 0.27 `child_count()` is `u32`, `kind()` is `&'tree str`. Only in `specengine-code`, which the CLI depends on (`spec refs`), so tree-sitter (with `tree-sitter-language`, `streaming-iterator`, `regex`; `cc` builds) is in the CLI's graph and, through the CLI library, the MCP server's and the daemon's; never the core's or the store's (`build_graph.rs`). Use: `crates/specengine-code/README.md` "Hash recipe" |
| own RON lexer | -- (`specengine-code`) | `.ron` markers, field paths, the Bevy dump reader; replaces `tree-sitter-ron` 0.2.0 (05 s9) |
| `rusqlite` | =0.40.2 (`bundled`: SQLite 3.53.2, FTS5) | the index; never `sqlx` or `refinery` beside it. Transitive, pending the owner (Q1, store README): `libsqlite3-sys` 0.38.2, `fallible-iterator` 0.3.0, `fallible-streaming-iterator` 0.1.9; build: `pkg-config` 0.3.34, `vcpkg` 0.2.15 (unused) |
| `pulldown-cmark` | =0.13.4 (no default features) | heading attributes `{#ID}`, offset iterator for precise patches |
| `serde-saphyr` | =1.3.0 (`deserialize` only) | YAML front-matter (why: 05 s9). `deserialize` pulls unpinned crates no feature turns off: granit-parser, arraydeque, annotate-snippets (+ anstyle, unicode-width), encoding_rs_io, encoding_rs (+ simdutf8, multiversion_no_op; core_detect on x86), pending the owner (Q1, core README) |
| `serde` / `serde_json` | =1.0.229 (`derive`) / =1.0.151 (`float_roundtrip`) | serialization; JSON output of tools and `specengine-eval`, the `specengine-ra` protocol lines; a float read back bit for bit |
| `toml` / `regex` | =1.1.4 (`std`, `parse`, `serde`) / =1.13.1 (`std`, `unicode`) | configs (`specengine.toml`, importer; a direct CLI dependency for `Cargo.toml` package names) / importer ID patterns; `regex` already in the graph via tree-sitter |
| `blake3` | =1.8.7 | node and AST hashes; core's own dependency for the `[auto]` rule hash (`auto_toml.rs`, `auto-mode.md`) |
| `petgraph` | =0.8.3 (no default features) | `depends-cycle` (`tarjan_scc`; owner, Q-C); new to the default members: `fixedbitset` 0.5.7, `hashbrown` 0.15.5, `foldhash` 0.1.5 |
| `schemars` | 1.2.2 | JSON Schema 2020-12 for tools, via the `rmcp::schemars` re-export |
| `clap` | =4.6.7 (`derive`) | CLI |
| `ra_ap_*` (nine: `load-cargo`, `project_model`, `ide`, `ide_db`, `hir_expand`, `vfs`, `paths`, `syntax`, `proc_macro_api`) | =0.0.352 (2026-09-14), all together | `MonikerResult::from_def` for resolved identity (layer C); only in `specengine-ra`, outside `default-members`, so none enters the core graph; API without guarantees (`ra_ap_edition` is already 0.0.354: the set is skewed). Its binary's normal graph: the daemon's licence set plus `CC0-1.0` (`notify` 8.2.0), asserted in `build_graph.rs` |
| `salsa`, `salsa-macros`, `salsa-macro-rules` / `unicode-ident` | =0.28.2 / =1.0.24 | direct exact pins of `specengine-ra`: the `ra_ap` manifests ask `^`, and newer versions break the 0.0.352 build (salsa 0.28.5 changed `HashEqLike`; unicode-ident 1.0.26 is Unicode 18 against `unicode-properties` 0.1.4's 17). One lock file, so the `unicode-ident` pin governs the core graph too |
| `libc` | =0.2.189 (`default-features = false`) | `specengine-cli`, a plain dependency: the process groups and signals of `verify --tests` and `resolve` (`group.rs`); `specengine-eval` feature `ra`: peak RSS and process groups; the `specengine-ra` binary: `getrusage`, `getpgrp`, `kill` (`docs/canon/layer-c-protocol.md`) |
| `syn` / `quote` / `proc-macro2` | =3.0.6 (+ `extra-traits`) / =1.0.47 / =1.0.107 | comparison only, behind `specengine-eval`'s `syn` feature: not an identity source (no name resolution) and not the digest (05 s5.2, ADR-0021) |

**Deployment.** A hub's third-party images (Traefik v3.7.17, Authelia 4.39.28, restic 0.19.1, Debian 13 slim, Node 24.22.2, the Rust 1.90.0 builder) and `image.yml`'s four actions are pinned by version and digest or commit SHA in the files, listed below shortened: recorded 2026-11-03 under the owner's approval of new dependencies (restic 2026-11-04, the orchestrator's answer to Q5), they await the owner's confirmation. pnpm stays `ui/package.json`'s.

| Pin | Value |
|---|---|
| Traefik | `v3.7.17@sha256:68ae5fe5...3748` (2026-11-03) |
| Authelia | `4.39.28@sha256:bd97cff4...6f54` (2026-11-03) |
| restic | `0.19.1@sha256:136600b6...d510` (2026-11-04) |
| Debian | `trixie-20261027-slim@sha256:f6b08b09...3ec4` |
| Node | `24.22.2-trixie-slim@sha256:54f84b4c...b446` |
| Rust | `1.90.0-slim-trixie@sha256:7fa728f3...b39e` |
| pnpm | 10.28.2, `ui/package.json` |
| Actions | `actions/checkout` v7.0.1 `3d3c42e5`, `docker/login-action` v4.7.0 `81c6f93d`, `docker/setup-buildx-action` v4.4.1 `f87e5991`, `docker/build-push-action` v7.4.0 `c3c9e263`; `cli-release.yml` (`cli-release.md`, 2026-11-29): `actions/upload-artifact` v7.0.2 `cf430e03`, `actions/download-artifact` v8.0.2 `9000827c` |

## Not taken

`rusqlite_migration` (the queue's `user_version` steps; `refinery` and `sqlx` conflict), `similar` (`git diff`, `merge-file`), CRDTs (`loro` 1.16, `automerge` 0.12, `yrs` 0.28): one human writer and N proposing agents is a review-queue problem, not collaborative editing; optimistic locking by `base_hash` + SSE is enough.
