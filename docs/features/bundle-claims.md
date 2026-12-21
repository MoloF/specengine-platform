---
class: spec
status: shipped
scope: [crates/specengine-core, crates/specengine-cli, crates/specengine-mcp, crates/specengine-http, ui, plugin, fixtures]
ref: RM-0152; umbrella code-claims S2; the owner's word of 2026-12-20 (08 s2 Phase 7, its code-claims section); the requirement-analyst's breakdown of that day, items 1 and E1 forward, its working answers adopted (ADR-0012)
shipped: 2026-12-20
adrs: []
---

# bundle-claims (code-claims S2): the bundle names the rules the code beside its targets claims

## Why

The bundle draws candidates only through spec links (`spec-cli-bundle.md` "Layers"), while code reaches the spec through markers. So the rules claimed by the code around a task's targets are never candidates: on a pilot consumer project, of 138 same-item and same-file co-claims of single-target tasks the bundle named 13, at 10 000 tokens and at a million alike. An agent editing that code reads the target's rule and never the neighbouring rules the same function enforces. This slice makes them context: an eleventh layer `claims`, and a guarantee that every claim the budget leaves out is still named.

## Description and interactions

As built, in canon: `docs/canon/code-claims.md`; `spec-cli-bundle.md` "Layers", "Fitting", "Output", "API"; `code-reads.md` "The seam"; `card-context.md`, `mcp-read.md`, `plugin.md`, `plugin-files.md`, `doc-view.md` "Spec tree links stay"; the guide's `markers.md`, `practices.md`; 05 s6. No store, index or queue change; no claims on a hub.

## Data

