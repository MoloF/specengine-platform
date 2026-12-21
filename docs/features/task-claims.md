---
class: spec
status: shipped
scope: [crates/specengine-cli, crates/specengine-mcp, plugin, fixtures]
ref: RM-0153; umbrella code-claims S3; the owner's word of 2026-12-20 (08 s2 Phase 7, its code-claims section); the requirement-analyst's breakdown of that day, items 2, E4, E5, E1 reverse and E2-lite's counting, its working answers adopted (ADR-0012)
shipped: 2026-12-20
adrs: []
---

# task-claims (code-claims S3): the rules claimed on code a task changed that its context never named

## Why

A forward layer cannot close the gap alone: on a pilot consumer project 18 of the 41 claims real tasks never saw belonged to two tasks whose targets are bound in none of the files they touched. Only the plan or a check after the work can name those. Nothing today compares what a task edited with what it read, so the miss is silent. The core exists: `spec impact --since REV` computes the changed, added and removed items and the nodes their markers bind (`spec-impact.md` "Since", "Delta"), its rows give the tests reaching each node, and approval records the base, the snapshot place's `HEAD` (`tasks.md` "Place"). This slice adds `--task`: the claims on the changed items, each **in context** or **outside**, warn-only by construction (nothing `impact` shows changes an exit, ADR-0046).

## Description and interactions

As built, in canon: `docs/canon/code-claims.md` "Outside a task" (claims, context, outside, mentions, text, `claims`), `spec-impact.md` "Command" (the task read, base, exits), "Output", "Cut", "MCP get_impact"; `code-delta.md` "Comments"; `code-reads.md` "The seam"; `mcp-read.md` "Tools"; `plugin.md` "Skills", `plugin-files.md`. No store, index, queue or ADR change; plugin 0.53.0, folded into `bundle-claims`' MINOR. Carried from `bundle-claims`, done: `around` opt-in, `judge_every_key` dropping all but the tree before `judge_walk` (memory only, no testable output), no claims `Corpus` without layer 5 rows, `get_context_bundle`'s two sentences.

## Data

Pointers kept for the citations into this spec: `code-claims.md` "Outside a task" (the lines, `claims`' keys, `TASK_CLAIMS_MENTIONS_MAX` 16 under "Constants"), `spec-impact.md` "Output" (`input.task`, `truncated.outside`, `.mentions`). Fixture `fixtures/code-claims/` committed in a temporary repository, a task on `LAW-T` approved at C0.

## Rules and edge cases

Pointers kept: the base's markers, never the worktree's, for the base claims; a marker-only task lists nothing; a commit merged after approval is the task's (`code-claims.md` "Known limits").

## Acceptance criteria

`crates/specengine-cli/tests/impact_task.rs` over the temporary repository unless named.

- [x] TC1 — **Outside listed.** Edit `h`'s body alone: `LAW-V` outside with header, summary, its claim site and `no test reaches it`; `LAW-U`, on the unchanged `k`, only in `counts.file_level` 1; exit 0. Edit `k`'s body alone: `LAW-U` outside with its `t_u` test row and `sync`. Mutations: list file-level co-claims → `LAW-U` listed on the first edit, red; drop the tests lookup → no test line, red.
- [x] TC2 — **Context from the base.** Edit `f`'s body and add `// @implements LAW-U` on `f` (claimed only in `src/ledger.rs` at C0): `LAW-U` outside, `added: true`. Mutation: compute base claims over the worktree → `LAW-U` in context, red.
- [x] TC3 — **Affected in context.** With `LAW-V` in T's `affected_nodes`, the edit of TC1: `LAW-V` in context, `counts.in_context.affected` 1.
- [x] TC4 — **Nothing outside.** An edit of `f`'s body alone (`LAW-Y`, `LAW-Z` base claims; `LAW-T` target), or an edit of comments alone anywhere: `counts.outside` 0, no `outside` line, `counts.in_context.base_claims` 2 on the first. Mutation: drop the base-claims reason → `LAW-Y`, `LAW-Z` outside, red.
- [x] TC5 — **Exits.** In each state above `spec impact --task T`'s exit equals `spec impact --since <base>`'s; a never-approved task gives the note, `claims.base` `null`, exit 0; an unknown task exit 1; another repository's task exit 2.
- [x] TC6 — **Parity and schema** (`crates/specengine-cli/tests/parity.rs`, `crates/specengine-mcp/tests/mcp_impact.rs`). `get_impact {task_id}`'s `structuredContent` equals `spec impact --task T --json`; it validates against the output schema; `SCHEMA_PINS` gains the entry; two non-null of `id`, `symbol`, `since`, `task_id` give the error text, no `structuredContent`.
- [x] TC7 — **Cut and caps.** With 20 generated outside claims and 30 mentions the text stays within `OUTPUT_CAP_CHARS`, mentions listed up to `TASK_CLAIMS_MENTIONS_MAX` and `mentions_more` the rest, and the JSON holds exactly the printed items.
- [x] TC8 — **Plugin.** `implement`'s impact step names `get_impact` with `task_id`; `plugin_files.rs` green (bodies ≤ 4 096 B, a MINOR `PINS` entry).

## Out of scope

- A gate or write-time note (E3, RM-0157): nothing here blocks or runs inside the hook (ADR-0039).
- Call-graph or shared-data neighbours (E6, RM-0158); a stored `affected_code` (RM-0159).
- Review over a merge request's diff: RM-0141.

## Implementation

Two iterations. Review ACCEPT on iteration 1; iteration 2 implements that reviewer's own recommendations (among them the bundle reason's nodes within an item placed as `text`), test-covered, not separately re-reviewed.

