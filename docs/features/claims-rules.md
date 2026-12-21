---
class: spec
status: shipped
scope: [plugin, docs/guide, docs/canon, scripts/presets, crates/specengine-mcp]
ref: RM-0155; umbrella code-claims S5; the owner's word of 2026-12-20 (08 s2 Phase 7, its code-claims section), the development skills updated so this is stated explicitly; the requirement-analyst's breakdown of that day, item 5 (R1-R7) and E2-lite, its working answers adopted (ADR-0012)
shipped: 2026-12-20
adrs: []
---

# claims-rules (code-claims S5): the development texts read what the code claims before changing it

## Why

The tools make claims visible (`bundle-claims`, `task-claims`); only the agents' instructions make them read. Today no plugin text asks an implementer to look at the rules a function's markers claim before editing it, no reviewer compares a diff with those rules, and the analyst's plan need not name the code it will change. The implementer binds without a revision, against the guide's own rule (`docs/guide/markers.md`, bind new work with `ID@rev`). Plugin texts also never reach a project with its own roles ("The project's CLAUDE.md and its roles take precedence"): there only the guide and a snippet the owner copies carry the rules. The owner asked for exactly this: the development skills updated "so this is stated explicitly".

## Description and interactions

As built, in canon: `docs/guide/markers.md` (the rules below, the snippet), `docs/canon/plugin.md` "Skills", "Roles", `plugin-files.md` "Changing it". Seven rules, each where the agent that needs it reads ("Implementation"):

- **R1′** — a marker gains the revision `get_node` shows only on code the task wrote or brought in line with the node's current text; one added elsewhere goes without, and an unversioned one gains it once its item is aligned (ADR-0018, raise-then-align).
- **R2′** — a touched rule no test reaches is named in the report; a question only when the change altered its behaviour.
- **R3** — before editing an item, read the claims on it and in its file (`find_symbols` with `file`, not `at` alone); a claimed rule outside the targets is kept, or raised with a working answer, never changed silently (ADR-0012).
- **R4**, **E2-lite** — the plan names the files and items to change; every rule claimed on them goes to `affected_nodes`.
- **R5** — the reviewer calls `get_impact` with the `task_id`; a non-target claimed rule changed with no record is a blocking finding of the review, never SpecEngine's.
- **R6** — after acceptance, relocking is the owner's, on his terminal. **R7** — a marker keyword only to bind; in prose without its `@`.

Working answers adopted: R1′ over R1, R2′ over R2, E2-lite now (the field is RM-0159).

## Data

R1′ as shipped, the implementer's step 6: "A marker gains the revision `get_node` shows only on code this task wrote or brought in line with the node's current text; one you add elsewhere goes without." The other shipped sentences are in the texts, held verbatim by `plugin_files.rs` (RU2). Guide rules: `GD-MARKERS-READ-CLAIMS` (R3, R4, E2-lite, R5), `-REV-WHEN-ALIGNED` (R1′), `-NAME-UNTESTED` (R2′), `-RELOCK-AFTER-ACCEPT` (R6), `-OWN-ROLES` (the snippet), `-NO-PROSE-KEYWORD` (R7). Preset: `{#PRA-DEV-CLAIMS}`. Plugin 0.53.1, PATCH, no `SCHEMA_PINS` entry.

## Rules and edge cases

Pointers kept: bodies ≤ 4 096 B, descriptions untouched (`plugin-files.md` "Changing it"); the precedence sentences verbatim; nothing blocks a tool or a write (ADR-0012).

## Acceptance criteria

