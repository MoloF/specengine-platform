---
class: canon
tier: 2
scope: [crates/specengine-cli, crates/specengine-mcp]
owner: owner
reviewed: 2026-12-20
---

# Code file form: every claim in a code file, `spec symbols --file`

`spec symbols --file PATH`, and `--at` on a RON file, list each stored marker of PATH in exactly one target, so the bundle's pointer `spec symbols --file <path>` (`code-claims.md` "Claims") and `GD-MARKERS-READ-CLAIMS` (`docs/guide/markers.md`) lead to every claim of the file; MCP `find_symbols {file}` and `{at}` are the same read. The other forms, the keys and the exits: `symbol-reads.md` "spec symbols". A read only: no finding, no exit change (ADR-0012); one state, one answer across roots, CRLF copies and creation orders, its order from stored strings, never a rowid. Built by `docs/features/symbols-file-claims.md` (RM-0162, umbrella `code-claims` S7).

## Targets

In this order, all from the form's snapshot (`code_snapshot(File(path))`; no store change):

| `target` | Listed | `bindings` | Text |
|---|---|---|---|
| `module` | when a stored marker binds the file's module (`//! @implements X`) | each such marker | `<qpath> \| module \| <path>` |
| `item` | every stored item, by `ord` | its direct markers | as before |
| `ron` | per marked value path, `root` included; two values sharing a path one merged `ron_ambiguous` target; by (first marker line, qpath bytes), a merged one at its least line | each marker anchored there | `<path>#<field path> \| ron \| <path>:<line>` |
| `file` | when a marker of the file is bound to nothing: `unanchored` (inside a body), `cannot_verify` (on a broken item), or stored as `file` | each, by line, column | `<path> \| file \| <path>` |

A Rust file: module, items, `file`; a RON file: `ron` targets, then `file`; a RON file with no marker: zero rows, exit 0. A module or `ron` target as `--node` builds it. A `file` target: `qpath` the path; `start_line`, `end_line`, `name`, `discriminator`, `item_kind`, `signature`, `ambiguity`, `layer`, `tier`, `mentions`, `c_state`, `moniker`, `agrees` null; `roles` `[]` with `[code] frameworks`, else null; no `sig`, role or `c` line; its rows name no binding kind (`refs` does). No new JSON key; `total` counts every target. A stored module marker on a file with no stored module name: exit 2, the stored-word error, as `--node`. With no module marker and none bound to nothing, a Rust file's answer is 0.53.1's byte for byte, within the cap or with no marked item past the in-order cut.

- **`--at PATH:LINE`** on a RON file (the stored `lang`, never the extension): exactly `--file`'s targets for any LINE ≥ 1, past the end too, `form` `at`, `line` the given LINE: a RON file is one item, its value spans unstored (`code-delta.md` "Records"); LINE 0: exit 2. On a Rust file: items only, never the module or `file` target.
- **`--node REF`** also lists a file's `file` target when one of its markers bound to nothing names REF, last among its path's targets.

## Cap

`--file` and RON `--at` keep the marked targets first under `OUTPUT_CAP_CHARS`, each target's lines counted whole: (1) a module, an item with a binding, a `ron` and the `file` target, in the form's order, each kept when it fits in what is left (the first always), one that does not fit skipped and the next tried; (2) then the unmarked items by `ord` while they fit, the first that does not ending the fill (the first always when (1) kept none). The kept print in the form's order; `[truncated: <k> symbols not shown]` and `omitted.symbols` count every target cut; JSON `symbols` the printed ones. With no marked target this is the other forms' in-order cut, byte for byte.

## Code

- CLI `symbols.rs`: `Marks.unbound` (a file's markers placed `File` or `Nothing`); `file_targets` (the form's targets in its order), `module_target`, `ron_target`, `file_target`; `Bound::File` (`--node`'s `file` target); `node_order` (path, the `file` target last, line, the module first, qpath); `SymbolsOutcome.marked_first`, set by `--file` and RON `--at`; `kept()`, the one cap for every form. `main.rs`' help names each form's targets.
- MCP `code.rs`: the description (`mcp-code.md` "Texts"), `FILE_DOC`, `NODE_DOC` (the data paths, then the markers bound to nothing); `mirror.rs` `CodeTarget::File`. Folded into the unreleased 0.53.0 `SCHEMA_PINS` entry, `as_of_0_52_3` setting it back (`plugin-files.md`); plugin 0.53.1.
- Consumers unchanged: the bundle's pointer text, `impact`, `unmapped`, Health's row 5 never call the read; eval `claims` maps `module` and `ron` and drops `file` (`Target::from_symbol`), its own RON rows now redundant.

## Known limits

- RON `--at` cannot locate a value (no value spans); merged `ron_ambiguous` paths are one target.
- When the marked targets alone overflow the cap (some 400 markers in a file), a cut marked target is counted in the tail, never named.
- `file_targets` scans every RON path of the project per call (small).

## Tests

CLI `symbols_file_claims.rs` over `fixtures/file-claims` (a module marker, in-body and broken-item markers; a RON file with root markers, a doubled field, reversed column and path order, a marker before the closer) and `code-index` (its goldens in `file-claims/expected.json` `code_index`): SF1-SF3, SF5, SF6 (an independent cap computation) and SF4, the oracle: over the 11 `[code]` fixtures' 74 walked files and 142 markers, the bindings' multiset equals the store's, 0 missing, 0 extra. Eval `symbols_file_pilot.rs` (`#[ignore]`, read-only, counts only): a pilot's 1 008 files, 268 markers, 0 missing, 0 extra. `bundle_claims.rs` SF9 (the pointer's listing holds the claim), `symbol_reads_determinism.rs` SF10, MCP `mcp_code.rs` SF7.
