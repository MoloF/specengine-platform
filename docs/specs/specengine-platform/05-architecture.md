---
class: spec
status: in-progress
scope: [specengine]
ref: research-2026-09-28
---

# 05. Target architecture of SpecEngine

> Recommended architecture after the research. Deviations from the initial spec are justified in `03-critique-of-initial-spec.md`.
> Accepted decisions live in `docs/decisions/ADR-NNNN.md`; the rules that follow from them are in `docs/canon/architecture.md`.

## 1. Topology

```
                ┌────────────────────────── project repository (git, worktrees) ──────────────────────────┐
                │  docs/spec/**.md   docs/records/**.md   spec.lock   specengine.toml                     │
                │  src/**.rs (// @implements R-12)   tests/**.rs (// @verifies AC-07)   data/**.ron       │
                └───────────────▲──────────────────────────────▲───────────────────────────▲──────────────┘
                     reads/writes │ (apply_proposal — one door)    │ tree-sitter              │ git CLI
                                 │                               │                           │
┌────────────────────────────────┴───────────────────────────────┴───────────────────────────┴──────────────┐
│ specengine (one Rust binary)                                                                             │
│                                                                                                          │
│  core:  parser(md+yaml) · refs · records · graph · checks · budget · bundle · proposals · tasks          │
│  code:  tree-sitter · RON lexer · module resolver · symbol index · AST canonical hash · bevy detector    │
│  store: SQLite (WAL) = index (rebuildable) + operational state (queue, tasks, runs)                      │
│                                                                                                          │
│  adapters:  CLI (clap) │ MCP stdio │ HTTP daemon: REST + SSE + MCP Streamable HTTP + static Web UI       │
└──────────────▲──────────────────────────────▲─────────────────────────────▲──────────────────────────────┘
               │ owner's terminal              │ Claude Code (agents,         │ owner's browser
               │ spec inbox / review / task    │ hooks, /feature)             │ tree, graph, queue, diff
```

Principles:

1. **One core, four adapters.** CLI, MCP, HTTP and the CI check call the same core functions, so their results cannot diverge: the gate and the editor show the same numbers.
2. **Git is the truth for specs and bindings; SQLite is the index and the work queue** (see 03 §2.1; the DB: `crates/specengine-cli/README.md`).
3. **One writing door** into spec files — `apply_proposal`, confirmed by a human on a terminal or, on a hub alone, by one click under a login `[team]` entitles (ADR-0061), a hub's merge of others' commits authoring none (ADR-0064); else the UI or an MCP form only stages (ADR-0035). Agents read and propose, never write (ADR-0004).
4. **Local and native.** The daemon listens on `127.0.0.1` only. Docker is a launch option, not the primary mode.
5. **Several projects in one daemon**: consumer projects are registered by path. The shared library (§3.6) is a separate project they reference.
6. **One daemon per data directory** (tracey topology, 04 §1.5), for the browser; hooks never need it (ADR-0039). CLI and stdio MCP write SQLite directly (WAL, CAS). A `spec mcp` socket bridge, auto-starting it as sole writer, waits for a trigger: a watcher index, MCP staging forms, measured busy exits.

## 2. File layout in the project repository

Now canon: `docs/canon/architecture.md#layout` (granularity, the default directories; ADR-0026); `[paths]`: `crates/specengine-core/README.md`; the import's projection into it: `docs/canon/import-layout.md`.

### 2.1. Mechanic example

`fixtures/spec-a/docs/spec/movement/stamina.md`: front-matter with `parent` and `links:` (`derived_from`, `depends_on`, `uses_term`), an H1 whose first paragraph is the summary, rules as `## Regeneration {#RULE-STAM-REGEN}` sections.

### 2.2. Question record example

`fixtures/spec-a/docs/records/Q/Q-031.md` (values in comments); rules: `docs/canon/spec-check-process.md`.

## 3. Data model

### 3.1. Node kinds (`kind`)