| Module | What it does |
|---|---|
| CLI `task_claims.rs` | `read_task`; `delta_claims`: sites, first site, counts; `finish`: context reasons, outside, mentions; the lines, `ClaimsJson`; `TASK_CLAIMS_MENTIONS_MAX` 16, kept by RT6 on 2026-12-21 (`claims-recall`) |
| CLI `impact.rs`, `main.rs` | `--task` in the form; the no-snapshot note; the base's refusal; outside and mentions first in the cut; `input.task`, `truncated`, `claims` |
| CLI `code_delta.rs` | `Compared::comments` (each side's markers and mentions on delta items), `tree_markers` |
| CLI `bundle_claims.rs` | `marker_nodes`, `every_claim`: layer 11's rule over a commit's markers |
| CLI `bindings.rs`, `bundle.rs`, `verify_node.rs` | `SetScope.around` opt-in; `judge_every_key`'s drop; no claims `Corpus` without rows |
| MCP `read.rs`, `mirror.rs` | `task_id`, `IMPACT_TASK_DOC`, `IMPACT_DESCRIPTION` 2 048 B; the bundle texts 1 709 / 1 800 B; `Impact{Claims,ClaimCounts,InContext,Outside,Mention}` |
| plugin | `implement` step 6 (4 011 B); 0.53.0's `PINS`, `SCHEMA_PINS` amended |
| tests | CLI `impact_task.rs` (13); MCP `mcp_impact.rs` (`task_claims_tc6_*`, `FIELD_DOCS`), `plugin_skills.rs`, `plugin_files.rs` |

**Evidence.** Iteration 1: CLI 3 091/3 091, MCP 385/385, `impact_task` 12/12, eight mutations red. Iteration 2: `the_bundle_reason_holds_the_sections_of_an_item_placed_whole` (a criterion placed as `text` at `bundle_task` 10 000 holds its claimed section under `bundle`; a non-`text` neighbour's stays outside; at 600 the criterion is unplaced, its section outside), M9 (drop the within-`text` clause) red on it alone; `impact_task`, `impact`, `impact_since` 57/57, MCP 385/385 (4 skipped), clippy clean; re-pinned 0.53.0 `SCHEMA_PINS` (`87751a57…`), `TOOLS_LIST_CLAIMS_B3`, `FIELD_DOCS`.

**Deviations**, criteria kept verbatim: (1) TC1: `f` carries `@verifies LAW-V`, so the test checks `LAW-V`'s real row; `no test reaches it` is TC7's; `LAW-V` is a section, no summary. (2) An outside line shows the item's line (`src/ledger.rs:4`), not the marker's. (3) TC6's files: `mcp_impact.rs` and `impact_task.rs`, not `parity.rs`. (4) Before approval `claims` is set: `base` `null`, zero counts. (5) Task-read failures come before `--since <base>`'s exits; a stored base passes `--since`'s refusal. (6) `IMPACT_DESCRIPTION` at 2 048 B: "(an ID several documents hold: all, with a warning)" cut, the closing sentence shortened; its naming-nothing and cannot-run sentences omit the task, accepted. (7) `tests` `null` when no code row was read. (8) The bundle reason excludes layers 5 and 9; a `text` item's sections count. Limits: `code-claims.md` "Known limits".
