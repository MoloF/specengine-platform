---
class: canon
tier: 2
scope: [crates/specengine-cli, crates/specengine-core]
owner: owner
reviewed: 2026-12-20
---

# Code delta: the items a commit and the disk hold differently

One record builder (CLI `code_delta.rs`) and comparer (core `symbol_delta::compare`, pure), read by `spec impact --since` and `--task` (`spec-impact.md` "Since", `code-claims.md` "Outside a task") and `verify --changed`: an uncut `--since HEAD`'s `delta` equals `verify --changed --json`'s `delta.symbols`.

## Records

- **Files**: `.rs`, `.ron` paths one side alone holds, or both with other bytes; non-UTF-8 skipped on its side.
- **Records**, afresh from each side's bytes (index digests unread): each Rust item `{file, qpath, item_kind, line, sig, body}` as its side's walk names it, digests by `item_levels` (`None`: unhashable, a re-parse failed); a RON file one (`qpath` its path, `item_kind` `file`, line 1, digests the `b3_hash` of its bytes).
- **Compare**: key `(file, qpath, item_kind)`, twins by (line, order), the surplus added or removed; `changed`: `sig` or `body` differs, or a `None`; lists by (file, line, qpath, item_kind).
- Comments, markers, formatting, CRLF change no Rust item (a RON CRLF copy is `changed`); a move: removed plus added; a `mod`, `#[path]` or package change over equal bytes: `bindings.moved` only.
- `verify --changed` (`--task` too) computes it under `--json` only (`VerifyFormat`, `verify_as`; the library `verify()` is `Json`): `HEAD`'s code (`HeadSide::code`; unborn: all `added`) against the walk, uncapped (`spec-verify-output.md` "JSON").

## Comments

`Compared::comments(old, new, scheme) -> DeltaComments {markers, mentions}`, each list the disk's, then the commit's, in file and source order:

- **Markers** of the files holding delta items, per side (`ReadSide::Disk` for the added and changed items, `Base` for the removed and changed): `DeltaMarker {side, file, line, relation, id, …}` placed on a delta item of its side or an item enclosing one (never the file's module), file-level (the file's module, an item of no delta) or elsewhere (bound to nothing, or that cannot be verified); a RON file is one item, every value-anchored marker on it.
- **Mentions**: the IDs the `[ids]` grammar finds outside a marker's own token, as the code index stores them, in the comments a delta item holds, with that item.
- `tree_markers(tree)`: every marker of a tree's comments, by file in the tree's order, in source order, whatever it binds (a commit's markers read whole).

## Tests

Core `symbol_delta.rs`; CLI `verify_delta.rs`, `impact_since.rs`, `impact_task.rs`.