A kind is project vocabulary, named per prefix in `[ids]`: the core knows none (ADR-0008, ADR-0031). Usual kinds: `game`, `domain`, `mechanic`, `rule`, `invariant`, `edge_case`, `data_contract`, `requirement`, `assumption`, `decision`, `principle`, `term`, `question`, `feature`, `criterion`, `check`, `generated`. IDs are Latin (ADR-0009): a look-alike letter gives `homoglyph` with the Latin fix as data (`spec check` rejects; only `apply_proposal` writes, ADR-0004); legacy IDs resolve through `aliases_from` / `aliases`; `spec new` issues numbers. `[ids]` and the grammar: `crates/specengine-model/README.md`; the parser: §3.2.

### 3.2. Link types

Link types and the one grammar for text, markers and search: `crates/specengine-model/README.md`; declaring keys, parser caps: `crates/specengine-core/README.md`; containment, graph and impact reads: `docs/canon/spec-cli-graph.md`.

### 3.3. Index schema (SQLite)

The rebuildable part (deleted and regenerated by `spec index`) is shipped for the spec corpus: `crates/specengine-store/README.md`, with `nodes.norm_hash` (§3.5, `docs/canon/node-revision.md`). Beside it, the code index (6a-2, `docs/canon/symbol-index.md` "Tables"): `symbols` (file, qpath, kind, layer, signature, lines, the level digests; no `ast_hash`), `code_markers` and `code_mentions` with their bindings.

Operational tables (not recoverable from git, §8): `proposals`, `events`: `docs/canon/proposal-queue.md` "Store", `agent-intake.md` "Stored", `decision-record.md`, `proposal-*.md`, `decision-staging.md`; `tasks`, `runs`, `task_id`: `tasks.md` "Store", states `draft|analysis|review|changes_requested|ready|in_progress|in_review|done|accepted|cancelled` (no `blocked`, ADR-0012). Later: states `changes_requested|deferred|superseded`, `proposal_comments`; a task's `contour` (07 §4; its priority is its plan item's: `docs/canon/spec-roadmap.md`, read from Phase 6 slice 2), a run's `cost` and `bundle_hash`, and `bundles (hash PRIMARY KEY, task_id, node_ids, tokens, budget, created_at, body)` for determinism and audit (§6).

### 3.4. Status axes

- `spec_status` (front-matter): `draft → review → accepted → superseded | rejected`.
- `impl_status` (lock/index): `none → planned → in_progress → implemented → verified`; `verified` only from SpecEngine's own run (`spec verify --tests`, shipped 8a-1: `docs/canon/spec-verify-tests.md`), its evidence a `[[tested]]` block in `spec.lock` judged on read (shipped 8b-1: `docs/canon/spec-lock-tested.md`).
- `sync` — **computed only** (§5.3).
- `acceptance` (feature): `pending → accepted`.
- `has_open_proposal` — flag from the queue: the node is "in question"; the context bundle shows it.

### 3.5. `spec.lock`

```toml
recipe = 1                  # normalization recipe version: a better normalizer = an honest rebase

[[binding]]
node = "RULE-STAM-REGEN"
rev = 3                     # node revision the binding was verified against
symbol = "movement::stamina::regen_system"
relation = "implements"
file = "src/movement/stamina.rs"
file_blob = "5f1c9e…"       # git blob OID of the file: unchanged → binding fresh in O(1), no parsing
spec_hash = "b3:9f2c…"      # norm_hash of the node
ast_hash  = "b3:41aa…"      # canonical symbol hash
commit    = "a0cea48"
verified_by = "owner"       # owner only (CI writes nothing) — review record: who, when, against which revision; a test run's evidence: `[[tested]]` (8b-1)
verified_at = "2026-09-28"
```

Committed with the code, written only on the owner's terminal (ADR-0041), by `apply_proposal` only under `--editorial` (ADR-0043); `spec lock regen` resolves its conflicts, `spec lock rebase` carries an older format or `code_recipe` over (`docs/canon/spec-lock-rebase.md`). Shipped as `format = 1`, now `format = 2` (`norm_recipe`, `code_recipe`; per binding its `levels` and every level's digest in place of `ast_hash`): `docs/canon/spec-lock.md`. It turns "the spec matches the code" into a **verifiable fact at a specific commit**.

**What goes into `norm_hash`** (after Doorstop): the section text and semantic fields (`links`, for records `working_answer` etc.). **Excluded** are presentational and process fields: `title`, `status`, `tier`, `owner`, `reviewed`. Renaming a heading must not invalidate coverage. Shipped as recipe `specengine-norm/v1`, with the revision rule (ADR-0040): `docs/canon/node-revision.md`.

