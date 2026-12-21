---
class: spec
status: shipped
scope: [crates/specengine-cli, crates/specengine-mcp, fixtures]
ref: RM-0162; umbrella code-claims S7, found in the review of S5 (RM-0155); the owner's word of 2026-12-20 (08 s2 Phase 7, its code-claims section, "fix it so everything is covered"); the requirement-analyst's breakdown of that day, its working answers Q1-Q5 adopted (ADR-0012)
shipped: 2026-12-20
adrs: []
---

# symbols-file-claims (code-claims S7): `find_symbols {file}` lists every claim in its file

## Why

The development texts shipped in `claims-rules` (`docs/guide/markers.md` `GD-MARKERS-READ-CLAIMS`; the implementer and analyst, `implement`, `analyze`) send an agent to `find_symbols {file}` to read every rule claimed on an item and elsewhere in its file, and the bundle's claims line points at `spec symbols --file <path>` for the claims it could not place (`code-claims.md` "Text"). The file form lists only the file's stored items (`symbol-reads.md` "spec symbols"), so four kinds of claim are invisible there: (1) a marker on the file's own module (`//! @implements X`); (2) every RON value marker (`--file` and `--at` give a RON file zero rows); (3) markers bound to nothing (`unanchored`, `cannot_verify`); (4) the late items of a big file, cut in order by `OUTPUT_CAP_CHARS`. On a pilot consumer project (counts only): 11 `@configures` in 8 RON files, each listing zero rows; one `@implements` inside a function body, unanchored; its largest code file about 500 items and 16 markers, several past line 4 600, its listing far over 40 000 characters. So the pointer can lead to a listing that lacks the claim, and `claims-rules`' known limit sends the agent to the file itself. The rows are already in the file form's snapshot, and `--node` already builds module and RON targets from them. This slice makes the file form complete before the reference test (RT, `claims-recall.md`) measures it.

## Description and interactions

