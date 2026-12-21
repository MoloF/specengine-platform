---
class: spec
status: shipped
scope: [crates/specengine-eval, fixtures]
ref: RM-0154; umbrella code-claims S4 and its reference test RT; the owner's word of 2026-12-20 (08 s2 Phase 7, its code-claims section); the requirement-analyst's breakdown of that day, item 3, its working answers adopted (ADR-0012)
shipped: 2026-12-20
adrs: []
---

# claims-recall (code-claims S4): how many claimed rules reach an agent, measured, and the reference test

## Why

The gap was found by a one-off measurement on a pilot consumer project: of 46 claims in the items real tasks changed, 5 were in their bundles, at 10 000 tokens and at a million alike; of 138 co-claims of single-target tasks, 13. A one-off cannot prove a fix or catch a regression. This slice makes it a permanent measurement, `specengine-eval claims`, and runs the owner's reference test on it: "then we check for errors on the game: it has a large number of documents, it will be the reference test" (a pilot consumer project, never named here).

## Description and interactions

As built: `docs/canon/code-claims-recall.md` ("Method", "The check", "Unmeasured tasks"); the eval README's `claims` row. No store, MCP, plugin or ADR change.

## Data

Pointers kept: the tasks file, `code-claims-recall.md` "Tasks file"; `result`, "Output". `fixtures/code-claims/` gained `tasks.toml`, `expected-recall.json`, `overlay/`.

## Rules and edge cases

Pointers kept: `code-claims-recall.md` "Safety", "Exits"; labels, IDs and paths never on stdout.

### Risks

The clone and two worktrees per task cost minutes on a large corpus: the harness's `--timeout` bounds the run.

## Acceptance criteria

- [x] CR1 — **Fixture** (`crates/specengine-eval/tests/claims_cli.rs`). `specengine-eval claims --out <scratch>`: stdout's `result` equals `fixtures/code-claims/expected-recall.json`, byte-identical across two runs; `git status -- fixtures/` empty after. Mutation: count tail names as not named → `before` differs, red.
- [x] CR2 — **Counts only** (same file). stdout holds no fixture ID (`LAW-`), path (`src/`, `docs/`) or label; `tasks.json` under `--out` holds them; `crates/specengine-eval/tests/anonymity.rs` green.
- [x] CR3 — **Pilot, read-only** (`crates/specengine-eval/tests/claims_pilot.rs`, `#[ignore]`; `SPECENGINE_PILOT_A`, `SPECENGINE_SCHEME_A`, `SPECENGINE_CODE_ROOTS_A`, `SPECENGINE_CLAIMS_TASKS_A`). The child gets only `PATH`, those variables and an empty scratch `HOME`; `git --no-optional-locks status` and a (path, kind, size, mtime) listing of the corpus equal before and after, as `tests/pilot/mod.rs` proves.

