---
class: canon
tier: 2
scope: [crates/specengine-cli, crates/specengine-core, crates/specengine-mcp, ui]
owner: owner
reviewed: 2026-12-21
---

# Code claims: the rules the code beside a bundle's targets claims

The bundle draws candidates through spec links (`spec-cli-bundle.md` "Layers"); code reaches the spec through markers. Layer 11 `claims` adds the nodes the markers on and beside the targets' bound code claim, and every claim the budget leaves out is still named. Built by `bundle-claims` (RM-0152, `code-claims` S2, plugin 0.53.0) on ADR-0008, -0012, -0027, -0046; no ADR; `task-claims` (RM-0153, S3) added "Outside a task". Code: CLI `bundle_claims.rs` (`claims_of`, `ClaimScope`, `ClaimPlace`), `bundle.rs` (`assemble_claims`, `ClaimsLine`, `ClaimsSummary`), `bindings.rs` (`SetAround`); core `BundleLayer::Claims`, last of `ALL`, no candidate; MCP `mirror.rs`; UI `tree/BundlePanel.tsx`.

## The layer

With `[code]` and a code row read, after layer 10, heading `## Claims`. A hub holds no code (`hub-mcp.md`): no claims there.

- **Bound code**: the targets' layer 5 rows. Their files, a keyless or unanchored row's too, are the **bound files**; their items the **bound items**: a Rust item or inline module (a row on the file's module binds none), a RON value path but `root`. A target bound only by `verifies` adds nothing.
- **Scope**: a marker is **same item** on a bound item, an item enclosing one (up the stored parent chain: inline modules, `impl`s, traits; never the file module) or an item within one; a RON path when bound, enclosing one or within one by whole segments (`.`, `[`, `{`), never `root`. Elsewhere in a bound file: **same file**. A bound item is matched by qpath, an inline module also by `MOD_KIND`.
- **Claims**: the nodes an `implements`, `configures` or `assumes` marker in a bound file resolves to (an alias too; an ambiguous ID, each holder), never a target or a node within one. A claimed candidate of layers 2-10 stays in its layer.
- **Read**: the bundle's one code read keeps the selected files' stored markers, mentions and symbols (`SetAround`, asked by that read alone (`code-reads.md` "The seam"), `Some` exactly when rows are, each file BLAKE3-checked, filtered to the selection) instead of dropping other nodes' keys. No new read, table, column or `INDEX_FORMAT`; no claims `Corpus` built when the targets' layer 5 rows are empty.
- **Order**: a site is a row's key (node, relation, file, binding); a node's first site the least by (scope, relation `implements` < `configures` < `assumes`, file, first marker line, symbol); nodes by (first site's scope, its relation, path, ord). `sites` counts across relations and scopes. Byte-identical across file orders, roots and `HOME`s.
- **Counted**: `unresolved`, the distinct written IDs of the bound files' markers of any relation that resolve to no node (dangling, queue, another project's, a look-alike, never its fix's node); `verifies`, the distinct nodes their `verifies` markers resolve to, targets and nodes within them aside.
- **Mentions**: the resolving IDs of the bound files' stored mentions, never a target, a node within one, a layer 2-10 candidate or a claim node; same item (by the mention's binding, as a marker's) named by (path, ord) up to `CLAIMS_MENTIONS_MAX`; the rest of the bound files one count; same item wins.
- **Archived**: a claim in a Tier 3 file is still named, ` | archived` after `<path>:<line>`: a marker enforcing a withdrawn rule is load-bearing.
- By relation and place only: no kind literal in the bundle sources (ADR-0008).

## Text

```text
## Claims
LAW-Y | law | Yield | docs/laws.md:9 | claimed implements same item <qpath of f>

LAW-W | law | Ward | docs/laws.md:17 | claimed implements same file <qpath of g>

also: mentions LAW-M; same-file mentions 1; unresolved 2; verifies 1
```

- **Item**: the bundle item header, then ` | claimed <relation> <same item|same file> <place>[ +<m>]`, `<place>` the first site's row `symbol` (a RON row `<file>#<path>`), else its file, `+<m>` its other sites; then a document's summary (a section: the header alone).
- **Also line**, last, one item: `also: ` and the parts not zero, `; `-joined: `mentions <ID>, …[ +<k>]`, `same-file mentions <n>`, `unresolved <n>`, `verifies <n>`; none when all are zero. Left out: the tail entry `- also | claim counts | <t> tokens` (path the first bound file), or counted in `- <k> more`.
- **Claims line**, first under `## Not included`, while a claim node is neither placed nor a tail entry: `- claims <ID>, …[ +<k>: spec symbols --file <path>]`, at most `CLAIMS_NAMED_MAX` IDs in claim order, `<path>` the first unnamed node's first claim file, listing that claim. A layer 11 item's tail entry is never printed. `not included` on the summary line adds the line's IDs and `k`.

## Fit

- Layer 11 fits after layer 10, each item against the whole reserve; its items never count in the reserve's `- <n> more` (the also line does).
- The claims line is reserved whole in the frame, so the minimum counts it: at the budget the exit-2 message names, every claim is placed or named. The message is unchanged.
- A named node leaves the line; each fit holds the line as it would then stand, so a fit never fails. Nodes in the line are not counted in `- <k> more`.
- A claimed layer 2-10 candidate left out stays a tail entry and leaves the line when printed; an unplaced layer 11 item is only in the line.
- Layers 1-10 are unchanged in form, and in content when no claim node exists. At tight budgets the reserved line takes room: an earlier item can fall into `more`, a left-out row go unnamed (`code-a`, 24 bindings: one more in `more` at 300, two at 3 000; at 700-3 000 a left-out row 0.52.3 named goes unnamed; a pilot's 3 019 bundles: 15 lose one entry at 2 000, 1 at 10 000, `code-claims-recall.md` "Reference run").
- Degrade (`code-reads.md` "Degrade"): no `[code]`, (1), (3), (8): no layer, no line, body and hash as before; (4)-(6): claims from the listed keys, which need no judgement.

## JSON

- `layers.claims`, the eleventh key: items with the bundle item's keys (`via`, `working_answer`, `status` `null`), then `claim {relation, scope, file, symbol, item_kind, line, sites}`: `relation` `implements | configures | assumes`, `scope` `same_item | same_file`; `symbol`, `item_kind`, `line` the row's, `null` keyless (`line` also for a module); `sites` ≥ 1.
- `claims_summary`, top level after `more`: `null` when no code row was read (no `[code]`, (1), (3), (8), a REF naming nothing); else `{unplaced, more, pointer, mentions, mentions_more, file_mentions, unresolved, verifies, also_placed}`: `unplaced` the line's IDs, `more` its `k`, `pointer` `spec symbols --file <path>` when `more` > 0 else `null`, `mentions` the named same-item IDs, `mentions_more` the rest; `also_placed` true when the also line is printed last in layer 11, false when it was left out (a tail entry or counted) or there is none. Zeros and `[]` when nothing.
- `tail[].layer` may be `claims`: the also line, `name` `also`, `title` `claim counts`.

## Surfaces

- One function: `spec bundle`, stdio `get_context_bundle`, a card's context (`card-context.md`), the package's `bundle` reference, the daemon's `GET .../bundle`: one body, hash and JSON.
- MCP: `BundleClaimItem`, `BundleClaim`, `ClaimRelation`, `ClaimScope`, `ClaimsSummary`, `LayerKey::Claims`; the description: "…then the practices' rules, then the other rules their code claims, in that order", its `[code]` sentence names "the claimed rules", `disciplines`' practices "come after the tests" (1 709 B; the hub's twin 1 800).
- Plugin 0.53.0: `read-spec`'s bundle step names the rules the code claims (`plugin.md` "Skills").
- UI: the Bundle tab's Claims section: each item with "Claimed in the code:", its scope and place; the also counts drawn only when `also_placed`; left out, its tail entry, or, only counted, a muted "Claim counts were left out of the agent's text." under Not included; the claims line and its pointer; EN and RU (`tree.layer.claims`, `tree.claimScope`, `tree.bundle.*`). Types `BundleClaimItem`, `ClaimsSummary` (`provisional.ts`); `BundleView` 14 keys (`fixtures/daemon-keys.json`).

## Outside a task

`spec impact --task T`, MCP `get_impact {task_id}` (`task_claims.rs`): the rules claimed on the code T changed that its context never named. Warn-only: no exit changes (ADR-0046); not on a hub. The task read, its base and exits: `spec-impact.md` "Command".

- **Claims**: each node an `implements`, `configures` or node-resolving `assumes` marker names on a delta item or an item enclosing one (`code-delta.md` "Comments"), the disk's for added and changed items, the base's for removed and changed; once, at its first site (disk side first, then file, item line, marker line). `file_level`: distinct nodes claimed on a changed file's module or unchanged items, minus those listed; `unresolved`, `verifies` apart.
- **Context**, a node counted by its first reason: `targets` and nodes within; `affected` (`affected_nodes` resolved now) and within; `bundle`, the task's bundle (the package's `bundle` reference): an item placed in layers 1-10 but 5 and 9, a tail name of one, or a node within an item placed as `text` (an outline, header or summary adds itself alone); `base_claims`, layer 11's rule over every marker of the base's tree (`tree_markers`, `every_claim`), `+k` included. The bundle and base claims are read only for a node beyond the first two; an unread bundle or cards: a note.
- **Outside**, the rest: header, a document's summary (a section none), first site, `added` (no claiming marker at the base on that item (file, symbol, kind) names it; a relation change is not added), `tests` its `verifies` rows, `null` when no code row was read.
- **Mentions**: resolving IDs in the comments of delta items or items enclosing one, not markers, in no reason and not outside; up to `TASK_CLAIMS_MENTIONS_MAX` listed, `mentions_more` the rest.

```text
task <T> | base <7 hex|-> | <status>
since …
claims: <n> on changed items: <i> in context, <o> outside[; unresolved <u>][; verifies <v>][; file-level <l>][; mentions <m>]
impact: …
outside <ID> | <kind|-> | <title|-> | <path>:<line> | <relation> <file>:<item line> <symbol> <item kind>[ | added by this task]
  <summary>
  test <row>
mention <ID> | <file>:<line> | <symbol> <item kind>
```

Before `node` lines; no `claims:` line before approval; `  no test reaches it` for no row, neither line when `tests` is `null`. JSON `claims`, last, `null` without `--task` and at exit 1: `{task, status, base, counts {claims, in_context {targets, affected, bundle, base_claims}, outside, unresolved, verifies, file_level, mentions}, outside: [{id, kind, title, path, line, summary, relation, file, symbol, item_kind, item_line, added, tests}], mentions: [{id, file, line, symbol, item_kind}], mentions_more}`; Cut, `truncated`: `spec-impact.md`. MCP `IMPACT_TASK_DOC`; `INSTRUCTIONS` unchanged. Plugin: `implement`'s step 6 (`plugin.md` "Skills").

## Constants

`CLAIMS_NAMED_MAX` 32, `CLAIMS_MENTIONS_MAX` 8 (CLI `bundle_claims.rs`), `TASK_CLAIMS_MENTIONS_MAX` 16 (`task_claims.rs`): kept by RT6 (`code-claims-recall.md` "Reference run").

## Known limits

- Claims exist only where markers do: unmarked code and coupling through calls or data stay invisible (RM-0158).
- `--task`: a commit merged after approval counts as the task's; a marker-only edit changes no item, so lists nothing; `list_existing_tasks` decodes every task, twice a call; with the bundle read, the worktree's layer 11 is built and dropped; a queue unreadable (exit 2) is untested.
- A claimed practice rule past `PRACTICE_RULES_MAX` can be named twice (rare).
- No soak exercises code rows; DP17 proves the unchanged hub path (RM-0161).
- Cost (`bundle_bindings_cost`, release, warm, one state, two sessions): `bundle` 248-263 ms, 0.52.3 248-258.

## Tests

CLI `bundle_claims.rs` over copies of `fixtures/code-claims`, `common/claims.rs`, the golden `bundle_claims_before.json` (143 cases from the published 0.52.3); `impact_task.rs` (a committed copy, a task approved on it); MCP `bundle_claims.rs`, `mcp_impact.rs` (`task_claims_tc6_*`), `plugin_skills.rs`; UI `tree/BundleClaims.test.tsx`, `api/provisional.test.ts`, `api/daemonKeys.test.ts`.
