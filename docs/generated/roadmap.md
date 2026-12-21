---
class: generated
generator: cargo run -q -p specengine-cli -- export index
source: the plan items of [roadmap]
---

# Roadmap

<!-- Built by `cargo run -q -p specengine-cli -- export index`. Manual edits are overwritten on rebuild, and `cargo run -q -p specengine-cli -- check` rejects them. -->

roadmap: 52 open, 112 done; current mvp; to mvp 2-3 days; total 13-21 days, 1 unestimated

## release mvp | current | mvp cut | 1 open, 0 done | 2-3 days

1. [RM-0001](../roadmap/RM-0001.md) | Live check: real tasks of each pilot through the full cycle | draft | must | 2-3

## release v1 | 0 open, 13 done | 0 days

## release v2 | 6 open, 2 done | 11-18 days, 1 unestimated

1. [RM-0016](../roadmap/RM-0016.md) | Metrics and compaction | draft | must | 2-3
2. [RM-0039](../roadmap/RM-0039.md) | check-parity-b3: gap B3 of pilot A, before its id-width debt expires | draft | must | -
3. [RM-0014](../roadmap/RM-0014.md) | Full migration of pilot B | draft | should | 3-5
4. [RM-0015](../roadmap/RM-0015.md) | A shared project linked from several projects | draft | should | 2-4
5. [RM-0018](../roadmap/RM-0018.md) | URL-mode elicitation onto UI cards | draft | could | 2-3
6. [RM-0038](../roadmap/RM-0038.md) | task-stage: the owner's staging form approve_task | draft | could | 2-3

## release v3 | 0 open, 28 done | 0 days

## release v4 | 0 open, 8 done | 0 days

## release v5 | 0 open, 23 done | 0 days

## pool | 45 open, 38 done | 7-12 days, 41 unestimated