**Reference test** (the umbrella's gate; the test-engineer, on the final head 0.53.1 after RM-0155, RM-0156 and RM-0162; **met 2026-12-21** on two pilots, figures in `code-claims-recall.md` "Reference run"). Release builds of 0.52.3 and the final head, the former the tag's published macOS archive checked by `SHA256SUMS`, else built from the tag in `target.noindex` and copied to scratch before the head's build (no second build directory); scratch `HOME`; `SPECENGINE_*_A`; the tasks file outside the repository; the run proven read-only as CR3 (also no newer file, `.git` included).

- [x] RT1 — **Synthetic.** At 2 000 and 10 000, the head's `after` equals `expected` in both scopes (every co-claim named), `pointer_only` 0. `before` is the 0.52.3 binary's run (`--spec-bin`) on the same corpus state, where it equals the count that binary's bundles name; the head's own `before` may differ at a tight budget (the reserved claims line, `code-claims.md` "Fit"): a working answer adopted 2026-12-21. Mutation: let the before-run count layer 11 → `before` equals `after`, red. *Met: 140 of 140 at both budgets; 0.52.3's `before` 3 and 11, one for one; the head's own 8 and 11; the mutation red.*
- [x] RT2 — **Real tasks.** For each task the outside list equals an independent recomputation outside the library (the verify rows, `spec symbols --at` over `git diff base head` by item, the bundle's JSON): 0 missing, 0 extra; recall before and after reported, no bar. *Met: 5 tasks, 5 agreeing uncut, 0 missing, 0 extra, 0 unmeasured.*
- [x] RT3 — **Grammar.** Prose-born markers 20 → 0 (MP6's comparison); every other category unchanged. *Met: 288 → 268, the 20 removed all prose `verifies`; MP6 green on both pilots.*
- [x] RT4 — **Sweep.** `spec bundle` of every document at 10 000 with `[code]`: 0 panics; exit 2 only for documented refusals (the minimum, the ceiling); every output ≤ 40 000 characters. For each task created and approved at its base in a scratch queue, `spec impact --task` at its head exits 0. *Met: 3 019 and 881 bundles exit 0, largest 23 467 characters; `impact --task` 5 of 5.*
- [x] RT5 — **Latency.** Release, warm, two runs of RT4's sweep per build: the head's bundle p95 ≤ 0.52.3's p95 × 1.10 + 50 ms. *Met: 220.2 ms ≤ 281.9.*
- [x] RT6 — **Figures.** Coverage per group (`claims-coverage`, the scratch scheme's `[[health.bound]]`) and the distributions reported; the spec-writer fixes `CLAIMS_NAMED_MAX`, `CLAIMS_MENTIONS_MAX`, `TASK_CLAIMS_MENTIONS_MAX` from them and records the values in `bundle-claims` and `task-claims`. *Met: kept at 32, 8, 16.*
- [x] RT7 — **Anonymity.** Committed figures are counts only; `anonymity.rs` green; no ID, path or name of the pilot in any committed file. *Met: 15/15.*

## Out of scope

- A bar on real-task recall: reported, not judged.
- The E3 and E6 value study (RM-0157, RM-0158), after RT (08 s2 Phase 7, "Owner's word, 2026-12-20: code claims").
- A code-bearing soak (RM-0161).

## Implementation

Three iterations, review ACCEPT on each (the third with known limits only).

| Module | What it does |
|---|---|
| eval `claims/mod.rs`, `tasks.rs` | refusals in order, the tasks file, `run`, counts, `result` |
| `git.rs`, `child.rs` | shared clone, scratch-branch worktrees, git's cleared environment; process groups under deadlines |
| `read.rs`, `library.rs` | bundle (library or `--spec-bin`), verify, symbols, `impact --task`; the scratch queue's tasks |
| `real.rs`, `synthetic.rs`, `recall.rs` | recomputed claims, reaches by scope, RT2's check, distributions |
| `code.rs`, `graph.rs` | items, markers, a private stripper; `SpecGraph::locate` |
| `main.rs`, `harness.rs`; tests | `ClaimsArgs`, `SPECENGINE_CLAIMS_TASKS_{A,B}`; `claims_cli.rs`, `claims_common/`, `claims_pilot.rs` |

**Evidence.** `claims_cli` 13/13, a pilot-shaped copy 1/1, `anonymity` 15/15, `doc_pointers` 10/10, units 12/12; mutations M1-M6, N1-N5, R1-R5 red; a cut case (`cut` 1, `agreeing_cut` 1). CR3, debug: no markers 10 s, all zero; with markers 602 s, three real tasks: synthetic expected 140, before 8 at 2 000 and 11 at 10 000, after 140; real claims 18 (elsewhere 12), before 8, after 8, outside 10, all elsewhere.

**Deviations**, criteria verbatim: (1) scratch-branch worktrees of one `git clone --shared` (`task approve` refuses a detached `HEAD`); (2) the composed config in each worktree's corpus root; (3) `--spec-bin`, for RT1's 0.52.3 run; (4) `spec symbols --file` per side, not `--at`; (5) the measured `outside` per budget from the base bundle, `impact --task`'s from the head's; (6) `result` gained `tasks.unmeasured`, `check`, `pointer_only`, `refused`.

**Reference test, 2026-12-21**, counts only; every figure and layer 11's cost on layers 1-10: canon "Reference run". Against the one-off measurement that opened the umbrella: co-claims named 13 of 138 then, 140 of 140 now (0.52.3 today: 3 at 2 000, 11 at 10 000); changed-item claims unseen 41 of 46 then (another method), 0 now (7 outside the context, each printed by `spec impact --task`). Found: the run leaves the head's worktree and the scratch `HOME` under `--out`, RM-0164. Limits: canon "Known limits".
