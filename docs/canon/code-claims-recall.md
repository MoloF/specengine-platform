---
class: canon
tier: 2
scope: [crates/specengine-eval, fixtures]
owner: owner
reviewed: 2026-12-21
---

# Claims recall: how many claimed rules reach an agent, measured

`specengine-eval claims` (`src/claims/`): for the real tasks of a tasks file and one synthetic task per anchored binding, at budgets 2 000 and 10 000, how many of the rules the code claims (`code-claims.md`) an agent's context names before and after layer 11. It is the instrument of the reference test's RT1, RT2, RT4 task half and RT6 distributions (`docs/features/claims-recall.md`); RT6's coverage per group is `spec health`'s (`code-coverage.md`). The harness's contract, exits and read-only rule hold (`crates/specengine-eval/README.md` "CLI contract", "Rules").

## Command

`specengine-eval claims [--pilot <dir>] --out <scratch> [--label <name>] [--scheme <toml>] [--tasks <toml>] [--spec-bin <file>] [--timeout <s>]`; `--config` is refused.

- `--scheme`: `[project]`, `[ids]`, `[paths]`, `[code]`; default `SPECENGINE_SCHEME_A` / `_B` under `--label pilot-a` / `pilot-b`, else the corpus root's `specengine.toml`; `SPECENGINE_CODE_ROOTS_A` / `_B` (and `SPECENGINE_CODE_FRAMEWORKS_A` / `_B`) replace `[code]`. The composed config is written into each worktree's corpus root, so every read sees the same config.
- `--tasks`: else `SPECENGINE_CLAIMS_TASKS_A` / `_B`; without `--pilot`, the fixture's `tasks.toml` at its root; on a pilot never a file inside the corpus; none: no real task.
- `--spec-bin`: a `spec` binary (0.52.3's, for RT1) whose `spec bundle --json` gives before and after, under a scratch `HOME` of its own; default this build's library. `spec impact --task` is always this build's.

## Tasks file

TOML outside the repository, made from a read-only copy of a queue:

```toml
[[task]]
label       = "t1"          # detail files only, never stdout
targets     = ["LAW-T"]
affected    = ["LAW-V"]     # optional: recorded by the task's plan
disciplines = []            # optional: the cards' disciplines
base        = "base"        # a commit: the snapshot's HEAD
head        = "head"        # a commit: the work's last
```

A missing key, a wrong type, an unknown key, a `base` or `head` naming no commit: exit 2, `<file>:<line>: <message>`, nothing written.

## Method

- **Corpus.** Fixture mode (no `--pilot`): a scratch repository under `--out` from `fixtures/code-claims/`, its tree but `overlay/`, `tasks.toml` and `expected*.json` committed and tagged `base`, then `overlay/` (`src/ledger.rs`: `h`'s body; `docs/norms.md`: a first paragraph of about 2 600 tokens for `LAW-N`) copied over, committed and tagged `head`. A pilot: `git clone --shared` once under `--out`; on the corpus itself only `git rev-parse`. Each commit a task names is a worktree of the clone on a scratch branch `claims-recall/<oid>` (`task approve` refuses a detached `HEAD`), removed best-effort after its last task, the synthetic head's aside ("Known limits").
- **Reads.** The CLI library's `spec bundle`, `spec verify`, `spec symbols --file` and `spec impact --task` under one scratch `HOME` (`home/library`: library and queue); `--spec-bin` under `home/binary`. Each real task is created, planned (`affected`) and approved at its base in that queue, with a fixed committer identity; `disciplines` go on its card.
- **Real tasks.** The claims on the changed items are recomputed outside the code that lists them: `git diff --name-status base head`; each changed code file's items and direct markers by `spec symbols --file` on each side; an item changed when its text without comments and whitespace differs; the markers on a changed, added or removed item or on one enclosing it (the base's for removed and changed items, the head's for added and changed); RON markers from `spec verify`'s rows; each ID resolved in the head's documents. Base claims and the targets' bound code: `spec verify`'s rows at the base.
- **Synthetic tasks.** One per node holding an anchored `implements` or `configures` binding at head. Expected: the claims of the files its own rows bind, except the target and the nodes within it; **same item** when the row's item is a bound item, encloses one or lies within one, else **same file**; uncapped, no diff.
- **Before**, per budget: the targets and the nodes within them, plus what the base bundle (a synthetic task: the target's bundle) names in layers 1-10 and the tail, plus the nodes within an item placed as `text`. **After**: before, plus the affected nodes, layer 11's items and the claims line's IDs. A claim reached only through the claims line's `+k` pointer counts in `pointer_only`, not in `after`. **Outside** (real tasks): claims minus after, per budget, from the base bundle.
- **Scopes** (real tasks): same item, same file, elsewhere (a changed item in no file that binds a target). `file_level`: co-claims on a changed file's unchanged items, counted only; `mentions`: resolving IDs in comments that are not markers.

## Output

stdout `{measurement: "claims", label, versions, wall_ms, result}`, counts only:

```text
tasks {real, synthetic, unmeasured}
budgets {"2000", "10000"}: {
  synthetic {expected, before, after, pointer_only, refused,
             by_scope {same_item, same_file: {expected, before, after, pointer_only}}}
  real {claims, file_level, before, after, outside, pointer_only, mentions, refused,
        by_scope {same_item, same_file, elsewhere: {claims, before, after}}}}
check {compared, agreeing, cut, agreeing_cut, counts_differ, not_compared, missing, extra}
distributions {claims_per_target, mentions_per_item, file_mentions_per_file: {p50, p95, max}}
```

`tasks.real` counts the measured tasks, and `check.compared + check.not_compared = tasks.real`. `refused`: the bundles the frame refused (the minimum, the ceiling). Detail under `--out/claims/<label>/`: `tasks.json` (per task: label, IDs, files, each claim's reason) and `synthetic.json`.

## The check

RT2, for each measured real task: the outside list `spec impact --task` prints, against one recomputed from the context `impact` uses (the targets, the affected nodes, the head bundle at the task budget, the base claims) and the claims above. An uncut list with no difference counts in `agreeing`. A list `impact` cut counts in `cut`: its printed part must be a subset of the recomputation and its size must match, the remainder taken as cut; such a list with no difference counts in `agreeing_cut`. `counts_differ`: the lists agree, the `claims` or `file_level` counts do not. `missing` and `extra` are summed over tasks. `not_compared`: no task made or approved, or a refusal. The measured `outside` (base bundle, per budget) and `impact`'s list (head bundle, task budget) differ by design.

## Unmeasured tasks

On a pilot, a `spec verify` run cause at a real task's base (or at its head, when a changed RON file needs the head's rows) leaves the task unmeasured: counted in `tasks.unmeasured`, no figure counted, never taken as fresh nor as having no claims. In fixture mode, or at the synthetic head, a run cause exits 1; the head is read before the real-task loop, so that failure comes first.

## Safety

- `--out` nested either way with the corpus root, its repository's top or (in a linked worktree) the main working tree is refused.
- git runs with a cleared environment and `GIT_OPTIONAL_LOCKS=0`.
- Every git and `--spec-bin` child leads its own process group under a deadline (at least 300 s, at most the run's end, taken when `run` starts), and is killed with `/bin/kill` and reaped on overrun; a killed child leaves the harness's `"timeout"` envelope.

## Exits

0 measured (an overrun: `"timeout"`). 2, nothing written, checked in this order: `--out` against the corpus, the scheme and code roots, the tasks file, `--spec-bin`, the commits, `--out` against the repository; also `--config`. 1: an internal failure, or a run cause where it ends the run.

## Reference run

2026-12-21, RT1-RT7 all met (`claims-recall.md`), two pilot consumer projects, counts only: the published 0.52.3 against the release head 0.53.1, both pilots read-only (git status, a (path, kind, size, mtime) listing, no newer file, `.git` included). The pilot with markers unless said.

- **Synthetic**, 29 targets: expected 140 (same file 128, same item 12); `after` 140 at 2 000 and 10 000, both scopes, `pointer_only` 0. `before` by `--spec-bin` 0.52.3: 3 and 11; the head's own: 8 and 11 (the reserved line, below).
- **Real tasks**, 5, alike at both budgets: `check` 5 agreeing, 0 cut, missing, extra or unmeasured; claims on changed items 20 (same item 4, same file 2, elsewhere 14), before 10, after 13 (layer 11 adds 0, the affected nodes 3), outside 7, all elsewhere, each printed by `spec impact --task` (largest 39 992 characters); `file_level` 15, mentions 2 924.
- **Then and now**: the one-off measurement before `code-claims` named 13 of 138 co-claims at a million tokens and left 41 of 46 changed-item claims unseen (another method); now 140 of 140 and 0.
- **Grammar**: markers 288 → 268, the 20 removed all prose `verifies` in 3 files; symbols 14 813, mentions 12 606 unchanged.
- **Sweep** at 10 000: 3 019 refs (1 967 files, 103 archived; 1 052 ID sections) and the other pilot's 881 exit 0, 0 panics, largest 23 467 characters, repeats hash-identical (the other's equal 0.52.3's); at 300 and 2 000 alike; at 20 tokens each exits 2 (the minimum), the 1 052 sections in one call exit 2 (the ceiling). `spec symbols --file` over 1 008 code files lists 268 of 268 markers (0.52.3: 249 of 288).
- **Layer 11's cost**: at 2 000, 15 of 3 019 bundles lose one layer 1-10 entry (decisions 11, bindings 3, neighbours 1); at 10 000, 1 (a neighbour); 28 differ from 0.52.3's at each budget.
- **Latency**, release, warm, interleaved, two runs each: `bundle` p95 0.52.3 216.8 / 210.8 ms, head 220.2 / 219.8 (bar 281.9); `symbols --file` p95 119 / 121 against 122 / 122; `spec health` median 730 against 723.
- **Figures**: two `[[health.bound]]` rules, row 5 1 043 selected, 59 bound: code 15 of 70, tests 44 of 973 (the other pilot 0 of 212, 0 of 181). p50 / p95 / max: claims per target 5 / 12 / 12, mentions per item 2 / 8 / 32, file mentions per file 27 / 171 / 499; mentions per real task 6 to 1 321. The caps stay (`code-claims.md` "Constants"): `CLAIMS_NAMED_MAX` 32 over a max of 12, `CLAIMS_MENTIONS_MAX` 8 the p95, `TASK_CLAIMS_MENTIONS_MAX` 16, no larger cap fitting a big task's mentions either.

## Known limits

- RT2 shares the code index (marker lexer, item boundaries) and the bundle with the library; a cut list is checked beyond its printed part by its size only.
- RON markers come from `spec verify`'s rows, though `spec symbols --file` lists them since `symbols-file-claims` (RM-0162, `code-file-form.md`): redundant, harmless.
- The group kill after a normal exit has a theoretical pgid-reuse window (a strict fix needs `libc` as a default dependency); pipe joins after a normal exit have no deadline (a `setsid` grandchild holding a pipe waits for `--timeout`); `/bin/kill` must exist.
- On a pilot, a `--timeout` shorter than the preparation's `rev-parse` phase exits 2 rather than giving the timeout envelope.
- The nesting refusal does not cover other linked worktrees, a bare common directory or a superproject.
- The scratch queue gains a task per measured task: cost grows with the square of the tasks; cross-task order is untested.
- Cost: on a pilot with markers, 602 s in debug for three real tasks, most of it two bundles per synthetic target.
- A pilot run leaves the synthetic head's worktree at `--out/claims/<label>/wt/<head-oid>` (about 170 MB): `releases` skips the head and nothing removes it at the end; the scratch `HOME` under `--out` grows 0.3-0.75 GB a run (RM-0164).

## Tests

`crates/specengine-eval/tests/claims_cli.rs` (the fixture's `expected-recall.json` twice, counts only, the tasks file's refusals, the nesting refusals, an unmeasured task, a never-answering `--spec-bin`, a cut list), `claims_common/`, `claims_pilot.rs` (`#[ignore]`, `SPECENGINE_{PILOT,SCHEME,CODE_ROOTS,CLAIMS_TASKS}_A`, proven read-only as `tests/pilot/mod.rs`), `anonymity.rs`; unit tests in `src/claims/`.