Pointers kept for the citations into this spec: `code-claims.md` "Text" (item, also line, claims line), "JSON" (`claims_summary`'s nine keys, `also_placed` last), "Constants". Fixture `fixtures/code-claims/` with its `expected.json`, shared with `task-claims` and `claims-recall`.

## Rules and edge cases

Pointers kept: scope, order, counting, archived claims `code-claims.md` "The layer"; the line, the minimum, the degrade "Fit".

## Acceptance criteria

Tests over copies of `fixtures/code-claims` (`crates/specengine-cli/tests/bundle_claims.rs`) unless named.

- [x] BC1 — **Same item, then same file.** `spec bundle LAW-T --budget 10000 --json`: `layers.claims` names `LAW-Y`, `LAW-Z`, `LAW-W` in that order, once each, with `claim.scope` `same_item`, `same_item`, `same_file`; the text prints `## Claims` after the earlier layers. Mutation: drop the same-file pass → `LAW-W` missing, red.
- [x] BC2 — **Never named.** `LAW-T-SUB`, `LAW-N` (in its earlier layer only), `LAW-GONE`, `PR-0007`, `LAW-V` appear in no claim item; `claims_summary.unresolved` 2, `verifies` 1. Mutation: drop the earlier-layer exclusion → `LAW-N` twice, red.
- [x] BC3 — **Named at the minimum.** At the budget the minimum's exit-2 message names, `LAW-Y`, `LAW-Z`, `LAW-W` are each placed or in the claims line. The test adds `src/many.rs` to its copy: target `LAW-T2` on `m0`, items `m1`…`m40` each `@configures` its own node: at the minimum the line names `CLAIMS_NAMED_MAX` IDs and ends `+<40 − CLAIMS_NAMED_MAX>: spec symbols --file src/many.rs` (`+8` at 32), `claims_summary.more` the same number. Mutation: fit claims like other candidates with no line → red.
- [x] BC4 — **Determinism.** Two copies written in opposite file orders, at different roots and `HOME`s: text, JSON and `bundle_hash` byte-identical.
- [x] BC5 — **Nothing else moves.** On `spec-a`, `spec-b` (no `[code]`) and on each `code-a` target with no co-claim, the text and `bundle_hash` equal 0.52.3's pinned ones, and the JSON equals after dropping `layers.claims` (`[]`) and `claims_summary`; a `code-a` golden with co-claims is re-pinned, its diff only layer 11 and the claims line. Mutation: print an empty `## Claims` heading → red.
- [x] BC6 — **Mentions.** `claims_summary.mentions` `["LAW-M"]`, `file_mentions` 1; the also line reads as in "Data"; a dangling ID in a comment is in neither. Mutation: count file mentions as named → red.
- [x] BC7 — **MCP** (`crates/specengine-mcp/tests`). `get_context_bundle {node_ids: ["LAW-T"], budget: 10000}`: `structuredContent` validates against the output schema and equals the CLI's JSON; `SCHEMA_PINS` gains an entry at the new version; `plugin_files.rs` green with `read-spec`'s claims sentence, the MINOR `PINS` entry and every body ≤ 4 096 B.
- [x] BC8 — **UI** (vitest). `ui/src/api/provisional.ts` holds `claims` and `claims_summary`; `daemonKeys.test.ts`, `provisional.test.ts` and `fixtures/daemon-keys.json` list the new keys; the Bundle tab renders the Claims heading (English and Russian catalogs) and the claims line. Mutation: drop `claims` from the mirror → the key test red.
- [x] BC9 — **Cost.** `bundle_bindings_cost` (`#[ignore]`, release, warm, median of five) on this build and on 0.52.3 in one session: `bundle` within +10 % of 0.52.3's; both figures in "Implementation".
- [x] BC10 — **Soak.** DP17 (`practices_soak.rs`, release `--bins`, `SOAK_SECS` ≥ 300) passes twice within its `soak-runs.md` budgets; both reports attached to the task.
- [x] BC11 — **Card and package.** `spec card show <C> --context` for a card targeting `LAW-T` prints the same Claims; `spec task show`'s `bundle` reference hash equals `spec bundle`'s at `bundle_task`.

## Implementation

Two iterations; core review ACCEPT twice, UI review ACCEPT; UI iteration 2 implements that reviewer's own recommendation (the also counts drawn only when `also_placed`) and was not re-reviewed.

| Module | What it does |
|---|---|
| core `check/bundle.rs` | `BundleLayer::Claims`, last of `ALL`, no candidate |
| CLI `bundle_claims.rs` | `claims_of`: bound items, scope, sites, order, counts, mentions; the caps `CLAIMS_NAMED_MAX` 32, `CLAIMS_MENTIONS_MAX` 8, kept by RT6 on 2026-12-21 (`claims-recall`) |
| CLI `bundle.rs` | `assemble_claims`, `ClaimsLine`, `prepare_claim`, `prepare_also`; `ClaimsSummary`, the JSON |
| CLI `bindings.rs` | `SetAround`: the selection's stored markers, mentions, symbols |
| MCP `mirror.rs`, `read.rs` | the claim shapes, `LayerKey::Claims`, the description |
| plugin | 0.53.0, `read-spec`, `.env.example` |
| UI | `provisional.ts`, `BundlePanel.tsx`, `labels.ts`, catalogs, `policy.test.ts` |
| tests | CLI, MCP `bundle_claims.rs`, `common/claims.rs` (other tests drop layer 11 and `claims_summary`; no `bundle_hash` re-pinned); UI `BundleClaims.test.tsx`; `fixtures/code-claims/` |

**Evidence.** BC5: a golden of 143 cases from the published v0.52.3. Ten mutations, each red but M10 (drop the inline module's `MOD_KIND` check: defensive, discriminated qpaths already part them). BC9: `bundle` GOAL-01 248-263 ms, 0.52.3 248-258, one state, two sessions, worst +2.7 %. BC10: DP17 four runs, then two (slopes 0.164, 0.0, −1.927, −0.07, then 0.0, 0.0 MiB/min; p95 689, 706 ms; 0 hangs): the hub path, no `[code]` (RM-0161). Full run, iteration 1: 6 864 of 6 867 (genre fixed in iteration 2; `rt04` the deploy README, set here; `wc25` a known flake).

**Deviations**, accepted in review: (1) layers 1-10 are byte-identical in form, in content only without claim nodes: at tight budgets the reserved line can push an earlier item into `more` or leave a left-out row unnamed, so BC5's "diff only layer 11 and the claims line" holds at the golden's budgets. (2) "The line only shrinks" became: a named node leaves it; each fit holds it as it would then stand. (3) The counting rules and the developer's choices: `code-claims.md` "The layer", "Fit". Limits and carried items: its "Known limits", `task-claims.md`.