**Node revision `rev`** (after tracey and OpenFastTrace): a monotonic number in front-matter. `spec check --staged` in pre-commit **fails if a locked node's `norm_hash` changed with neither a `rev` raise nor an editorial refresh of its lock entries** (`rev-not-raised`). `spec bump` lists the nodes to raise and the line to write, writing nothing; the editorial way, without a new revision, is `spec approve --editorial` or `spec lock accept --editorial` (shipped: `docs/canon/node-revision.md` "Raising"). "Rewrote the meaning, coverage stayed green" is impossible, and typos make no false drift.

### 3.6. Shared library

A separate project `shared`: Bevy 0.19 conventions, test rules (probes, named mutations, "no mocks"), RON data rules, common glossary. A project node references it via `links: { adopts: [shared:PAT-PROBES@rev] }` with a pinned revision. A change in `shared` shows the project "update available"; SpecEngine never applies it itself.

## 4. Checks (`spec check`)

Canon: `docs/canon/spec-check*.md`; pending: 08 Phase 1; queue state → Phase 2; code → Phase 3.

## 5. Code: symbol index, bindings, drift

### 5.1. Symbol index: three layers

**Layer A (always, MVP) — tree-sitter.** Fast, incremental, no build: markers, item spans, canonical AST hash, heuristic `qpath`. If `qpath` is ambiguous (`#[path]`, twins across files, macros), the state is `cannot_verify`, not a guess; twins within one file (adjacent `impl`s, `cfg` twins) are named apart by a discriminator (`docs/canon/symbol-names.md` "Discriminator"). This is enough because **link identity comes from the marker in code**, not from the symbol path.

**Layer B (Phase 3) — Bevy's own schedule graph.** Bevy 0.19 `bevy_dev_tools::schedule_data` (features `debug` + `schedule_data`): `SerializeSchedulesPlugin` writes `app_data.ron` — schedules with their systems (full `type_name` paths), sets, ordering edges, conditions, access conflicts, `apply_deferred` sync points; **no observers and no plugins**. **Only it sees systems from macros, loops, generic instances and third-party plugins**: the truth for registrations, layer A reconciled against it. Obtaining it (verified on both pilots): a 6-line patch in 2 files (the two features, winit off, `ScheduleRunnerPlugin::run_once()`, `SerializeSchedulesPlugin`) on a scratch copy with its own `CARGO_TARGET_DIR`; a seconds-long headless run writes the dump before the first frame (assets may be left out); a scratch `HOME` keeps the user's settings untouched. The typed reader runs over the RON lexer; fields outside the pinned Bevy schema are counted, not fatal (the schema changes across minors: re-check on every Bevy upgrade). `bevy_mod_debugdump` stays a fallback (not needed so far). Reconciliation is one-to-one by schedule and terminal name (generic arguments dropped, a closure → its `fn`, `Pipe(a, b)` → `a`); every other dumped own-crate system is a miss with a named category.

**Layer A alone covers 93.4–100 %** of dumped own-crate systems on the pilots (threshold 95 %, counted per system, not per registration site); every miss was a `generic_instance` — instances of one generic system from a single site. Layer A cannot enumerate them, so layer B or C stays required (ADR-0020).

**Layer C (ADR-0020) — rust-analyzer as a library** (04 §1.7), crate `specengine-ra`, outside the core build graph: for what layer B does not cover (components, plain functions, methods). Entry point **`MonikerResult::from_def`** for the needed definitions only, not `StaticIndex::compute` (hover and docs for every token); type inference (~68 % of analysis time) is not needed. The `ra_ap_*` set is pinned to one **`=0.0.352`** and needs rustc ≥ 1.98 (04 §6). Result: a resolved moniker in SCIP grammar with two amendments (package version → `.`, `disambiguator` for adjacent inherent impls) and Bevy system registration by resolved types via HIR (`Semantics::resolve_method_call`). A load: `cargo metadata` (`--locked --offline`) → build scripts and proc-macro dylibs (`cargo check --compile-time-deps`) → database + proc-macro server, in its own `CARGO_TARGET_DIR`; it runs the project's own build scripts and proc macros. **Measured on both pilots** (release, proc-macro server on): cold load 33–65 s (8–10 s without the server), warm full pass ≈ 0.2 s, whole-process-group peak ≤ 3.76 GiB on the heavier pilot (≈ 6 % under the 4 GiB threshold), no crash, timeout or panic, monikers on 99.7–100 % of items. **Open for Phase 3**: items under attribute proc macros (`#[tokio::main]`-style) lose their moniker with the server: the scan does not follow an attribute expansion. As built (ADR-0049): `specengine-ra` speaks protocol v1 with no build script or proc macro (`docs/canon/layer-c-protocol.md`), spawned only by `spec resolve`, which stores one advisory snapshot per worktree (`docs/canon/layer-c.md`); never in the daemon or in the background. **An LSP client is not used for identity**: LSP has no monikers.

