---
class: spec
status: shipped
scope: [crates/specengine-code, crates/specengine-cli, crates/specengine-eval, fixtures]
ref: RM-0151; umbrella code-claims S1; the owner's word of 2026-12-20 (08 s2 Phase 7, its code-claims section); the requirement-analyst's breakdown of that day, item 4, its working answers adopted (ADR-0012)
shipped: 2026-12-20
adrs: []
---

# marker-position (code-claims S1): a marker keyword counts only where a marker can begin

## Why

The marker grammar took `@implements`, `@verifies`, `@configures` or `@assumes` anywhere in a comment, so prose became a marker. On a pilot consumer project 20 of 288 markers were prose ("criterion 2 (nothing to bind @verifies to)"): each a `dangling` marker that `spec verify`, health and the reads showed as a broken binding, noise beside real problems. The rest of the umbrella relies on markers to tell which rules code claims (S2, S3), so a false marker would become a false claim. This slice is also the tool half of R7 (`claims-rules`): a keyword in prose stops counting. Position, not ID shape: `@implements this` passes any shape test, and `[ids]` prefixes would tie the config-free lexer to config.

## Acceptance criteria

- [x] MP1 — **Prose is no marker** (`crates/specengine-code/tests/marker_position.rs`). `markers_in("// C-1, criterion 2 (nothing to bind @verifies to).")` is empty. Mutation: restore the anywhere scan → one `verifies` marker, red.
- [x] MP2 — **Positions kept** (same file). `// @implements X`, `///`, `//!`, `////`, `/* */`, `/** */`, `/*! */`, a block's continuation line ` * @verifies X`, `/*@implements X*/`, a tab after the opener, RON `pos: (/* @configures X */ 10)` and `speed: 1, // @configures X`, `X@@verifies Y`, `// @implements X @verifies Y`, `// @implements X [sig] @verifies Y` yield the relations, IDs, revs, levels and notes they yielded on 0.52.3. Mutation: require the line's very first byte after the opener → the tab case red.
- [x] MP3 — **After prose, in a note, backticked** (same file). `// see @implements X`, `// TODO: @verifies X`, `/// - @implements X`, ``// `@implements X` is how`` give no marker; `// @implements X see @verifies Y` gives one marker `X`, note `see @verifies Y`. Mutation: end a note at the next keyword → two markers, red.
- [x] MP4 — **Reads follow** (`crates/specengine-cli/tests/marker_position.rs`, a copy of `fixtures/marker-position`). `spec verify --json` lists one row (`LAW-A`, line 1), no `bad_marker`; `spec refs LAW-A --json` one marker and the two prose lines as mentions, equal to `expected.json`. Mutation: skip the mention scan for prose lines → mentions 0, red.
- [x] MP5 — **Stored rows re-derive** (CLI `code_index_cache.rs`, `code_format_history.txt`). An index written at format 5 holding the prose markers re-derives every file at the first read under 6 and holds no prose row. Mutation: change the grammar and keep 5 → the history test red.
- [x] MP6 — **Both pilots** (`crates/specengine-eval/tests/marker_position_pilot.rs`, `#[ignore]`; `SPECENGINE_PILOT_{A,B}`, `SPECENGINE_CODE_ROOTS_{A,B}`; read-only as `tests/pilot/mod.rs` proves it). Every walked `.rs` and `.ron` comment scanned by `markers_in` and by the 0.52.3 rule kept in the test, keyed (file, line, relation, token). Measured 2026-12-20: the pilot with 288 markers keeps 268, adds 0, removes 20, all `prose`, 0 on literal-opener lines; `code-index` `markers.total` 268, `prose_keywords` 20. The other pilot holds no marker keyword under either rule, so Assumption 1 (its markers stand at line start) had nothing to test. Read-only proved on both.

## Implementation

Canon: `code-identity.md` "Marker grammar" (position, unclosed head, note), "Eval outputs", "API"; `code-bindings.md` "Mentions"; `symbol-index.md` "Analyzer stamp" (6); the code and eval READMEs; the guide's `markers.md` "CLI".

| Module | What it does |
|---|---|
| code `markers.rs` | `markers_in` line by line: `marker_position` (literal opener, then blanks), `keyword_start`, `marker_at` (one head; the next marker when only blanks follow), `skip_blanks`; `prose_keywords_in` |
| code `lib.rs` | `CODE_INDEX_FORMAT` 6; exports `prose_keywords_in` |
| eval `code_index.rs` | `result.markers {total, prose_keywords}` (19 result keys); the prose scan parses each `.rs` once more, untimed |
| tests | code `marker_position.rs` (MP1-MP3); CLI `marker_position.rs` (MP4), `code_index_cache.rs`, history line `6 1ae75383…` (MP5); eval `marker_position_pilot.rs` (MP6), `code_index_cli.rs`; the fixture registries count the new corpus |

**Deviations:** (1) choices accepted in review: an unclosed level list belongs to the head, a keyword where it stops starts the next marker, after `*/` a keyword is prose; blanks = Unicode whitespace but `\n`; openers literal (`///!`, `//!!`, `/***`, a `**` line are prose; `*@verifies X` is a marker); no opener: the first non-blank; `user@implements X` is prose. (2) The fixture gained `[paths] roots = ["docs"]`, four one-line docs (the store test needs ≥ 5) and a root `Cargo.toml`. (3) The history line hashes code-index's, code-bevy's, then marker-position's dump. (4) No pinned case in `marker_tokens.rs`, `marker_levels.rs`, `code_refs.rs` or eval `ron_cli.rs` changed; only `fixtures/hash-levels/expected.json`'s `root-anchor-comment-text` pair became `// @implements CFG-1@1 root`.
