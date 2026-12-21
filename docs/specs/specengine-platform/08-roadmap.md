---
class: spec
status: in-progress
scope: [specengine]
ref: research-2026-09-28
---

# 08. Roadmap: phases, import, criteria, risks

## 1. SpecEngine repository layout

Built: `CLAUDE.md` "Layout", each subtree's README; planned crate roles: 05 §1. Still to come: `specengine-http`'s other writes, `spec mcp` and `/mcp` (on a trigger), alias `specengine`.

## 2. Phases

The open work, its order and the time left (open items' estimates summed, the pool excluded; rough, for one developer with agents): the generated view `docs/generated/roadmap.md` or `spec roadmap`, over the plan items in `docs/roadmap/` (`docs/canon/spec-roadmap.md`). Releases, in `[roadmap]`'s order: `mvp` the rest of Phases 0-2, `v1` Phases 3, 4 and 6, `v2` Phase 5, `v3` Phase 7 through the hosted hub, `v4` the trade workspaces, the writer studio and the board's hand-off, `v5` a Jira-like UI over the pipeline (Phase 7, "Release scope", "v4 scope", "v5 scope"); v4's unstarted tail is in the pool. **MVP = Phase 0-2 on CLI + MCP**, no web UI. Enough for the main requirement: reading tasks, sending them back for elaboration, approval, the discrepancy queue.

### Phase 0. Decisions and spikes — done 2026-09-29

- ADR-0001…ADR-0025 with canon diffs; spikes: `docs/features/phase-0-spikes.md`.
- Carried to Phase 1: pre-code reading (tracey sources and a run on one pilot crate, input for ADR-0019; limpet `anchor.rs`, sem, cgr docs, fiberplane/drift, amiss, `/speckit.converge`).
- **Hold W** (`docs/canon/documentation-system.md` §1) is a standing rule: each task extracts its slice of 04-08 into `docs/features/<slug>.md` and moves the truth into canon on shipping; an exhausted section of 04-08 is shortened, an exhausted document gets `status: shipped`. Worst W (`spec check`'s summary): ~108 KB against <= 40 KB, driven by 05 and 04.

### Phase 1. Reading core — done 2026-10-05

- Shipped (open questions: crate READMEs, `docs/canon/*`): the parser, the SQLite/FTS5 index, CLI passes 1, 3 and 4 (`bundle`), check increments 1-4 (`check` to `--changed`, the gate, process rules ADR-0031), index compaction, shards (ADR-0028, ADR-0030), MCP stdio reads, layer A identity, pilot schemes (§3 AC-10), import records, gaps and layout (§3 AC-6, §4.3), token calibration, pilot W (§3 AC-1, `docs/canon/w-measurement.md`).
- **Pilot projects** (ADR-0008): `specengine.toml` and an importer for each, dry-run import, "before / after / hashes" reports; W on every task document.
- **Migration order** (owner, 2026-10-05; no ADR, `docs/features/pilot-w.md` AC-12): pilot A first, then B, after an ADR on hyphenless codes superseding ADR-0009 (decision table there).

### Phase 2. Queue and tasks — in progress since 2026-10-05  ⟵ value for the owner

- Slices: `proposal-apply` (1: `apply_proposal` for `update`), `queue-export` (2: backup, restore), `agent-intake` (3: MCP intake), `queue-path-targets` (4: path targets), `plugin-skills` (`.mcp.json`, skills; owner's check open) shipped 2026-10-05; `decision-apply` (5: answers as decision records), `daemon-read` (`specengine-http`) shipped 2026-10-06; `proposal-kinds` (6: `create`), `task-package` (7, ADR-0027) shipped 2026-10-07 (UI: Phase 4); `decision-staging` (ADR-0035), `plugin-gate`, `round` (ADR-0038), `ui-round` (Phase 4), `plugin-roles`, `spec-serve` 2026-10-08; `kind-{interpretation,decision,amendment}`, `health-left` (`docs/canon/health.md`) 2026-10-09.
- MCP lever (Phase 0 spike): `_meta["anthropic/maxResultSizeChars"]` (500 000) declared; open: does it act, the maxima (`docs/canon/mcp-read.md` "Owner's check": 48-60 k on 2.1.288).
- MCP: `get_task`, `claim_task`, `submit_plan`, `report_run`, `complete_task` shipped; no tool takes a choice from an agent or decides (ADR-0035, ADR-0054); the owner's staging forms: Phase 5.
- Daemon `spec serve` shipped (the UI inside since Phase 4 `ui-embed`): `specengine-http` per data directory; `spec mcp` on a trigger (05 §1 (6)); no gate needs it (ADR-0039).
- **Plugin** (06 §8; `docs/canon/plugin.md`): the gate hook, skills, stack-neutral roles, `/specengine:feature` shipped; other hooks (07 §4) later; stack roles from a profile plugin or the project (ADR-0027).
- Live check: 2-3 real tasks of **each** pilot project go through the full cycle (ADR-0008); stack neutrality done 2026-10-08: `fixtures/spec-c` (07 s1.2 P2-5).

### Phase 3. Code and drift

- Shipped (specs `docs/features/<slug>.md`, canon `docs/canon/`): 2026-10-10 `code-refs`, `norm-hash` (ADR-0040); 10-12 `spec-lock` (ADR-0041); 10-13 `spec-verify` (4a, ADR-0042); 10-14 `rev-discipline` (4b-1, ADR-0043); 10-15 `rev-rule` (4b-2), `drift-queue` (4c-1, ADR-0045), `drift-follow-up` (4c-2); 10-16 `hash-levels` (5a-1), `hash-levels-ron` (5a-1b), `hash-levels-eval` (5a-2), `symbol-discriminator` (6a-1), `symbol-index` (6a-2), `symbol-reads` (6a-3), `code-tools` (6b-1, plugin 0.9.0), `verify-tests` (8a-1, ADR-0044), `bevy-roles` (10a-1), `bevy-roles-reads` (10a-2, plugin 0.10.0); 10-19 `health-code` (9a-1, ADR-0047, ADR-0051), `health-code-ui` (9a-2), `health-ui-follow-up` (9a-3), `citation-sweep`, `layer-c` (11a-1, ADR-0049), `layer-c-resolve` (11a-2), `constant-census` (12a); 10-20 `hash-levels-use-lists` (5a-1c), `lock-levels` (5b-1a, ADR-0050), `lock-rebase` (5b-2), `lock-levels-verify` (5b-1b), `anchor-states` (5c), `verify-task` (8a-2); 10-21 `verify-node` (6b-2a), `check-binding` (6b-2b), `show-bindings` (7a-1), `bundle-bindings` (7a-2), `impact` (7b-1, plugin 0.15.0), `impact-since` (7b-2, plugin 0.16.0), `tested-evidence` (8b-1, plugin 0.17.0), `tested-reads` (8b-2, plugin 0.18.0), `health-drift` (9b-1), `health-drift-ui` (9b-2), `hygiene-pass` (RM-0029 from the pool: the review nits of 5b-1b, 5c, 8a-2).
- The owner's pilot runs: TE-1 (5a-2) passed 2026-10-20, rerun after 5a-1c; TE-6 (11a-2) passed 2026-10-22 (`docs/features/layer-c-resolve.md`); open: TE-3 (6b-1), TE-4 (6a-3, 12a), TE-7 (9a-1, 10a-1, 9b-1), TE-8 (10a-2), TE-9 (8a-1), TE-5 (6b-2a, 6b-2b), TE-6 (7a-1), TE-5 (7a-2).
- 5b-1a froze the bytes TE-1 measured: an edit of `specengine-code`'s `levels.rs`, `hash.rs`, `ron/` or `Cargo.lock`'s tree-sitter entries that moves a digest is a recipe bump and a rebase of every lock (ADR-0050); 5a-1c was the last change before it.
- Symbol index (layers A tree-sitter, B the Bevy `schedule_data` dump, C `ra_ap_ide`, ADR-0020; generic instances need B or C, 05 §5.1), Bevy detector on resolved types, signatures in the bundle.
- Layer C: `spec resolve` stores rust-analyzer's monikers as an advisory snapshot (shipped 2026-10-19: `docs/canon/layer-c.md`); `spec symbols` and `find_symbols` show it (11a-3, shipped 2026-10-22: `docs/canon/layer-c-reads.md`). 11b `layer-c-macros` (RM-0022) not triggered: with the proc-macro server on no item gains a moniker (A loses 1, 0.01 %; B 19, 0.25 %; cold 3.9 and 6.3 times), under its 1 % trigger; re-measured on a new pilot (`crates/specengine-ra/README.md`).
- Markers `@implements/@verifies/@configures/@assumes` (revision `@N`), `spec.lock`, `lock accept [--editorial]`, `lock regen`, `lock rebase` (shipped: `docs/canon/spec-lock.md`), drift cascade, `spec verify [--changed | --staged]` (shipped: `docs/canon/spec-verify.md`), `spec verify --tests` (shipped: `docs/canon/spec-verify-tests.md`), `spec verify --task` (shipped: `docs/canon/spec-verify-scope.md`), `spec propose drift` (shipped: `docs/canon/proposal-drift.md`), `spec reject --follow-up` (shipped: `docs/canon/proposal-completion.md` "Reject"), `spec bump` (shipped: `docs/canon/node-revision.md` "Raising"), per-level hashes and fingerprints (shipped: `docs/canon/code-hash.md`, figures `docs/canon/code-hash-eval.md`; recorded by lock format 2: `docs/canon/spec-lock.md`; judged by verify: `docs/canon/spec-verify.md` "Cascade"), `refs` (shipped: `docs/canon/code-bindings.md`), `unmapped`, `spec impact` and `get_impact` for a node, a symbol or the code since a revision (shipped: `docs/canon/spec-impact.md`).
- ID citations in code become **weak** `mentions` (shipped: `spec refs` lists them); markers only in new or touched code (ADR-0016).
- Machine bindings `check → const → test` (slice 12): free string constants whose whole value is a record's code are reported as candidates (12a), bind a node without a marker only under a decision amending ADR-0020 (12b), and what reaches them is listed, never evidence (12c); nothing writes code (ADR-0016).

### Phase 4. Web UI

Screens and SSE per 07 s3, begun on mocks (ADR-0033, `ui/README.md`): `ui-shell` shipped 2026-10-05, `ui-tree-node`, `ui-graph`, `ui-tasks`, `ui-home` and `ui-markdown` (ADR-0036) 2026-10-06, `ui-health`, `ui-live`, `ui-live-tasks` 2026-10-07, `ui-round` 2026-10-08, `ui-embed` (the UI inside `spec serve`) 2026-10-10. The drift screens (RM-0011), split 2026-10-21 into `ui-node-bindings`, `ui-drift-evidence` and `ui-tree-drift`, UI only, all shipped 2026-10-21 (`docs/canon/drift-screens.md`); the lock diff inspector moved to RM-0033 (ADR-0053): `lock-diff` (`spec lock diff`, the daemon's `lock-diff`, the UI's types) shipped 2026-10-21 (`docs/canon/spec-lock-diff.md`), then the Bindings tab's panel `lock-diff-ui` (`docs/canon/lock-diff-panel.md`), UI only, shipped 2026-10-21: RM-0033 done.

### Phase 5. Maturity

- Full migration of the pilot projects (order: Phase 1). A was migrated 2026-10-07 through a pilot-side wrapper (§3 AC-6); RM-0013 has SpecEngine replay it alone from config, nothing written into the pilot: `import-homes` (shipped 2026-10-22: `[definitions] home`, `[layout] inherit`), `import-lead-ins` (shipped 2026-10-30: wrapped lead-ins, a `not_taken` count, the emitted scheme keeping the before walk); the owner's replay stays open; check parity: RM-0039 (before 2026-12-31), RM-0040. Then B (RM-0014).
- A `shared` project (common library) linked from several projects.
- The owner's staging forms over MCP, form mode (ADR-0054): `review_proposal` (`review-form`, RM-0012), then `approve_task` (`task-stage`, RM-0038, its own ADR).
- Metrics and compaction, URL-mode elicitation onto UI cards (staging only, ADR-0035); notifications moved to Phase 7 (RM-0017).
- Optional: queue export to Beads/Task Master, spec digest into `AGENTS.md`/`CLAUDE.md` for external reviewers. No vector search (04 §2.1).

### Phase 6. Planning: roadmap and pool (moved before the rest of Phase 3 by the owner's decision, 2026-10-20)

Releases, priority, a `depends_on` chain, range estimates, a computed position, the pool; plan items are files in git (ADR-0052). Slices decided 2026-10-20 under the owner's pre-approval, review open, each scoped in its spec. Shipped 2026-10-20 (`docs/canon/spec-roadmap.md`): `roadmap-items` (1a; the open work seeded once as items in `docs/roadmap/`, read by `spec roadmap`), `roadmap-view` (1b; the generated view replacing §2's slice lists, its "~N weeks" and "Total"), `roadmap-position` (2a; this repository's open tasks on `spec roadmap`, read-only) and `roadmap-surfaces` (2b; `spec task show --next` by the plan, the package's `roadmap`, MCP `get_roadmap`, the daemon's uncut route, plugin 0.11.0). Shipped 2026-10-21: `roadmap-screen` (3a; the Roadmap screen, read-only: lanes, the chain canvas; `docs/canon/spec-roadmap-screen.md`), completing Phase 6's roadmap feature; 3b `roadmap-moves` (a move staged from the screen) was parked on N12 (`roadmap-items.md`), unparked 2026-11-03 by ADR-0062, no spec file. 6b-2 (RM-0005), split 2026-10-21 into 6b-2a `verify-node` (the CLI) and 6b-2b `check-binding` (MCP, plugin 0.12.0), shipped 2026-10-21. 7a (RM-0006), split 2026-10-21, both shipped 2026-10-21 (`docs/canon/code-reads.md`): 7a-1 `show-bindings` (`spec show --bindings`, `get_node` `with: ["bindings"]`, `delta.tests_reaching`, plugin 0.13.0), 7a-2 `bundle-bindings` (layers 5 and 9, the package's `bindings`, the Bundle tab's rows, plugin 0.14.0); tree counters deferred to RM-0034. 7b (RM-0007), split 2026-10-21, both shipped 2026-10-21 (`docs/canon/spec-impact.md`): 7b-1 `impact` (`spec impact REF | --symbol`, MCP `get_impact`, plugin 0.15.0), 7b-2 `impact-since` (`--since REV`, `verify --changed --json`'s `delta.symbols`, plugin 0.16.0); 8b, split 2026-10-21: 8b-1 `tested-evidence` (RM-0008), shipped 2026-10-21 (`docs/canon/spec-lock-tested.md`: format 3, the run's evidence commit, plain verify's and `check_binding`'s `tested`, plugin 0.17.0) and 8b-2 `tested-reads` (RM-0032), shipped 2026-10-21 (the reads' `tested`, `spec-lock-tested.md` "Reads", plugin 0.18.0). 9b (RM-0009), split 2026-10-21: 9b-1 `health-drift` (`docs/canon/health-drift.md`: `spec health`'s row 6, plain verify's judge in-process over the call's code index; the route, the daemon keys, the UI's types) and 9b-2 `health-drift-ui` (Health draws row 6), both shipped 2026-10-21, closing the 6b-2 to 9b chain; RM-0011, the drift screens, followed (Phase 4), then RM-0033's `lock-diff` and `lock-diff-ui`, both shipped 2026-10-21: RM-0033 done; then RM-0010 `layer-c-reads` (11a-3), shipped 2026-10-22 after the owner's TE-6. The draft `docs/features/roadmap.md` is abandoned as split.

### Phase 7. Full cycle: flow, board, trace, then a hub (planned 2026-10-30; first result closed 2026-10-31: steps 0-7 and 7a-7d shipped, the gate, step 7e, passed; step 8 `hub-identity` and step 9a `hub-team` shipped 2026-11-01, step 9b `hub-confirm`, step 10a `apply-outputs`, step 10b `hub-git`, step 11 `hub-mcp`, step 11b-1 `hub-deploy`, step 11c-1 `hub-accounts` and step 11c-2 `stream-life` 2026-11-03; step 12 `scale-reads` split in five 2026-11-03, 12a `flow-linear`, 12b `scale-eval`, 12c `edge-table`, 12d `store-reads` and 12e `read-trust` shipped 2026-11-04, closing step 12; release `v3` scoped to the hosted hub 2026-11-04, its code items RM-0073 `spec-ids` and 11b-2 `hub-ops` shipped 2026-11-04: next the owner's gate 11b-3, `v0.29.1` tagged 2026-11-06; 10c `board-in-git`, step 13 `zone-index` onward and RM-0070 deferred to `v4`; `v4` re-scoped 2026-11-08: the trade workspaces and the writer studio first, RM-0080 to RM-0090, then steps 13-21; its step 0 `local-landing`, 1a `workspaces`, 1b `ui-languages`, 2a `flow-scope`, 2b `writer-studio` and 2d `ui-languages-sweep` shipped 2026-11-09, 3a `board-handoff` 2026-11-09 and 3b `card-tasks` 2026-11-10, closing `v4`; `v5` scoped 2026-11-10, a Jira-like UI over the pipeline, RM-0093 to RM-0100, v4's unstarted tail to the pool; its step 1 `design-foundation` shipped 2026-11-10)

**Goal.** One tool for the whole development cycle of a game or any project. Writers, with an AI over MCP, build a flow diagram with branches, loops, reuse and collapsible groups. One plain kanban board carries the work of every trade. Cards and brief sections link both ways; accepted cards confirm the brief and fill a timeline; a changed brief marks its cards and records the consequences. Code binding is phase two and stays as it is: markers, `spec.lock`, verify, the gate, terminal approvals, local `T-` tasks and layers A-C.

**First result, closed 2026-10-31: steps 0-7e, 34.5-52 pipeline hours, local, no server.** The owner, alone on the local daemon, has his AI write a real flow from an empty project, sees it collapse, cuts cards and moves them; accepted cards confirm their nodes, a changed node marks its cards, and the timeline fills. Trace (`card-trace`, `trace-views`) belongs to this result. Steps 0-7 (27-43 hours) shipped 2026-10-31; a trial the same day showed the cycle works and costs too much, so the closing group, steps 7a-7e, 7.5-9 hours, stood before the hub. `trace-truth` (7a), `proposal-rehearsal` (7b), `flow-authoring` (7c, RM-0068) and `screen-fit` (7d) shipped 2026-10-31; the gate, step 7e, the re-run of the trial, passed the same day and closed the result (its record below). Step 8, `hub-identity`, shipped 2026-11-01 (ADR-0058, ADR-0059, `docs/canon/hub.md`), steps 9a to 11c-2 by 2026-11-03, step 12's five slices 2026-11-04, 10c deferred; the hub waits for RM-0073, 11b-2 and the gate ("Release scope" below); RM-0070 `trial-followups` keeps what the trials left and blocks nothing. The team result, steps 0-11c with `board-in-git`, `hub-deploy`, `hub-ops`, `hub-accounts` and `stream-life`, is 64-95 hours; everything is 96-147 hours. Hours are pipeline hours at the measured pace (15 items, 33-54 "days", 37 hours), with a 1.25-2x margin for undecided design. Items keep them in their body, never in `estimate:`, whose unit is human-paced days, so the view counts them unestimated.

**This reverses the single-user premise, at step 8.** The owner cancelled it on 2026-11-01: ADR-0058 `hub-mode`, issued by step 8, replaces the decision "One user, a local daemon; server and multi-user mode are out of plan". Nothing before step 8 depends on that reversal: steps 0-7e run on the local daemon, which stays as it is, and the work can stop after the gate with a whole local tool.

| Step | Slice | Item | Result | ADR issued | Hours | After |
|---|---|---|---|---|---|---|
| 0 | `full-cycle-decisions` | RM-0041 | Owner's round, two ADRs, this plan | ADR-0055 `flow-graph`, ADR-0056 `cards` | 3-5 | - |
| 1 | `flow-links` | RM-0042 | `follows`, `uses`, `supplies`, labelled edges, impact, bundle | - | 2-4 | 0 |
| 2 | `flow-read` | RM-0043 | `spec flow`, `get_flow`, lifted edges, gap rows | - | 3-5 | 1 |
| 3 | `flow-canvas` | RM-0044 | Collapsing groups, gap marks, text twin | - | 4-6 | 2 |
| 4 | `card-store` | RM-0045 | Cards, flows, events, CLI and MCP tools | - | 4-6 | 0 |
| 5 | `board-ui` | RM-0046 | Board, filters, card panel, write routes | ADR-0057 `card-accept-page` | 4-6 | 4 |
| 6 | `card-trace` | RM-0047 | Targets, suspect, clearing, re-estimate, corrections, rollup | - | 4-6 | 4 |
| 7 | `trace-views` | RM-0048 | Flow badges, `stage:`, timeline lanes, a node's cards | - | 3-5 | 3, 5, 6 |
| 7a | `trace-truth` | RM-0066 | A nested edit marks, counts stop at containers, `get_card` shows its mark | - | 2-2.5 | 7 |
| 7b | `proposal-rehearsal` | RM-0067 | `dry_run`, no false `ref-dangling`, `spec approve --open` | - | 1.5-2 | - |
| 7c | `flow-authoring` | RM-0068 | `write-flow` skill, remedies in gap rows, errors that teach, `spec init` comments | - | 2-2.5 | 7b |
| 7d | `screen-fit` | RM-0069 | A drop lands on an empty column, a clean flow takes the width | - | 1 | 7 |
| 7e | gate: the trial again | - | Done 2026-10-31: the re-run below, no code; closed the first result | - | 1 | 7a-7d |
| 8 | `hub-identity` | RM-0049 | Public origin, identity header, the login as the actor of five card writes; nothing that confirms | ADR-0058 `hub-mode`, ADR-0059 `hub-identity` | 3.5-4.5 | 0 |
| 9a | `hub-team` | RM-0071 | `[team]`, the fence's classes; accept, clear, stages and round answers under a login; no spec file changes | ADR-0060 `hub-team` | 2.5-3.5 | 8 |
| 9b | `hub-confirm` | RM-0050 | One click confirms one stage, a commit in the hub's checkout, nothing pushed; `Decided-by`, a person in `Author`; `door.rs` extended; plugin 0.29.0 | ADR-0061 `hub-confirm` | 3-4 | 9a |
| 10a | `apply-outputs` | RM-0072 | Shipped 2026-11-03: the index in every apply commit, rendered from the committed tree, terminal and hub, never refusing; a hub mints `PR-` from a stored floor, `PR-100001`; no network | ADR-0062 `apply-outputs`, ADR-0063 `hub-ids` | 2-3 | 9b |
| 10b | `hub-git` | RM-0051 | Shipped 2026-11-03: a `--push` hub fetches, merges never rebasing, pushes, apart from any confirm; the sole writer a convention; credentials git's; push status and "N not pushed" in the UI; `spec sparse-set` | ADR-0064 `hub-push` | 3-4.5 | 10a |
| 11 | `hub-mcp` | RM-0053 | Shipped 2026-11-03: `/mcp/<slug>` on a hub, both eras, in the project's turn; sessions bound to a login and capped; the login the author and the card's actor; 17 tools that decide nothing; `Authorization` refused elsewhere | ADR-0065 `hub-mcp` | 6-9 | 8 |
| 11b-1 | `hub-deploy` | RM-0064 | Shipped 2026-11-03: `scripts/deploy/`, the image workflow: Docker compose, Traefik TLS, Authelia with the step-up, a per-person MCP secret, the entrypoint, moving a project, `Author.login` checked on decode; no network in its tests | ADR-0066 `hub-image`, ADR-0067 `hub-door` | 3-4 | 8, 9b, 10b, 11 |
| 11c-1 | `hub-accounts` | RM-0065 | Shipped 2026-11-03: the deployment's `hub-admin` in a one-shot `admin` service with no network: add, disable, enable, reset, MCP secrets, list, check, an act log; the door re-reads a person on every request; `spec team`; no account code in a crate | ADR-0068 `hub-accounts`, the owner's confirmation open | 2.5-3.5 | 8, 11b-1 |
| 11c-2 | `stream-life` | RM-0075 | Shipped 2026-11-03: a hub's events tail and `/mcp` GET streams end 300 s after they open, between two events, their sessions kept; the client reconnects through the door with `Last-Event-ID`, losing nothing; a local daemon's never end; no UI change | ADR-0068 (no new ADR) | 1-1.5 | 11, 11c-1 |
| 12a | `flow-linear` | RM-0076 | Shipped 2026-11-04: a flow read linear in `parent:` depth, one parent map and one fold per read; bundle counts, running sums of characters and thousandths that make the concatenation's decision; byte-equal output, no store change; the `--trace` counts left to RM-0070 | - | 1-1.5 | - |
| 12b | `scale-eval` | RM-0077 | Shipped 2026-11-04: `specengine-eval scale`, a seeded domain-free corpus, warm reads timed as MCP calls them, each step replayed alone, W_after; at 100k the reads take 0.4-1.6 s, linear, reparse, hash and decode dominating (`docs/features/scale-eval.md` "Baseline") | - | 1.5-2 | - |
| 12c | `edge-table` | RM-0078 | Shipped 2026-11-04: core's resolved edges in four index tables, `INDEX_FORMAT` 16, kept by a full or an incremental pass over recorded lookups, equal to a rebuild and to core's resolution; `parent:` qualifiers from the parse, batched probes; reads unchanged (`docs/canon/spec-index-edges.md`) | - | 2-3 | 12b |
| 12d | `store-reads` | RM-0079 | Shipped 2026-11-04: `show`, `--links` and `bundle` over a subset from one index snapshot, every file used checked against its row's BLAKE3, else one targeted update and retry, then the whole read; whole-corpus reads reuse a matching row's parse; at 100k links and bundle 0.37 s, about the freshness step (`docs/canon/spec-read-subset.md`) | - | 1.5-2.5 | 12c |
| 12e | `read-trust` | RM-0054 | Shipped 2026-11-04: a read reads a file only when its stat key moved or is racy, a no-op update takes no write lock, `INDEX_FORMAT` 17; on a hub only reads trust the index its confirms and merges keep, walking after start, a doubt or 5 minutes; fan-out under 1 s at 100k (`docs/canon/spec-read-freshness.md`) | ADR-0069 `read-freshness` | 2-3 | 12d |
| - | `spec-ids` | RM-0073 | Shipped 2026-11-04: a hub mints record and created node IDs from 100001, a terminal below it, each counting its own side's; propose refuses the other side, apply never (ADR-0012); `id-width` passes a hub's number; no format changes; plugin 0.29.1 (`docs/canon/spec-ids.md`) | ADR-0070 `spec-ids` | - | 10b, 11, 12e |
| 11b-2 | `hub-ops` | RM-0074 | Shipped 2026-11-04: every 15 minutes two sidecars with no network stage the queues and the door's own exports on tmpfs, and restic sends them encrypted to the operator's backend (`secrets/restic_env`); runbooks for restore, upgrade and `--push`; `specengine-health`, the fence's loopback 403 and port 443; no crate change (`docs/canon/hub-ops.md`) | ADR-0071 `hub-ops` | 1-1.5 | 11b-1, RM-0073 |
| 11b-3 | gate: the hub on a VPS | - | The owner's session, no code: `v0.29.1`, tagged at 979b8f4, its image published 2026-11-06; VF4-VF9 and HO1-HO17 of `hub-ops`, H1-H17 of `hub-deploy`, G1-G10 of `hub-accounts` and the claude.ai client check; then `--push` and real people | - | - | RM-0073, 11b-1, 11b-2 |
| 10c | `board-in-git` | RM-0052 | Pool since 2026-11-10. The board's snapshot on a dedicated branch, checked by CI | `board-snapshot` | 2-4 | 10b |
| 13 | `zone-index` | RM-0055 | Pool since 2026-11-10. Index-free zone, `status: retired` | `zone-index` | 2-3 | 12e |
| 14 | `change-record` | RM-0056 | Pool since 2026-11-10. `CR-`, baseline tag, RM-0035, RM-0036 | `changeset` | 4-6 | 6, 10b |
| 15 | `draft-overlay` | RM-0057 | Pool since 2026-11-10. Revisable drafts in reads | - | 3-5 | 11 |
| 16 | `reuse-overrides` | RM-0058 | Pool since 2026-11-10. Overrides, variants, usage reads | - | 3-5 | 2 |
| 17 | `intake-similar` | RM-0059 | `v5` step 8. `similar`, `distinct_from` on create | - | 2-4 | 12e |
| 18 | `collision-pass` | RM-0060 | `v5` step 9. Candidates, pair ledger, skill | - | 3-5 | 17 |
| 19 | `pack` | RM-0061 | `v5` step 11. `spec init --pack`, config proposal | - | 3-5 | 4 |
| 20 | `writer-skills` | RM-0062 | Pool since 2026-11-10. Profile plugin or MCP prompts | - | 3-5 | 11 |
| 21 | `notify` | RM-0017 | Pool since 2026-11-10. Notifications | - | 1-2 | 8 |

**Release scope, 2026-11-04.** The owner's instruction: do only what the hub's release to a server needs, and defer everything after it to the next release. `v3` ends with the hosted hub: RM-0073 `spec-ids`, so a hub and a terminal never mint the same ID (shipped 2026-11-04), then 11b-2 `hub-ops` (shipped 2026-11-04), then the owner's gate 11b-3 on the VPS, then `--push` and real people (RM-0074's last bullet). The order is the owner's instruction; the scope is the orchestrator's reading of it, the owner's review open. A release `v4` was added to `[roadmap] releases` and takes, as `release: v4`, the rows marked `v4` above: 10c `board-in-git` (RM-0052), step 13 `zone-index` (RM-0055: its draft spec `docs/features/zone-index.md` stays committed, a partial implementation exists outside the tree), steps 14-21 (RM-0056 to RM-0062, RM-0017) with RM-0035 and RM-0036, which ship inside step 14; also RM-0070 `trial-followups` and RM-0063's load flakes. The other pool items keep no release; `mvp` (RM-0001) and `v2` are untouched, so `spec roadmap` still reads `current mvp`. Since 2026-11-10 those rows read the pool or `v5` ("v5 scope").

**v4 scope, 2026-11-08.** The owner's requirement: a full development tool for game writers and every other trade, simpler and clearer, each trade with the pages it needs; modules, each flow and the whole timeline, gaps filled, questions without walls of IDs and paths; Flow in three panes on one screen; a board with static columns and columns per discipline; roadmap states; an Overview that says something. His decisions: (1) four roles to start with: writer, developer, artist or level designer, and lead (the owner); (2) the UI in Russian and English, switchable: ADR-0072 `ui-languages`, issued with 1b's spec on 2026-11-09, replaces the English-only interface and amends decision 10 below; (3) Tasks leaves the nav, and an agent task shows inside its card, with the `T-` model and the gate kept (ADR-0056); (4) role research and the writer studio first: the slices below, then steps 13-21 as they stand, except what the hosted hub needs; the partial step 13 (`zone-index`, RM-0055) is stashed, its draft spec kept. He accepted the orchestrator's outline, which the table follows. The slices, order and working answers are the orchestrator's and the analyst's, the owner's review open. `v0.29.1` is tagged at 979b8f4, its image published 2026-11-06, so `v4` lands on `main`; a fix the hub's gate 11b-3 needs branches from the tag. The twelve items are `release: v4`, `priority: must`, so `spec roadmap` puts them before steps 13-21 (`should`, `could`): 51-78 pipeline hours, 24-37 up to the studio trial (2d re-estimated from its measured count, 2026-11-09; step 3 split into 3a and 3b the same day, 13-18 hours against 8-12). Closed 2026-11-10 with its eight shipped items; the rest moved by the v5 scope below.

| Step | Slice | Item | Result | ADR issued | Hours | After |
|---|---|---|---|---|---|---|
| 0 | `local-landing` | RM-0080 | Shipped 2026-11-09: the local fence admits a top-level `GET /` navigation from any site, as a hub's landing does, by one shared predicate; `Host` and `Origin` are still judged first | - | 0.5-1 | - |
| 1a | `workspaces` | RM-0081 | Shipped 2026-11-09: a workspace per trade from `[[workspace]]` (sections, landing, card flows, default module), a bad table the implicit one with a note; a Workspace select per viewer, changing no right; Tasks off the nav, still a route; `[[module]]` roots Tree and Flow; `spec workspace`, `GET .../workspaces` with no turn; `scripts/presets/gamedev.toml` (`docs/canon/workspaces.md`) | ADR-0073 `workspaces` | 4-6 | - |
| 1b | `ui-languages` | RM-0082 | Shipped 2026-11-09: the chrome in English and Russian, a Language select per browser; one catalog in `ui/src/i18n/` behind i18next 26.5.11 and react-i18next 17.1.9, English the key source, Russian typed against it; plurals and dates by `Intl`; letter hotkeys by `letterOf`; the shell, nav, palette, Home, `src/ui/`, the labels and 1a's strings; main chunk +99 kB; the owner's review of the Russian open (`docs/canon/ui-languages.md`) | ADR-0072 `ui-languages` | 3-5 | 1a |
| 2a | `flow-scope` | RM-0083 | Shipped 2026-11-09: Flow back to ADR-0055's three link types; `spec flow --stage S` in the CLI, MCP and the daemon, cutting the shown nodes after the fold; plugin 0.30.0; flow, trace and tree timed by `specengine-eval scale`, about 1 s at 100k, whole O(N) reads | - | 3.5-5 | parallel with 1 |
| 2b | `writer-studio` | RM-0084 | Shipped 2026-11-09, 2c included: Flow in three panes, places by module, scope and stage, one scope's canvas that holds still, a panel always shown; the place in the hash, a reload and Back landing in it; an edge click selects the edge; the List an outline of links; a gap handed to the AI as a card; its strings in 1b's catalog; main chunk +12 kB (`docs/canon/spec-flow-screen.md`, `docs/canon/spec-flow-place.md`) | - | 8-12 | 1a, 1b, 2a |
| 2d | `ui-languages-sweep` | RM-0090 | Shipped 2026-11-09, uncut: every screen 1b and 2b left joins the catalog (Inbox, Tasks, Board, Roadmap, Spec tree, Graph, Health, Questions, Flow's panel parts; English 551 values to 1 806); every `src/` directory but five scanned, words in code too; Russian a lazy chunk, the size gate first-load JS, 768.96 kB against a bar of 845; Flow's Up by title; English slips to RM-0091 (`docs/canon/ui-languages.md`) | - | 5-8 | 2b |
| gate | the studio trial | - | Never run: replaced 2026-11-10 by `v5`'s pipeline trial (Q13 of the v5 scope) | - | - | 2b, 2d |
| 3a | `board-handoff` | RM-0085 | Shipped 2026-11-09, uncut: columns that never move, a card modal at `#/<p>/board/<C>` and a page at `.../page`, swimlanes by assignee or parent; a hand-off in one act (`spec card new --reviewer`), a return into a flow's configured `return` column with a reason (`spec card move --note`), the parent's rollup, `spec card list --parent`; the preset's `sent-back` per flow; plugin 0.31.0; first-load JS 794.35 kB of 845; a real-mouse drop the owner's hand check (`docs/canon/card-flows.md`, `docs/canon/board-screen.md`) | ADR-0074 `card-handoff` | 9-12 | 1a, 2d |
| 3b | `card-tasks` | RM-0092 | Shipped 2026-11-10, uncut: a card links `T-` tasks on its own row (`spec card edit --task`, queue schema step 10, backup format 4, which still imports 3); `show`, `get_card` and the daemon serve each task's state read now, `null` with a note where it cannot be read; a Tasks block in the modal and page, the open card re-read on `task.*`; the link decides nothing; a hub shows the IDs without state; plugin 0.32.0; first-load JS 797.95 kB of 845 (`docs/canon/card-tasks.md`) | ADR-0075 `card-task-link` | 4-6 | 3a |
| 4 | `role-dashboards` | RM-0086 | Moved 2026-11-10 to `v5` step 12, re-scoped as `department-overview` | - | 4-6 | 1a, 3a |
| 5 | `roadmap-states` | RM-0087 | Pool since 2026-11-10 (Q12 of the v5 scope): the owner's states derived per read; views by state, release and timeline | `plan-states`, only if `status:` values are added | 3-5 | Q8 |
| 6 | `plain-questions` | RM-0088 | Moved 2026-11-10 to `v5` step 10, re-scoped: a question's gist, why it matters and 2-3 options; collisions as pairs | - | 6-10 | 1b |
| later | `hub-workspace` | RM-0089 | Moved 2026-11-10 to `v5` step 13, `hub-department`: a hub's per-login default, presentation only; `[team]` untouched | `hub-workspace` (supplements ADR-0060) | 1-2 | 11b-3, 1a |

**The studio trial**, the gate after 2b and 2d, no code, never run (replaced by `v5`'s pipeline trial, Q13): a person who did not write the project, given only the URL and one-line tasks, on a local daemon over a copy of a real corpus, unaided (1) finds a named step by module and stage, (2) reads it with no page scroll, (3) clicks an arrow and reads what it joins, (4) hands one gap to their AI as a card the AI then lists with `list_cards`, (5) reloads, presses Back and lands in the same place, (6) switches to Russian and back. Recorded as step 7e was: counts of actions, help requests and dead ends. `v4`'s own bar stays the writers' trial of at least a calendar week ("Only people can do" below).

**The owner's answers, 2026-11-09:** Q1 Russian text in the repository only in the UI's translation catalog; keys, comments, tests and docs stay English; ADR-0072 narrows ADR-0024 to the one file `ui/src/i18n/ru.ts`. Q2 "use any good and reliable library": i18next with react-i18next (MIT), the orchestrator's pick, at exact pins at least two weeks old. 1b no longer waits.

**The owner's answers on step 3, 2026-11-09:** Q1 on a return only the child card moves, into its flow's return column with a reason; the writer's card stays and shows the rollup. Q2 tasks inside cards are local only: a hub card shows linked IDs without state (3b). Q3 no board across trades now: tabs plus assignee lanes, revisited with RM-0086. The analyst's split of step 3 into 3a and 3b, and the rest of 3a's open points, are working answers (`docs/features/board-handoff.md` "Questions").

**Owner stops, each with its working answer:** Q8 new roadmap statuses in `status:`: no, states derived per read plus a `[roadmap]` vocabulary (5 waits). Q9 a gap to a `T-` task from the UI: no, a card only; a task stays a command to copy.

**Working answers taken, the owner's review open:** Q3 only the chrome is translated; daemon, CLI and MCP text stay English (ADR-0072). Q4 Flow back to ADR-0055's three link types (2a): in the owner's real corpus `depends_on` appears only in plan items and steps are ordered with `follows`, so no step order is lost. Q5 a module is a configured root document, or a kind selector, and its subtree; 1a builds the root form, the selector waiting for a route that reads the corpus (`docs/features/workspaces.md` D4). Q6 a hub login's default workspace later (RM-0089), presentation only, `[team]` untouched. Q7 development takes a hand-off by a move, a return is a move with a reason, the writer accepts the result (ADR-0074, 3a). Q10 the List made useful, not dropped. Q11 answered: `v0.29.1` tagged.

**Step 12 in five, 2026-11-03.** The orchestrator split `scale-reads` while the owner was away, 8-12 hours against the 6-10 planned; the split and each decision below await the owner's review. Q1: "under 1 s at 100k" and "under 2x from 10k" measure a read's own work, the trusted path on a hub and a local read after its freshness step; the local stat walk has its own bar, no file read when warm, its time reported. Q2: release build, best of three, about 20 000 files at about five nodes each, target degree and query hits bounded; highly linked nodes reported apart, with no bar. Q3: on a hub, writers update the index inside the turn; the first read after start walks, a dirty mark forces a walk, printed files are checked, a stat reconcile runs in the turn every 5 minutes, the operator's guide names `spec index`; no file watcher. Q4: the local stat key is size, mtime ns, ctime ns, inode and device, with a 2 s racy margin and no opt-out; `spec index --full` repairs. Q5: the code index stays on "never mtime". Q6: one working-answer ADR, `read-freshness`, issued by 12e. Q7: whole-corpus reads use the indexed parse when a file's BLAKE3 matches its row, and stay O(N) (12d). Q8: a new `specengine-eval scale`, a seeded generator, timings and W_after by `w`'s formula, under `--timeout` (12b). Q1 and Q3-Q5 are 12e's.

**The hub's gate, step 11b-3.** No code: the owner's session on a clean VM, then the VPS, with RM-0073 and the files of 11b-1 and 11b-2 at the tag `v0.29.1` (979b8f4, its image published 2026-11-06); a fix it needs branches from the tag. Its bar is VF4-VF9 and HO1-HO17 of `docs/features/hub-ops.md`, H1-H17 of `docs/features/hub-deploy.md`, G1-G10 of `docs/features/hub-accounts.md` and the claude.ai half of the client check (`docs/canon/hub-mcp.md` "Client check"), each finding recorded with the client's or image's version and the date. `--push` and real people come only after it.

**The gate, step 7e, passed 2026-10-31.** The trial of 2026-10-31 again: the same brief, a fresh AI, an empty project, built binaries at the commit of `flow-authoring`, only what a user's AI is given. No code. Its bar, all of: 0 rejected probes; no update made only to fix grammar; discovery under a third of calls; the flow collapses; cards move and accept; a nested edit marks; the timeline fills. One consent over a set of proposals was not in the group: ADR-0038 says "never one for a round", and whether the keys still hurt is the owner's call and a new ADR, kept open in RM-0070.

**The gate's record,** verified against the queue, the daemon and a browser. Counts: rejected probes 0 (6 in the first trial); the queue reads 17 proposals, all applied; updates made only to fix grammar 0; owner acts 7 commands against 33 (one config edit and commit, 2 `spec approve --open`, 2 `card assign`, 2 `card accept`) with 19 consent keys, the first flow's 16 proposals taking one walk; 16 nodes, 15 edges, ten rows measured at 0, `spec check` 0 errors 0 warnings; 6 cards, 2 trades; at 1440x900 an empty column of 227x480 took a real mouse drop at 80 % of its height. Seen, no number: the flow collapses and opens; cards moved and accepted; a text edit of a nested `{#ID}` section marked the card on its document; the stage rows filled; on a real daemon the canvas took the full width, the line `No gaps: every row reads None` came through its real React path, and the console stayed clean. Judgements: discovery, 22 calls of 85, 26 % (70 % in the first trial, about 30 of 43; the bar was under a third), is the AI's own sorting of its calls, where the rejected count is directly observed; that the text reads is a look.

**ADRs.** Each is written by the slice that builds it, so the canon never describes unbuilt machinery as true; only `flow-graph` and `cards` are issued, by step 0, shipped 2026-10-30. `flow-graph` is built by step 1, `flow-links`, shipped 2026-10-31 (`docs/canon/flow-links.md`); `cards` by step 4, `card-store`, shipped 2026-10-31 (`docs/canon/cards.md`); ADR-0057 `card-accept-page` by step 5; ADR-0058 `hub-mode` (replaces the single-user decision) and ADR-0059 `hub-identity` (supplements ADR-0034, ADR-0057: the daemon trusts one identity header) by step 8, `hub-identity`, shipped 2026-11-01 (`docs/canon/hub.md`); ADR-0060 `hub-team` (supplements ADR-0057, ADR-0059: what stayed local opens under `[team]`) by step 9a, `hub-team`, shipped 2026-11-01 (`docs/canon/hub-team.md`); ADR-0061 `hub-confirm` (narrows ADR-0035's "the only confirmation" and ADR-0038's "the UI only stages" on a hub alone, no `supersedes:` key) by step 9b, `hub-confirm`, shipped 2026-11-03 (`docs/canon/hub-confirm.md`); ADR-0062 `apply-outputs` (`roadmap-items.md`, N12; amends ADR-0005's one commit and the generated rule) and ADR-0063 `hub-ids` (a hub's own `PR-` range) by step 10a, `apply-outputs`, shipped 2026-11-03 (`docs/canon/proposal-outputs.md`, `docs/canon/queue-backup.md`); ADR-0064 `hub-push` (the first network verb; narrows ADR-0061's "nothing pushed") by step 10b, `hub-git`, shipped 2026-11-03 (`docs/canon/hub-git.md`); ADR-0065 `hub-mcp` (`/mcp` under each request's login) by step 11, `hub-mcp`, shipped 2026-11-03 (`docs/canon/hub-mcp.md`). ADR-0066 `hub-image` (supplements ADR-0015: a hub ships as a container image built on a version tag) and ADR-0067 `hub-door` (supplements ADR-0034, ADR-0059, ADR-0065: the compose file is the whole host, the proxy alone sets `Remote-User`, a per-person secret on `/mcp`) by step 11b-1, `hub-deploy`, shipped 2026-11-03 (`docs/canon/hub-deploy.md`). ADR-0068 `hub-accounts` (supplements ADR-0034, ADR-0059, ADR-0067: the account acts are the deployment's script, no crate holds account code; accepted by the orchestrator, the owner's confirmation open) by step 11c-1, `hub-accounts`, shipped 2026-11-03 (`docs/canon/hub-deploy.md#accounts`), its stream life built by 11c-2. ADR-0069 `read-freshness` (the local stat key, and only a hub's reads trust the index its writers keep; Q6 of step 12; accepted by the orchestrator, the owner's review open) by step 12e, `read-trust`, shipped 2026-11-04 (`docs/canon/spec-read-freshness.md`). ADR-0070 `spec-ids` (a hub's spec IDs from 100001, a terminal's below; replaces ADR-0063's last clause, ADR-0063 standing for `PR-`; accepted by the orchestrator, the owner's review open) by RM-0073, `spec-ids`, shipped 2026-11-04 (`docs/canon/spec-ids.md`). To come, each in the commit of the slice that builds it, as working answers, the owner's review open: `board-snapshot` (amends ADR-0003: a snapshot of the board enters git on a dedicated branch) by 10c; `zone-index` (amends ADR-0030, ADR-0022), `changeset` (amends ADR-0038: one confirm for a baseline), all three with their slices, in the pool since 2026-11-10. For `v4`'s new slices: ADR-0073 `workspaces` (a workspace is a lens, never an entitlement or a control point) by 1a, written with its spec on 2026-11-08 at the orchestrator's request, its canon `docs/canon/workspaces.md`, built by 1a, shipped 2026-11-09, the owner's review open; ADR-0072 `ui-languages` (replaces the English-only interface, narrows ADR-0024 to the Russian catalog file, amends decision 10; the owner's Q1 and Q2 of 2026-11-09, Q3 a working answer) by 1b, written with its spec on 2026-11-09, its canon `docs/canon/ui-languages.md`, shipped 2026-11-09, the owner's review of the Russian open; later `hub-workspace` (supplements ADR-0060) by RM-0089, maybe `card-handoff` by 3, and `plan-states` by 5 only if `status:` values are added; `local-landing` and `flow-scope` issued none, being canon changes and a return to ADR-0055 (shipped 2026-11-09). For `v5`: ADR-0076 `departments` (amends ADR-0073) by RM-0096, written with its spec on 2026-11-11, its canon `docs/canon/workspaces.md` "The lens", and ADR-0077 `card-questions` (supplements ADR-0056, ADR-0057, ADR-0074, ADR-0075) by RM-0097, written with its spec on 2026-11-11, its canon `docs/canon/card-questions.md` "The rule"; RM-0093 issues none ("v5 scope"). Unchanged: ADR-0012, ADR-0032, ADR-0039, ADR-0052, ADR-0054.

**The owner's decisions, 2026-10-30, pre-approved, review open:**

1. Git is the store, a thin server is the door. Approved text, decisions and change records are files in git; the server pushes a snapshot of the board to a dedicated branch, so history on the main branch stays clean; CI validates each push; the board can be rebuilt from git, losing only the last minutes. The server gives the live board, MCP over the network and login through an external proxy.
2. The web UI may confirm under a named login, with a step-up at the proxy on confirm routes.
3. Zone leads confirm brief changes; the owner sets global baselines.
4. A rejected brief stops nothing (ADR-0012 holds).
5. The requesting side accepts a result, never the assignee.
6. The brief lives in the same repository as the game, with a sparse hub clone.
7. One named person operates the host.
8. A card (`C-NNNN`) is a separate lighter record; `T-` stays the code-work extension for phase two.
9. A brief is `canon`; `status: retired` is added.
10. English chrome, pack vocabulary in the project's language (amended 2026-11-08: the chrome in English and Russian, ADR-0072 `ui-languages`, built by v4 step 1b).
11. The hand-written canvas layout is tried on 200 nodes before any library is asked for.
12. One confirm for a baseline, with the impact shown.
13. Steps 0-7 run locally with no server, and trace belongs to the first result.

**Only people can do:** the host, buying the domain and pointing its DNS at the VPS, TLS, proxy, passkeys and backups, about a working day; the by-hand check that a writer's client attaches a remote MCP; judging how the canvas looks; a writers' trial of at least a calendar week. **Risks:** scope (§5 rates creep high, and this reverses a founding rule; the first result tests the idea before any hosting); a hub before `scale-reads` serialises the team behind O(n) reads; a forged identity header on the host passes as anyone, so only the proxy and an agent-free host stand behind it.

**Phase two** keeps the code layer exactly as it is, and the same repository puts brief nodes in every developer's walk. New work: a `card-task-link` and `.ron` binding by data ID (RM-0024); the layer items (RM-0021 to RM-0025) wait for it.

#### v5 scope, 2026-11-10

**The owner's request, 2026-11-10.** He wrote it in chat, in Russian; this is a translation.
- **Speed.** Development should be fast, with everything "on shelves" and grounded in documents.
- **Directions.** Documents and mechanics are simple and spread into directions the project configures (mechanics, models, scenes, ...), so one sees what an object consists of.
- **Flow.** Its left pane shows a path that goes deeper and deeper, not a scope.
- **The pipeline:**
  1. a writer creates an entity and writes it up in a document;
  2. its type is set: a mechanic, a model, a scene, an ambient sound, rules;
  3. it is compared with what exists: reused where it can be, and collisions from parallel work resolved with hints on what to do and why;
  4. a task with its dependencies is split to departments, and each decides on its own side;
  5. the task closes when every subtask is done, or resolved with a comment.

  Each department sees and works its own tasks.
- **The design**, "much more like Jira": the project is the workspace, and each department has its own statuses. Nothing is hard-coded: each project defines its settings, or extends a preset.
- **Local stays local.** Technical things live on each machine as a cache. The server holds documents, links and decisions, and nobody sees low-level things.
- **Questions and decisions.**
  - Writers describe, link and record decisions, so questions close.
  - Development sends a task back with a question, and the writers' answer becomes a decision record or a document that proves the work.
  - A developer who decides alone says so.
  - Who decided what, and why, stays visible.
- **The look.** It should be professional and consistent; today it "looks hand-made".

The same day, Flow v2 (RM-0094, RM-0095): the canvas is noisy, the documents in the right panel are unreadable, and "this is information for the AI".

**His answers, 2026-11-10**, given through the question dialog:
1. **Themes.** Light and dark. Light is the default, dark follows the system setting, and a toggle is remembered per viewer.
2. **Font.** Inter, bundled in the build under the OFL, with Cyrillic, and no font host.
3. **Parent tasks.** A parent task shows "Ready to accept" and a progress bar, and a person accepts it. Nothing closes it on its own (ADR-0074 stands).
4. **Words.** "Project" for the project, "Task" for a card, "Subtask" for a child card, "Agent task" for a `T-` task, and "Department" for a workspace lens. Their Russian lives only in the catalog (ADR-0072). Config keys stay as they are: `[[workspace]]` keeps its name, with no `[[department]]` alias, since a new top-level key makes older binaries refuse the file.
5. **Flow v2.** Records and ID-less documents leave the canvas, into a "Records for the AI" list and the Spec tree. One document modal serves every screen, with technical fields folded and a minimal panel. Now, with a mockup first.

**Working answers taken.** These are the analyst's recommendations, taken at the owner's call; his review is open.
- Q3: a department is focus only, never an entitlement (ADR-0073).
- Q5: people raise question and decision items from a task in the UI (the `card-questions` ADR, RM-0097).
- Q8: the design foundation comes before Flow v2's UI.
- Q9: journeys wait for the trial (RM-0100, optional). Superseded on 2026-11-11: RM-0100 is `department-split`, a `must` before the trial, and the soft `after` is out ("Owner's vision, 2026-11-11" below).
- Q10: presets are copied and extended by `spec init --pack` (RM-0061).
- Q11: a decision record names no card; the card links back to it.
- Q12: RM-0087 `roadmap-states` leaves the direction.
- Q13: the pipeline trial replaces the studio trial.
- Q14: Flow walks top to bottom with stage dividers, until the owner's look. Closed by his look on 2026-11-11: Flow walks left to right, as before step 2, keeping its stage dividers (step 6, `docs/canon/spec-flow-layout.md` "Layout").
- Flow v2's Q1-Q4 stand at their recommendations.

**Not taken**, because each would contradict a standing ADR: a parent closing itself (ADR-0074), a department hiding others' work (ADR-0073), and `spec.lock` out of git (ADR-0018, ADR-0041).

**The mapping.**
- **Project** is `[project]` and `#/<p>`.
- **Department** is an ADR-0073 workspace. Its statuses are its `[[card.flow]]` columns. Each column's status category comes from its position: the first column is to do, `accept.to` is done, `return` is returned, and the others are in progress. There is no `categories` key in `v5`.
- **Task** is a card (`C-`), **Subtask** a child card from a hand-off, and **Agent task** a `T-` task.
- **Entity type** is a node kind. **Direction** is a `[[module]]`: a root, or `kinds` from RM-0096.
- **Path** is the served `ancestors` list, the `parent:` chain from the top (RM-0094).
- **Proof** is a decision record that the card links back to.
- **Folded in the UI.** These are local technical details: the UI folds them and never moves them. They are IDs, paths, raw kinds, revisions and hashes, tokens, distance, gap codes, Bindings, Bundle, the lock diff and drift. `T-` tasks show as a Development summary.

The order is the one `spec roadmap` computes: `must` first, then `should`, then `could`, each after what it waits on. Steps 1-6d come to 84-126 pipeline hours (step 3 took RM-0101 in; steps 4 to 6 re-estimated by their analyses, step 6 with the owner's fixes of 2026-11-11, step 6b his next four of that day, steps 6c and 6d from his vision of that day) and steps 7-13 to 39-56; the six items taken on 2026-11-12, RM-0103, RM-0035 and RM-0105 to RM-0108, to 29-43 (steps 7-13 and those items re-estimated by their analyses of that day); the pool rows, outside `v5`, to 12-19. Since 2026-11-12 the order of the rest is the owner's word below ("Owner's word, 2026-11-12"); the step numbers stay as names.

| Step | Slice | Item | Result | ADR issued | Hours | After |
|---|---|---|---|---|---|---|
| 1 | `design-foundation` | RM-0093 | Shipped 2026-11-10: light and dark tokens as `light-dark()` roles (light by default, dark by the system, a Theme select per viewer); Inter 4.001 bundled as files; a rem type scale, spacing on 8 px, radii, a guard with 29 listed exceptions; Button, Lozenge, PropertyList, Breadcrumbs, IssueView, EmptyState, Disclosure; the card modal and page as the first work item; column heads by status category; a one-row header; first-load JS 806.03 kB of 845 (`docs/canon/ui-design.md`) | - | 12-17 | - |
| 2 | `flow-scenario` | RM-0094 | Shipped 2026-11-10: a domain-free `in_flow` on every flow node, folded, `types`, and an opt-in cut counting `not_in_flow`; the canvas the cut's nodes, top to bottom, stage dividers, 160 px boxes, a 0.92 fit floor, off-walk edges on selection; Gaps in the bar; Records for the AI on demand; a served `ancestors` path from the subset's `PARENT` rows, the places pane that path, Up gone; plugin 0.33.0; first-load JS 815.13 kB of 845; its follow-up RM-0101 `gap-titles` in the pool (`docs/canon/spec-flow-cuts.md`, `spec-flow-bar.md`) | - | 11-17 | 1 |
| 3 | `doc-modal` | RM-0095, RM-0091, RM-0101 | Shipped 2026-11-11: link ends' `title`, `end_kind` and gap items' `titles` (RM-0101) served; one document view, the `doc` hash pair's modal over any screen and a page, the path its breadcrumb, links by title, Inside on expansion, technical details folded; `DocLink` outside the Spec tree; Flow's panel minimal; RM-0091's thirteen plural fixes; plugin 0.34.0; first-load JS 824.13 kB of 845 (`docs/canon/doc-view.md`) | - | 10-16 | 1, 2 |
| 4 | `departments` | RM-0096 | Shipped 2026-11-11: the owner's words (Department, Task, Subtask, Agent task); `[[card.flow]] title` on the Board; `[[module]] kinds` directions, the Tree's flat list and Inside's groups, Flow rooted only (RM-0102 in the pool); Hand off by department, its `disciplines` served; preset flow titles; plugin 0.35.0; first-load JS 827.62 kB of 845 (`docs/canon/directions.md`, `workspaces.md`) | ADR-0076 `departments` (amends ADR-0073) | 10-14 | 1 |
| 5 | `card-questions` | RM-0097 | Shipped 2026-11-11: intake items name `card_id` (queue schema 11, backup format 5); a decision's `why` and its `{{why}}` slot; the card's `items` and Activity; "Ask a question" in Return; ask, record and answer (a stage) from the task; the route a hub's sixth plain write; plugin 0.36.0; first-load JS 840.79 kB of 845 (`docs/canon/card-questions.md`) | ADR-0077 `card-questions` (supplements ADR-0056, ADR-0057, ADR-0074, ADR-0075) | 13-19 | 1 |
| 6 | `handoff-progress` | RM-0098 | Shipped 2026-11-11: the work item reads its own children, cancelled ones too, and each cancelled one's reason; a segmented bar with its words, Ready to accept beside Accept (never a gate), Relies on, cancelled subtasks with reasons; `RoadmapView` and `GraphView` lazy first; the owner's fixes: Flow left to right again (Q14 closed), a press moving up to 5 px a click, the minimap and dividers taking no pointer, work-item and document modals 1200 px with a 360 px side; arrows named from source to target; UI only, no ADR; first-load JS 815.11 kB of 845; about 2.5 Flow columns in view at 1440 with both panes, more the owner's call; its follow-up RM-0103 `canvas-clicks` in the pool (`docs/canon/card-progress.md`, `spec-flow-layout.md`) | - | 9-14 | 1 |
| 6b | `room-and-scroll` | - | Shipped 2026-11-11, the owner's four requests of that day on `v0.36.0`, no item: room on Flow (a 96 px column gap, 88 px edge words, 48 px between a column's boxes, 104 px boxes padded 8 and 12); a selected box's or arrow's lines in the accent, set inline in `edgeOf`, the rest faded to 0.4, Flow only, a legend row; start and end boxes rounded 16 px (`--radius-xl`), their text inside; a dialog's Main and side scrolling apart, its head still; UI only, no ADR; first-load JS 815.45 kB of 845; about 2 Flow columns in view at 1440 with both panes, more the owner's call (`docs/canon/spec-flow-layout.md`, `ui-design.md`) | - | 2-3 | 6 |
| 6c | `department-split` | RM-0100 | Shipped 2026-11-11: one act, a task on a document or a stored one and a subtask per chosen discipline, the split's reviewer on each, all or none; `[[card.split]]` pre-selects and picks targets by kind, never refusing; `spec card split` and `--dry-run`, `split_card` (30 tools, a hub's 18), a hub's seventh plain write; one lazy dialog from the document, Flow's panel and a task; the preset's `sound`; plugin 0.37.0; first-load JS 818.68 kB of 845; a dry run 0.25-0.39 s on a real corpus (`docs/canon/card-split.md`) | ADR-0078 `card-split` (supplements ADR-0056, ADR-0074, ADR-0076) | 10-15 | 4, 6 |
| 6d | `task-mandate` | RM-0104 | Shipped 2026-11-12: a subtask binding, or its department decides: `mandate` on the card (queue schema 12, backup format 6), named per subtask at creation, required in Hand off and Split, changed by the reviewer alone; a binding task leads with Return and a question, an open one with Record a decision, its why required by the form; the parent's Decisions from subtasks, one read; nothing reads it; plugin 0.38.0; first-load JS 823.45 kB of 845 (`docs/canon/card-mandate.md`) | ADR-0079 `card-mandate` (supplements ADR-0056, ADR-0074, ADR-0077) | 7-11 | 5, 6c |
| gate | the pipeline trial | - | No code: the bar below | - | - | 1-6d |
| 7 | `design-sweep` | RM-0099 | Two slices: (a) `design-sweep`, shipped 2026-11-12: the rename of every legacy-token use and the weights, the aliases out, the guards G1 and G2, Inbox, Questions and the Spec tree on primitives (a list's one item a pane), the Overview renamed only; first-load JS 825.27 kB of 845 (`docs/canon/ui-design.md`); (b) `design-sweep-b`, shipped 2026-11-12: Health, Graph, Roadmap and Agent tasks on primitives (an Agent task a pane), the exceptions down to the two kept (G3), the header heights from `--nav-height`, the old empty states gone, Questions sending `as`; first-load JS 831.15 kB of 845 on `main` (`docs/canon/ui-design.md`) | - | 11-15 | 1, RM-0103 |
| 8 | `intake-similar` | RM-0059 | Shipped 2026-11-12: a create's `similar` from five probes (an equal title, an alias, a live create's or amendment's title, a search rank, shared link targets), each with its source and reason; the exact three gate until `distinct_from` names each, the rest advise; `keywords` per call; nothing new stored, no schema step; plugin 0.42.0; a 9.5 ms median at 100k, recall 80 of 100 at 10k (`docs/canon/proposal-similar.md`) | - | 4-6 | - |
| 9 | `collision-pass` | RM-0060 | Shipped 2026-11-12: candidates from shared link targets and alike titles, a pair ledger keyed by both norms (queue schema 14), two stdio tools and the eighth skill (plugin 0.44.0) | - | 5-8 | 8 |
| 10 | `plain-questions` | RM-0088 | Shipped in two halves: the questions 2026-11-12, a question's gist, why it matters and 2-3 priced options (queue schema 13, backup format 7, plugin 0.43.0; `docs/canon/plain-questions.md`); the pairs, `collision-pairs`, 2026-11-13, a two-target `contradicts` served as a `pair` and shown as two documents side by side under their titles (plugin 0.45.0; `docs/canon/agent-intake-documents.md` "Pair") | - | 9-13 | 5, 7; the pair half 9 |
| 11 | `pack` | RM-0061 | Shipped 2026-11-12: `spec init --pack PATH`, `[project]`, the slug and a preset's bytes verbatim in one write, checked first by the core readers, each refusal at the pack's own line; by path, never a name; a second, software preset (five flows, five workspaces, return `reopened`) and its fixture `plant-diary`; CLI only, no plugin version; the config proposal split off to RM-0110 (`docs/canon/presets.md`) | - | 3-4 | 4 |
| 12 | `department-overview` | RM-0086 | Shipped 2026-11-12: `spec card counts` and `GET .../cards/counts`, per flow and column the open, accepted and cancelled tasks and open subtasks, per flow its open items and the oldest, parents ready to accept and agent tasks in review (a hub's `local_only`), six grouped statements in one read, never stored; no `[card]` counted under the default `plain` flow, as the Board; the Overview replaced: each department's Work by status category over its flows, Waiting on it, Gaps where its sections list Flow, Departments side by side where its `flows` is null, lazy; drift and collisions out; no MCP tool, plugin version or schema step; first-load JS 829.97 kB of 845 (`docs/canon/card-counts.md`) | - | 5-7 | 4, 5, 6 |
| 13 | `hub-department` | RM-0089 | Shipped 2026-11-13: `[[workspace]] logins`, `spec workspace --login L` and a hub's `…/workspaces` serve the asking login's `default` alone, never the map; a stored choice wins, kept per login on a hub; presentation only, `[team]` unread; no ADR, no plugin version (`docs/canon/hub-department.md`) | - | 2-3 | 4, 11b-3 |
| v5 | `upstream-signal` | RM-0105 | Shipped 2026-11-12: an open subtask's `upstream`, what changed above it since it was made, by `seq`: its parent's goal, criteria or targets edited, an applied question, discrepancy or decision on their nodes, the parent suspect or correcting; per read, its own key, no mark changed; `card show --marks`, `get_card`, a flag on `list --marks` rows, the tile's "Changed above" and the work item's part; plugin 0.41.0 (`docs/canon/card-upstream.md`) | - | 4-6 | 6c |
| v5 | `node-history` | RM-0035 | Shipped 2026-11-12: `spec show --history`, `get_node {with: ["history"]}`, the daemon's `with=history`: the commits that changed a node's span with their apply trailers (hand commits marked), the tasks accepted on it and the items applied to it, newest first; a History part in the document view; out of RM-0056 (`docs/canon/spec-history.md`) | - | 5-7 | - |
| v5 | `direction-catalog` | RM-0106 | Shipped 2026-11-12: `spec catalog --kind K…`, `GET .../catalog` and the Spec tree's lazy table at a direction's start: per node its version, the trace's state, open items, tasks and its file's last commit on `HEAD`'s first-parent line, one git walk cached per `HEAD` in the daemon; per read, never stored; no MCP tool, plugin version or schema step; first-load JS 835.33 kB of 845 (`docs/canon/spec-catalog.md`) | - | 6-9 | 4, RM-0035 |
| v5 | `delivery-analytics` | RM-0107 | Two parts: (a) `delivery-analytics`, shipped 2026-11-12: `spec delivery [--as-of D]`, `GET .../delivery` and the Roadmap's lazy Delivery tab: per release and per department, tasks delivered of tasks, open, overdue, delivered late, cancelled and lead days, then each late task with its returns, re-estimates, cancelled subtasks and items; per read, never stored; no MCP tool, plugin version or schema step; first-load JS 833.46 kB of 845 (`docs/canon/spec-delivery.md`); (b) `delivery-timeline`, RM-0087's timeline, the last core slice, shipped 2026-11-13: `spec delivery --timeline` and `timeline=true` put every task not cancelled on one axis, created, taken, accepted and due, with a marker per group (its first take and last accept) from the same read; the tab's lazy Timeline view and its table twin; first-load JS 834.16 kB of 845 (`docs/canon/spec-delivery-timeline.md`) | - | 8-12 | 6 |
| v5 | `card-context` | RM-0108 | Shipped 2026-11-12: `get_card {context}`, `spec card show --context [--budget N]`: the parent's goal and one bundle of its targets and its own applied records, fitted into the room its lines leave; a bundle not made is a note (`docs/canon/card-context.md`) | - | 4-6 | 5 |
| v5 | `canvas-clicks` | RM-0103 | Shipped 2026-11-12: Graph and Roadmap's Chain take a short press as a click, Graph's minimap no pointer, Graph centres only on a keyboard focus; a lazy chunk gone after a redeploy reloads the page once per build (`docs/canon/spec-flow-layout.md`, `docs/canon/ui-languages.md` "Size"); UI only | - | 2-3 | 6 |
| trigger | `code-languages` | RM-0109 | Markers and AST hashes in a second language, once a real project in it exists | one amending ADR-0010, ADR-0018, ADR-0020 | 6-10 | - |
| pool | `config-proposal` | RM-0110 | A writer's type change as a reviewed config proposal, out of RM-0061; never widening `[team]`, `[zones]`, `[gate]` on a hub | `config-proposal`, on `architecture.md#apply` | 6-9 | RM-0061 |

**Lanes.** Two lanes run side by side.
- **The Rust lane** holds the cores of steps 2-5 (`in_flow` and `ancestors`, link ends' and gap members' titles, the department keys, the card's intake link), then steps 8 and 9.
- **The UI lane** starts with step 1, then takes the UIs of steps 2-5, then steps 6, 6b and 7. Steps 6c and 6d each run both lanes in parallel, the contract fixed by the spec.

A slice's UI waits for its core and for step 1; no core waits for the UI lane. Steps 10-13 follow both lanes. Since 2026-11-12, "Owner's word, 2026-11-12" below orders both lanes.

**The pipeline trial** is the gate after steps 6 to 6d; since 2026-11-12 the owner runs it when he chooses, and nothing waits on it. It needs no code and replaces the studio trial (Q13). A person who did not write the project gets only the URL and one-line tasks, on a local daemon over a copy of a real corpus, with two departments configured (writers and developers). Unaided, they:
1. find a named document by its path and read it in the modal;
2. split it to both departments in one act, a task on it and a subtask for each, one binding and one the department's to decide;
3. as the developer, send the binding subtask back with a question to the writers;
4. as a writer, answer with a decision, which then shows in the task's Activity with who decided and why (on a local daemon the answer is a stage there and its record comes from a terminal, ADR-0035);
5. as the developer, record a decision on the other subtask, the department's to decide; as the writer, see it on the parent, under its subtasks' decisions;
6. as the developer, take the returned subtask again and move it on; the reviewer accepts both subtasks, the parent shows "Ready to accept" and its bar, and the reviewer accepts the parent;
7. switch the theme and the language, and switch them back.

It is recorded as step 7e was: counts of actions, help requests and dead ends, plus each screen's look in both themes. `v5`'s own bar stays v4's: a writers' trial of at least a calendar week ("Only people can do" above).

**Bookkeeping, 2026-11-10.**
- **`v4`** keeps its eight shipped items, steps 0-3b.
- **Into `v5`.** RM-0086 becomes step 12 and RM-0088 step 10, both re-scoped; RM-0089 becomes step 13. Steps 17-19 (RM-0059 to RM-0061) become steps 8, 9 and 11. RM-0091 ships inside step 3.
- **To the pool**, priorities kept: 10c (RM-0052), steps 13-16 (RM-0055 to RM-0058, with RM-0035 and RM-0036 inside step 14), steps 20 and 21 (RM-0062, RM-0017), RM-0070 and RM-0063. RM-0087 goes to the pool as `could` (Q12).
- `zone-index`'s draft spec stays committed.
- RM-0101 `gap-titles`, step 2's follow-up, joins the pool as `should`; the same day it rides in step 3's Rust lane, as `must` in `v5` (one plugin MINOR for both).
- RM-0102 `flow-directions`, Flow drawn through a kind direction, which step 4 leaves out, joins the pool as `could` (2026-11-11).
- `spec roadmap` still reads `current mvp`.

**Risks.**
- **Old binaries.** New config keys break older binaries (ADR-0073's rollout rule).
- **Size.** First-load JS is 797.95 kB of a bar of 845. Fonts are not JS. A slice that would pass the bar first moves Roadmap or Graph out of first load.
- **The queue.** Step 5 takes queue schema step 11.
- **Scale.** The path must come from the subset read's parent edges.
- **Accessibility.** Disclosures, focus, and contrast in two themes.
- **Both languages** for every new string.
- **Wording.** ADR-0012 and ADR-0074 hold: "Ready to accept" is a hint, never a gate.
- **Genre.** No kind, column, record or branch word enters the core.
- **Anonymity.**
- **Two stores on a hub.**
- **Test churn.** Each slice lists the tests it replaces, and why.

#### Owner's vision, 2026-11-11

**His words**, written in chat in Russian; this is a paraphrase and translation.
- **Top-down and spec first.** Work starts from the spec at the top, and a correction is made at the top first.
- **Full documentation, with proofs.** The implementation, in Rust, Go or another language, is a second layer, chosen per project.
- **A roadmap of delivered features:** where we are, how much is left, what took longer and why.
- **A game-development catalog:** mechanics, items, sound, maps, each with its version and its fixes, who made them and when.
- **One distributed app for every trade,** with departments, flows each project configures, and no shifting of responsibility.
- **Documents indexed** as the AI's context.
- **Code bound per language,** case by case.
- **The target workflow.** A writer describes the game; it is split into subtasks per department; questions go back up; a task is either binding, or its department decides. His draft case: "a new female character", where the sound designer picks the voice.

**The gap map** (the analyst's, 2026-11-11), each wish against what has shipped:

| Wish | Shipped | Gap, item | Priority, hours |
|---|---|---|---|
| The workflow: split, then binding or the department's | hand-off by department (RM-0096), questions on a task (RM-0097), progress (RM-0098) | one act for every department: RM-0100 `department-split`, re-scoped; a mandate: RM-0104 `task-mandate` | must, 10-15; must, 7-11 |
| Corrections at the top first | proposals, the trace's marks | a subtask sees its parent change: RM-0105 `upstream-signal` | should, 3-5 |
| The catalog | directions (RM-0096), revisions | a node's history: RM-0035 `node-history`, out of RM-0056; a direction's table: RM-0106 `direction-catalog` | should, 4-6; should, 4-7 |
| The roadmap of delivered features | `spec roadmap`, the Roadmap screen | delivery against estimate, and why: RM-0107 `delivery-analytics`, taking RM-0087's timeline | should, 6-9 |
| Documents for the AI's context | the index, the bundle, MCP | a task read with its context: RM-0108 `card-context` | should, 3-5 |
| Code per language | Rust, tree-sitter and markers (ADR-0010, ADR-0020) | a second language: RM-0109 `code-languages`, an ADR amending ADR-0010, ADR-0018 and ADR-0020, on a real project's trigger | could, 6-10 |
| Proofs, departments, one app | decision records, `why`, the hub, workspaces | none | - |

**Working answers taken**, the analyst's recommendations; the owner did not answer, and his review is open:
- templates are `[[card.split]]` rows under `[card]`, which only pre-select;
- a subtask targets its rows' kinds' nodes, else the document;
- the mandate is the next slice, not the split's;
- two slices, then one hub upgrade after both. The live hub runs `v0.36.0` at queue schema 11, where the departments' config works; the mandate takes schema 12.

**Order.** Step 6b `room-and-scroll` and 6c `department-split` (shipped 2026-11-11), then 6d `task-mandate` (shipped 2026-11-12), then the pipeline trial: its step 2 becomes one act, and it gains a step where the writer sees an open subtask's decision on the parent. The `should` items follow the trial in the pool, and `code-languages` waits for its trigger. Superseded on 2026-11-12 ("Owner's word, 2026-11-12" below): nothing waits on the trial.

#### Owner's word, 2026-11-12

**His word**, written in chat in Russian; this is a translation: build the remaining features to the end, in parallel where it is safe. The stop point after step 6d is lifted. The pipeline trial stays his gate: he runs it when he chooses, and nothing waits on it. The hub's upgrade to 0.38 still waits for his OK (`docs/canon/card-mandate.md` "Known limits").

**The order** is the orchestrator's scheduling, the analysts' working answers taken (each spec records them as the owner's questions). The core slices run one after another on `main`, each with a Rust lane and a UI lane; a UI-only lane runs beside them. Plugin versions and queue schema numbers are fixed now, so parallel slices never claim the same one; a slice that ends up not changing the MCP surface releases its number to the next.

| # | Core slice | Item | Fixed now |
|---|---|---|---|
| 1 | `card-context` | RM-0108 | plugin 0.39.0; shipped 2026-11-12 (`docs/canon/card-context.md`) |
| 2 | `node-history` | RM-0035 | plugin 0.40.0; shipped 2026-11-12 (`docs/canon/spec-history.md`) |
| 3 | `upstream-signal` | RM-0105 | plugin 0.41.0; shipped 2026-11-12 (`docs/canon/card-upstream.md`) |
| 4 | `intake-similar` | RM-0059 | plugin 0.42.0; no schema step; shipped 2026-11-12 (`docs/canon/proposal-similar.md`) |
| 5 | `pack` | RM-0061 | CLI only, no plugin version; the config proposal split off to RM-0110, which needs its own ADR; shipped 2026-11-12 (`docs/canon/presets.md`) |
| 6 | `delivery-analytics`, part a | RM-0107 | the read and its tables; no MCP tool, no plugin version; shipped 2026-11-12 (`docs/canon/spec-delivery.md`) |
| 7 | `direction-catalog` | RM-0106 | no MCP tool, no plugin version; shipped 2026-11-12 (`docs/canon/spec-catalog.md`) |
| 8 | `plain-questions`, the question half | RM-0088 | queue schema 13, backup format 7, plugin 0.43.0; shipped 2026-11-12 (`docs/canon/plain-questions.md`) |
| 9 | `collision-pass` | RM-0060 | queue schema 14, plugin 0.44.0; two stdio tools, an eighth skill; shipped 2026-11-12 (`docs/canon/collision-pass.md`); follow-up `collision-names` shipped 2026-11-13 (`docs/features/collision-names.md`), no plugin change |
| 10 | `collision-pairs`, the pair half | RM-0088 | a served `pair` for a two-target `contradicts`, plugin 0.45.0; shipped 2026-11-13 (`docs/canon/agent-intake-documents.md` "Pair") |
| 11 | `department-overview` | RM-0086 | no MCP tool, no plugin version; shipped 2026-11-12, ahead of 8-10 (`docs/canon/card-counts.md`) |
| 12 | `hub-department` | RM-0089 | no MCP tool, no plugin version; shipped 2026-11-13 (`docs/canon/hub-department.md`) |
| 13 | `delivery-timeline`, part b | RM-0107 | the timeline; no MCP tool, no plugin version; shipped 2026-11-13 (`docs/canon/spec-delivery-timeline.md`), closing RM-0107 |

**The order changed, 2026-11-12**, to follow the UI stack: slice 11's UI was built ahead and merged onto `main`, and the slice shipped before 8-10. 8 `plain-questions` (the question half) and 9 `collision-pass` shipped 2026-11-12. 10 `collision-pairs` (the pair half) and 12 `hub-department` shipped side by side 2026-11-13. 13 `delivery-timeline`, the last core slice, shipped 2026-11-13: **`v5`'s core scope is closed**; the pipeline trial and the hub's upgrade stay the owner's ("Owner's word, 2026-11-13" below).

**The UI lane**, beside core slices 1-5, in the same tree: RM-0103 `canvas-clicks`, shipped 2026-11-12 (no plugin version; `docs/canon/spec-flow-layout.md` "Layout", `docs/canon/ui-languages.md` "Size"), then RM-0099 in two slices, `design-sweep` (a), shipped 2026-11-12 (no plugin version; `docs/canon/ui-design.md` "Guards and exceptions", "The work item"), and `design-sweep-b` (b), shipped 2026-11-12 (no plugin version; `docs/canon/ui-design.md` "Guards and exceptions", "The work item"), which closes RM-0099 and the lane. It shared only documents with the core lane, so the owner committed each slice on its own.

**Not taken:** RM-0109 `code-languages` (its trigger), RM-0087, RM-0070, 10c and RM-0110 `config-proposal`. The taken pool items, RM-0103, RM-0035 and RM-0105 to RM-0108, are `release: v5`; their estimates, and those of steps 7-13, are their analyses' of 2026-11-12.

#### Owner's word, 2026-11-13

**Released.** On 2026-11-13 the owner pushed `main` and the tag `v0.45.0`: `v5`'s core scope, shipped in full. His pilot pipeline trial and the hub's upgrade to 0.45 (a dump first: `docs/canon/card-mandate.md` "Known limits") still wait on his word. **The hub upgraded**, on his word, 2026-11-13 at about 12:12 UTC: to 0.45.0 (queue schema 14, backup format 7), after a dump; its next upgrade, to 0.46.0, has no schema or format step.

**His word** (written in chat in Russian, translated): writers describe only documents, thoroughly, making links and reusing props and mechanics. They see what is used where, how, by which documents and in which places, and they see orphan documents to delete or bring in later. The full development cycle lives in SpecEngine, with implementation as a second layer. He likes Obsidian's dependency map. External editors stay rejected (2026-10-30).

**His answers.**
- Q1: an orphan is a document linked to nothing (no link to or from another document, and no child).
- Q3: the map shows the whole corpus at once, as Obsidian's global graph; he knew this needs a layout engine, a new dependency and an ADR.
- Q2 was not asked; the analyst's working answer stands: no stored state. An open card means "bring in later"; a proposal setting `status: abandoned` means "delete".
- Extras he chose: scope rings; graph filters (only broken, only orphans, ghost nodes, a fixed colour per kind with a label); and `GATE_DEADLINE` from 3 s to 5 s.

**First, a hardening release**, `release-hardening` (`docs/features/release-hardening.md`): every known flake fixed in the tests, the scan's defects closed, one clean full run. `GATE_DEADLINE` joins it as R8: 5 s, with a backstop of 5.4 s, under the wrapper's 7 s and the hook's 10 s, which stay. No ADR; `docs/canon/gate.md` "Verdict" changes at its ship. **Shipped 2026-11-13** with `usage-orphans`, in one commit, closing RM-0063; its gate RH-G1, one clean full run, runs on that commit on an idle machine; the R5 and R6 re-measures are owed.

**Then the writer map**, three items; their release is his to name:

| # | Slice | Item | Fixed now |
|---|---|---|---|
| 1 | `usage-orphans` (`docs/features/usage-orphans.md`) | RM-0111 | must; one count per read, never stored; plugin 0.46.0 (`get_node`'s links `usage`); no ADR; **shipped 2026-11-13** (`docs/canon/spec-usage.md`; owed: UO13's English look) |
| 2 | `corpus-map` (`docs/features/corpus-map.md`) | RM-0112 | must, after RM-0111's core; ADR-0080 (`d3-force` 3.0.0 on a 2D canvas, a lazy chunk; the allowlist from 19 to 21); no MCP tool, no plugin version; **shipped 2026-11-13** (`docs/canon/spec-map.md`) |
| 3 | `scope-rings` (`docs/features/scope-rings.md`) | RM-0113 | should, beside 1 and 2; `[[map.ring]]`, plain SVG; no ADR, no plugin version; **shipped 2026-11-13** (`docs/canon/spec-rings.md`) |

**The writer map shipped**, 2026-11-13: 2 and 3 in one commit, their code sharing files, after a look on a scratch copy of a real game corpus that turned four findings into rulings (canonical node names, colour per kind, mentions off by default, notes folded). The plugin stays 0.46.0. A hub runs tagged images, so the map and rings reach the hub only with a tag at or after that commit. What is left of Phase 7 is the owner's: the hub's upgrade, gate 11b-3, the pipeline trial.

**Order:**
- `delivery-timeline` (shipped 2026-11-13), then `release-hardening` (lanes T, U and R; shipped 2026-11-13 with `usage-orphans`).
- Beside them, on files neither touches: `usage-orphans`' core, `scope-rings`' core and UI, and `corpus-map`'s `src/map/` UI.
- Then registration and the shared seams, one lane at a time.

#### Owner's word, 2026-11-14

**From real use of the hub** (0.46.0, his game project), reported in Russian. His word that day was "do all the fixes and release a new version". Six items, each with its spec, go into a patch release, **0.46.1**. None needs a schema or format step. A hub runs tagged images and `tag-check.sh` requires the tag to equal the plugin's version, so the plugin's version is bumped with no plugin text change.

| Item | Slice | What |
|---|---|---|
| RM-0114 | `board-subtasks` (`docs/features/board-subtasks.md`) | the Board's Show: all tasks, tasks only, subtasks only; UI-only; **shipped** (`docs/canon/board-lanes.md`) |
| RM-0115 | `door-step-up` (`docs/features/door-step-up.md`) | a fix: the door's 401 on a step-up act becomes a notice and a link, never its body; **shipped** (`docs/canon/hub-confirm.md` "Screen"; owed: DS10 on the live hub) |
| RM-0116 | `question-accept-note` (`docs/features/question-accept-note.md`) | a fix: a question's Accept says its note is not the answer, takes an own answer, and warns on a diverging note; **shipped** (`docs/canon/plain-questions.md` "UI") |
| RM-0117 | `inbox-closed-link` (`docs/features/inbox-closed-link.md`) | a fix: a link to a decided proposal shows it read-only, not another; **shipped** (`docs/canon/proposal-review.md` "Inbox") |
| RM-0118 | `slow-requests` (`docs/features/slow-requests.md`) | the daemon's slow-request and long-turn lines, and Traefik's access log; the hub hung about 14:01-14:12 UTC with no evidence; **shipped** (`docs/canon/serve-slow.md`) |
| RM-0119 | `hub-turn-fairness` (`docs/features/hub-turn-fairness.md`) | a fix, from the analyst's diagnosis: a line per login before the turn for `/mcp`, and a live event never aborts a read in flight; the page answers within 10 s under 8 parallel agent writes; **shipped** (`docs/canon/hub-mcp.md` "Turn"; owed: TF14 on the live hub) |

**The orchestrator's working answers** for RM-0119, his review open: the page goes before an agent's queued calls; no busy refusal; two agents under one login share a line. The next slices are planned and not specified: cutting a write's cost (the full check twice per proposal, the tree re-parsed, the trailer lookup), concurrent trusted reads (an ADR), and measuring the memory growth (422 MB to 498 MB after 8 writes).

**Shipped 2026-11-14**, the six in one commit, plugin 0.46.1 (a version-only bump: `docs/canon/plugin-files.md` "Changing it"), the next tag `v0.46.1`. No queue schema or backup format step: a hub upgrades from 0.46.0 as `docs/canon/hub-ops.md` "Upgrade" says, a dump first, and runs the fixes only from an image of that tag. Owed, the owner's on the live hub after the upgrade: DS10 (the step-up link and Retry) and TF14 (8 parallel agent writes with the Inbox open, read from the daemon's lines: `docs/canon/serve-slow.md` "Reading them"). The three next slices stay plan text above, unspecified.

#### Owner's word, 2026-11-15

**His words**, three chat messages in Russian; this is a translation:
1. "How can I build the pipeline to run fully automatically, so that I set a task or a pack of tasks and Claude Code, over MCP, drives and confirms the progress itself? That is, I would trust it with development, and handle the scenarios and so on myself to keep control. I want it to run autonomously while I follow how it goes, get the tasks filtered by the last change and see how everything flows, with some details; otherwise I spend a lot of time on plain confirmation."
2. "I would like an auto mode set in specengine.toml itself, so one can work calmly, leave development overnight and go to sleep. In the end everyone chooses the production mode they work in. I am now the only developer, and it pays me to parallelise development across virtual departments and delegate it to agents; once a team appears, auto mode is removed and manual stays, where everyone checks their own actions and everything works in harmony."
3. "Go on, do it to the end, push and publish the tag, then update the hub with the new auto setting so that everything works."

**The analysis.** His literal mechanism, an agent confirming over MCP, is what `docs/canon/architecture.md#apply` forbids ("no tool takes a choice from an agent"). The outcome survives another mechanism: agents only report through today's tools; his committed rule decides, judged by SpecEngine's deterministic code over the queue and git; every delegated act is an event `by: "rule"` and a `Delegated-by:` trailer. ADR-0081 (local: a pack started on a terminal, approved and landed by the rule; amends ADR-0012, ADR-0035, ADR-0038) and ADR-0082 (hub: the sole owner's covered `/mcp` proposals applied by the hub's code; narrows ADR-0061). Canon: `docs/canon/auto-mode.md`, `docs/canon/hub-auto.md`, `docs/canon/hub-ops.md` "Auto". This repository's own pipeline (`CLAUDE.md` "Process") stays manual.

**Working answers**, the analyst's, adopted by the orchestrator under his "do it to the end"; each is his to revise:

| Q | Working answer | Cost of the other |
|---|---|---|
| Q1 a pack is | `T-` tasks and requirement lines | Board cards: a third ADR, against ADR-0056 and ADR-0075 |
| Q2 local lands on | the `auto` integration branch, merged by him each morning | main: a bad night lands on main and, through the hub's sync, on the remote |
| Q3 off | both: by itself at two `[team]` logins, and by removing the table | the table only: an agent keeps applying beside a writer |
| Q4 exclusions by | zones and node kinds | departments: a workspace becomes a right, against ADR-0073 |
| Q5 delegated kinds | `update`, `create`; a rebase held | interpretations and amendments change accepted meaning unseen |
| Q6 tests | the runner's results are claims; `verified` and the lock stay his | amending ADR-0044 and ADR-0041 |
| Q7 a hub applies | at once, as its own command | a veto window adds a scheduler |
| Q8 the gate under auto | a warning; the feed lists the night's `gate.observed` | requiring `selective` gates his own sessions |

**Fixed now**: release `auto-mode`, plugin 0.47.0 (MINOR: the plugin gains `scripts/autopilot.sh`), one tag; no queue schema step (it stays 14) and no backup format step (7): the new events ride the `events` table.

| # | Slice | Item | Fixed now |
|---|---|---|---|
| 1 | `auto-rule` (`docs/features/auto-rule.md`) | RM-0120 | shipped 2026-11-15; must, first: the table, hash, predicate, events, the apply seam, `spec auto show`, `stop`, `resume` |
| 2 | `hub-auto` (`docs/features/hub-auto.md`) | RM-0121 | shipped 2026-11-15; must, after 1, beside 3: the hub's delegated apply, one door file |
| 3 | `auto-land` (`docs/features/auto-land.md`) | RM-0122 | shipped 2026-11-15; must, after 1, beside 2: `start`, `approve`, `land`, `hold`, `next`, the line binding |
| 4 | `auto-runner` (`docs/features/auto-runner.md`) | RM-0123 | shipped 2026-11-15; must, after 3's command contract: `plugin/specengine/scripts/autopilot.sh` |
| 5 | `auto-feed` (`docs/features/auto-feed.md`) | RM-0124 | shipped 2026-11-15; must, beside 2-4 once 1's event names are fixed: `spec feed`, the route, Activity, the Tasks sort |

**The release's gates:**
- G1: one tag, `v0.47.0`, with no queue schema or backup format step.
- G2, the order (`docs/canon/hub-ops.md` "Auto"): the hub upgraded to the tag, a dump first (from 0.46.0 or 0.46.1: neither steps the schema or the format); then the laptop's `spec` and plugin reinstalled from it; only then `[auto]` committed in his game project and pushed, since 0.46.1 refuses the table.
- G3, his, on the live hub: an agent's covered update applied and pushed with no click; a `narrative` one waits for Confirm with the step-up (`hub-auto.md` HA9).
- G4, his: one overnight run on his game project with three or more tasks, read from the feed in the morning (`auto-feed.md` FD8, `auto-runner.md` RN0).

His game project's committed config, as the analyst read it: one `[team]` login, role `owner`, a commented-out `lead` for a writer with a `narrative` zone, and `[gate] mode = "observe"`. Uncommenting the `lead` switches auto off on the hub and the laptop alike.

**Shipped 2026-11-15**, the five in one commit, plugin 0.47.0 (MINOR: the plugin gains `scripts/autopilot.sh`: `docs/canon/plugin-files.md` "Changing it"), the next tag `v0.47.0` (G1); no queue schema or backup format step. Canon: `docs/canon/auto-mode.md`, `spec-auto.md`, `spec-auto-land.md`, `hub-auto.md`, `auto-runner.md`, `spec-feed.md`. The orchestrator's decisions and the deviations (Activity in the nav, the owner's word over the spec's off-nav; MCP reviews leaving `delegated` out; a hub without `[auto]` taking one more turn hold per stored write) are in each slice's "Implementation". Owed, the owner's: G2, the hub upgraded to 0.47.0 (a dump first; no schema or format step), then the laptop's `spec` and plugin, then `[auto]` committed in his game project; G3 (`hub-auto.md` HA9); G4 (`auto-feed.md` FD8, `auto-runner.md` RN0).

#### Owner's word, 2026-11-15, later: a write's cost (0.47.1)

**His words**, in chat, in Russian, translated here. There were three that day:
1. "do all the points, 1, 2, 3 at once". The points were the orchestrator's, put to him after he measured the hub:
   - check only what a change touches;
   - the hub's confirm POST does not recompute when nothing moved since its GET;
   - the as-is check is cached until the tree changes.
2. "include b in the release; step c, can also be done right away".
3. "make sure not to break the project; it must work with several participants at once; I plan to use it in a team of up to 10 people in parallel".

His goal is that the Inbox's Confirm opens and lands in about 1 s, and stops slowing as the corpus grows. He also asked why the 0.47.0 gate had three red timing tests. They failed under his other builds' load and pass alone, so this release makes the wall-clock tests in `crates/specengine-core/tests/cost.rs` and `crates/specengine-code/tests/hash_levels_depth.rs` relative.

**The measurement.** The hub has 2 vCPU, 4 GB and 1 841 documents. A question's confirm GET holds the turn for 3.2-3.3 s and its POST for 4.4-4.6 s. The causes:
- every write reads and checks the whole tree twice, and re-parses what the call has just decoded;
- the POST repeats the GET's rehearsal;
- about 25 and 44 git processes, at 2-5 ms each (git 2.47.3).

The first plan (parse reuse, memos, an incremental check, git cuts) cut about a third. Three choices, each needing an ADR, went further:
- (a) the POST reuses the whole question: it narrows ADR-0061 and is not recommended;
- (b) a write's check trusts the walked rows;
- (c) git read in-process.

The analyst's supplement split it: (b) is worth about a second, while (c) is worth 0.01-0.07 s per call against a C library and a stale-read risk under concurrency. It also showed the POST's write side, ≈1.1 s, to be untouched: synced queue transactions, two git index writes, the post-commit update.

**Working answers.** They are the analyst's, adopted by the orchestrator. Q3 and (b) are his own; the rest stay open for his review (ADR-0012).

| Q | Working answer | Cost of the other |
|---|---|---|
| Q1 the gate | GET ≤ 1 000 ms, POST ≤ 2 000 ms, MCP `propose_change` ≤ 1 500 ms `run_ms` (median of three, about 1 900 documents); `check_ms` ≤ 150 on a GET after another login's commit, ≤ 30 on a POST after its GET; 500 more documents add ≤ 60 ms per 1 000. The POST's ≈1 s waits for a durability slice measured by `write_ms` | durability decisions in a patch release |
| Q2 the POST reuses | findings only; it still renders, asks and compares its own question | an ADR narrowing ADR-0061, and a record committed that nobody saw |
| Q3 the tree key | **his answer: the walked rows, (b)**, ADR-0083 | the bytes: about 0.17 s per write on the hub, growing |
| Q4 the incremental check not green by iteration 3 | ship (b) with whole runs over the rows, the memos and the git cuts; the gate falls back to GET ≤ 2 400 ms, POST ≤ 3 200 ms | hold the release, or ship an unproven check |
| Q5 attribution | ` check_ms= index_ms= git_ms= git= write_ms=` on the daemon's request lines | the gate cannot say where the time goes |
| Q6 test hygiene | the two files, whole; the other wall-clock bars listed | a bigger release, or siblings failing the next loaded gate |
| (c) | deferred, its draft decision and criteria recorded in the spec; it comes back if he insists | a C library and three amended dependency tests for 0.01-0.07 s |
| doubt | empties the findings memo; the as-is memo waits for the walk's digest | a whole check after every refused confirm |

**Ten people at once**, his third word, is turned into hard rules, all in scope:
- the memos are read and written only inside the project's turn, with a leaf lock;
- no findings cross logins: the findings memo's key holds the login;
- a commit between another login's GET and POST makes the POST recompute, answering as 0.47.0 does;
- 32 MiB per project;
- nothing weakens the turn, the per-login line or the fence.

A 10-login test (`write-cost.md` WC28) holds this.

**Fixed now.** RM-0125 `write-cost` (`docs/features/write-cost.md`) goes into the patch 0.47.1:
- ADR-0083 (b), with its canon `docs/canon/spec-check-write.md`, applied in the same change;
- no step in the queue schema (14), the backup format (7) or `INDEX_FORMAT` (17): the walk-state digest is computed, never stored;
- the plugin, a version-only bump.

Out, awaiting his word: `[auto] start = "always"`, `spec auto night`, and auto-closing questions.

**The gate** is his, WC16, on the live hub after the upgrade: three question confirms in a row at about 1 900 documents, meeting Q1, read from the daemon's lines with `SPECENGINE_SLOW_MS=0` set for the session. That is a new entrypoint variable, added at his ask for metrics (`write-cost.md` WC35). A hub at 0.46.0 or 0.47.0 upgrades with no schema or format step, a dump first (`docs/canon/hub-ops.md` "Upgrade").

**Shipped 2026-11-15**, in one commit. Release facts:
- plugin 0.47.1, a version-only bump; the next tag `v0.47.1`;
- no queue schema, backup format or `INDEX_FORMAT` step.

Canon:
- `docs/canon/spec-check-write.md`: ADR-0083's rows, the affected set, the memos, the cost fields;
- `docs/canon/serve-slow.md`: the five fields and `SPECENGINE_SLOW_MS`;
- `docs/canon/hub-deploy.md` "Entrypoint".

Measured:
- git spawns, a question's GET and POST: 25 and 45 → 11 and 25; an update's: 29 and 46 → 15 and 25;
- the laptop's approve up to its prompt: 0.16-0.18 s → 0.08-0.09 s;
- `specengine-eval write-cost`, 0 differ: this repository, 79.2 ms whole → 9.1 ms over the rows per case; a real corpus of about 1 860 documents, run locally, 315 → 35 ms.

The deviations are in the spec's "Implementation". (c) is plan item RM-0126, with his review still open.

Owed, his:
1. the hub upgraded to 0.47.1. From 0.46.x or 0.47.0 the image alone is enough, a dump first;
2. WC16, read with `SPECENGINE_SLOW_MS=0` for the session, then removed.

#### Owner's word, 2026-11-19: documents, department practices, a guide

**His words**, four chat messages in Russian; this is a translation:
1. "I want to see up-to-date documentation of the project: for example, how this or that feature works. It looks like ADRs with decisions, but ADRs can override each other's decisions, whereas this is always a fresh summary of this or that mechanic. Maybe that is the /graph page, but it must also be shown as documents, not just a ring, with classifications, tags and so on."
2. "I need common documents per department: a documentation corner that each department fills and that is served over MCP — common practices, decisions taken. E.g. to generate a 3D model a list of agreed rules must be kept; for development, take these and these points into account; for production, back your arguments with certain things. Just documents, formatted as documents, holding instructions or conditions to keep or to reckon with. E.g. for 3D models: decide the degree of realism, and account for normal maps, the level of detail, limits and optimisations. Development and review will refer to these; if a developer does not keep something, there is a direct, current link to the documentation on that point."
3. "Instructions on using SpecEngine itself are a must — for example, a description of how this or that feature works and what it solves, so that when it is implemented in some project there is a full knowledge base and an effective distribution during development that one can refer to and keep, instead of keeping in one's head what should go where."
4. "Yes, the language is English; the canon is for the project as such, and the interface is a presentation and does not belong to the project itself."
5. Later that day, confirming the analyst's reading of word 4: "The analyst understood it right: English is the main language for this project, its documentation and so on; in another project the implementation, tasks and so on may be in any language."

**Language, decided by the owner** (words 4 and 5):
- SpecEngine's own repository is in English: its canon, the guide and the preset example practices. ADR-0024 is unchanged.
- A consumer project's canon, tags, practices, cards and code may be in any language, and are shown as written (`architecture.md#ui`).
- Only the UI chrome has its Russian catalog (ADR-0072).

**The analysis** (the analyst's, 2026-11-19). One requirement in three shelves: the project's own canon (wish 1), each department's practices (wish 2), SpecEngine's own guide (wish 3). Wish 1 is a discovery gap, not a data gap: a fresh summary of a mechanic is already a `class: canon` document with `rev`, `reviewed`, `owner` and `parent`, and a decision points at it with `canon:`. What he cannot do is browse those as documents:
- the Tree's direction catalog shows one kinds direction at a time;
- Graph's Map List shows names and links, not front-matter;
- the document modal lists decisions as raw `canon` In rows, accepted and superseded mixed;
- there is no `tags` key.

He asked for this before ("Owner's vision, 2026-11-11": "Full documentation, with proofs", "A game-development catalog"). Wish 2 is new: nothing ties a document to a discipline, so no card or task receives its department's rules. Wish 3: no user guide exists, and the root `README.md`'s Status is stale.

**Working answers**, the analyst's, adopted by the orchestrator; each is his to revise:

| Q | Working answer | Cost of the other |
|---|---|---|
| tags | a free typed `tags:` list in front-matter, capped, stored in the index, never in `norm_hash`, changed only by a proposal | a configured vocabulary: a new config table, which older binaries refuse |
| who confirms a practice | anyone proposes; a department's lead confirms inside its `[zones]`; the owner anywhere | a new entitlement |
| `[auto]` and practices | not applied: the presets and the guide put the practices' zone in `exclude_zones` | an agent changing its own standing instructions overnight |
| a `T-` task no card lists | gets no practices | a discipline guessed for it |
| the guide | a read-only shelf served from the build, never inside the project's corpus | a `spec init` copy: frozen at an old version, written outside `apply_proposal` (ADR-0004), in the project's check, map and ID space |
| order | 1, then 2, then 3 | - |

**Fixed now**, three plan items in the pool; the release is his to name:

| # | Slice | Item | Fixed now |
|---|---|---|---|
| 1 | `doc-library` (`docs/features/doc-library.md`) | RM-0127 | must, first; no ADR; `tags:`, `spec library` and its route, the Documents section; `INDEX_FORMAT` 18; no MCP tool; **shipped 2026-11-19** (`docs/canon/spec-library.md`), plugin 0.47.2 |
| 2 | `department-practices` (`docs/features/department-practices.md`) | RM-0128 | must, after 1; ADR-0084: a document naming disciplines is a practice, standing context for their cards and tasks, gating nothing; `INDEX_FORMAT` 19; plugin 0.48.0 (MINOR: `get_card`, `get_task`, `get_context_bundle` return new keys); **shipped 2026-11-20** (`docs/canon/card-practices.md`), tag `v0.48.0` |
| 3 | `specengine-guide` (`docs/features/specengine-guide.md`) | RM-0129 | must, after 1; ADR-0085: the guide ships in the build and is served read-only beside a project's corpus, never in it; `get_guide` on stdio and the hub (`HUB_TOOLS` 19), plugin 0.49.0 (MINOR); `INDEX_FORMAT` 20; ten topics written by the spec-writer in the slice; **shipped 2026-11-20** (`docs/canon/spec-guide.md`), tag `v0.49.0` |

**Ten people at once** (his word of 2026-11-15) binds slice 1:
- its read is trusted on a hub (`run_read`) and shows no trace data, so it never walks the tree there;
- it adds no cache: it uses the bounded `LastChangeCache`;
- its turn hold is barred, and an `#[ignore]`d soak judges the daemon's memory over repeated library reads by a Theil-Sen slope, two runs of at least 5 minutes (`doc-library.md` DL14).

Like every route today, the read still holds the project's turn. Reads outside the turn stay the planned concurrent-trusted-reads ADR.

**Slice 1 shipped 2026-11-19**, after three iterations; the deviations are in the spec's "Implementation".
- No ADR, MCP tool or plugin file change. `INDEX_FORMAT` goes to 18, so `spec`, the plugin's server and a hub's image come from one commit. It goes out as plugin 0.47.2, a version-only bump (`docs/canon/plugin-files.md` "Changing it"), the next tag `v0.47.2`; from 0.46.x or 0.47.x a hub takes the image alone, a dump first (`docs/canon/hub-ops.md` "Upgrade"), and re-indexes by the stamp.
- Measured at 10k nodes (1 631 documents): the hub's warm read takes 71 ms in the turn, 322 ms after a commit.
- Under 10 readers, 8 MCP writers and the Inbox, every page answered within 2.1 s.
- The soak, DL14, ran two runs of 300 s: slopes 0.0 and 0.062 MiB/min against 0.5.
- The UI's first load is 829 030 B, with the Spec tree's Bindings tab made lazy.
- Open for him: `behind: null` looks the same as `false`.

**His word, 2026-11-20** (in chat, in Russian, translated): "do all the remaining parts and publish each intermediate result to the hub yourself". Slice 1 was committed and tagged `v0.47.2` (690fe65e) and pushed, and the hub's upgrade followed. Slices 2 and 3 follow in turn, each released to the hub when it ships.

**Slice 2 shipped 2026-11-20**, after three iterations: plugin 0.48.0 (MINOR), tag `v0.48.0`, `INDEX_FORMAT` 19. A card's context and a task's package carry their disciplines' practices; rule IDs in cards and proposals link to their documents. At 10k nodes with 20 practices × 30 rules, a card's context costs 31 ms and a hub's `get_card` 76 ms; the soak's slopes were 0.0 and 0.0 MiB/min. The UI's first load is 835 195 B of 845 kB, so the next UI slice plans a lazy chunk.

**Slice 3 shipped 2026-11-20**: plugin 0.49.0 (MINOR), tag `v0.49.0`, `INDEX_FORMAT` 20. Ten guide pages in `docs/guide/`, embedded in every build and served read-only by `spec guide`, `get_guide`, `/api/guide` and a Documents shelf; `summary-stale` keeps them fresh. A `guide:` citation is plain text in every project. Under 10 readers beside 8 writers a guide read took at most 118 ms with no turn; the daemon's memory grew 1.68 MiB/min with the writers and not at all without them, so RM-0132 `write-memory` (must) takes the write path. The UI's first load is 838 633 B of 845 kB: the next UI slice plans lazily.

**Ops findings, 2026-11-20** (the orchestrator's, at the hub's upgrade to 0.47.2; RM-0130 `hub-backups`, must):
- `backup` restarts in a loop: `restic_env` names no `RESTIC_REPOSITORY`, so no off-host snapshot has ever been taken. Choosing the repository and its credentials is the owner's step.
- `dump-door` fails every round: the door's passkey export finds no `/config/configuration.yml`, so the door's accounts are not dumped. This is a deployment defect.
- `dump-queue` works, and a pre-upgrade copy sits in the host's `~/hub-snapshots/20261120-before-0.47.2/`.
- **His word, 2026-11-20:** off-host backups stay off for now ("not required, don't worry about it, let it stay off"). The host copies taken before each upgrade remain the hub's only backups.
- **Closed 2026-11-20**: RM-0130 shipped as 0.48.1, tag `v0.48.1`. Every storage call of `hub-admin` passes `--config`, a comment-only file, verified on the pinned 4.39.28, so `dump-door` dumps the door; `backup` waits unconfigured, its line(s) each round, never restart-looping.
- Still his: the live check after the upgrade (HB11); turning backups on, by the steps in `scripts/deploy/README.md` "Going live"; and RM-0131's question, whether `reset` of a person with no TOTP should keep warning `totp-left` (decided later that day: nothing to delete; `release-tail` below).

**His word, 2026-11-20**: "do all the remaining parts and publish each intermediate result to the hub yourself". It authorises the main session to commit, tag, push and upgrade the hub for RM-0127 to RM-0129, each slice's release on its own; RM-0127 goes first, as 0.47.2.

**His word, later on 2026-11-20** (in chat, in Russian, translated): "fix what remains, to the end". On it the main session decided the open questions of RM-0132 `write-memory` (must), now in progress (`docs/features/write-memory.md`, WM1-WM10):
- the write soaks' budget is 0.25 MiB/min, and reads keep 0.5;
- ADR-0086 records his stability policy: a rule in `architecture.md#stability` and the canon page `docs/canon/soak-runs.md`, with every soak's budget;
- if glibc's arenas are the cause, the image may set `MALLOC_ARENA_MAX=2`; an allocator crate needs its own ADR;
- the dedup may read fewer rows when its hits and related stay byte-identical, behind an oracle;
- the Linux confirmation, WM10, is an owner's gate that blocks nothing. The main session records the live hub's passive RSS, with no synthetic writes on it, since it serves real projects; Docker is off on the laptop by his choice.

On the same word the main session decided the questions of `release-tail` (`docs/features/release-tail.md`, RT1-RT12), now in progress. It is a version-only PATCH, 0.49.1 (tag `v0.49.1`), with no ADR, and it ships RM-0131 and the new plan item RM-0133:
- RM-0131: the door's "no TOTP configuration" answer is nothing to delete; other failures keep the warning.
- RM-0133:
  - the install clones the current tag, pinned by a test alone;
  - `rn4_until` takes a held-leg shape;
  - Documents: `behind: null` gets its own "not known" look, the last-answer line a live region, and a failed Retry disarms the focus;
  - guide citations: the `#ID` after one is skipped (`INDEX_FORMAT` 21), and the UI takes the grammar's left boundary;
  - a 0.01rem gap in the scroll margin closed.

RT3, the run on the pinned door image, is an owner's gate, since Docker is off on the laptop; RM-0131's record of 2026-11-20 stands until then. `write-memory` proceeds in parallel and ships after `release-tail`, as its own release.

**`release-tail` shipped 2026-11-20**: plugin 0.49.1 (a version-only PATCH), the next tag `v0.49.1`, `INDEX_FORMAT` 21; RM-0131 and RM-0133 done.
- `reset` reads the door's "no TOTP" line for its login as nothing to delete.
- The install clones `v0.49.1`.
- `rn4_until` waits past `--until` with a leg held.
- Documents: the "Not known" mark, the announced last-answer line, the focus after a failed Retry.
- A guide citation's tail is no reference, and the UI links a citation exactly where the grammar reads one: 17 shared rows agree.

The full run: 6 554 of 6 557 tests passed, and the 3 failures were outside the slice's code (`release-tail.md` "Release"). `rn4_until` passed 20 of 20 under load. Open: RT3, the door-image run, his Docker gate. `write-memory` is next, as its own release.

**`write-memory` shipped 2026-11-20**: plugin 0.49.2 (a version-only PATCH), the next tag `v0.49.2`, `INDEX_FORMAT` unchanged at 21.
- The diagnosis found no leak in the agents' questions: each write's corpus load is transient, and the RSS plateau is the allocator keeping freed pages.
- The only growth was the check memo, whose budget counted about 2.7 times less than it held. It now counts its real heap, its D key holds no root, and the stdio server keeps one memo per root.
- The hub's image sets `MALLOC_ARENA_MAX=2`.
- The soaks judge the live heap on macOS (`docs/canon/soak-runs.md`, ADR-0086). After the fix, W, U, M and R pass two runs each.

Open:
- WM10, his Linux gate: the live hub read 254.4 MiB on 0.49.0 after 7 h, and the main session records it again after the upgrade.
- RM-0134 `mixed-load-memory` (must), the next slice: under writers and readers together, about 200 MB is held between calls that malloc does not count.

**`mixed-load-memory` in progress, 2026-11-20** (`docs/features/mixed-load-memory.md`, MX1-MX10), the next release, 0.49.3, a version-only PATCH with no ADR.
- **The diagnosis** on 0.49.2: no leak. The live heap stays flat; libmalloc keeps freed large blocks. It takes writers and inbox readers together: each alone is flat to 3 100 pending, while M over 2 000 pending climbs 34 MiB/min of RSS. One `spec inbox --json` peaks at about 6.6 KB per pending item against a 304 B answer per item, since the store reads every row and column of the project before decoding. Each call of a project runs alone in its turn, so the "ten concurrent inbox reads" hypothesis was wrong.
- **The fix:** the rows decode one by one into the inbox's answer, closed rows filtered in SQL with NULL and unknown states kept, and `queue_matches` streams its rows; answers stay byte-identical, behind goldens and oracles.
- **On his word "fix what remains, to the end"**, the main session decided his questions: the second judge is the quiet-moment footprint, 5 MiB/min on macOS for every variant, both runs, beside the live heap; the inbox is not paged unless the fix and the answer's buffers leave M red; delivery and the other per-event reads that read every state go to the pool as RM-0135 (should); `queue_matches` streams only, with no SQL prefilter.
- Open after it: WM10 and MX10, his Linux gate, the live hub's passive RSS after the upgrade.

**`mixed-load-memory` shipped 2026-11-20**: plugin 0.49.3 (a version-only PATCH), the next tag `v0.49.3`, `INDEX_FORMAT` unchanged at 21.
- The store hands each row to its caller as it decodes, and the inbox keeps only its answer, so one read peaks 1 611 B per pending item (6 641 before). Closed rows stay in SQLite, and NULL and unknown states are still noted. Answers are byte-identical to 540db8ff's goldens and oracles.
- M over 2 000 pending: quiet footprint −1.22 and −2.13 MiB/min (25.0 and 12.5 before), RSS 79 → 79 MiB (216 → 443 before). W, U, M and R pass both judges twice each.
- (iv), the answer's buffers, was not needed. M with no prefill still shows 1.4 MiB/min of RSS on macOS, reported only: his Linux gate reads it.
- Open: WM10 and MX10, the full run (the spec's "Release"), and RM-0135 in the pool.

#### Owner's word, 2026-11-21/22: discussion and references

**His request**, 2026-11-21, in chat, in Russian; this is a translation: attach assets, references and sources to a task (a writer attaches a photo reference of a location or a model, a sound, …) and use them later; and comments and notes under tasks, "like Jira", so that SpecEngine becomes a full platform for running and discussing tasks.

**The proposal he accepted:**
- comments are queue data, not truth, with "turn into a question or a decision", so decisions do not drown in chatter;
- working references live on the hub, in a content-addressed store with previews;
- approved references are promoted into git (LFS) beside the entity document, through the one writing door;
- images reach the executing agent's context; audio and 3D need a required "what matters here" text;
- no sprints, time tracking, custom fields or e-mail notifications.

**His decisions, 2026-11-22:**
1. Off-host backup is "not needed at all for now". Uploads may live on the hub with no off-host copy; the loss risk with the VPS is his accepted choice, recorded, and restic is not pushed.
2. Comments go under cards, spec nodes and proposals ("just in case").
3. A comment is deleted only by its author and the root admin.

Then, the same day: "you can start executing, to the end". The main session runs the pipeline through every slice, releases each and upgrades the hub, as on his word of 2026-11-20. On it, every working answer of the analyst's breakdown is decided:
- the root admin is a `[team]` `owner` login plus the host's terminal;
- a delete erases every version's text, and a "deleted by" line stays;
- nobody edits another person's comment;
- mentions get their own view, not the Inbox;
- uploads are capped at 256 MiB a file and 10 GiB a project, and refused under 5 GiB free;
- images reach agents up to a 1 568 px long edge, larger ones as a copy the browser makes;
- `.blend` files are download-only, with a warning;
- slice 3 ships git-lfs in the image, skips the smudge and verifies the push at the gate;
- the entity link is a typed, uncounted `references:` key, each entry `<path> | <what matters>`.

**Three releases**, in order, each its own:

| # | Slice | Item | Fixed now |
|---|---|---|---|
| 1 | `comments` (`docs/features/comments.md`) | RM-0136 | must; ADR-0087: a comment is queue data, never truth; queue schema 15, dump format 8; `list_comments`, `add_comment` (`HUB_TOOLS` 21); plugin 0.50.0 (MINOR), tag `v0.50.0`; **shipped 2026-11-22** (`docs/canon/comments.md`, `comments-surfaces.md`); CM19's soak and the full run passed; open: CM21 on the live hub |
| 2 | `work-references` (`docs/features/work-references.md`) | RM-0137 | must, after 1; ADR-0088: a reference is queue data, its file in a BLAKE3-named store in the data directory, its own volume `specengine-blobs` on a hub, never in a repository, a dump or an off-host copy; queue schema 16, dump format 9; `spec ref`, `list_references`, `get_reference`, `add_reference` (`HUB_TOOLS` 24); plugin 0.51.0 (MINOR), tag `v0.51.0`; **shipped 2026-11-23** (`docs/canon/work-references.md`, `work-references-surfaces.md`), released to the hub that day; RF23's soak and the full run passed; open: RF25 (an upload through Traefik) and RF26 (an image to Claude Code) on the live hub |
| 3 | `reference-promotion` (`docs/features/reference-promotion.md`) | RM-0138 | must, after 2; ADR-0089: a `reference` proposal applied to a `[references]` home, LFS by `.gitattributes`, git-lfs in the image, an uncounted `references:` key; queue schema 17, dump format 10, `INDEX_FORMAT` 22; plugin 0.52.0 (MINOR), tag `v0.52.0`; **shipped 2026-11-24** (`docs/canon/work-references-promotion.md`, `work-references-promotion-surfaces.md`); the RP soak and the full run passed; open: PR10 (an LFS push from the live hub) |

**Ten people at once** (his word of 2026-11-15) binds every slice:
- each write is one `Immediate` transaction in the project's turn;
- `/mcp` calls wait in their login's line;
- an edit is a compare-and-set;
- reads step their rows and page at 100;
- slice 2 streams an upload outside the turn.

Each slice adds a soak row (ADR-0086).

#### Owner's word, 2026-11-26: what development needs

**His thesis**, in chat, in Russian; this is a translation: all development now goes with AI, so writing code is not the problem; the problem is taking decisions that shape the future and learning from mistakes. Everything rests on one developer's context and how it reaches the others, so 10 or 100 developers on undivided domains bring chaos, not speed. Gamedev parallelises by department; product development must split by domain. SpecEngine was meant for exactly this: close work with AI, decisions, documentation as the primary approach. He wants it for his NestJS + Nx work monorepo too (a consumer project, unnamed here), where decisions float during a task, drown in discussion and are lost once it closes.

**The research he asked for** (the main session, 2026-11-26; surveys and papers of 2025-2026) found the industry naming the same pains: verification, not generation, as the bottleneck; comprehension debt; intent debt (the why is caught only when decided); stale agent instruction files; spec-driven tools that write a spec per task and drop it; semantic clashes of parallel agents; ownership blurred by agents; postmortem follow-ups that die.

**His answers**, point by point:
1. More languages in the code layer: yes, at least Node.js (RM-0139, then RM-0140).
2. Capturing decisions from chats, merge requests and meetings: last, and a separate adapter's job, not SpecEngine's (RM-0147).
3. Review against intent: agreed (RM-0141).
4. A learning loop: "exactly the solution I wanted"; lessons written at once and used, from every developer on every task (RM-0142).
5. A decision's revisit trigger and outcome: agreed (RM-0143).
6. Workspaces over projects with domain ownership and a PM's view across them: to be thought through well (RM-0144).
7. Task overlap before start: he believed it exists; it does not, so it is wanted (RM-0145).
8. A microfix cheap but never silent; reliability first, to be tested and settled (RM-0146).
9. Git stays the source of truth: versioned, it outlives the infrastructure.

**His word on timing:** "let's write it all down and take it into development later, when I say". The nine items sit in the pool; none starts until he names it, and each is then estimated and asked about before its pipeline runs.

| Item | Slug | Priority | Waits on |
|---|---|---|---|
| RM-0139 | `typescript-code` | must | - |
| RM-0140 | `nestjs-roles` | should | RM-0139 |
| RM-0141 | `review-against-intent` | must | - |
| RM-0142 | `learning-loop` | must | - |
| RM-0143 | `decision-revisit` | should | - |
| RM-0144 | `workspaces` | must | - |
| RM-0145 | `task-overlap` | should | - |
| RM-0146 | `microfix-path` | must | - |
| RM-0147 | `decision-capture` | could | - |

#### Owner's word, 2026-12-05: hub ergonomics

From the hub's web UI at 100+ proposals a day, nine items: (1) approve and confirm faster; (2, 3) dialogs that never jump, one structure; (4) no Board scroll on closing a card; (5) Board search by card number; (6) Questions' item in a modal; (7) a pasted `PR-10001.` cleaned, the arrows stepping the ID; (8) collapsible Board columns; (9) what Questions lists against the Inbox. Items 2-9: RM-0148 `ui-ergonomics`, **shipped 2026-12-05** (`docs/canon/ui-dialogs.md`, `board-lanes.md`; UE2, his look check, open); item 1: RM-0149 `inbox-fast-confirm`, **shipped 2026-12-06** (`docs/canon/hub-fast-confirm.md`: Shift+A or Shift+R stages, then confirms each item in one dialog, then shows the next, nothing sent for it until his act); UI-only. **His decision on item 1**, asked that day: one modal per item, within ADR-0061, no new ADR; Shift+A or Shift+R (or a Shift+click) opens one dialog, the pick, the diff or question, one Confirm; Enter confirms; then the next item. Q1-Q4 settled: Q4 by his order below, Q1-Q3 on their working answers (`docs/features/inbox-fast-confirm.md` "Implementation"). **A tenth item** that day: (10) notices that push the content become notifications top right, readable in detail, with a list of all his own acts and no act notice on the page: RM-0150 `ui-notifications`, **shipped 2026-12-05** (`docs/canon/ui-notifications.md`; NT6, his look, open). **His answers:** the order RM-0148 → RM-0150 → RM-0149; the list in `sessionStorage`, per tab and login; a confirm whose answer carries notes stays in its dialog ("important information must be read, skipping is not allowed"); no "keep until I close" switch ("just a notification and that's it, no such feature needed for now"). The three released as 0.52.3, a version-only PATCH.

#### Owner's word, 2026-12-20: code claims

**The finding.** A measurement on a pilot consumer project (unnamed here) found a context-selection gap, not a budget problem: the bundle draws candidates only through spec links, while code reaches the spec through markers, so the rules claimed by the code around a task's targets, and by the code a task edits, are never candidates. Of 46 claims in the items real tasks changed, 5 were in their bundles, at 10 000 tokens and at a million alike; of 138 co-claims of single-target tasks, 13. Nothing afterwards compares what was edited with what was read, so the miss is silent. The marker grammar also turned prose into markers: 20 of 288.

**His words**, in chat, in Russian; translations: "can we fix all of it?"; "then the development skills must be updated too, so this is stated explicitly"; "do it all through subagents, fix it so everything is covered, then we check for errors on the game: it has a large number of documents, it will be the reference test". Later that day, on E3 and E6: "keep E3 and E6 in the pool, do the rest; at the end we re-check whether these items are still relevant and prove with tests what they affect and whether they pay off".

**The release**, the umbrella `code-claims`, no ADR (it rests on ADR-0008, -0010, -0012, -0016, -0018, -0027, -0046, -0047, -0051, -0085, -0086); order S1 → S2 → S3 → S4 → (S5 ∥ S6) → S7 → RT; one tag after RT, each slice bumping the plugin as `plugin-files.md` requires.

| # | Item | Slug | What | Waits on |
|---|---|---|---|---|
| S1 | RM-0151 | `marker-position` | a keyword is a marker only where a marker can begin; shipped 2026-12-20 | - |
| S2 | RM-0152 | `bundle-claims` | layer 11 `claims`, every claim named; plugin 0.53.0; shipped 2026-12-20 | RM-0151 |
| S3 | RM-0153 | `task-claims` | `spec impact --task`, the claims outside a task's context; plugin 0.53.0; shipped 2026-12-20 | RM-0152 |
| S4 | RM-0154 | `claims-recall` | `specengine-eval claims`; shipped 2026-12-20; holds the reference test RT1-RT7, met 2026-12-21 | RM-0153 |
| S5 | RM-0155 | `claims-rules` | R1′-R7 in the plugin texts, the guide, a snippet, a preset; plugin 0.53.1; shipped 2026-12-20 | RM-0154 |
| S6 | RM-0156 | `claims-coverage` | Health's row 5 coverage per relation group; a hub's rows 4-6 `off`; CV5, the owner's look, open; shipped 2026-12-20 | RM-0154 |
| S7 | RM-0162 | `symbols-file-claims` | found in S5's review: `find_symbols {file}` lists module, RON and bound-to-nothing markers, marked targets first under the cap; 0.53.0's `SCHEMA_PINS` amended, plugin 0.53.1; shipped 2026-12-20 | RM-0156 |

**Working answers** (the analyst's, adopted under ADR-0012; he may step in): forward claims always named, a line up to a cap, then `+k` and a pointer; scope same item, then same file; reverse granularity changed items, file-level co-claims counted only; relations `implements`, `configures`, node-resolving `assumes`, `verifies` apart; mentions item level apart under a cap, file level a count; the grammar positional, a prose keyword nothing; the reverse check in `impact --task` and `get_impact {task_id}`, its base the snapshot's commit; S3 does not start RM-0141, which later reuses its seeds; R1′ (a revision only when the item was brought in line), R2′ (an untested rule named; a question only on a behaviour change); E2 lite now. The caps (32 claims, 8 and 16 mentions): RT6 kept them.

**Deferred**, cost against value:

| Item | Slug | Why | Cost | State |
|---|---|---|---|---|
| RM-0157 (E3) | `gate-claims-note` | contradicts ADR-0039 and `gate.md` "Rule": a warning past `GATE_DEADLINE` becomes a block; the hook's line likely never reaches the model | 6-10 h with an ADR | in the pool by his word; studied 2026-12-21: close, his word open |
| RM-0158 (E6) | `claims-call-neighbours` | no resolved call edges in layer A; ECS couples through data; layer C at read time contradicts ADR-0049 | spike 3-4 h, then 10-14 h | in the pool by his word; studied 2026-12-21: keep, narrowed, his word open |
| RM-0159 (E2) | `affected-code` | a tasks column, queue schema 18, `STATE_FORMAT`, an MCP input | 6-9 h | pool; automates E2-lite |
| RM-0160 | `tail-overflow` | 78 candidates only counted at the ceiling: a general limit | 4-6 h | pool |
| RM-0161 | `claims-soak` | no soak exercises code rows | 3-5 h | pool |
| RM-0163 (S7's Q5) | `task-claims-unbound` | `impact --task` never lists a marker bound to nothing; RT2 shares the blind spot | 2-3 h | pool; studied 2026-12-21: close, his word open |
| RM-0164 (RT's find) | `claims-cleanup` | `specengine-eval claims` leaves the head's worktree (about 170 MB on a pilot) and its scratch `HOME` (0.3-0.75 GB a run) under `--out` | 0.5 h | pool |

**The reference test**, 2026-12-21, on the final head 0.53.1 against the published 0.52.3, two pilots, both read-only: RT1-RT7 met (`docs/features/claims-recall.md`; counts only, `docs/canon/code-claims-recall.md` "Reference run"). Co-claims named 140 of 140 (0.52.3: 3 at 2 000, 11 at 10 000), changed-item claims unseen 0 (7 outside, each printed by `spec impact --task`), bundle p95 220 ms against 211; RT1's `before` is the 0.52.3 run's, a working answer adopted that day. His gates RU5 and CV5 open.

**The value study**, 2026-12-21, on his later word of 2026-12-20: a scratch measurement on the pilot with markers, five real tasks, read-only, counts only; figures, method and what it did not cover in each item's "Value study". RM-0157 (E3): the 7 outside claims are all in one task and R3 at its base lists the 6 that existed then, so the note adds nothing for an agent that follows R3; recommended: close, reopen only if transcripts show R3 routinely skipped. RM-0158 (E6): of 13 hand-judged call neighbours 2 are load-bearing, both hop-1 callers, 1 invisible to every current surface across 5 tasks; recommended: keep in the pool, narrowed to hop-1 callers with unique resolution in `impact --task`, re-measured after 10 more tasks or past about 2 % claimed functions. RM-0163: 0 new task-node pairs; recommended: close, anchoring the markers is cheaper. Statuses unchanged: each decision, then the commit and tag, awaits his word.

Open after every slice, made visible, not closed: unmarked code, coupling through data, stale markers, agents skipping the rules. Estimate, agent wall-clock: 30-48 h, critical path 24-40 h.

## 3. Product acceptance criteria

| # | Criterion | How it is checked |
|---|---|---|
| AC-1 | **Task W**: median on the pilot projects ≤ 40 KB or the project's own target | `bundles` log on every task document per pilot. **Measured 2026-10-05** (`specengine-eval w`, budget 10 000, debug; A / B): tasks 70 / 51; median (p90, max) W_before 533 076 (743 566, 922 383) / 225 562 (396 166, 483 850), W_after 43 061 (45 048, 45 760) / 27 233 (39 154, 41 216), W_after_followups 101 031 (160 515, 200 347) / 76 516 (306 313, 417 480); third_step 70 / 21, incomplete 67 / 15, refused 0, unresolved 100 / 0, wiki_links 1 030 / 2 216; 40 KB (not an AC) unmet on both W_after_followups medians, met on B's W_after; bundle ms median 2 035 / 640. Phase 2 re-measures: `bundles` log, `--task` at `bundle_task`, follow-ups, live-check tasks |
| AC-2 | **AST isolation**: `cargo fmt`, edits to comments and neighbouring functions do not change a symbol's hash | property test over all symbols of the pilot projects. **Phase 0 baseline met for fmt and comments**: 100 % on both pilots (`specengine-eval ast-hash`, 05 §5.2); the Phase 3 property test **met on both pilots** (5a-1 fixtures; 5a-2 TE-1, 2026-10-20: every judged level 100.0, 0 unstable rows; `docs/canon/code-hash-eval.md` "Measured"); verify honours it by declared level since 5b-1b (2026-10-20: rustfmt, a comment, a neighbour item, a sibling RON value read `ok`; `docs/canon/spec-verify.md` "Cascade", CLI `tests/verify_levels.rs`) |
| AC-3 | **Single door**: no agent-facing MCP tool modifies spec files | call every tool on a temp repo + `git status` is empty |
| AC-4 | **Task approval**: without an approved task an agent cannot write a file in a gated zone (`selective`), no daemon needed; in `observe` it passes, a finding recorded | hook integration test. **Met 2026-10-08** (`plugin-gate`); in Claude Code: the owner's check |
| AC-4b | **Nothing is blocked by a discrepancy** (ADR-0012): an open proposal does not change the task status, several proposals can be open on one node, applying the second one rebases | test |
| AC-5 | **No repeated questions**: `ask_question` on an already answered question returns the decision instead of opening a new one | test: a repeated call yields `decision`, the question count does not grow. **Met 2026-10-05** (`agent-intake` AC-04); a decided item returns its record (`decision-apply` AC-11, 2026-10-06) |
| AC-6 | **Lossless import**: all records of the corpus are imported, verbatim-text hashes match; **the project's full test suite is green** after migration | importer report + the project's `cargo test`. **Dry run met 2026-10-04** (`specengine-eval layout`): A 2 242 of 2 249 definitions matched (7 headers core rejects), B 251 of 251; none unexplained, enforce clean; B one residue, a corpus fact. **A's half met 2026-10-07**, through a pilot-side wrapper; the SpecEngine-only replay is RM-0013: 2 180 of 2 180 definitions matched, no prose, residue or emitter finding, a re-run byte-identical, the suite green (1 693 tests in both build configurations, 1 733 on the merged commit). B: at its migration (RM-0014) |
| AC-7 | **Bundle determinism**: one state → one `bundle_hash` | test. **Re-confirmed on both pilots** 2026-10-05 (`w`: every bundle twice, `nondeterministic` 0) |
| AC-8 | **Machine-verified**: `verified` is set only after SpecEngine itself runs the `@verifies` tests | test. **Met 2026-10-21**: the run (`verify-tests`, 8a-1, 2026-10-16: `spec verify --tests` on the owner's terminal, `docs/canon/spec-verify-tests.md`) and its evidence (`tested-evidence`, 8b-1: a `[[tested]]` block in `spec.lock`, `verified` computed on read, `docs/canon/spec-lock-tested.md`); CLI `tests/verify_tests_*.rs`, `tests/tested_*.rs`; in the reads (`tested-reads`, 8b-2, 2026-10-21): `tests/tested_reads.rs` |
| AC-9 | **Staleness**: editing a node from the `spec_snapshot` of a `ready` task makes it `stale`, the bundle shows the diff | test |
| AC-10 | **Performance**: full symbol hash ≤ 2 s per 300 kLOC, full index ≤ 10 s for hundreds of md files; per-file increment ≤ 200 ms. The `ra_ap_ide` layer is measured separately | benchmark on the pilot projects. **`ra_ap_ide` layer measured in Phase 0** (`specengine-eval ra`, 05 §5.1): cold 33–65 s, warm pass ≈ 0.2 s, group peak ≤ 3.76 GiB; `spec resolve` (TE-6, 2026-10-22, release; A / B) 9.1 / 10.7 s, peak 2.76 / 3.46 GiB. Index (`specengine-eval index`, 2026-10-03, dev profile): `full_ms` A 3 637, B 1 373; `one_file_ms` A 184, B 76. Code index (`specengine-eval code-index`, 6a-2: `docs/canon/symbol-index.md` "AC-10 measurement"): release, `hash_ms` × 300 / `kloc` ≤ 2 000, `one_file_ms` ≤ 200, `noop_ms` ≤ 200; pilot figures: the owner's TE-8. v3 levels (5a-2 TE-1, 2026-10-20, release; A / B): 4.09 / 4.17 ms/kLOC against 6.67 (`docs/canon/code-hash-eval.md` "Measured") |
| AC-11 | **Homoglyphs**: IDs with mixed scripts are rejected with an auto-fix | test on IDs where a Latin letter is swapped for its Cyrillic look-alike (U+0420 for `P`, U+0415 for `E`). **Rejection met** (`spec check`, `check_ids.rs`); applying the fix: Phase 2 (`apply_proposal`) |
| AC-12 | **Responsiveness**: an MCP event is visible in the UI ≤ 1 s | e2e |
| AC-13 | **Meaning change without revision fails**: pre-commit fails if a locked node's `norm_hash` changed with neither a revision raise nor an editorial refresh of its lock entries | test on a temp repo. **Met 2026-10-15** (`rev-rule`, 4b-2: `rev-not-raised` in `spec check --staged`, `docs/canon/node-revision.md` "Raising"; CLI `tests/rev_rule_hook.rs`, a real hook on temp repos); the raise at apply `rev-discipline` (4b-1, 2026-10-14: `docs/canon/proposal-revisions.md`); the pilots' run is the owner's |
| AC-14 | **"Could not verify" ≠ "fresh"**: an unparseable file yields `cannot_verify` and exit 2, not a green run; two different unparseable items do **not** get the same hash | test (regression for the `is_extra()` trap on ERROR). **Hash half met in Phase 0** (`specengine-code` `tests/hash_traps.rs`); **exit 2 met 2026-10-13** (`spec verify`, every mode: `docs/canon/spec-verify.md` "Verdict and exit", CLI `tests/verify_cannot.rs`), kept on lock format 2 2026-10-20 (`two_broken_golden_items_are_never_compared`), for `module` and `ron` bindings by 5b-1b (`module_file_error_elsewhere_cannot_verify`, `broken_ron_file_binding_cannot_verify`) |
| AC-15 | **Rename is not drift, twin is not a trap**: a renamed function with a non-trivial body is tracked (`MOVED`), a trivial one (< 124 B buffer) yields `LOST`/`STALE` rather than false tracking; copies the fingerprints cannot tell apart (one body or skeleton, one quote) yield `AMBIGUOUS` | test |

## 4. Importing existing corpora

One core for all projects (ADR-0008); corpus specifics live only in `specengine.toml` and the importer, an adapter translating the project's convention (§4.1) into SpecEngine nodes, records and links.

### 4.1. What the importer carries over

| Source in the corpus | → | Notes |
|---|---|---|
| Documents with front-matter (requirements, decisions, features) | nodes and records, header normalization | `canon:` on decisions is kept; feature criteria → `{#AC-..}` sections (ADR-0026) |
| Records as table rows (assumptions, questions, terms), also rows without an ID | one record per row, `immutable_text`; missing IDs issued (agent proposes, owner confirms) | status prefixes in cells ("closed …", "implemented in code …") → status + events; text verbatim |
| Table-style headers and journals (registry, decisions, trade-offs, blockers, milestones) | registry -> computed; journal -> `DEC-NNN` with `cost`; blockers -> high-severity questions; milestones -> plan items (ADR-0052) | decisions without `cost` -> debt baseline |
| Principles and check codes | `principle`, `check`; constant bindings; candidates reported (`specengine-eval constants`), no code written (ADR-0016) | old designations -> aliases (ADR-0009) |
| README files of code subtrees (Tier 1) | domain nodes | stay in place (locality), indexed as `domain` |
| Roadmap state and queue | plan items (`[roadmap]`, ADR-0052); work in flight -> tasks | the markdown becomes generated |
| An existing tree of mechanics or domains | `mechanic` + rings → domains | no tree → built **through the queue**: the analyst proposes a clustering, the owner approves (SpecEngine's first test of its own cycle) |
| Homoglyphs, links to deleted files, numbers without files | fixes or baseline | importer report |
| Project generators (`gen` commands) | stay in the project | their output is the `generated` class |
| Project test harness that reads docs | moves to `spec show --json` / the new layout | adapter first, then file moves |

### 4.2. Preservation rules

1. The verbatim text of every record is kept with its hash; the importer prints a "before / after / hashes" report and supports dry-run without writing.
2. The project's test harness is adapted **before** files are moved: otherwise sentinel tests on verbatim text and layout break en masse, and an agent reports "green" before running them.
3. Corpus debt (decisions without `cost`, broken links, duplicates, homoglyphs) is recorded in a baseline and does not block the import.
4. All IDs become Latin; old ones remain as aliases (ADR-0009).
5. Project generators stay in the project (ADR-0013); the project's checks and `spec check` run in parallel until they converge.
6. Migration happens on a separate branch and is delivered as one PR.

### 4.3. Census findings (Phase 0, both pilots)

Each finding is a per-corpus import setting, not core code (ADR-0008; `crates/specengine-import/README.md`, `docs/canon/import.md`; counts: `docs/features/import-records.md` AC-10): (a) link base → `[links] base`, `[paths] link_base`; (b) wiki links to 8 targets that exist nowhere → the baseline (§4.2.3); (c) legacy prefixes → `[ids.legacy]` aliases (§4.2.4); (d) definition vs reference → `[definitions]`; (e) locally numbered tables → `tables.local_number` (candidates for §4.1's feature-scoped IDs); at import: (f) criteria as list items → `[lists]`; (g) field/value table headers → `header_table`, key and value maps; (h) hyphenless codes → `hyphenless`, counted only (ADR-0009 needs a superseding ADR before that pilot migrates).

## 5. Risks

| Risk | Likelihood | Mitigation |
|---|---|---|
| Migration breaks sentinel tests and verbatim corpus texts | high | harness adapter before the move; text hashes in the report; AC-6 |
| The queue grows faster than the owner processes it | medium | nothing is blocked (ADR-0012), sorting by `severity` and number of dependent `@assumes` (not built; `spec health` row 4 lists them); batched rounds; metric "decided differently from the working answer" |
| Agents do not add markers | medium | rules in plugin roles; `unbound` on the panel (`spec health` row 5, shipped); `SubagentStop` reminder; check in `spec verify` |
| The tool eats time from the main projects (scope creep) | high | MVP = CLI + MCP; live UI only after live-task validation; "enforcement first, the bot never first"; the hub only after the first result (ADR-0058) |
| The core silently bends toward one project | medium | pilots of different nature connected from Phase 1 (ADR-0008); specifics only in `specengine.toml` and the importer; core tests on fixtures of all pilots |
| Bevy 0.20 changes the schedule API | medium | tree-sitter detector covered by `fixtures/bevy-mini`; observers behind a Bevy-version gate (05 §5.1); the `schedule_data` dump schema changes across minors: re-run `specengine-eval bevy-detector --dump` per Bevy upgrade |
| The MCP protocol changes again | medium | rmcp + both eras; logic in core, MCP a thin adapter; Claude Code verified on 2.1.283 (MCP README), re-check on upgrade; Streamable HTTP without GET → 405 unmeasured (stdio-only build) |
| rust-analyzer memory near the threshold | medium | whole-group peak 3.76 of 4 GiB (≈ 6 % headroom) on the heavier pilot; re-measure (`specengine-eval ra`) when a pilot grows or `ra_ap` is bumped; fallback: no proc-macro server (≤ 3.2 GiB) |
| HTTP hook is open when the daemon is down | known | `command` hook with exit 2 + managed-deny |
| Specs do not reduce the cost of change (O(n) cross-cutting edits) | fact | do not promise it; show the blast radius via `spec impact`, `get_impact` (shipped: `docs/canon/spec-impact.md`) |