Layer A details:

- **Items and `qpath`** (Cargo target units, method names, ambiguity): `docs/canon/code-identity.md`; following `mod x;` is layer C. Macro-generated items are invisible, a stated limitation.
- **Bevy detector** (`specengine-code`; the node layer is inferred, not written by hand). Shipped (systems, observers, plugins and their uses, macro bodies read from tokens, `uncertain` categories, caps): `crates/specengine-code/README.md` "Modules" (`bevy`), "Rules", "Known limits and open minors". Built (10a-1, opt-in `[code] frameworks`): `#[derive(Component | Resource | Message | Event | EntityEvent | Reflect)]`, `impl Component for`, `.add_message::<T>()` and the registrations above as role rows of the code index, counted by `spec index`: `docs/canon/code-roles.md`.
- **Signature** — the text before the body (`fn regen_system(q: Query<…>, time: Res<Time>)`) goes into the context bundle instead of the body (built: `docs/canon/symbol-names.md` "Signature"; stored: `symbol-index.md`; read from 6a-3 and 7a). It is a targeted "repo map": unlike Aider's, it sees systems that are merely registered.
- Detector boundaries: registration via `inventory`/`linkme`/`bevy_auto_plugin` and hierarchies inside `bsn!` are invisible (declared limitations); completeness is checked by layer B. The `add_systems` signature is unchanged from 0.16 to 0.19.1; in 0.20-rc observers change again (`On<Add<A>>`), so observer reading goes through a Bevy-version gate.
- **User anchors** (option): instead of a marker a node may reference an ast-grep rule (`anchor: { rule: "...", inside: "mod player" }`). Needed for code where a marker cannot be placed, e.g. macros.

### 5.2. Canonical AST hash

The shipped recipes, their formulas, traps, measurement and limits: `docs/canon/code-hash.md` (`crates/specengine-code/README.md` "Hash recipe" points there): **`specengine-hash/v2`**, the whole-item hash `spec.lock` format 1 recorded, and **`specengine-hash/v3`** (5a-1 `hash-levels`), format 2's: a symbol's levels `sig`, `body`, `deps` (beside `path`, the lock key) and fingerprints `skeleton`, `quote`, `body_bytes`. **A binding declares which levels it depends on** (`// @implements RULE-X@3 [sig]`, default `[sig, body]`: `code-identity.md` "Marker grammar"): an interface requirement `sig`, an invariant `body` + `deps`, a "lives here" note `path`, so a refactor is not an alarm the owner learns to ignore. Recorded since 5b-1a (`docs/canon/spec-lock.md` "Entry"), judged by them since 5b-1b (`docs/canon/spec-verify.md` "Cascade").

- Option `--deep`: hashes of called functions from the same crate are added, depth 1.

**Following renames and moves — the anchor-state vocabulary of code-graph-rag (cgr)**, which agents already see via MCP:

| Anchor state | When |
|---|---|
| `EXACT` | marker in place, symbol found (reverting the edit returns the state to `EXACT`) |
| `MOVED` (+ `moved_from`) | a key gone, its marker on one new key of its node matching by fingerprint, one to one |
| `AMBIGUOUS` (+ `candidates`) | several match, either side; the owner decides |
| `LOST` | nothing found |

cgr's `STALE` (body changed) is our `code_ahead`. The anchor state answers "where is the symbol"; `sync` (§5.3) answers "does the meaning still match".

