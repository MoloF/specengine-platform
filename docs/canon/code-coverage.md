---
class: canon
tier: 2
scope: [crates/specengine-core, crates/specengine-cli, crates/specengine-http, ui]
owner: owner
reviewed: 2026-12-20
---

# Code coverage: the nodes that must be bound, and how far code and tests bind them

A project's `[[health.bound]]` rules select the nodes that must be bound; Health's row 5 (`health-code.md` "Row 5: unbound") lists those no marker binds and, when `measured`, counts per relation group how many are bound, so the gap claims cannot see (unmarked code, `code-claims.md` "Known limits") is measured, not guessed; the reference test's RT6 reads it (`code-claims-recall.md`). Coverage was built by `claims-coverage` (RM-0156). Visibility only: no finding, rule, gate, target or threshold; the exit never changes (ADR-0012, ADR-0047). Core's `bound_candidates` is unchanged: coverage counts row 5's own selected set.

## Rules

Which nodes must be bound is the project's to declare: `[[health.bound]]` in `specengine.toml`, read only by Health (row 5 and its coverage).

```toml
[[health.bound]]  # every live law
kinds = ["law"]
[[health.bound]]  # accepted canon, by code or data
paths     = ["docs/spec/**"]
classes   = ["canon"]
when      = { status = "accepted" }
relations = ["implements", "configures"]
```

- `[health]` holds `bound` alone; `ProjectConfig` only name-checks `health`: a bad rule fails no other command, `spec check` judges none. No table, an empty one or `bound = []`: `not_configured`, cause ``no [[health.bound]] rule: which nodes must be bound is the project's to declare``, never "all unbound".
- Selectors `kinds`, `classes`, `paths`, `when`: `[[check.rules]]`' grammar (`spec-check-process.md` "A rule"), at least one, ANDed, a list's items ORed. `relations`: optional, non-empty, of `implements`, `verifies`, `configures`, `assumes`; default the first three.
- Errors: the first by line, `<config>:<line>: <message>`: row 5 `cannot`. Check's, prefixed `` `[[health.bound]]` `` (`` without a selector: give `kinds`, `classes`, `paths` or `when`; `when` is a table of front-matter key = "value" ``); another key: the TOML reader's `unknown field …`.
- The candidates, binding and rows: `health-code.md` "Row 5: unbound".

## Groups

| Group | Relations |
|---|---|
| `code` | `implements`, `configures` |
| `tests` | `verifies` |

`assumes` is in neither. The groups come from the model's `Relation` (`CODE_GROUP`, `TESTS_GROUP`), never a project's words (ADR-0008).

## Counting

One `Tally` per group inside row 5's loop over its selected nodes:

- **selected**: the nodes for which a rule selecting them lists a relation of the group (the default `relations` list both groups').
- **bound**: those of them that a stored marker binds by row 5's predicate (`health-code.md` "Row 5: unbound", "Binding": `maps`, its judged nodes hold the node, no containment) with a group relation such a rule lists. Mentions, look-alikes, `queue`, `dangling`, `other_project`, `unanchored` and `cannot_verify` never count.
- **percent**: ⌊bound × 100 ÷ selected⌋, selected ≥ 1, so 100 means every node and 1 bound of 400 is 0.
- A group no selecting rule lists (every rule `relations = ["implements"]`: `tests`) is `null`, never 0.
- **Not row 5's verdict**: a node selected by a rule listing `implements` and one listing `configures`, bound by a `configures` marker alone, counts code-bound while row 5 lists it unbound (the first rule fails). Coverage asks whether the group binds a node, row 5 whether every selecting rule does.
- **Parity**: bound in a group ⇔ `spec refs <node> --json` lists a marker of a listed group relation with an `id_state` and `binding` row 5 accepts.

## Document

`unbound.counts` (`UnboundCounts`) ends with `coverage` (`UnboundCoverage {code, tests}`), each a `CoverageGroup {selected, bound, percent}` or `null`. It is present whenever `counts` is, and `counts` is `null` unless `measured`: `not_configured`, `off`, `cannot` and a hub (rows 4-6 `off`, `health-code.md` "Reading") give no figure. Key sets in `fixtures/daemon-keys.json` (195, these three among them).

```json
"counts": {"rules": 1, "selected": 5, "bound": 3, "unbound": 2,
           "coverage": {"code": {"selected": 5, "bound": 3, "percent": 60},
                        "tests": {"selected": 5, "bound": 1, "percent": 20}}}
```

## Text

`coverage_line`: one line right after row 5's summary, groups in that order, a `null` one left out, no line when both are; no `%` anywhere unless `measured` (AC-3's tree, `health-code.md` "Text"):

```text
unbound: 2 of 5 selected nodes, 1 rules
coverage: code 3 of 5 (60 %), tests 1 of 5 (20 %)
```

## UI

Row 5's card (`ui/src/health/UnboundPart.tsx` `Coverage`; placed by `LeftRegion.tsx`): after the total line, or after "Measured over <n> selected nodes." when none is unbound, a list labelled "Coverage by relation group", a line per non-null group in the JSON's order: "Code: 3 of 5 nodes bound (60%)", "Tests: …" (`health.unboundRow.coverage*`, plural forms), each with its twin in the Russian catalog (ADR-0072). The percent as sent, never computed; words only, no colour or meter; neither group or `counts` null: nothing. English writes "60%", the CLI and the Russian catalog "60 %" (a no-break space in Russian), the catalogs' convention; "coverage" shows only in the list's label. Types `UnboundCoverage`, `CoverageGroup` (`provisional.ts`). Mocks: harbor-sim both groups, the code group's bound not row 5's; `large` tests 0 % with 3 bound; `empty` ledger-api tests `null`.

## Modules

| Module | What it does |
|---|---|
| core `health_toml.rs` | the rules: `HealthConfig`, `BoundRule` (`health-code.md` "Modules") |
| CLI `health_code.rs` | `UnboundCounts.coverage`, `UnboundCoverage`, `CoverageGroup`; `CODE_GROUP`, `TESTS_GROUP`; `Tally::add` in `unbound()`'s loop; `coverage_line` |
| CLI `lib.rs` | the types re-exported; `Outcome::Health(Box<HealthOutcome>)` (clippy's `large_enum_variant`) |
| UI `health/UnboundPart.tsx`, `api/provisional.ts`, `i18n/{en,ru}.ts`, `mocks/health.ts`, `styles/app.css` | `Coverage`; the types; the catalog keys; the scenarios; `.health-coverage` |

## Tests

CLI `health_rows/` (`expected.json` `ac3`, `cv1`): `coverage_per_group_on_the_fixture` (AC-3's tree plus LAW-TESTED, bound by a test alone, and LAW-NAMED, a mention alone: code 3 of 7, tests 2 of 7), `coverage_group_counts_the_nodes_its_rules_select` (two rules, the `[implements]`/`[configures]` case), `coverage_never_a_percentage_unmeasured`, `coverage_is_refs_parity_on_the_coverage_tree`; http `daemon_keys.rs`; UI `daemonKeys`, `provisional`, `mocks/health`, `HealthView` ("row 5's coverage per relation group").

## Known limits

- Per node only: no figure per file, directory or item, and none on a hub (no code there).
- Bound means a marker binds, not that the code is right: drift is row 6's (`health-drift.md`).