- [RM-0139](../roadmap/RM-0139.md) | typescript-code (pool): markers, symbols and hashes for TypeScript and JavaScript | draft | must | -
- [RM-0141](../roadmap/RM-0141.md) | review-against-intent (pool): a change reviewed against the decisions and criteria it touches | draft | must | -
- [RM-0142](../roadmap/RM-0142.md) | learning-loop (pool): lessons from every task, bound to code, surfaced on a repeat | draft | must | -
- [RM-0144](../roadmap/RM-0144.md) | workspaces (pool): projects under one workspace, domain ownership and a portfolio view | draft | must | -
- [RM-0146](../roadmap/RM-0146.md) | microfix-path (pool): a small fix costs little and never passes silently | draft | must | -
- [RM-0036](../roadmap/RM-0036.md) | impact-daemon: spec impact on the daemon and the graph's impact mode | draft | should | -
- [RM-0040](../roadmap/RM-0040.md) | check-parity: what pilot A's own docs check still does beside spec check | draft | should | -
- [RM-0052](../roadmap/RM-0052.md) | board-in-git (Phase 7, step 10c): the board's snapshot on a dedicated branch | draft | should | -
- [RM-0055](../roadmap/RM-0055.md) | zone-index (Phase 7, step 13): an index-free zone and status: retired | draft | should | -
- [RM-0056](../roadmap/RM-0056.md) | change-record (Phase 7, step 14): what a change invalidated, cost and who accepted it | draft | should | - | waits on RM-0036
- [RM-0070](../roadmap/RM-0070.md) | trial-followups (Phase 7): what the second trial and earlier review left | draft | should | -
- [RM-0135](../roadmap/RM-0135.md) | per-event-reads (pool): delivery and the other reads repeated on each proposal event read every state | draft | should | -
- [RM-0140](../roadmap/RM-0140.md) | nestjs-roles (pool): NestJS roles and a service and topic map | draft | should | - | waits on RM-0139
- [RM-0143](../roadmap/RM-0143.md) | decision-revisit (pool): a decision's revisit trigger and its outcome | draft | should | -
- [RM-0145](../roadmap/RM-0145.md) | task-overlap (pool): tasks touching the same decisions, nodes or symbols, seen before they start | draft | should | -
- [RM-0159](../roadmap/RM-0159.md) | affected-code (pool): a task's planned code places, stored | draft | should | -
- [RM-0160](../roadmap/RM-0160.md) | tail-overflow (pool): bundle names past the output ceiling, not only counted | draft | should | -
- [RM-0161](../roadmap/RM-0161.md) | claims-soak (pool): a soak whose corpus carries code | draft | should | -
- [RM-0163](../roadmap/RM-0163.md) | task-claims-unbound (pool): impact --task names markers bound to nothing | draft | should | -
- [RM-0017](../roadmap/RM-0017.md) | Notifications | draft | could | -
- [RM-0019](../roadmap/RM-0019.md) | roadmap-moves (Phase 6, 3b): moves from the Roadmap screen | draft | could | -
- [RM-0021](../roadmap/RM-0021.md) | bevy-dump (10b): the project's schedule dump annotates symbols | draft | could | 3-5
- [RM-0024](../roadmap/RM-0024.md) | machine-bindings (12b): a string constant binds its node without a marker | draft | could | -
- [RM-0025](../roadmap/RM-0025.md) | constant-reach (12c): what reaches a bound constant, listed, never evidence | draft | could | - | waits on RM-0024
- [RM-0026](../roadmap/RM-0026.md) | spec mcp: the MCP stdio bridge | draft | could | 1-2
- [RM-0027](../roadmap/RM-0027.md) | Queue export to Beads or Task Master | draft | could | 2-3
- [RM-0028](../roadmap/RM-0028.md) | Spec digest into AGENTS.md or CLAUDE.md for external reviewers | draft | could | 1-2
- [RM-0031](../roadmap/RM-0031.md) | symbol-renamed: delta.symbols.renamed from the anchor pairing | draft | could | -
- [RM-0034](../roadmap/RM-0034.md) | tree-bindings: opt-in binding counters in spec tree, get_tree and the daemon's tree | draft | could | -
- [RM-0037](../roadmap/RM-0037.md) | evidence-level: each node's evidence level, computed per read | draft | could | -
- [RM-0057](../roadmap/RM-0057.md) | draft-overlay (Phase 7, step 15): revisable drafts in reads | draft | could | -
- [RM-0058](../roadmap/RM-0058.md) | reuse-overrides (Phase 7, step 16): overrides, variants, usage reads | draft | could | -
- [RM-0062](../roadmap/RM-0062.md) | writer-skills (Phase 7, step 20): a profile plugin or MCP prompts | draft | could | -
- [RM-0087](../roadmap/RM-0087.md) | roadmap-states (Phase 7, v4 step 5): the owner's states, and views by state and release | draft | could | -
- [RM-0102](../roadmap/RM-0102.md) | flow-directions (Phase 7, v5 pool): Flow drawn through a kind direction | draft | could | -
- [RM-0109](../roadmap/RM-0109.md) | code-languages (Phase 7, pool, on a trigger): bind code in a second language | draft | could | -
- [RM-0110](../roadmap/RM-0110.md) | config-proposal (Phase 7, pool): a writer's type change as a reviewed config proposal | draft | could | -
- [RM-0126](../roadmap/RM-0126.md) | git-reads (deferred from 0.47.1): in-process git reads on the write path | draft | could | -
- [RM-0147](../roadmap/RM-0147.md) | decision-capture (pool, last): decisions from chats, merge requests and meetings, by an adapter | draft | could | -
- [RM-0157](../roadmap/RM-0157.md) | gate-claims-note (pool): a write-time note on claimed code | draft | could | -
- [RM-0158](../roadmap/RM-0158.md) | claims-call-neighbours (pool): claims one or two calls from the edited code | draft | could | -
- [RM-0164](../roadmap/RM-0164.md) | claims-cleanup (pool): specengine-eval claims leaves its head worktree and scratch HOME behind | draft | could | -
- [RM-0020](../roadmap/RM-0020.md) | code-index-speed (6c): a faster code index | draft | - | -
- [RM-0022](../roadmap/RM-0022.md) | layer-c-macros (11b): items under attribute macros keep their monikers | draft | - | -
- [RM-0023](../roadmap/RM-0023.md) | layer-c-registration (11c): what the schedule dump cannot give | draft | - | - | waits on RM-0021

## unplaced | 0 open, 0 done | 0 days