Following a rename and telling copies apart takes three fingerprints, not one (cgr technique; `code-hash.md` "Fingerprints"): `body` for drift, `skeleton` (survives a rename, coincides for copies), `quote` (tells copies with one skeleton apart); per-branch skeletons giving a change ratio are Phase 4. A body under the triviality threshold (`code-hash.md` "Triviality", limpet's 124 B) is **not followed**: "a missed follow heals as STALE, a false follow lies forever". A rename is "symbol vanished + a marked one with its body, or its skeleton in its file, appeared", one to one (`docs/canon/spec-verify-anchors.md`). With identical `qpath`s in one file a discriminator applies (`docs/canon/symbol-names.md` "Discriminator"), and resolution does not depend on row order in the DB.

**`qpath` lookup** — through a suffix index from day one (stored: `docs/canon/symbol-index.md` "Tables"; the tiers: `docs/canon/symbol-reads.md` "Lookup"): in cgr a linear scan of the name registry ate 48 % CPU; the index sped this up 178–382×. `find_symbols` accepts both a name and `path:line` (returns the definitions covering the line, innermost first); ranking: exact → path suffix → same name. Every resolved link carries a resolution confidence (`exact | heuristic`), and destructive operations (rebinding, ID rename) **refuse** to act on a heuristic without an explicit flag.

**Reply to every write** (cgr "structural delta" contract): `spec verify --json` returns `delta` `{symbols: {added, removed, renamed, changed}, bindings: {moved, ambiguous, lost, stale}, affected_nodes, tests_reaching}`, no `ms` (no timing in output); `tests_reaching` built in 7a-1, `symbols` in 7b-2 under `--changed --json` (`docs/canon/spec-verify-output.md` "JSON"). No `spec check --base <ref>`: a project's pre-commit or CI runs `spec verify --changed`.

**Performance is not a concern** (research, several hundred kLOC, 14 cores): parse + hash ~112 MB/s with rayon and one `Parser` per thread (`thread_local!`); no caching or incremental parsing for the hash layer, the complexity goes into correctness (the code index re-derives only files whose key moved: `symbol-index.md` "Cache key and cross-file pass").

**`syn` 3 + `extra-traits` is not the digest** (ADR-0021): no error recovery (whole file or nothing), a trailing comma and `///` -> `#[doc]` change its hash, 94.5-94.9 % stable on the pilots after normalisation, time ratio ~0.55; only the comparison behind `specengine-eval`'s `syn` feature.

### 5.3. Markers and the sync matrix

**Marker grammar** and **RON binding** (own lexer, §9): `docs/canon/code-identity.md`. **Rust binding**, a marker's ID and revision states (`@2` on `rev: 3` is `spec_ahead`, `@4` `predated`, no `@N` `unversioned`), weak mentions, `spec refs`: `docs/canon/code-bindings.md`. **Revision in the marker** (`@3`, ADR-0018, tracey discipline): the code is brought to the new text first, then the marker is raised, visible in the code diff (`docs/canon/architecture-code.md#markers`).

**Drift-check cascade** — the next level runs only if the previous one said "changed":

1. **git blob OID** of the file matches the lock → all bindings in the file are fresh, no parsing, only a binding's level sets compared (Swimm `file_blobs` technique). "Which nodes could this commit touch" reduces to a set intersection of changed paths;
2. *(dropped: a normalized-text fallback would pass a symbol that does not parse, which is `cannot_verify`, exit 2; `docs/canon/spec-verify.md` "Cascade")*;
3. **the declared levels' digests** (§5.2) of every kind (an item, a module, a RON value): the lock's and the markers' levels united, minus `path`; a `[path]`-only binding stops before (`docs/canon/spec-verify.md` "Cascade");
4. *(optional, later)* **LLM audit** only over nodes flagged at steps 2–3. The audit runs in a **clean context** of a separate agent without Edit/Write, and every behavioural claim must carry a `file:line` quote.

| spec_hash ≠ lock | a level digest ≠ lock | sync | Action |
|---|---|---|---|
| no | no | `ok` | — |
| yes | no | `spec_ahead` | a `drift` item (`docs/canon/proposal-drift.md`): approve, `--editorial` for `same_revision`, or reject; a "bring code to spec" task: `reject --follow-up code` (`docs/canon/proposal-completion.md` "Reject") |
| no | yes | `code_ahead` | a `drift` item: approve accepts the code (lock) or reject (`--follow-up code`: a task to fix the code; `--follow-up spec`: a task to propose a spec edit) |
| yes | yes | `conflict` | a `drift` item; `spec lock diff REF`: git's hunks of both sides since the lock entry (ADR-0053) |
| — | symbol not found | `broken_binding` | marker removed or symbol renamed, not followed (§5.2); a `drift` item, its approve locking what accept finds |
| node accepted, no bindings | | `unbound` | `spec health` row 5, the nodes `[[health.bound]]` selects (`docs/canon/health-code.md`) |
| marker `@N` > node `rev` | | `predated` | error: reference to a non-existent revision |
| unparseable / symbol ambiguous | | `cannot_verify` | **never counted as `ok`**; shown separately |

`spec verify` verdicts follow the amiss discipline: **Fix** (broken by this change), **Check** (a human should re-read), **Pre-existing** (predates the change, goes to the backlog). Exit codes: **0** — nothing blocks, **1** — a Fix finding blocks, only under the project's own `[verify] mode` (ADR-0042), **2** — the run cannot be trusted, no verdict (`docs/canon/spec-verify.md` "Verdict and exit"; the backlog: `spec propose drift`, `docs/canon/proposal-drift.md`). Changing spec and code in the same change is not drift; it is a `conflict` only when revisions disagree.

Git as the truth gives "since verification" diffs: an entry's `commit` and `file_blob` hold the old spec text and code; `spec lock diff` compares them with the working tree (ADR-0053).

### 5.4. Tests as evidence

`spec verify --tests [--task T]` (shipped 8a-1: `docs/canon/spec-verify-tests.md`, ADR-0044) runs the tests carrying `@verifies` for the selected nodes through the project's own `[verify] tests` argv template, never a runner SpecEngine names (ADR-0008, ADR-0027): one invocation per distinct argv, a probe first, only on the owner's terminal after one `[y/N]`, over a clean committed tree. Each started run is a `verify.tests` queue event (command, commit, outcomes, output hashes), no `runs` row. The `implemented → verified` transition is made **by SpecEngine from the result** (shipped 8b-1: a pass commits its `[[tested]]` evidence to `spec.lock` under the same `[y/N]`, judged on each read, `docs/canon/spec-lock-tested.md`), not by an agent's self-report.

### 5.5. Node evidence level

Computed, shown in the UI and the context bundle. The answer to "agents get their power from the test suite, not from prose":

| Level | Evidence |
|---|---|
| 1 | a bound **passing test** (`@verifies`) run by SpecEngine (`spec verify --tests`; recorded as `[[tested]]` since 8b-1) |
| 2 | a **deterministic machine assertion**: e.g. "system X in schedule Update after Y", "component Z requires W" — checked by extracting `add_systems`/`#[require]`; no slice yet (`constant-census.md` D9) |
| 3 | a fresh binding to a symbol (AST hash matches) |
| 4 | an LLM-audit verdict with a `file:line` quote |
| 5 | prose only |
| — | `non_verifiable`: the node is explicitly marked unverifiable (procedural principle, lore) |

The coverage requirement is set **on the node**, not globally (OpenFastTrace `Needs:`): `needs: [impl, test]` on an invariant, `needs: []` on an explanation. Not built: Health's row 5 selects by the project's `[[health.bound]]` rules (`docs/canon/health-code.md`).

## 6. Context bundle (`get_context_bundle`)

Shipped in Phase 1 as `spec bundle` (CLI pass 4): layers by link type, budget, fitting, the tail and `bundle_hash`: `docs/canon/spec-cli-bundle.md`; in Phase 3 (7a-2) target bindings (`qpath`, file, **signature**, layer, `sync`) and `@verifies` tests as layers 5 and 9: `docs/canon/code-reads.md`; in Phase 7 (`code-claims`) layer 11, the rules the markers on and beside the targets' bound code claim, each named even when left out: `docs/canon/code-claims.md`. Not delivered yet: open proposals in layer 2 and task bundles (`--task`, `bundle_task` 10k tokens, Phase 2); ancestors' invariants, criteria's named mutations; the `bundles` log and the follow-up-reads signal: over three follow-up reads after a bundle are recorded in `runs` as "bundle/tree incomplete".

## 7. Proposals, owner queue and gates

The full scenario is in `06-workflows.md`. The engine invariants:

1. A discrepancy comes **with evidence**, a **gap type** and **priced options**; a question with a working answer and the other way's price (`docs/canon/agent-intake.md`).
2. It is validated before the owner sees it: introduced findings attached, never refusing (`docs/canon/proposal-queue.md` "Creation").
3. **Deduplication** against accepted decisions and the queue: re-asking a settled question is the most expensive noise in the queue (canon `agent-intake`).
4. `approve` calls `apply_proposal` (`docs/canon/proposal-apply.md`; a question or discrepancy: a decision record, `decision-apply`): applied where raised (ADR-0004, ADR-0032), one commit `spec: apply PR-0042` with provenance (ADR-0005); revisions: `docs/canon/proposal-revisions.md`. Under a project's committed `[auto]` rule SpecEngine's code alone approves a covered `update` or `create`: a pack's task-bound ones as its task lands, a hub's sole owner's over `/mcp`, each commit `Delegated-by:` (ADR-0081, ADR-0082, `docs/canon/auto-mode.md`; planned for 0.47.0).
5. **Nothing blocks** (ADR-0012): several proposals may be open on a node; on apply each rebases from its `base_hash` by three-way merge, a conflict refused with its text (shipped; resolving it in a UI diff: later). The only control point is **task approval by the owner**: `claim_task` from MCP hands out only `ready`, and `ready` is set by a human on a terminal, or by the `[auto]` rule for the tasks of a pack he started there (ADR-0081).
6. **Reconciliation with the working answer**: agent code written before the decision carries `// @assumes PR-…`; a decision diverging from the working answer creates a follow-up task (not built: `spec health` row 4 lists each such marker, `docs/canon/health-code.md`).
7. **Task staleness** (`docs/canon/task-package.md`): a `spec_snapshot` node changed in the compared place sets an informational `stale` per read, with the diff; its own proposals applied there refresh the snapshot.

## 8. Operational-state reliability

**SQLite.** `rusqlite` `bundled`, FTS5, PRAGMAs, `Immediate` writes, the walk, the queue's own `user_version` steps: shipped (store README, `docs/canon/proposal-queue.md`). Still to come: a periodic `PRAGMA optimize`; WAL fails on network and synced file systems, so the DB lives in the user's data directory (`crates/specengine-cli/README.md`) and the daemon warns about a repository on iCloud Desktop/Dropbox; watching by `notify` 8.2 (not 9.0-rc) + `notify-debouncer-full` 0.7 (merges atomic saves by file ID). Queue backup: `docs/canon/queue-backup.md`, never in git; `docs/generated/queue.md`: `task-package`.

## 9. Technology stack (versions — in `04-prior-art-and-stack.md` §6)

| Layer | Choice | Why |
|---|---|---|
| Language | Rust 2024 | consumer projects are Rust; native tree-sitter; one binary |
| HTTP | axum + tokio, SSE via `axum::response::sse` | the standard; SSE instead of WebSocket |
| MCP | official `rmcp` 3.5 (stdio + Streamable HTTP, both protocol eras) | see 04 §3–4 |
| DB | SQLite (`rusqlite` bundled, FTS5) | local, no server |
| Markdown | `pulldown-cmark` (heading attributes, offsets) | `{#ID}` sections and exact spans for patches |
| YAML | `serde-saphyr` | `serde_yaml` is deprecated, forks unmaintained since 2024 |
| AST | `tree-sitter` 0.27 + `tree-sitter-rust`; RON — own lexer | `tree-sitter-ron` 0.2.0 has no crate API for 0.27 (only beside a second C runtime: undefined behaviour, broke Rust parsing), rejects `#![enable(..)]` and raw strings, 5–6× slower; the lexer is parse-clean on 97.5–100 % of pilot files (the rest malformed). Resolved identity — layer C (§5.1) |
| Hash | `blake3` | fast, stable |
| Git | system `git` via `std::process` | worktrees, diff, `merge-file`, show without bindings |
| Watch | `notify` | live drift in the daemon |
| CLI | `clap` 4 | — |
| UI | `ui/README.md` | ADR-0011, ADR-0033 |
