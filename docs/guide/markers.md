---
class: canon
tier: 2
scope: [guide]
owner: owner
reviewed: 2026-12-21
summarises: [docs/canon/architecture-code.md#markers, docs/canon/code-identity.md#marker-grammar, docs/canon/code-bindings.md#revision-state, docs/canon/architecture-code.md#spec-lock, docs/canon/architecture-code.md#verify, docs/canon/architecture-code.md#sync-in-reads, docs/canon/code-bindings.md#the-code-table, docs/canon/spec-verify.md#states, docs/canon/proposal-drift.md#raise, docs/canon/code-claims.md#the-layer, docs/canon/code-claims.md#outside-a-task, docs/canon/plugin.md#roles]
---

# Code markers and the lock

A marker is a one-line comment binding Rust or RON code to the spec node it implements, and `spec.lock` records the pair's hashes as the owner verified them. This page covers writing markers, choosing their levels, reading drift with `spec verify`, and who writes the lock.

## What it solves

Spec and code drift apart quietly: a rule changes and nobody knows which systems to revisit; a system is refactored and nobody re-reads the rule. A marker names the code's node and the revision it was written against. The lock keeps a verified state of each pair, so SpecEngine can say exactly which side moved since, without blocking anyone.

## When to use it

- **New work**: an agent or developer adds a marker to each item that implements, tests or configures a node.
- **Touching old code**: add the marker then. Existing ID mentions in comments stay weak `mentions`; there is no mass conversion.
- **After a rule changes**: find the code that lags; after code changes, find the rules to re-read.
- **Before an edit**: read what the code's markers claim; after it, what the task changed outside its context.

## How

### CLI

A marker is a comment on the item it binds, usually the line above it:

```rust
// @implements RULE-STAM-REGEN@2 [sig, body]
pub fn regen_system(mut q: Query<&mut Stamina>, time: Res<Time>) { ... }

// @verifies EDGE-STAM-ZERO@1 [body] drained stamina applies Exhausted at once
#[test]
fn zero_stamina_exhausts() { ... }
```

The keywords are `@implements`, `@verifies`, `@configures` and `@assumes`. `@2` is the node's revision the code matches. The levels in brackets say which changes of the item count: `path`, `sig`, `body`, `deps`; none written means `[sig, body]`. A keyword counts only as its comment line's first text or right after another marker's head; mid-sentence (`// see @implements X`, `TODO: @verifies X`) it is prose, its ID a mention.

```text
$ spec refs RULE-STAM-REGEN
$ spec symbols --node MEC-STAMINA
$ spec unmapped src/
$ spec symbols --at crates/game/src/stamina.rs:42
$ spec impact --task T-0042
$ spec verify
$ spec lock accept RULE-STAM-REGEN
```

`spec refs` lists the code bound to a node; `spec symbols` and `spec unmapped` look the other way, from code to nodes and to unbound items; `spec symbols --at` names the items at a line with their markers, `--file` a file's; `spec impact --task` lists the rules claimed on a task's changed code that its context never named, `outside`, with their tests or `no test reaches it`. `spec verify` prints one row per binding with its state: `ok`, `spec_ahead` (the rule changed, the code did not), `code_ahead` (the code changed, the rule did not), `conflict` (both), `broken_binding`, `bad_marker` or `cannot_verify`. The owner records a verified pair with `spec lock accept` on a terminal. `spec propose drift` queues current drift as items for the owner; `spec health` and `spec impact` show what a change reaches.

### MCP

`find_symbols`, `refs`, `unmapped` and `check_binding` read the code side; `get_impact` shows what a node, a symbol, the code since a revision or a task's changes reach (`task_id`: the rules outside its context, as `spec impact --task`); `report_drift` queues drift. `get_node` with `with: ["bindings"]` and `get_context_bundle` show each binding's `sync`, the same state `spec verify` would give now. The bundle also names the other rules that `implements`, `configures` and `assumes` markers claim on and beside its targets' bound code, so an agent editing a function reads every rule it enforces.

### Screen

A node's Bindings tab lists its code and each binding's sync, with "Changes since the lock" when code moved. Health shows drift and unbound nodes as counts with their causes.

## Where it lives

The code layer is off until `specengine.toml` has a `[code]` table:

```toml
[code]
roots      = ["crates", "assets/data"]
exclude    = ["**/target/**"]
frameworks = ["bevy"]          # optional: ECS roles of items

[verify]
mode = "observe"               # observe (default) | enforce-introduced | enforce
```

`spec.lock` sits beside `specengine.toml` and is committed. Each entry pairs a node and revision with a symbol and its hashes:

```toml
[[binding]]
node = "RULE-STAM-REGEN"
rev = 2
relation = "implements"
file = "crates/game/src/stamina.rs"
symbol = "game::stamina::regen_system"
levels = ["sig", "body"]
# ... the hashes, the file's blob and the commit
verified_by = "owner"
```

### Read what the code claims before changing it {#GD-MARKERS-READ-CLAIMS}

A marker claims a rule for the code around it, which an edit can break though the task never named it. Before editing an item, read the rules the markers on it and elsewhere in its file claim: the bundle's Claims for the targets' code, else `find_symbols` with its `file`, which lists every marker in it: on its module, its items, data values, and those bound to nothing (`at` only locates the item). A plan names the files and items it will change, their claimed rules in `affected_nodes`. A claimed rule outside the targets is never changed silently: keep its behaviour, or raise a question or a discrepancy, or propose a change, with a working answer, and keep working on it. After the work, `get_impact` with the `task_id` lists the claimed rules changed outside its context; the report names each with what was done. The review checks the diff against every rule the changed code claims; a non-target one whose behaviour changed with no record is its blocking finding, never a block by SpecEngine.

### Bind new work with a marker {#GD-MARKERS-BIND-NEW-WORK}

Every item that implements, verifies, configures or assumes a node gets a marker when it is written or touched, with a revision only as `guide:markers#GD-MARKERS-REV-WHEN-ALIGNED` says. A working answer the code relies on is marked `// @assumes PR-0009`, so the code can be found when the question is decided.

### A revision says the code matches {#GD-MARKERS-REV-WHEN-ALIGNED}

`ID@rev` vouches that the item matches that revision, the one `get_node` and `spec show` print, so a marker carries it only on code the work wrote or brought in line with the node's current text. One added to old code touched for another reason goes without, and an unversioned one gains it only once its item is aligned: a revision on unchecked code claims a match nobody made. A marker without a revision still binds.

### Raise the rule, then align the code {#GD-MARKERS-RAISE-THEN-ALIGN}

A change in a rule's meaning raises its revision (`guide:records#GD-RECORDS-REVISION`). The markers citing the old revision then show `spec_ahead`: bring the code in line, raise the marker to the new revision, and have the owner run `spec lock accept`. Never raise a marker before the code matches the rule.

### Name a claimed rule no test reaches {#GD-MARKERS-NAME-UNTESTED}

A rule the change touched that no test reaches (no `verifies` marker on a test that fails when it breaks; `spec impact --task` prints `no test reaches it`) is named in the work's report. Raise a question only when the change altered that rule's behaviour: an untested rule left unchanged is a gap to name, not a record.

### Drift is shown, never blocking {#GD-MARKERS-DRIFT-SHOWN}

`spec verify` reports and stops nothing unless your own `[verify] mode` makes CI or a hook fail on it. Reads show `sync` and Health counts drift; no task, card, approval or gate waits on them. A binding that cannot be verified is never shown as `ok`.

### Only the owner writes the lock {#GD-MARKERS-OWNER-LOCK}

`spec.lock` is written by the owner's terminal alone: `spec lock accept`, approving a drift item, `spec lock regen` after a merge, `spec lock rebase` for a new build, an editorial approve, and `spec verify --tests` for test evidence. Each is its own commit with provenance.

### Relock once the work is accepted {#GD-MARKERS-RELOCK-AFTER-ACCEPT}

The bindings a task's work changed show `code_ahead`, or `conflict` when their rule was raised too, and those it added `unlocked`, until the owner records them. Once the work is accepted, `spec verify` shows them and `spec lock accept` records each, on the owner's terminal. An agent's report names the bindings it changed or added and reminds the owner; it never writes the lock.

### Carry the rules into a project's own roles {#GD-MARKERS-OWN-ROLES}

SpecEngine's plugin gives its own roles these rules; a project whose `CLAUDE.md` routes work to its own roles follows those texts alone. Paste this into that `CLAUDE.md`, translated if need be (`spec guide markers#GD-MARKERS-OWN-ROLES` prints it). Where that file shows markers without a revision, align its example with the snippet, or delete the snippet's revision line if the project keeps unversioned markers on purpose: two unranked forms leave the agent guessing.

```text
## Code markers: read what the code claims

- Before editing an item, call `find_symbols` with its `file` (`at` only locates the item) and read every rule the markers on it and elsewhere in that file claim. A claimed rule that is not among the task's targets is not yours to change: keep its behaviour, or raise `ask_question` or `report_discrepancy` with your working answer (and the `task_id` on a task), or `propose_change`, and keep working on that answer.
- A plan names the files and items it will change; every rule claimed on them goes into `affected_nodes`.
- A marker cites the node's current revision, the one `get_node` shows, only on code the work wrote or brought in line with the node's current text; a marker added to old code touched for another reason, or one that has no revision, stays without one until its code is brought in line.
- Write a marker keyword with its at-sign only to bind code; in prose, write the word without it.
- After the work, call `get_impact` with the `task_id` (no task: with `since` the commit the work started from, and read every rule it lists). Run the tests it lists; in the report, name each claimed rule it lists as outside, with what you did about it, and each touched rule no test reaches. Raise a question only when the change altered that rule's behaviour.
- A review calls `get_impact` the same way and checks the diff against every rule the changed code claims, those listed as outside first. A claimed rule not among the task's targets whose behaviour changed with no question, discrepancy or proposal on record is a blocking finding.
- Relocking the changed bindings is the owner's, on a terminal, once the work is accepted.
```

## What not to do

### Never edit `spec.lock` by hand {#GD-MARKERS-NO-HAND-LOCK}

No agent, tool, role or hand edit writes the lock; it would vouch for a pair nobody verified. On a merge conflict in `spec.lock`, run `spec lock regen` instead of resolving it by hand.

### Never write a marker keyword in prose {#GD-MARKERS-NO-PROSE-KEYWORD}

A keyword with its `@` is written only to bind, where a marker starts ("CLI" above). In prose, write the word without the `@` (`// the cap here also implements RULE-STAM-CAP`): people read the same, SpecEngine keeps a mention, and no build takes it for a marker, not even an older one, which read a keyword anywhere in a comment.

### Never mass-convert old citations {#GD-MARKERS-NO-MASS-CONVERSION}

A comment that merely mentions an ID is a weak mention and stays one. Turning hundreds of mentions into markers at once binds code nobody checked against the rule; add markers as you touch the code.

### Never let an agent mark tests verified {#GD-MARKERS-TESTS-BY-OWNER}

A test counts as evidence only when the project's own test command runs it on the owner's terminal (`spec verify --tests`), never from an agent's report that the tests passed.
