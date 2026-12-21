---
class: canon
tier: 0
scope: [root]
owner: owner
reviewed: 2026-11-13
---

# SpecEngine

A local specification engine for projects built with AI agents; Rust first, including ECS-style game code. It keeps a business-logic tree and atomic records (requirements, assumptions, questions, decisions, criteria) in git next to the code, binds them to code symbols through markers and AST hashes, surfaces drift, and runs a proposal queue for the owner. Interfaces: CLI, MCP for Claude Code agents, a web UI. The goal: the context cost of a task does not grow with the size of the project.

State: shipped: Phases 0-1 (parser, index, reads, graph, bundle, check, shards, layer A, pilot W); Phase 2 slices 1-7 (`daemon-read`, `decision-staging`, `plugin-*`, `round`, `spec-serve`, `kind-*`, `health-left`); Phase 3 (code refs, norm hashes, `spec.lock`, `spec verify`, revision discipline, drift, hash and lock levels, anchors, the symbol index and reads, Bevy roles, tested evidence, impact, code and drift health, layer C, the hygiene pass); Phase 4 `ui-*`; Phase 5 `review-form`, `import-homes`, `import-lead-ins`; Phase 6 `roadmap-*`; Phase 7 up to the release 0.52.3: `full-cycle` steps 0-12 (flow, board, trace, the hosted hub, `scale-reads`), `spec-ids`, `hub-ops`, `v3` (the hosted hub, code-complete), `v4` (trade workspaces, the UI in English and Russian, the writer studio, the Board's hand-off, a card's tasks), `v5` (a Jira-like UI over the pipeline: departments, presets `spec init --pack`, `spec delivery`, `spec catalog`), then the releases below. Each slice's spec is in `docs/features/`, its canon routed by `docs/index.md`; which release shipped what, when, at which plugin version and tag, with the owner's words: `docs/specs/specengine-platform/08-roadmap.md` Phase 7 and `spec roadmap` (items in `docs/roadmap/`, the view `docs/generated/roadmap.md`). Since `v5`, canon in `docs/canon/`: usage and orphans `spec-usage.md`; the writer map `spec-map.md` (ADR-0080), `spec-rings.md`; slow requests `serve-slow.md`; `auto-mode` (a committed `[auto]` rule; with no table, manual mode) `auto-mode.md` (ADR-0081, ADR-0082); `write-cost` `spec-check-write.md` (ADR-0083: correct for his team of up to 10 in parallel); the library `spec-library.md`; department practices `card-practices.md` (ADR-0084); SpecEngine's guide `docs/guide/`, `spec-guide.md` (ADR-0085); memory `soak-runs.md` (ADR-0086, his stability policy); comments `comments.md` (ADR-0087); references and their promotion `work-references.md`, `work-references-promotion.md` (ADR-0088, ADR-0089; queue schema 17, index format 22); the CLI's release archives `cli-release.md`; hub ergonomics `ui-dialogs.md`, `board-lanes.md`, `ui-notifications.md`, `hub-fast-confirm.md`. A hub's upgrade: `docs/canon/hub-ops.md` "Upgrade" and "Auto", a dump first; off-host backups stay off by his choice (`scripts/deploy/README.md`). **His open gates**: `v3`'s 11b-3 on a VPS (VF4-VF9, HO1-HO17, H1-H17, G1-G10 and the claude.ai check, then `--push` and real people; a fix it needs branches from `v0.29.1`, 979b8f4); WC16 with `SPECENGINE_SLOW_MS=0` for the session and his review (`docs/features/write-cost.md`); the laptop's `spec` and plugin, then `[auto]` committed in the hub's project, then HA9 (G3) and an overnight run (G4, FD8, RN0), with DS10 and TF14 (08 s2 Phase 7, "Owner's word, 2026-11-15"); RT3 on the door image (`docs/features/release-tail.md`); WM10 and MX10 on Linux; HB11 on the live hub; CM21; RF25-RF26; PR10 (an LFS push from the hub); UE2 and NT6 (his look); then the pipeline trial. **Pool**, nothing starts until he says: RM-0126 (in-process git), RM-0135 (per-event reads of every state), RM-0139 to RM-0147 (08 s2 Phase 7, "Owner's word, 2026-11-26"), v4's tail (10c, steps 13-16 and 20-21, RM-0070, RM-0087), concurrent trusted reads (an ADR, unspecified). **In progress**: `code-claims` (RM-0151 to RM-0156, RM-0162; 08 s2 Phase 7, "Owner's word, 2026-12-20: code claims"; canon `code-claims.md`, `code-claims-recall.md`), shipped 2026-12-20: RM-0151 `marker-position` (no prose markers), RM-0152 `bundle-claims` (layer 11, plugin 0.53.0), RM-0153 `task-claims` (`spec impact --task`), RM-0155 `claims-rules` (the plugin texts read claims first, 0.53.1), RM-0154 `claims-recall` (`specengine-eval claims`, the reference test's instrument; RT1-RT7 met 2026-12-21 on the pilots, `code-claims-recall.md` "Reference run"), RM-0156 `claims-coverage` (Health's row 5 coverage per relation group, `code-coverage.md`; a hub's code rows `off`; CV5, his look, open), RM-0162 `symbols-file-claims` (`find_symbols {file}` lists every claim in its file, `code-file-form.md`). The E3 and E6 value study (RM-0157, RM-0158, with RM-0163) done 2026-12-21, each item's "Value study": recommended, close RM-0157 and RM-0163, keep RM-0158 narrowed in the pool; those decisions, then the commit and tag, are his; his open gates here: RU5 (his reading of the plugin texts), CV5. His language decision: this repository in English; a consumer project's content in any language, shown as written.