As built, in canon: `docs/canon/code-file-form.md` (targets, order, RON `--at`, `--node`'s `file` target, the cap), `symbol-reads.md` "spec symbols", `mcp-code.md` "Mirrors", "Texts". Readers, their texts unchanged: the plugin's roles and `GD-MARKERS-READ-CLAIMS` through `find_symbols {file}`, the bundle's claims pointer, eval `claims` (it drops `file`).

## Data

`target` gains `file`, no new key (`code-file-form.md` "Targets"). MCP `code.rs`: the description 2 045 of 2 048 B, `FILE_DOC`, `NODE_DOC`; `mirror.rs` `CodeTarget::File`. The unreleased 0.53.0 `SCHEMA_PINS` entry amended, `as_of_0_52_3` setting it back; `plugin.json` 0.53.1, `PINS` unchanged. No store, index, queue or daemon change; no ADR.

## Rules and edge cases

Each stored marker of a walked file sits in exactly one `--file` target (SF4); a read only (ADR-0012).

## Acceptance criteria

- [x] SF1 — **Module** (`crates/specengine-cli/tests/symbol_reads.rs`). On `fixtures/code-index`, `spec symbols --file crates/inkwell/src/twins.rs --json`: `symbols[0].target` `module`, its `bindings` exactly the file's `//!` marker rows, `start_line`, `end_line`, `mentions`, `signature`, `c_state` null, text `<qpath> | module | <path>`; the items that follow byte-identical to the 0.53.1 golden. A file whose module holds no marker and none bound to nothing: text and JSON byte-identical to 0.53.1. Mutation: build no module target in the file form → red.
- [x] SF2 — **RON.** `--file data/inks.ron --json` on `fixtures/code-index`: one `ron` target per marked value path, each with every marker anchored there, `start_line` its first marker's line; and on a fixture RON file holding a `root` marker, a `ron_ambiguous` marker and two paths whose first markers share a line: ordered by first marker line, then qpath bytes. Mutations: zero rows for a RON file → red; order by qpath alone → red.
- [x] SF3 — **Bound to nothing** (Q1). A fixture file with an `@implements` inside a function body (unanchored) and a marker on a broken item (`cannot_verify`): `--file` ends with one `file` target holding both by line, text `<path> | file | <path>`; `--node` on the in-body marker's ID lists that same target, last among its path's; a RON file's unanchored marker lands on its own `file` target. Mutation: skip `Place::Nothing` in the file form → red.
- [x] SF4 — **Coverage oracle.** For every walked code file of the ten fixtures with `[code]` (`anchor-states`, `code-a`, `code-bevy`, `code-claims`, `code-index`, `impact`, `marker-position`, `promote-mini`, `verify-ecs`, `verify-tests`), the multiset (relation, written ID, line, column) over the bindings of the library's uncut `symbols --file F` equals F's stored markers read from the store snapshot, never through `symbols.rs`: 0 missing, 0 extra. Pilot leg, `#[ignore]`, read-only: the same over pilot A's walked files, counts only. Mutation: drop any one place (module, RON, nothing) from the file form → red.
- [x] SF5 — **`--at`.** On `data/inks.ron`, `--at` at line 1, at its last marker's line and past its end each equals `--file data/inks.ron`'s targets, `form` `at`, `line` the given L. Rust `--at` byte-identical to its 0.53.1 goldens, a line in `twins.rs` (module marked) too. Mutations: a module target in Rust `--at` → red; zero rows for RON `--at` → red.
- [x] SF6 — **Cap** (Q3). A test-built file of at least 300 items, its text over `OUTPUT_CAP_CHARS`, markers on its module and its last item: text and JSON hold both marked targets, the kept ones in the form's order, the tail's k and `omitted.symbols` equal total minus shown, every cut target unmarked; the same file with no marker: byte-identical to today's prefix cut. Mutation: the in-order cut → red.
- [x] SF7 — **MCP** (`crates/specengine-mcp/tests/mcp_code.rs`, `plugin_files.rs`). `find_symbols {file}` and `{at}` on SF1-SF3's files: `content` equals the CLI's text, `structuredContent` its `--json` and validates against `outputSchema`; the description equals "Data"'s edits, 2 045 B, ASCII, `mcp_genre` green; `SCHEMA_PINS` green with the amended 0.53.0 entry and the set-back; `PINS` unchanged, `plugin.json` 0.53.1. Mutations: `CodeTarget` without `file` → schema validation red; `FILE_DOC` changed without the amendment → red.
- [x] SF8 — **Consumers unchanged.** Byte-identical: the 143 cases of `bundle_claims_before.json` (`bundle_claims.rs`), `impact_task.rs`, `fixtures/code-claims/expected-recall.json`, `symbol_unmapped.rs` and Health row 5's tests (`health_rows`). Mutation: map unanchored markers to `FileModule` in `place()` → the unmapped or row 5 tests red.
- [x] SF9 — **Pointer.** A test-built corpus with more than `CLAIMS_NAMED_MAX` unplaced claims at a tight budget, twice: the first unnamed node claimed only by a RON value marker, then only by a file-module marker; `spec symbols --file <the claims line's path>` lists that node's marker. Mutation: revert SF2 (or SF1) → red.
- [x] SF10 — **Determinism** (extend `symbol_reads_determinism.rs`). SF1-SF3's `--file`, RON `--at` and `--node` answers byte-identical across two roots, CRLF copies of every file and reversed file creation order. Mutation: RON targets by rowid → red.
- [x] SF11 — **Docs at ship.** The canon of "Implementation" edited within its caps; `claims-rules.md`'s and RM-0155's known limit, `code-claims-recall.md` "Known limits"' line and the guide's clause reworded; `cargo run -q -p specengine-cli -- export index && cargo run -q -p specengine-cli -- check` green; eval `doc_pointers` green.

## Out of scope

- Storing RON value spans (`CODE_INDEX_FORMAT`); a binding-kind key on rows; paging for `--file`.
- Eval's RON handling (redundant, harmless).
- `impact --task` ignoring markers bound to nothing: pool item RM-0163, decided after RT (RT2 cannot show it: the library and eval share the blind spot).
- The QUERY form, Rust `--at`; a hub (no code).

## Implementation

One iteration, review ACCEPT. Code and tests cite this spec with a criterion ID.

| Module | What it does |
|---|---|
| CLI `symbols.rs` | `Marks.unbound`; `file_targets`, `module_target`, `ron_target`, `file_target`; `Bound::File`; `node_order`; `marked_first` (RON `--at` by stored `lang`); `kept()` replaces `shown()` |
| CLI `main.rs`; MCP `code.rs`, `mirror.rs` | the help; the description, `FILE_DOC`, `NODE_DOC`; `CodeTarget::File` |
| `fixtures/file-claims` | module, in-body, broken-item and RON markers (root, a doubled field, reversed order, before the closer) |
| tests | CLI `symbols_file_claims.rs`, `bundle_claims.rs` SF9, `symbol_reads_determinism.rs` SF10; eval `symbols_file_pilot.rs` (`#[ignore]`); MCP `mcp_code.rs` SF7, `plugin_files.rs` (`6c6d4eaa…`) |

**Evidence.** SF4: 11 fixtures, 74 files, 142 markers, 0 missing, 0 extra; the pilot leg, counts only: 1 008 files, 268 markers, 0 missing, 0 extra, targets module 0, ron 10, file 6, 5 files cut by the cap. Mutations M1-M10 red.

**Deviations**, criteria verbatim: (1) `twins.rs` has no module marker (its `//!` marker binds an inline mod): SF1 ran on code-index `lib.rs` and file-claims `lib.rs`, `lamps.rs`. (2) code-index's goldens sit in `fixtures/file-claims/expected.json` `code_index`, leaving `write_cost_golden`'s base. (3) Moved: `bevy_roles_reads`, `verify_delta`, cn7, not `symbol_reads`, the library test, `mcp_size`. (4) SF1's byte identity holds within the cap, or with no marked item past the in-order cut. (5) The pilot's markers bound to nothing: 6 files, not one.

**Known limits.** Marked targets alone past the cap (some 400 markers): a cut one counted, never named. `file_targets` scans every RON path per call.
