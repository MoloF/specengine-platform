---
class: spec
status: shipped
scope: [crates/specengine-cli, crates/specengine-http, ui, fixtures]
ref: RM-0156; umbrella code-claims S6; the owner's word of 2026-12-20 (08 s2 Phase 7, its code-claims section); the requirement-analyst's breakdown of that day, item E7, its working answers adopted (ADR-0012)
shipped: 2026-12-20
adrs: []
---

# claims-coverage (code-claims S6): how much of the selected spec code and tests bind, per relation group

## Why

Claims only help where markers exist: on a pilot consumer project 288 markers cover about a thousand files, and unmarked code stays invisible to `bundle-claims` and `task-claims` alike. Health's row 5 already lists the nodes a project selects that no marker binds (`health-code.md` "Row 5: unbound"), but not how far binding has come for code and for tests. This slice adds that figure, so the remaining gap is measured rather than guessed, and RT6 (`claims-recall`) reads it.

## Description and interactions

As built, in canon: `docs/canon/code-coverage.md` (the `[[health.bound]]` rules, moved there from `health-code.md`; the groups code `implements`, `configures` and tests `verifies`; selected, bound, percent ⌊bound × 100 ÷ selected⌋, a group no selecting rule lists `null`; parity with `spec refs`; the UI), `health-code.md` "Reading" (a hub, then no `[code]`: rows 4-6 `off`), "Document", "Row 5: unbound", "Text", "Route", `health-drift.md` "Reading", "Route", `health.md` "UI", `serve.md` "Concurrency", `architecture-code.md#health`. No store, index, queue, MCP, plugin or ADR change; the plugin stays 0.53.1.

## Data

Pointers kept for the citations into this spec: `code-coverage.md` "Document" (`UnboundCounts.coverage {code, tests}`, each `CoverageGroup {selected, bound, percent}` or `null`, `counts` `null` unless `measured`; `fixtures/daemon-keys.json` 195 sets), "Text" (`coverage: code 3 of 5 (60 %), tests 1 of 5 (20 %)` after row 5's summary), "UI" (row 5's card), "Tests" (the fixture's two laws).

## Rules and edge cases

Pointers kept: not `measured`, no figure and no `%`; a group no rule lists `null`, never 0; both `null`, no line; visibility only, the exit unchanged (`code-coverage.md` "Counting", "Text").

## Acceptance criteria

- [x] CV1 — **Coverage per group** (`crates/specengine-cli/tests/health_rows`). On the fixture, `spec health --json`'s `unbound.counts.coverage` equals `expected.json` (code and tests `selected`, `bound`, `percent`) and the text prints the coverage line. Mutation: count a mention as bound → the mention-only law counts, red.
- [x] CV2 — **Never a percentage unmeasured.** No `[[health.bound]]`: `not_configured`, `counts` `null`, no `%` on stdout; no `[code]`: `off`, the same; a rule with `relations = ["implements"]`: `tests` `null`. Mutation: print `0 %` for a `null` group → red.
- [x] CV3 — **Keys and UI.** `fixtures/daemon-keys.json`, `ui/src/api/daemonKeys.test.ts` and `ui/src/health/HealthView.test.tsx` green with the new keys; the card shows both groups. Mutation: drop the UI render → the view test red.
- [x] CV4 — **Parity.** For every selected node of the fixture, its group-bound state equals what `spec refs <node> --json` lists.
- [ ] CV5 — **The owner's look** at the Health card; open until he says.

## Out of scope

- Coverage per file, per directory or per item; a target or threshold; a finding when coverage drops.
- Coverage on a hub (no code).

## Implementation

Core two iterations: review "changes needed", iteration 2 implemented that reviewer's own recommendation, test-covered, not separately re-reviewed. UI two iterations: review ACCEPT, iteration 2 the reviewer's test and wording fixes.

| Module | What it does |
|---|---|
| CLI `health_code.rs` | `UnboundCounts.coverage`, `UnboundCoverage`, `CoverageGroup`; `CODE_GROUP`, `TESTS_GROUP` from `Relation`; `Tally` in `unbound()`'s loop; `coverage_line`; `code_rows(.., hosted)`, `HOSTED` |
| CLI `health.rs`, `main.rs`; http `app.rs` | `HealthRequest.hosted`: `false` on a terminal, `app.hub.is_some()` in the route |
| CLI `lib.rs` | `Outcome::Health(Box<HealthOutcome>)` (clippy `large_enum_variant`); re-exports |
| `fixtures/daemon-keys.json` | 193 → 195 sets: `UnboundCounts` +`coverage`, `UnboundCoverage`, `CoverageGroup` |
| UI `health/UnboundPart.tsx`, `api/provisional.ts`, `i18n/{en,ru}.ts`, `mocks/health.ts`, `styles/app.css` | `Coverage` after the total line; types; catalog keys; scenarios; `.health-coverage` |
| tests | CLI `health_rows/` (`expected.json` `ac3`, `cv1`; four `coverage_*`, `a_hub_holds_no_code_rows_4_to_6_off`), `kind_amendment.rs`; http `health.rs` (`a_hub_serves_rows_4_to_6_off`), `daemon_keys.rs`; UI `HealthView`, `daemonKeys`, `provisional`, `mocks/health`, `health.smoke` |

**Evidence.** CLI health 99 passed (1 skipped); http health and daemon keys 10; `kind_amendment` 24; eval `usage_scale`, `doc_pointers`; the keys fixture byte-equal to the binary's; mutations M1-M6 (a mention bound, `0 %` for `null`, rounding, a group over every rule, an unlisted relation binding, `null` as zeros) and L1, D1 (`hosted` ignored in the core, in the daemon) each red; UI 274 files, 6 954 tests, lint clean, dropping `<Coverage>` red. No soak: the spec asked none; the release's final verification runs them.

**Deviations**, criteria kept verbatim: (1) Core unchanged: `bound_candidates` needed nothing; the counting lives in CLI `health_code.rs`. (2) The hub case is explicit: `hosted` turns rows 4-6 `off` with one cause before `[code]` is read (a malformed one too, `cannot` on a terminal), no stderr note, so a hub's first Health call no longer builds the code index in the project's turn. (3) A node can count code-bound while row 5 lists it unbound (rules `[implements]` and `[configures]`, a `configures` marker alone). (4) Both groups `null` (every rule `relations = ["assumes"]`): no coverage line, nothing in the card. (5) The card is `UnboundPart.tsx`, placed by `LeftRegion.tsx`, not `HealthRegions.tsx`; English "60%", the CLI and Russian "60 %"; "coverage" shows only in the list's aria-label (for CV5). (6) CV1's fixture is AC-3's tree plus LAW-TESTED and LAW-NAMED as a separate tree (`cv1`); AC-3's own text only gains the line. (7) Canon in a new `code-coverage.md`, not `code-claims.md` "Coverage" (at its cap; its bytes kept for `symbols-file-claims`); RT6's pointer in `code-claims-recall.md`.