## How to read

`CLAUDE.md` -> `docs/index.md` -> at most three documents. The root lists Tier 0-1 canon and live specs; `docs/canon/*`, decisions, crate READMEs and plan items are in the live shards it links, one step each. A third step is an index or canon defect: fix it. The archive is read by id only. Long files: headings first, then the needed section. Details: `docs/README.md`.

## Rules that must not be broken

Full list with reasons: `docs/canon/architecture.md`; every rule changes only through a new ADR.

- The source of truth is files in the project's git; SQLite is an index and a queue, outside the repository (ADR-0001, ADR-0003).
- Spec files are written only by `apply_proposal` once a person confirms, where the proposal was raised, as a separate commit with provenance: on a terminal, or on a hub alone under a login `[team]` entitles, one click per item; or, under a project's committed `[auto]` rule, by SpecEngine's code alone, each commit `Delegated-by:`; a hub's merge of others' commits authors none (ADR-0004, ADR-0005, ADR-0032, ADR-0035, ADR-0061, ADR-0064, ADR-0081, ADR-0082).
- **Nothing is blocked by a discrepancy.** The only control point is the owner approving a task, or starting a pack under `[auto]` on a terminal; the daemon-free hook is closed with no verdict (ADR-0012, ADR-0039, ADR-0081).
- The core knows no subject domain: project specifics live in its `specengine.toml` and importer (ADR-0008).
- IDs are Latin-only, no mixed scripts; legacy IDs are aliases (ADR-0009).
- Markers `// @implements ID@rev [tiers]`; legacy citations become `mentions` (ADR-0010, ADR-0016, ADR-0018).
- MVP: tree-sitter + markers; rust-analyzer in Phase 3 (ADR-0020, ADR-0021).
- UI: React 19 + Vite + `@xyflow/react`; chrome English or Russian per viewer (ADR-0011, ADR-0072).
- The documentation convention is mandatory here and in every project under SpecEngine (ADR-0022).
- All repository content is in English but the UI's Russian catalog (ADR-0024, ADR-0072).
- A crash, a hang or a leak is a critical defect, above any logic bug; long-running work is soaked against written budgets (ADR-0086, `docs/canon/soak-runs.md`).

<a id="process"></a>
## Process: all development goes through roles

Code and documentation change **only through the pipeline** `/feature <requirement>`. The main session is an orchestrator: it hands stages to roles, passes results along, sums up, and writes no code, tests or specs itself. Exception: a direct instruction from the owner in the current session. ADR-0023, ADR-0029.

| Role | Does | Writes only to |
|---|---|---|
| `requirement-analyst` | requirement analysis, assumptions, questions, criteria | -- (nothing) |
| `spec-writer` | task specs, ADR + canon diff, index | `docs/`, `CLAUDE.md`, `*/README.md`, `README.md`, `specengine.toml`, `.spec-debt.toml` |
| `rust-developer` | Rust code | `Cargo.toml`, `crates/*/src`, `plugin/`, `.githooks/`, `.github/workflows/`, `scripts/`, `.cargo/` |
| `ui-developer` | web UI | `ui/**`, except generated types |
| `test-engineer` | tests and running checks | `crates/*/tests`, `fixtures/`, `#[cfg(test)]` |
| `code-reviewer` | review against the spec and the rules | -- (no Write/Edit) |

The developer must not touch `docs/`: a discrepancy between spec and code must be visible, not smoothed over. At most three implementation iterations; if they run out, the task is not marked implemented. Roles do not commit: the owner commits. `.claude/**` is the owner's: a role puts its text in the spec; the owner applies it. Role models live in front-matter (Opus 5.5).

## Documentation

Classes: canon, decision, spec, generated; tiers: `docs/README.md`. Caps: Tier 0 16 KB, Tier 1 and index 10 KB, Tier 2 canon 12 KB, ADR 1.5 KB. An accepted decision changes the canon in the same change; its `canon:` points at the section. `docs/index*.md` and `docs/generated/` are generated only. Before handing in any documentation change:

```bash
cargo run -q -p specengine-cli -- export index && cargo run -q -p specengine-cli -- check
```

The pre-commit hook and CI reject a red check (`docs/README.md` "Enforcement").

## Layout

- `docs/` -- `canon/`, `decisions/`, SpecEngine's guide (`guide/`), specs (`features/`, `specs/`), plan items (`roadmap/`), index and the roadmap view (`generated/`), archive.
- `crates/specengine-{model,core,store,cli,code,eval,import,mcp,http,ra}` -- the corpus model and reference grammar, the parser and check, the index (SQLite + FTS5), the `spec` binary, layer A parsing and hashing, the measurement harness, the corpus census, the stdio MCP server, the daemon, layer C (outside `default-members`); each has a Tier 1 `README.md`.
- `fixtures/` -- test corpora with `expected.json`; `bevy-mini`, `ra-mini` workspace-excluded.
- `.claude/` -- pipeline roles and commands.
- `plugin/` -- the Claude Code plugin (root `README.md`); `ui/` -- the web UI.
- `scripts/` -- the hooks installer, `scripts/deploy/`, a hub's compose deployment and image (its `README.md` the operator's guide), and `scripts/presets/`, the packs `spec init --pack` installs or a project copies.

## Owner's machine

A macOS laptop, not a build server. Build directory: `target.noindex` (`.cargo/config.toml`); do not create a second one. Tests: `cargo nextest run -p <crate> --test <file> <filter>`; the full run once at the end. Stress load only in self-terminating form `perl -e 'alarm 120; exec "yes"'`; never leave background processes without a timeout. Consumer projects used to exercise SpecEngine are read-only.