- [x] RU1 — **Caps and pins.** `cargo nextest run -p specengine-mcp --test plugin_files`: every body ≤ 4 096 B, descriptions unchanged and ≤ 1 200 B together, content rules and precedence sentences hold, a PATCH `PINS` entry, no new `SCHEMA_PINS` entry. Mutation: a digit in the implementer's new sentence → red.
- [x] RU2 — **Rules present** (`plugin_files.rs`). The implementer and `implement` name `find_symbols` with `at` or `file` before an edit and `report_run`'s `summary` with the outside claims; the reviewer names `get_impact` with `task_id`; the analyst and `analyze` name `affected_nodes` for claimed rules; the tester holds R2′; the implementer R1′ and R7. Mutation: delete R3's sentence from the implementer → red.
- [x] RU3 — **Guide.** `spec guide markers --json` lists the six new rules of "Data" (thirteen in all), and `spec guide markers#GD-MARKERS-OWN-ROLES` prints the snippet; `crates/specengine-cli/tests/guide.rs` and `guide_project.rs` green with their pins updated; `cargo run -q -p specengine-cli -- check` green; the snippet names no project, path or stack word (`anonymity.rs` green).
- [x] RU4 — **Preset** (`crates/specengine-cli/tests/practices_presets.rs`, beside DP18). `scripts/presets/practices/gamedev/development.md` holds the `{#PRA-DEV-CLAIMS}` section; copied into DP18's scratch project, `spec check` still gives no error and the rule shows. `spec init` installs no practice (`docs/canon/presets.md` "Example practices"): a person copies it. Mutation: drop the rule → red.
- [ ] RU5 — **The owner reads** the texts, the guide's sections and the snippet; open until he says.

## Out of scope

- Editing any consumer project, its `CLAUDE.md` or roles: the owner pastes the snippet.
- This repository's own `.claude/` roles: no `[code]` table, so no markers to claim.
- A structured `affected_code` (RM-0159); a write-time note (E3, RM-0157).

## Implementation

Two iterations: review "changes needed" on iteration 1, ACCEPT on iteration 2. Code and tests cite this spec with a criterion ID.

| Module | What it does |
|---|---|
| `agents/implementer.md` | step 4 R3 (`find_symbols` with `file`, not `at` alone, where the project binds code); step 6 R1′, R7; the report names the outside claims for `report_run`'s `summary` and the owner's relock (R6); 4 081 B |
| `skills/implement/SKILL.md` | step 4 R3, step 6 the outside claims in the `summary`; 4 094 B |
| `agents/analyst.md`, `skills/analyze/SKILL.md` | R4, E2-lite, where the project binds code; 3 302, 2 589 B |
| `agents/tester.md`, `agents/reviewer.md` | R2′ and R7; R5; 3 576, 2 979 B |
| `skills/feature/SKILL.md` | step 5: the summary carries the outside claims; 4 096 B |
| `scripts/presets/practices/gamedev/development.md` | `{#PRA-DEV-CLAIMS}` |
| `docs/guide/markers.md` | the six rules, the snippet, the known limit; 12 277 B |
| `docs/canon/plugin.md`, `plugin-files.md` | the tables (`disallowedTools`, the six names moved to "A role"); 0.53.1, its sizes |
| tests | MCP `plugin_files.rs` (`claims_rules_ru2_the_texts_hold_the_rules`, 13 rows and 5 order checks; `CLAIMS_RULES_EDITS`, 0.53.1's `PINS`), `plugin_roles.rs`, `plugin_skills.rs` (`claims_rules_ru1_*`); CLI `guide.rs` (`claims_rules_ru3_*`), `practices_presets.rs` (`claims_rules_ru4_*`); http `common/mod.rs`: `spec_bin()` refuses a binary older than any `docs/guide` page |

**Evidence.** MCP 389/389 (4 skipped); CLI guide, guide_project, guide_freshness, practices_presets, init_pack 57 (1 skipped); http guide and spec_ids_hub 10/10, deploy rt04 and op06 2/2; eval guide_pages, anonymity, doc_pointers 34/34; `spec check` clean. Mutations red: RU1 a digit, RU2 R3 deleted, RU4 the rule dropped.

**Cuts and deviations**, criteria kept verbatim: (1) `implement` holds R3 and the outside list only, without "where the project binds code" (2 B left); R1′, R7, R6 live in the implementer alone; `feature` lacks R6 and R2′. (2) Cut for bytes in `implement`: "when you are asked", "(its CLAUDE.md or roles)", ": keep the edits here", the refusal's example steps, "for the same change"; in the implementer, the intro folded, "skip those steps of the implement skill", "or the spec role's report", the refused-write paragraph. (3) R3 names `file`, not `at` alone (`at` only locates the item). (4) The relock reminder says "changed", the guide "changed or added": recorded, left.

**Known limit, closed** by RM-0162 `symbols-file-claims` (2026-12-20). `find_symbols` with `file` listed items only: markers on the file's own module, in RON files and bound to nothing had no rows there, so the guide's `GD-MARKERS-READ-CLAIMS` sent an agent to the file itself. It now lists every marker of the file (`code-file-form.md`), and the guide's clause is gone.
