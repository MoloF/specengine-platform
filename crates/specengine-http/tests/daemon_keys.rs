//! AC-09 of docs/features/daemon-read.md, its Rust half: the key sets of
//! the daemon's documents on fixture A, `Project`, `InboxEntry`,
//! `Proposal` (the review document of an update, a question and a
//! discrepancy alike), `NodeView`, `SearchHit`, `BundleView`, in the order
//! the daemon sends them, equal `fixtures/daemon-keys.json`, which
//! `ui/src/api/daemonKeys.test.ts` compares with the UI's types.
//! `SPECENGINE_WRITE_DAEMON_KEYS=1` regenerates the file from the daemon
//! instead of asserting it unchanged. M: a review key missing.
//!
//! AC-10 of docs/features/task-package.md: `Proposal` holds `task_id`
//! after `choice` (43 keys), `InboxEntry` none (11 keys).
//!
//! AC-09 of docs/features/ui-live.md, its Rust half: nine sets more, in
//! the order the daemon sends their keys. `GraphView`, `GraphNode`,
//! `GraphEdge`, `FollowedType` from graphs on A with nodes and edges (and
//! an exit-1 one); `CheckReport`, `CheckCounts`, `CheckFinding`,
//! `DebtEntry` (a `stale` entry), `CheckCause` (a `cannot_check` cause)
//! from checks on A (blocked), on a copy of A in `observe` mode with a
//! look-alike section ID in debt (a finding with both `fix` and `debt`),
//! a warning in debt and a stale entry, and on a copy whose
//! `.spec-debt.toml` is not TOML (cannot-check). `CheckFinding` is the
//! union of its instances: the order of the one instance holding every
//! key, every other instance's keys in that order. The debt dates are
//! centuries away: today's date never changes the answer.
//!
//! AC-07 of docs/features/ui-live-tasks.md, its Rust half: seventeen sets
//! more ("Key sets"), 32 in all, from the documents of A in state S
//! (`task_state`) served by a daemon of their own: `TaskList`,
//! `TaskListEntry` from `/tasks`; `TaskNotFound` from `/tasks/T-0099` and
//! `/tasks/foo`; `TaskPackage` and its parts (`TaskTarget`,
//! `TaskCriterion`, `TaskAssumption`, `TaskProposal`, `OwnerNote`,
//! `SpecSnapshot`, `SnapshotPlace`, `SnapshotNode`, `SnapshotDiff`,
//! `TaskClaim`, `TaskRun`, `TaskBundle`, `Author`) from T-0001 to T-0004,
//! each part from every package that holds one. M: a `TaskRun` key
//! dropped from the fixture.
//!
//! AC-14 of docs/features/decision-staging.md, its Rust half ("Data",
//! "Documents"): `Proposal` holds `staged`, `staged_at` between `task_id`
//! and `notes` (45 keys), `InboxEntry` `staged_at` after `record_id` (12
//! keys); two sets more, 34 in all, the stage's two shapes as the review
//! document serves them after a same-origin POST: `StagedApprove` (6 keys,
//! from a staged approve of the update, with its span hash, and of the
//! discrepancy, with an option and a note) and `StagedReject` (2 keys, from
//! the question's staged reject). M: the reject shape's `reason` dropped.
//!
//! T-04 of docs/features/ui-round.md, its Rust half ("Data"): six sets
//! more, 40 in all, last: `RoundSheet`, `RoundItem`, `RoundTarget`,
//! `RoundTask` from `GET round` on A (a question with a staged reject, a
//! discrepancy with a staged option) and on A in state S (a question
//! waited on by T-0003); `RoundAnswersOutcome` (`{project, answers,
//! notes}`) and `RoundAnswerEntry` (`{id, outcome, stage, staged_at,
//! replaced, reason}`) from a `POST round/answers` on A staging one answer
//! (replacing a stage) and refusing another. M: an item key dropped from
//! the fixture.
//!
//! AC-T4 of docs/features/kind-interpretation.md, its Rust half ("Data",
//! "Daemon keys"): `Proposal` holds `interpretation` between `staged_at`
//! and `notes` (46 keys, the update's, question's and discrepancy's
//! reviews alike: `null` there); one set more, 41 in all, then last:
//! `Interpretation` (`{decision, how, why}`) from the review of an
//! interpretation of `RULE-STAM-REGEN` carrying `DEC-0023`, raised through
//! `spec propose interpretation`. M: a key renamed in Rust.
//!
//! AC-T2 of docs/features/health-left.md, its Rust half ("Data"): three
//! sets more, 44 in all, last: `HealthReport` (`{documents, amendments,
//! notes}`, the CLI's `HealthOutcome` as `spec health --json` sends it),
//! `UnappliedAmendment` (`{path, id, title, class, status, links}`) and
//! `ShownLink` (the nine keys of a `spec show --links` link) from `GET
//! health` on A and on a copy of A holding amendments written in (a spec
//! draft amending `RULE-STAM-REGEN`, an accepted decision whose links are
//! resolved, an alias, dangling and in a Tier 3 file). M: a key dropped
//! from the CLI struct.
//!
//! TE-3 of docs/features/rev-discipline.md, its Rust half ("Review
//! document, stage, queue"): `Proposal` holds `revisions` after `conflict`
//! (47 keys), `StagedApprove` `editorial` after `canon` (7 keys); one set
//! more, 45 in all, last: `RevisionRow`, the five keys of a `revisions`
//! entry (`{id, rev, to, lock_entries, refused}`, Q15), from the reviews of
//! the update of `EDGE-STAM-ZERO` and the interpretation of
//! `RULE-STAM-REGEN`, each changing its node's meaning. M: `editorial`
//! dropped from the stage; `refused` dropped from the entry.
//!
//! TE-11 of docs/features/drift-queue.md, its Rust half ("Review, inbox,
//! round, stage"): `Proposal` holds `drift` after `revisions` (48 keys,
//! `null` on every other kind; the drift items' reviews served with the
//! same keys); one set more, 46 in all, last: `DriftEvidence`
//! (`{hash, rows, more}`) from the reviews of the drift items raised by
//! `spec propose drift` on `fixtures/code-a` with its golden lock and
//! `CAP` edited. M: `drift` dropped from the review document.
//!
//! AC-9 (TE-6) of docs/features/health-code.md, its Rust half ("The
//! document"): `HealthReport` holds `code`, `assumes`, `unbound` after
//! `notes` (6 keys; on A, which has no `[code]`, `code` null and both rows
//! `off`, the same keys); ten sets more, 56 in all, last: `HealthCode`,
//! `HealthAssumes`, `HealthUnbound`, `AssumesCounts`, `AssumesRow`,
//! `AssumedProposal`, `AssumedNode`, `UnboundCounts`, `UnboundRow`,
//! `UnboundMarker`, from `GET health` on `fixtures/code-a` served as
//! `code-health` ([`health_code_repo`]: a rule on its objectives by
//! `configures` alone, so `GOAL-01` is unbound with its markers listed;
//! `@assumes PR-0001` written in, `PR-0001` a question on `PREM-001`, which
//! `counter.rs:37` assumes: a row with its proposal, one with its node),
//! and on A and its amended copy (`off`). M: a key dropped from the
//! fixture.
//!
//! RD-9 of docs/features/roadmap-surfaces.md (Q-D, Q-H): `TaskPackage`
//! holds `roadmap` after `bundle` (26 keys; `null` on A, which has no
//! `[roadmap]`); no set more until 3a.
//!
//! TE-1 of docs/features/roadmap-screen.md (Phase 6, 3a), its Rust half:
//! ten sets more, 66 in all, last, in `docs/canon/spec-roadmap.md`
//! "Command"'s order: `RoadmapDocument` (15 keys), `RoadmapCounts` (2),
//! `RoadmapCut` (4), `RoadmapSum` (3: `total` and every group's `sum`),
//! `RoadmapGroup` (8), `RoadmapItem` (11), `RoadmapEstimate` (2),
//! `RoadmapItemTask` (2), `RoadmapPoolTask` (4), and the package's
//! `TaskRoadmap` (7), from a git copy of `fixtures/roadmap-a` served as
//! `tide-runner` by a daemon of its own ([`tide_runner`]: T-0001 on the
//! open item RM-0012, T-0002 a pool task on the non-item document
//! BAY-HARBOR): `GET roadmap` (200), `GET roadmap?release=nope` (404, the
//! exit-1 document, `groups` empty) and `GET tasks/T-0001` (its `roadmap`
//! an object; the package's keys `TaskPackage`'s). The ten are the key
//! sets of docs/canon/spec-roadmap-screen.md "Rules". M: a key dropped from
//! a roadmap set of the fixture.
//!
//! RD-8 of docs/features/bundle-bindings.md (7a-2), its Rust half
//! ("UI and daemon keys"): one set more, 67 in all, last: `BindingRow`
//! (docs/canon/code-reads.md "The binding row", 14 keys in order), from
//! the rows of a package's `bindings` on `code-health` (T-0001 on
//! `GOAL-01`, made by [`health_code_repo`]); `TaskPackage` stays at 26
//! keys. M: a row key dropped from the fixture.
//!
//! TE-5 of docs/features/tested-reads.md (8b-2), its Rust half ("Daemon
//! and UI"): `TaskPackage` holds `tested` after `bindings` (27 keys, the
//! 17th); one set more, 68 in all, last: `TestedRow` (`node, state,
//! category, rev, node_rev, commit, verified_at`), from the package of
//! code-health's T-0001, its repository holding code-a's golden lock plus
//! a made-up `[[tested]]` block on `GOAL-01` ([`health_code_repo`]). M: an
//! entry key dropped from the fixture.
//! TE-5 of docs/features/health-drift.md (9b-1), its Rust half ("Daemon
//! keys"): `HealthReport` holds `drift` after `unbound` (7 keys; `off` on
//! A and its amended copy, the same keys); six sets more, 74 in all, last,
//! after `TestedRow`: `HealthDrift` (6), `DriftCounts` (7), `DriftRow`
//! (verify's 17), `DriftMarker` (2), `DriftLock` (3), `DriftLevels` (3),
//! from code-health's row 6 ([`health_code_repo`] with "Data"'s `CAP`
//! edit, uncommitted: a row holds `lock` and `levels`); its non-`verified`
//! evidence (the made-up block) are more `TestedRow` instances. M: a key
//! dropped from a row-6 set of the fixture.
//! TE-1's daemon half: `tested_reads_daemon_equals_the_cli` (the kiln
//! with its golden format-3 lock: `nodes/{*ref}?with=bindings`, `bundle`,
//! `tasks/T-0001` are the CLI's documents byte for byte).
//!
//! TE-1 of docs/features/ui-node-bindings.md (RM-0011 slice 1), its Rust
//! half: two sets more, 76 in all, last, after `DriftLevels`: `ShownNode`
//! (the 19 keys of a `spec show --json` node, `bindings` the 19th, after
//! `links`) and `ShownBindings` (`{rows, omitted, tested}`), from `GET
//! nodes/GOAL-01?with=bindings` on code-health ([`health_code_repo`]: its
//! rows listed, `tested` holding the made-up block, `omitted` 0 in the
//! daemon's uncut view) and A's plain `nodes/MEC-STAMINA` (the same 19
//! keys, `bindings` null); that read's rows are more `BindingRow`
//! instances, its entries more `TestedRow` ones. M: `tested` dropped from
//! the fixture's `ShownBindings`.
//!
//! TE-2 of docs/features/lock-diff.md (RM-0033, slice 1), "Daemon keys":
//! five sets more, 81 in all, last, after `ShownBindings`: `LockDiffView`
//! (`ref, reason, notes, nodes`), `LockDiffNode` (`id, path, line, rows`),
//! `LockDiffRow` (`row, spec, code`), `LockDiffSpecSide` (`commit, path,
//! diff`) and `LockDiffCodeSide` (`blob, file, diff`), from `GET
//! …/lock-diff?ref=LAW-BOUND` on code-a ([`drift_repo`], its `CAP` commit,
//! LAW-BOUND's sentence then edited uncommitted: the golden lock's
//! `commit` is no object there, so the spec sides' `diff` is null, their
//! keys present) and the exit-1 document of `?ref=NOPE-1`; each `row` is
//! one more `DriftRow` instance. M8: `diff` dropped from the fixture's
//! `LockDiffCodeSide`.
//!
//! docs/features/flow-read.md "Files in scope": five sets more, 86 in all,
//! last, after `LockDiffCodeSide`: `FlowView` (11 keys), `FlowGap` (5),
//! `FlowNode` (12), `FlowEdge` (8) and `FlowInner` (2), from `GET flow` on a
//! git copy of `fixtures/flow-gaps`: a whole read, the fold at depth 1 (its
//! `inner` lists hold entries) and the exit-1 document of `?root=NOPE-1`.
//!
//! AC-09 of docs/features/board-ui.md, its Rust half ("Types"): twelve sets
//! more, 98 in all, last, after `FlowInner`: `CardList` (5 keys), `CardFlow`
//! (5), `CardColumn` (2), `CardMove` (3), `CardRow` (17), `Card` (26),
//! `CardEvidence` (4), `CardAcceptance` (3), `CardCancellation` (3),
//! `CardEvent` (4), `CardWrite` (7) and `CardNotFound` (2), the keys of
//! docs/canon/cards.md "Documents and events", from a git copy of
//! `fixtures/card-press` through the routes: an accepted card with evidence
//! and a cancelled one, the writes and a refusal (`CardWrite`, a 200 and a
//! 409 alike), the exit-1 documents. A flow's `accept` and a move's `allowed`
//! entry have no set of their own: their keys are pinned where they are read.
//! M: a `Card` key dropped from the fixture.
//!
//! board-handoff (RM-0085, BH-13), as docs/canon/cards.md
//! "Documents and events" gives it: `CardFlow` gains `return` after `accept`
//! (6 keys), the set count unchanged; card-press serves it `null` on both
//! flows.
//!
//! docs/features/card-trace.md "Data": seven sets more, 105 in all, last,
//! after `CardNotFound`: `TraceDocument` (7 keys), `TraceCounts` (5),
//! `TraceNode` (7), `TraceCard` (8), `TraceUse` (3), `CardFrozen` (4) and
//! `CardClearGroupWrite` (3), from the same copy of `fixtures/card-press`: a
//! card on a section departing from it, `GET trace` whole, over a tree and
//! with `uses`, the exit-1 document, a group's refused clear;
//! `CardAcceptance` grows to 6.
//!
//! docs/features/trace-truth.md "Data": `Card` grows to 30 (`mark`, `on`,
//! `discrepancy`, `correction` after `targets`), `CardFrozen` to 5
//! (`within_hash` after `norm_hash`).
//!
//! docs/features/trace-views.md "Routes and types": one set more, 106 in all,
//! last, after `CardClearGroupWrite`: `TraceStage` (3 keys), from `GET trace`
//! on `fixtures/trace-almanac`, whole, `summary=true` and `stage=-`, so a lane
//! is read with and without the rows beside it; card-press has no step and no
//! stage, so its documents hold none. `FlowNode` grows to 15 (`stage` after
//! `group`, `rollup` and `counts` last), from `trace=true` too; `CardRow` to
//! 21 (`mark`, `on`, `discrepancy`, `correction`), from `marks=true` too;
//! `TraceDocument` to 8 (`stages` after `counts`); `TraceNode` to 9 (`stage`,
//! `distance` after `path`). Each `counts` these reads serve holds
//! `TraceCounts`' keys.
//!
//! docs/features/hub-identity.md "Data": one set more, 107 in all, last, after
//! `TraceStage`: `Identity` (`{login}`), from `GET /api/identity` on the local
//! daemon, whose `login` is null; a hub's answer is the same key
//! (`tests/hub.rs`, byte for byte).
//!
//! docs/features/hub-team.md "Data": one set more, 108 in all, last, after
//! `Identity`: `Team` (`{login, name, allowed}`), from `GET .../team` on a hub
//! over `fixtures/card-press` ([`team_rows`]), a login on its `[team]` and one
//! outside it, so the row and the empty row hold one order of keys. A local
//! daemon does not serve it (`tests/hub_team.rs`).
//!
//! docs/features/hub-confirm.md "Data": one set more, 109 in all, last, after
//! `Team`: `ConfirmRead` (`{id, question, updated_at}`), from `GET
//! .../proposals/:id/confirm` on a hub over `fixtures/card-press`
//! ([`confirm_reads`]), a staged approve's read and a staged reject's, so the two
//! hold one order of keys. A local daemon does not serve it
//! (`tests/hub_confirm.rs`). `Author` stays at four keys: `login` is skipped when
//! none, and a local row holds none.
//!
//! docs/features/hub-git.md "Data": one set more, 110 in all, last, after
//! `ConfirmRead`: `HubSync` (`{ahead, behind, state, error, at}`), from `GET
//! .../sync` on a hub with `--push` over a checkout of `fixtures/card-press`
//! that tracks a bare repository in the scratch ([`hub_syncs`]): a sync that
//! ended `ok` (`error` null) and a look that stopped on a branch with no
//! upstream (`ahead`, `behind` null, `error` a line), so the two hold one order
//! of keys. A local daemon and a hub without `--push` do not serve it
//! (`tests/hub_git.rs`, P18).
//!
//! docs/features/workspaces.md "Acceptance criteria", WS-12: three sets more,
//! 113 in all, last, after `HubSync` ("The daemon", **Key sets**):
//! `WorkspaceDocument` (`{source, notes, workspaces, modules}`), `Workspace`
//! (`{name, title, landing, sections, flows, module}`) and `WorkspaceModule`
//! (`{name, title, root}`), from `GET .../workspaces` on a local daemon over git
//! copies of `fixtures/card-press` (its two workspaces, a module and none, two
//! modules) and `fixtures/spec-a` (the implicit document, `flows` null), so
//! every instance holds every key ([`workspace_documents`]). M27: a key missing
//! from a set.
//!
//! docs/canon/cards.md "Documents and events", CT-2: `Card` gains `tasks` after
//! `evidence` (31 keys), and one set more, 114 in all, last, after
//! `WorkspaceModule`: `CardTask` (`{id, status, title, stale}`), from the same
//! copy of `fixtures/card-press`, whose `C-0001` links `T-0001` (made by `spec
//! task new`) before its accept.
//!
//! docs/features/flow-scenario.md (RM-0094) FS-11: `FlowView` gains
//! `not_in_flow` and `types` (13 keys), `FlowNode` `in_flow` after `end` (16),
//! `ShownNode` `ancestors` before `links` (20), and one set more, 115 in all,
//! last: `ShownAncestor` (`{id, kind, title, path}`), from MEC-STAMINA's read
//! on spec-a. M: a key missing from the fixture.
//!
//! docs/features/doc-modal.md (RM-0095) DM-2: `ShownLink` gains `title` and
//! `end_kind` after `name` (11 keys), `FlowGap` `titles` after `items` (6);
//! still 115 sets.
//!
//! docs/features/departments.md (RM-0096) DP-4: `CardFlow` (set 88) gains
//! `title` after `name` (7 keys), `Workspace` (112) `disciplines` after
//! `flows` (7), `WorkspaceModule` (113) `kinds` after `root`, `root` now
//! nullable (4); still 115 sets. M: a key missing from the fixture.
//!
//! docs/features/card-questions.md (RM-0097) K1:
//! `Proposal` (3) gains `card_id`, `why` after `interpretation` (50 keys),
//! `Card` (92) `items` after `tasks` (32), and three sets more, 118 in all,
//! last: `CardItem` (116, 16 keys), `IntakeDocument` (117) and `IntakeMatch`
//! (118), from the same copy of `fixtures/card-press`, whose `C-0001` takes a
//! question and a decision through `POST .../cards/C-0001/items` and the
//! question again (a hit). M: a key missing from the fixture.
//!
//! docs/features/department-split.md (RM-0100) "Acceptance criteria", S7:
//! three sets more, 121 in all, last: `CardSplit` (119), `CardSplitParent`
//! (120) and `CardSplitChild` (121), from the same copy of
//! `fixtures/card-press`: a split of PRN-WEEKLY, a dry run of STY-0001, a
//! split under the stored parent and a refusal through `POST .../cards/split`.
//! M: a key missing from the fixture.
//!
//! docs/features/task-mandate.md (RM-0104) "Acceptance criteria", M7: one
//! set more, 122 in all, last: `CardSubtaskItem` (122, 17 keys, `card_id`
//! then `CardItem`'s 16), from the same copy of `fixtures/card-press`, whose
//! split parent `C-0004` reads the question raised on its child `C-0005`;
//! `CardRow` (91) gains `mandate` after `reviewer` (22 keys), `Card` (92)
//! `mandate` after `reviewer` and `subtask_items` after `items` (34),
//! `CardSplitChild` (121) `mandate` last (9). M: a key missing from the
//! fixture.
//!
//! docs/features/card-context.md (RM-0108) "Acceptance criteria", CC10: no
//! set more, 122 in all; `Card` (92) gains `context` after `history` (35),
//! `null` from `GET .../cards/C`, which never asks a card's context (the
//! route's `null` itself is `cards.rs`). M: `context` out of the fixture.
//!
//! docs/features/node-history.md (RM-0035) "Acceptance criteria", NH12:
//! two sets more, 124 in all, last: `ShownHistory` (`entries, truncated,
//! omitted`, 123) and `HistoryEntry` (the 15 keys in the table's order,
//! 124), from A's `GET nodes/MEC-STAMINA?with=history` (its commit, the
//! daemon's view uncut); `ShownNode` (75) gains `history` after
//! `bindings` (21 keys, `null` on the plain reads). M: `history` out of
//! the fixture.
//!
//! docs/features/upstream-signal.md (RM-0105) "Acceptance criteria", US-12:
//! two sets more, 126 in all, last: `CardUpstream` (`parent, mark, on,
//! correction, changes, more`, 125) and `CardUpstreamChange` (the nine keys
//! in "JSON"'s order, 126), from `GET .../cards/C-0005` of the same copy of
//! `fixtures/card-press` once its split parent `C-0004`'s goal is edited
//! through its route; `CardRow` (91) gains `upstream` after `correction`
//! (23 keys, `null` without `marks`, a flag with it), `Card` (92)
//! `upstream` after `correction` (36). M: `upstream` out of the fixture.
//!
//! docs/features/intake-similar.md (RM-0059) "Acceptance criteria", IS10:
//! `Proposal` gains `similar` after `why` (51 keys), `null` on every route
//! (`intake_similar.rs` asserts the value); no set added. M: `similar` out
//! of the fixture.
//!
//! docs/features/delivery-analytics.md (RM-0107 a) "Acceptance criteria",
//! DA-11: eleven sets more, 137 in all, last, in the document's order:
//! `Delivery` (8), `DeliveryRelease` (9), `DeliveryDepartment` (9),
//! `DeliveryTotal` (7), `LeadDays` (2), `DeliveryLate` (20),
//! `DeliveryReturn` (3), `DeliveryReestimate` (4), `DeliveryCancelled`
//! (4), `DeliveryItem` (3), `DeliveryMore` (4), from `GET
//! .../delivery?as_of=2026-11-20` over the spec's scenario (the shared scene
//! of `specengine-cli`'s `tests/delivery_scene`) on a daemon of its own. M:
//! a set left out of the fixture.
//!
//! docs/features/direction-catalog.md (RM-0106) "Acceptance criteria",
//! DC-9: three sets more, 140 in all, in the document's order:
//! `Catalog` (6), `CatalogRow` (13), `CatalogChange` (6), from `GET
//! .../catalog?kinds=scene` over the copy (the shared scene of
//! `specengine-cli`'s `tests/catalog_scene`: both rows hold a last change)
//! on a daemon of its own. M: a set left out of the fixture.
//!
//! docs/features/department-overview.md (RM-0086) "Acceptance criteria",
//! DO10: three sets more, 143 in all, last, in the document's order:
//! `CardCounts` (7), `CardColumnCount` (6), `CardFlowCount` (5), from `GET
//! .../cards/counts` over the spec's scenario (the shared scene of
//! `specengine-cli`'s `tests/counts_scene`) on a daemon of its own; DO5:
//! no key of the three holds an age. M: a set left out of the fixture.
//!
//! docs/features/hub-department.md (RM-0089) "Acceptance criteria": the
//! `WorkspaceDocument` gains `default`, last, 5 keys (`null` on a local
//! daemon), no set added.
//!
//! docs/features/collision-pairs.md (RM-0088, the pair half)
//! "Acceptance criteria", PP8: `Proposal` gains `pair` after `evidence`, 54 keys; two
//! sets more, 145 in all, last: `Pair` (`left, right, other`) and
//! `PairSide` (`id, title, path, evidence`), from `GET …/proposals/PR-0001`
//! over a git copy of `fixtures/spec-a` holding the spec's example (its hit
//! DEC-0023 named) on a daemon of its own. M: a set left out of the
//! fixture.
//!
//! docs/features/delivery-timeline.md (RM-0107 b) "Acceptance criteria",
//! DT6: `Delivery` gains `timeline` after `late` (9 keys); three sets more,
//! 148 in all, last, in the document's order: `DeliveryTimeline` (4),
//! `DeliveryMarker` (4), `DeliveryTask` (11), from `GET
//! .../delivery?as_of=2026-11-20&timeline=true` over the spec's scenario on
//! a daemon of its own (every marker and row; nulls among them). M: a set
//! left out of the fixture.
//!
//! docs/features/usage-orphans.md (RM-0111) "Acceptance criteria", UO9:
//! `CatalogRow` gains `used_by`, `mentioned_by` and `orphan` after
//! `tasks_open` (16 keys), `HealthReport` gains `orphans` last (8 keys);
//! three sets more, 151 in all, last, in "Data"'s order: `LinkUsage` (2,
//! from `GET .../nodes/MEC-STAMINA?with=links` on A: its links' `usage`),
//! `HealthOrphans` (3) and `HealthOrphan` (9, A's A-102 among the rows),
//! from the health documents above. The fixture holds no set for a links
//! block itself (its rows are `ShownLink`), so "Data"'s "the links set gains
//! `usage`" lands on `LinkUsage` alone. M: a set left out of the fixture.
//!
//! docs/features/scope-rings.md (RM-0113) "Acceptance criteria", SR4: three
//! sets more, 154 in all, after `HealthOrphan`, in "Data"'s order: `Rings`
//! (2), `Ring` (4) and `RingSector` (8), from `GET .../rings` over a git copy
//! of A with "Data"'s config and a card on MEC-STAMINA (a ring rooted and
//! one not, a section's `status` null).
//!
//! docs/features/corpus-map.md (RM-0112) "Acceptance criteria", CM3:
//! `GraphView` gains `both` and `kinds` right after `impact` (13 keys), and
//! six sets more, 160 in all, last, in "Data"'s order: `MapDocument` (7),
//! `MapCounts` (6), `MapNode` (12), `MapEdge` (5), `MapParent` (2) and
//! `MapGhost` (4), from `GET .../map` over a git copy of A holding CM2's
//! ghost. M: a set left out of the fixture.
//!
//! docs/features/auto-feed.md (RM-0124) "Data", FD3: eight sets more, 168
//! in all, last: `Feed` (7), `FeedEntry` (17), `FeedNeedsMe` (5) and its row
//! sets `FeedHeld` (9), `FeedOpen` (5), `FeedFailedRun` (5),
//! `FeedGateObserved` (5) and `FeedUnlanded` (3), from `GET
//! .../feed?since=0&needs_me=1` over a git copy of `fixtures/auto-mini` with
//! `rules/on.toml` committed and a pack started through the library: a task
//! held, one done and not landed, one whose run failed, an observed gate
//! write and an open proposal. The `auto` head has no set of its own (the
//! spec names none). M: a set left out of the fixture.
//!
//! docs/features/hub-auto.md (RM-0121) HA7: one set more, 169 in all, last:
//! `Delegated` (`{by, rule, commit}`), from `GET .../proposals/<id>` of a
//! row a hub applied by rule; `Proposal` keeps its keys (the mark is left
//! out of every other row, as `Author.login`). M: the key written `null`
//! on every row.
//!
//! docs/features/doc-library.md (RM-0127) "Acceptance criteria", DL2: five
//! sets more, 174 in all, last, in "Data"'s order: `Library` (6),
//! `LibraryCounts` (5), `LibraryRow` (22), `LibraryDecision` (10) and
//! `LibraryChange` (5, a row's and a decision's `last_change` alike), from
//! `GET .../library?archive=true` over the spec's scene at C2 (the shared
//! scene of `specengine-cli`'s `tests/library_scene`: every row and every
//! decision holds a last change) on a daemon of its own. M: a key only the
//! route adds.
//!
//! docs/features/department-practices.md (RM-0128) "Acceptance criteria",
//! DP14: `Card` (92) gains `practices` and `cited` after `context` (38),
//! `LibraryRow` `disciplines` after `tags` (23), and two sets more, 176 in
//! all, last: `CardPractice` (`name, title, path, disciplines, rules`) from
//! `GET .../cards/C-0001?practices=true` and `Cited` (`written, name,
//! title, path`) from it and from `GET .../proposals/PR-0001`, over the
//! spec's scene (`specengine-cli`'s `tests/practices_scene`) on a daemon of
//! its own. M: a key left out of the fixture.
//!
//! docs/features/specengine-guide.md (RM-0129) "Acceptance criteria", GU6:
//! five sets more, 181 in all, last, in "The daemon"'s order: `GuideIndex`
//! (1, `GET /api/guide`), `GuideTopic` (4, its `topics` items), `GuidePage`
//! (7, `GET /api/guide/<topic>` for every topic), `GuideRule` (3, every
//! page's `rules` item and every rule read's `rule`) and `GuideRuleRead` (3,
//! `GET /api/guide/<topic>%23<ID>` for every rule of `proposals`), on a
//! daemon of its own over a git copy of spec-a. M: a key the route adds or
//! drops.
//!
//! docs/features/comments.md (RM-0136) "HTTP", its routes and keys: the
//! review document holds `comment_id` after `why` (56 keys); six sets more,
//! 187 in all, last, in that list's order: `CommentList` (5, `GET
//! .../comments?on=`), `Comment` (13, its comments: a live one with an
//! item, a reply, a tombstone), `CommentOn` (2), `CommentDeleted` (2, the
//! tombstone's), `CommentItem` (3) and `MentionList` (4, `GET
//! .../mentions?login=`), from a local daemon of their own over a git copy
//! of spec-a. M: `comment_id` missing from the review document.
//!
//! docs/features/work-references.md (RM-0137) "Documents": five sets more,
//! 192 in all, last, in "Documents"' order: `Reference` (21, a link, a file
//! with its agent copy and a tombstone), `ReferenceMeta` (4, each file's
//! `meta`), `ReferenceDeleted` (2, the tombstone's), `ReferenceList` (5, `GET
//! .../references?on=`) and `BlobStored` (10, `PUT .../blobs`), from a local
//! daemon of their own over a git copy of spec-a. M: a key the route adds or
//! drops.
//!
//! docs/features/claims-coverage.md "Data" (RM-0156), CV3: `UnboundCounts`
//! gains `coverage` last (5 keys); two sets more, 195 in all, last:
//! `UnboundCoverage` (`{code, tests}`) and `CoverageGroup` (`{selected,
//! bound, percent}`), from `GET health` on `code-health` (its rule by
//! `configures` alone: `code` an object, `tests` null). M: a set left out
//! of the fixture.

mod common;
mod task_state;

#[path = "../../specengine-cli/tests/common/git.rs"]
mod git;

#[path = "../../specengine-cli/tests/delivery_scene/mod.rs"]
mod delivery_scene;

#[path = "../../specengine-cli/tests/catalog_scene/mod.rs"]
mod catalog_scene;

#[path = "../../specengine-cli/tests/work_refs_common/mod.rs"]
mod refs_common;

#[path = "../../specengine-cli/tests/counts_scene/mod.rs"]
mod counts_scene;

#[path = "../../specengine-cli/tests/library_scene/mod.rs"]
mod library_scene;

#[path = "../../specengine-cli/tests/practices_scene/mod.rs"]
mod practices_scene;

use std::ffi::OsStr;
use std::fmt;
use std::fs;
use std::time::{Duration, Instant};

use common::hub::{ORIGIN, P, Proxied, Setup, hub_args, through};
use common::{
    Scratch, Server, ask, propose_update, read_text, repository_root, run_product, spec, spec_bin,
    spec_json, write,
};
use serde::de::{Deserialize, Deserializer, IgnoredAny, MapAccess, Visitor};

/// A JSON object's keys, in the order written.
struct Keys(Vec<String>);

impl<'de> Deserialize<'de> for Keys {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Seen;
        impl<'de> Visitor<'de> for Seen {
            type Value = Keys;
            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a JSON object")
            }
            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Keys, M::Error> {
                let mut keys = Vec::new();
                while let Some((key, IgnoredAny)) = map.next_entry::<String, IgnoredAny>()? {
                    keys.push(key);
                }
                Ok(Keys(keys))
            }
        }
        deserializer.deserialize_map(Seen)
    }
}

fn keys_of(json: &str) -> Vec<String> {
    serde_json::from_str::<Keys>(json)
        .unwrap_or_else(|error| panic!("{error}: {json}"))
        .0
}

/// The keys of the objects in `texts`, one list for all (asserted equal).
fn one_key_set(name: &str, texts: &[String], ordered: impl Fn(&str) -> Vec<String>) -> Vec<String> {
    let mut sets = texts.iter().map(|text| ordered(text));
    let first = sets.next().unwrap_or_else(|| panic!("{name}: no instance"));
    for other in sets {
        let (mut a, mut b) = (first.clone(), other.clone());
        a.sort();
        b.sort();
        assert_eq!(a, b, "{name}: every instance has the same keys");
    }
    first
}

/// The keys of the objects in `texts` as one list: the order of the
/// instance holding every key seen (asserted to exist), every instance's
/// keys a subsequence of it.
fn union_key_set(
    name: &str,
    texts: &[String],
    ordered: impl Fn(&str) -> Vec<String>,
) -> Vec<String> {
    let instances: Vec<Vec<String>> = texts.iter().map(|text| ordered(text)).collect();
    assert!(!instances.is_empty(), "{name}: no instance");
    let mut every: Vec<&String> = instances.iter().flatten().collect();
    every.sort();
    every.dedup();
    let whole = instances
        .iter()
        .find(|keys| every.iter().all(|key| keys.contains(key)))
        .unwrap_or_else(|| {
            panic!("{name}: no instance holds every key {every:?}: the corpus needs one")
        })
        .clone();
    for keys in &instances {
        let positions: Vec<usize> = keys
            .iter()
            .map(|key| whole.iter().position(|k| k == key).expect("in the union"))
            .collect();
        assert!(
            positions.windows(2).all(|pair| pair[0] < pair[1]),
            "{name}: {keys:?} is not in the order of {whole:?}"
        );
    }
    whole
}

/// The raw text of `key`'s object in `json` (its first occurrence).
fn raw_object(json: &str, key: &str) -> String {
    let at = json
        .find(&format!("\"{key}\":{{"))
        .unwrap_or_else(|| panic!("no `{key}` object: {json}"));
    let start = at + key.len() + 3;
    let bytes = json.as_bytes();
    let (mut depth, mut in_string, mut index) = (0usize, false, start);
    while index < bytes.len() {
        let byte = bytes[index];
        if in_string {
            if byte == b'\\' {
                index += 1;
            } else if byte == b'"' {
                in_string = false;
            }
        } else {
            match byte {
                b'"' => in_string = true,
                b'{' | b'[' => depth += 1,
                b'}' | b']' => {
                    depth -= 1;
                    if depth == 0 {
                        return json[start..=index].to_owned();
                    }
                }
                _ => {}
            }
        }
        index += 1;
    }
    panic!("`{key}`'s object does not end: {json}")
}

/// The raw text of each item of `key`'s array in `json` (the order of
/// their keys kept).
fn raw_items(json: &str, key: &str) -> Vec<String> {
    // Re-serializing would sort the keys: cut the raw items out instead.
    let at = json
        .find(&format!("\"{key}\":["))
        .unwrap_or_else(|| panic!("no `{key}` array: {json}"));
    let bytes = json.as_bytes();
    let mut index = at + key.len() + 4;
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut start = None;
    let mut in_string = false;
    while index < bytes.len() {
        let byte = bytes[index];
        if in_string {
            if byte == b'\\' {
                index += 1;
            } else if byte == b'"' {
                in_string = false;
            }
        } else {
            match byte {
                b'"' => in_string = true,
                b'{' | b'[' => {
                    if depth == 0 {
                        start = Some(index);
                    }
                    depth += 1;
                }
                b'}' | b']' => {
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                    if depth == 0 {
                        out.push(json[start.take().unwrap()..=index].to_owned());
                    }
                }
                _ => {}
            }
        }
        index += 1;
    }
    out
}

/// `GET .../team` of a login on a hub's `[team]` and of one outside it.
fn team_rows() -> Vec<String> {
    let setup = Setup::new("daemon-keys-team", "card-press");
    let mut config = read_text(&setup.root, "specengine.toml");
    config.push_str(
        "\n[team.mira]\nname = \"Mira K\"\nrole = \"member\"\nemail = \"mira@example.org\"\n",
    );
    write(&setup.root, "specengine.toml", config);
    let hub = setup.start();
    ["mira", "eve"]
        .map(|login| {
            hub.get(login, &format!("{P}/team"))
                .status(200)
                .text()
                .to_owned()
        })
        .to_vec()
}

/// `GET .../proposals/:id/confirm` on a hub over `fixtures/card-press`
/// (docs/features/hub-confirm.md "Data"): a staged approve and a staged reject,
/// read by the owner; each a 200, each one document.
fn confirm_reads() -> Vec<String> {
    let setup = Setup::new("daemon-keys-confirm", "card-press");
    let mut config = read_text(&setup.root, "specengine.toml");
    config.push_str("\n[team.ann]\nrole = \"owner\"\nemail = \"ann@example.org\"\n");
    write(&setup.root, "specengine.toml", config);
    setup
        .scratch
        .git()
        .run(&setup.root, &["commit", "-qam", "the team"]);
    let update = propose_update(
        &setup.home,
        &setup.cwd,
        &setup.root,
        "SHT-FRONT-HEAD",
        "## The masthead {#SHT-FRONT-HEAD}\n\nThe masthead changes with the season.\n",
    );
    let asked = ask(
        &setup.home,
        &setup.root,
        &["SHT-BACK"],
        "Does the tide table keep its rule?",
    );
    let hub = setup.start();
    for (id, fields) in [
        (&update, serde_json::json!({"decision": "approve"})),
        (
            &asked,
            serde_json::json!({"decision": "reject", "reason": "Asked before."}),
        ),
    ] {
        let mut body = fields;
        body["updated_at"] = hub.proposal(id)["updated_at"].clone();
        hub.post("ann", &format!("proposals/{id}/decision"), &body)
            .status(200);
    }
    [update, asked]
        .map(|id| {
            hub.get("ann", &format!("{P}/proposals/{id}/confirm"))
                .status(200)
                .text()
                .to_owned()
        })
        .to_vec()
}

/// `GET .../sync` on a hub with `--push` (docs/features/hub-git.md "Data") over
/// a checkout of `fixtures/card-press` tracking a bare repository in the
/// scratch: once its start's sync has ended `ok`, then, the upstream unset, once
/// a second hub's look has stopped; each a 200, each one document.
fn hub_syncs() -> Vec<String> {
    let setup = Setup::new("daemon-keys-sync", "card-press");
    let git = setup.scratch.git();
    let bare = setup.scratch.dir("origin.git");
    git.run(
        &bare,
        &[
            "init",
            "-q",
            "--bare",
            "--template=",
            "--initial-branch=main",
        ],
    );
    git.quiet(&bare);
    git.run(&bare, &["config", "receive.autogc", "false"]);
    let path = bare.to_str().expect("UTF-8 path");
    git.run(&setup.root, &["remote", "add", "origin", path]);
    git.run(&setup.root, &["push", "-q", "-u", "origin", "main"]);
    let mut documents = Vec::new();
    for (upstream, state) in [(true, "ok"), (false, "stopped")] {
        if !upstream {
            git.run(&setup.root, &["branch", "--unset-upstream"]);
        }
        let mut args = hub_args(&[&setup.root], ORIGIN);
        args.extend(["--push", "--push-deadline", "3"].map(OsStr::new));
        let server = Server::start(&setup.home, &setup.cwd, &args);
        let started = Instant::now();
        let text = loop {
            let reply = through(
                &server,
                "GET",
                &format!("{P}/sync"),
                &Proxied::fetch("mira"),
                b"",
            );
            assert_eq!(reply.status, 200, "GET sync: {}", reply.text());
            if !reply.json()["at"].is_null() {
                break reply.text().to_owned();
            }
            assert!(
                started.elapsed() < Duration::from_secs(60),
                "no sync ended within 60 s: {}\n{}",
                reply.text(),
                server.stderr()
            );
            std::thread::sleep(Duration::from_millis(100));
        };
        let document: serde_json::Value = serde_json::from_str(&text).expect("JSON");
        assert_eq!(document["state"], state, "{text}");
        documents.push(text);
    }
    documents
}

/// `GET .../workspaces` on a local daemon over git copies of
/// `fixtures/card-press` and `fixtures/spec-a` (docs/features/workspaces.md
/// "Data"): the configured document and the implicit one, each a 200. Since
/// docs/features/departments.md (DP-4) `fixtures/studio-lamp` too: its
/// direction's `root` null and `kinds` a list, so a direction holds the same
/// keys as a rooted module.
fn workspace_documents() -> Vec<String> {
    let scratch = Scratch::new("daemon-keys-workspaces");
    let press = scratch.repo("card-press", "press", "main");
    let a = scratch.repo("spec-a", "a", "main");
    let lamp = scratch.repo("studio-lamp", "lamp", "main");
    let home = scratch.home("h");
    let cwd = scratch.dir("cwd");
    let server = Server::serve(&home, &cwd, &[&press, &a, &lamp]);
    ["card-press", "lantern-keep", "studio-lamp"]
        .map(|slug| {
            server
                .get(&format!("/api/projects/{slug}/workspaces"))
                .status(200)
                .text()
                .to_owned()
        })
        .to_vec()
}

/// docs/features/delivery-analytics.md DA-11: `GET .../delivery?as_of=
/// 2026-11-20` over the spec's scenario on a daemon of its own, its body
/// raw (the keys' order kept); with `timeline=true`
/// (docs/features/delivery-timeline.md DT6), so the timeline's sets are
/// read from it too.
fn delivery_document() -> String {
    let scene = delivery_scene::Scene::scenario("daemon-keys");
    let server = Server::serve(&scene.home, &scene.root, &[&scene.root]);
    server
        .get(&format!(
            "/api/projects/{}/delivery?as_of={}&timeline=true",
            delivery_scene::SLUG,
            delivery_scene::AS_OF
        ))
        .status(200)
        .text()
        .to_owned()
}

/// docs/features/direction-catalog.md DC-9: `GET .../catalog?kinds=scene`
/// over the copy on a daemon of its own, its body raw (the keys' order
/// kept).
fn catalog_document() -> String {
    let pinned = catalog_scene::Lamp::pinned("daemon-keys");
    let copy = &pinned.copy;
    let server = Server::serve(&copy.home, &copy.root, &[&copy.root]);
    server
        .get(&format!(
            "/api/projects/{}/catalog?kinds=scene",
            catalog_scene::SLUG
        ))
        .status(200)
        .text()
        .to_owned()
}

/// docs/features/department-overview.md DO10: `GET .../cards/counts` over
/// the spec's scenario on a daemon of its own, its body raw (the keys' order
/// kept).
fn counts_document() -> String {
    let scene = counts_scene::Scene::scenario("daemon-keys");
    let server = Server::serve(&scene.home, &scene.root, &[&scene.root]);
    server
        .get(&format!(
            "/api/projects/{}/cards/counts",
            counts_scene::SLUG
        ))
        .status(200)
        .text()
        .to_owned()
}

/// docs/features/collision-pairs.md PP8: `GET …/proposals/PR-0001` over a
/// git copy of `fixtures/spec-a` holding the spec's example (a two-target
/// `contradicts` discrepancy, its hit DEC-0023 named) on a daemon of its
/// own, its body raw (the keys' order kept).
fn pair_review() -> String {
    let scratch = Scratch::new("daemon-keys-pair");
    let a = scratch.repo("spec-a", "a", "main");
    let home = scratch.home("h");
    let cwd = scratch.dir("cwd");
    let input = serde_json::json!({
        "node_ids": ["RULE-SPRINT-COST", "RULE-STAM-REGEN"], "gap_type": "contradicts",
        "severity": "normal",
        "summary": "Sprint cost and regeneration disagree on when stamina refills",
        "evidence": [
            {"file": "docs/spec/movement/sprint.md", "lines": "18-20",
                "observed": "Sprinting pauses regeneration",
                "documented": "Cost is drained per second"},
            {"file": "docs/spec/movement/stamina.md", "lines": "21-23",
                "observed": "Regeneration never pauses", "documented": "Refill starts after 1.5 s"},
            {"file": "src/stamina.rs", "qpath": "stamina::regen", "lines": "40-52",
                "observed": "regen runs during sprint", "documented": "a pause is specified"}],
        "options": [{"label": "Pause while sprinting", "effect": "Sprint drains faster",
                "price": "Regeneration rewritten"},
            {"label": "Never pause", "effect": "Sprint lasts longer",
                "price": "Sprint cost rewritten"}],
        "recommendation": 0, "distinct_from": ["DEC-0023"]
    })
    .to_string();
    let run = run_product(
        &spec_bin(),
        &home,
        &a,
        &[
            "--root",
            a.to_str().unwrap(),
            "propose",
            "discrepancy",
            "--input",
            "-",
            "--author-role",
            "developer",
        ],
        input.as_bytes(),
    );
    run.code(0);
    assert_eq!(run.stdout.lines().next(), Some("PR-0001"), "{}", run.show());
    let server = Server::serve(&home, &cwd, &[&a]);
    server
        .get("/api/projects/lantern-keep/proposals/PR-0001")
        .status(200)
        .text()
        .to_owned()
}

/// The raw late row of `id` in a delivery body.
fn delivery_late(body: &str, id: &str) -> String {
    raw_items(body, "late")
        .into_iter()
        .find(|row| row.starts_with(&format!("{{\"id\":\"{id}\"")))
        .unwrap_or_else(|| panic!("no late row {id}: {body}"))
}

/// docs/features/scope-rings.md SR4: `GET .../rings` over a git copy of A
/// with "Data"'s config and a card on MEC-STAMINA, on a daemon of its own,
/// its body raw (the keys' order kept).
fn rings_document() -> String {
    let scratch = Scratch::new("daemon-keys-rings");
    let root = scratch.repo("spec-a", "a", "main");
    let home = scratch.home("h");
    let cwd = scratch.dir("cwd");
    let config = read_text(&root, "specengine.toml");
    write(
        &root,
        "specengine.toml",
        format!(
            "{config}\n[[map.ring]]\ntitle = \"Movement\"\nroot  = \"DOM-MOVEMENT\"\nkinds = [\"mechanic\"]\n\n[[map.ring]]\ntitle = \"Rules\"\nkinds = [\"rule\"]\n"
        ),
    );
    let root_text = root.to_str().expect("UTF-8 root");
    let run = spec(
        &home,
        &cwd,
        &[
            "--root",
            root_text,
            "card",
            "new",
            "--title",
            "Tune the stamina",
            "--target",
            "MEC-STAMINA",
        ],
    );
    assert_eq!(run.code, 0, "{}", run.show());
    let server = Server::serve(&home, &cwd, &[&root]);
    server
        .get("/api/projects/lantern-keep/rings")
        .status(200)
        .text()
        .to_owned()
}

/// docs/features/corpus-map.md CM3: `GET .../map` over a git copy of A
/// holding CM2's ghost (MEC-GONE, from MEC-SPRINT and MEC-STAMINA), on a
/// daemon of its own, its body raw (the keys' order kept).
fn map_document() -> String {
    let scratch = Scratch::new("daemon-keys-map");
    let root = scratch.repo("spec-a", "a", "main");
    let home = scratch.home("h");
    let cwd = scratch.dir("cwd");
    for (path, from, to) in [
        (
            "docs/spec/movement/sprint.md",
            "depends_on: [MEC-STAMINA]",
            "depends_on: [MEC-STAMINA, MEC-GONE]",
        ),
        (
            "docs/spec/movement/stamina.md",
            "\n## Regeneration {#RULE-STAM-REGEN}",
            "\nOnce paired with [[MEC-GONE]].\n\n## Regeneration {#RULE-STAM-REGEN}",
        ),
    ] {
        let text = read_text(&root, path);
        assert_eq!(text.matches(from).count(), 1, "{path}");
        write(&root, path, text.replacen(from, to, 1));
    }
    let server = Server::serve(&home, &cwd, &[&root]);
    server
        .get("/api/projects/lantern-keep/map")
        .status(200)
        .text()
        .to_owned()
}

/// docs/features/hub-auto.md HA7: a hub over a git copy of
/// `fixtures/auto-mini` (`rules/hub.toml`, `[team]` `ann` the sole owner),
/// `ann`'s update raised over `/mcp` and applied by the rule; `GET
/// .../proposals/<id>`'s body raw.
fn delegated_review() -> String {
    use common::mcp_http::Session;
    let scratch = Scratch::new("daemon-keys-delegated");
    let root = scratch.repo("auto-mini", "a", "main");
    let home = scratch.home("h");
    let cwd = scratch.dir("cwd");
    let git = scratch.git();
    git.run(&root, &["config", "user.name", "Owner"]);
    git.run(&root, &["config", "user.email", "owner@example.invalid"]);
    let config = read_text(&root, "specengine.toml");
    let rule = read_text(
        &repository_root().join("fixtures/auto-mini/rules"),
        "hub.toml",
    );
    write(
        &root,
        "specengine.toml",
        format!(
            "{}\n\n{rule}\n[team.ann]\nrole  = \"owner\"\nemail = \"ann@example.org\"\n",
            config.trim_end()
        ),
    );
    git.run(&root, &["commit", "-qam", "the rule and the team"]);
    let server = Server::start(&home, &cwd, &hub_args(&[&root], ORIGIN));
    let mut ann = Session::open(server.port, "auto-mini", "ann");
    let node = ann.call("get_node", serde_json::json!({"id": "R-02"}));
    let node = &node["result"]["structuredContent"]["nodes"][0];
    let raised = ann.call(
        "propose_change",
        serde_json::json!({"kind": "update", "target": "R-02", "base": node["span_hash"],
            "text": node["text"].as_str().unwrap().replacen("five seconds", "six seconds", 1),
            "rationale": "Six.", "author_role": "drafter"}),
    );
    let id = raised["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("stored: {raised}"))
        .to_owned();
    // The barrier: `ann`'s next call runs after the apply in her line.
    let _ = ann.call("get_tree", serde_json::json!({}));
    let path = format!("/api/projects/auto-mini/proposals/{id}");
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let body = through(&server, "GET", &path, &Proxied::fetch("ann"), b"")
            .text()
            .to_owned();
        if body.contains("\"delegated\":{") || Instant::now() > deadline {
            return body;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// docs/features/doc-library.md DL2: `GET .../library?archive=true` over
/// the scene at C2 (DEC-0023 newer than stamina, so a decision's `newer` is
/// `true` and another's `false`) on a daemon of its own, its body raw (the
/// keys' order kept).
fn library_document() -> String {
    let scene = library_scene::Scene::new("daemon-keys-library");
    scene.c2();
    let cwd = scene.dir("cwd");
    let server = Server::serve(&scene.home, &cwd, &[&scene.root]);
    server
        .get(&format!(
            "/api/projects/{}/library?archive=true",
            library_scene::SLUG
        ))
        .status(200)
        .text()
        .to_owned()
}

/// docs/features/department-practices.md DP14: `GET
/// .../cards/C-0001?practices=true` and `GET .../proposals/PR-0001` over the
/// spec's scene on a daemon of its own: the card (two practices, one
/// citation) and the review document (one citation), raw.
fn practices_documents() -> (String, String) {
    let scene = practices_scene::Scene::new("daemon-keys-practices");
    let proposal = scene.propose_cited();
    let cwd = scene.dir("cwd");
    let server = Server::serve(&scene.home, &cwd, &[&scene.root]);
    let base = format!("/api/projects/{}", practices_scene::SLUG);
    let card = server
        .get(&format!("{base}/cards/C-0001?practices=true"))
        .status(200)
        .text()
        .to_owned();
    let review = server
        .get(&format!("{base}/proposals/{proposal}"))
        .status(200)
        .text()
        .to_owned();
    (card, review)
}

/// docs/features/specengine-guide.md GU6: `GET /api/guide`, every topic's
/// page and every rule of `proposals`, raw, from a daemon of its own over a
/// git copy of spec-a: (the index, the pages, the rule reads).
fn guide_documents() -> (String, Vec<String>, Vec<String>) {
    let scratch = Scratch::new("daemon-keys-guide");
    let root = scratch.repo("spec-a", "a", "main");
    let home = scratch.home("h");
    let cwd = scratch.dir("cwd");
    let server = Server::serve(&home, &cwd, &[&root]);
    let index = server.get("/api/guide").status(200).text().to_owned();
    let topics: Vec<String> = raw_items(&index, "topics")
        .iter()
        .map(|entry| {
            serde_json::from_str::<serde_json::Value>(entry).expect("JSON")["topic"]
                .as_str()
                .expect("a topic")
                .to_owned()
        })
        .collect();
    let pages: Vec<String> = topics
        .iter()
        .map(|topic| {
            server
                .get(&format!("/api/guide/{topic}"))
                .status(200)
                .text()
                .to_owned()
        })
        .collect();
    let proposals = &pages[topics
        .iter()
        .position(|topic| topic == "proposals")
        .expect("the proposals topic")];
    let rules: Vec<String> = raw_items(proposals, "rules")
        .iter()
        .map(|rule| {
            let id = serde_json::from_str::<serde_json::Value>(rule).expect("JSON")["id"]
                .as_str()
                .expect("an ID")
                .to_owned();
            server
                .get(&format!("/api/guide/proposals%23{id}"))
                .status(200)
                .text()
                .to_owned()
        })
        .collect();
    (index, pages, rules)
}

/// docs/features/comments.md "HTTP": a local daemon over a git copy of
/// spec-a: card `C-0001`, `CM-0001` mentioning `lev` and raised into a
/// question, `CM-0002` its reply, `CM-0003` deleted, a node comment
/// mentioning `lev`; `GET .../comments?on=C-0001` and `GET
/// .../mentions?login=lev`, raw: (the list, the mentions).
fn comment_documents() -> (String, String) {
    let scratch = Scratch::new("daemon-keys-comments");
    let root = scratch.repo("spec-a", "a", "main");
    let home = scratch.home("h");
    let cwd = scratch.dir("cwd");
    let server = Server::serve(&home, &cwd, &[&root]);
    let project = "/api/projects/lantern-keep";
    let post = |path: &str, body: serde_json::Value| {
        let reply = server.stage(&format!("{project}/{path}"), &body.to_string());
        assert_eq!(reply.status, 200, "{path}: {}", reply.text());
    };
    post(
        "cards",
        serde_json::json!({"title": "Write the sprint foreword", "target": ["MEC-SPRINT"]}),
    );
    post(
        "comments",
        serde_json::json!({"on": "C-0001", "body": "Keep the rail at 1.2 m? @lev knows."}),
    );
    post(
        "comments",
        serde_json::json!({"on": "C-0001", "body": "MEC-SPRINT says 1.1 m.",
            "reply_to": "CM-0001"}),
    );
    post(
        "comments",
        serde_json::json!({"on": "C-0001", "body": "Deleted soon."}),
    );
    let removed = server.unstage(&format!("{project}/comments/CM-0003"));
    assert_eq!(removed.status, 200, "{}", removed.text());
    post(
        "comments",
        serde_json::json!({"on": "RULE-SPRINT-COST", "body": "@lev: is twelve slow?"}),
    );
    post(
        "comments/CM-0001/items",
        serde_json::json!({"kind": "question", "node_ids": ["MEC-SPRINT"],
            "text": "Is the rail 1.2 m?", "working_answer": "Yes: as built.",
            "price_of_other": "Every ledge is moved."}),
    );
    let list = server
        .get(&format!("{project}/comments?on=C-0001"))
        .status(200)
        .text()
        .to_owned();
    let mentions = server
        .get(&format!("{project}/mentions?login=lev"))
        .status(200)
        .text()
        .to_owned();
    (list, mentions)
}

/// docs/features/work-references.md "Documents": a local daemon over a git
/// copy of spec-a, a card, a link, an image with its agent copy, a sound
/// deleted: `GET .../references?on=C-0001` and each `PUT .../blobs`
/// answer, raw.
fn reference_documents() -> (String, Vec<String>) {
    let scratch = Scratch::new("daemon-keys-references");
    let root = scratch.repo("spec-a", "a", "main");
    // docs/canon/work-references-promotion-surfaces.md "Documents and text": two entries
    // in MEC-SPRINT's `references:`, so the list on its card carries
    // `in_spec` rows.
    let sprint = "docs/spec/movement/sprint.md";
    let text = fs::read_to_string(root.join(sprint)).expect("sprint");
    let text = text.replacen(
        "links:\n",
        "references:\n  - \"media/sprint.png | the runner's lean\"\n  - \"media/steps.wav\"\nlinks:\n",
        1,
    );
    assert!(text.contains("references:"), "premise: {text}");
    fs::write(root.join(sprint), text).expect("sprint");
    scratch
        .git()
        .run(&root, &["commit", "-qam", "Two entries."]);
    let home = scratch.home("h");
    let cwd = scratch.dir("cwd");
    let server = Server::serve(&home, &cwd, &[&root]);
    let project = "/api/projects/lantern-keep";
    let own = format!("http://127.0.0.1:{}", server.port);
    let post = |path: &str, body: serde_json::Value| -> serde_json::Value {
        let reply = server.stage(&format!("{project}/{path}"), &body.to_string());
        assert_eq!(reply.status, 200, "{path}: {}", reply.text());
        reply.json()
    };
    let put = |bytes: &[u8]| -> String {
        let reply = server.send(
            "PUT",
            &format!("{project}/blobs"),
            &[
                ("Sec-Fetch-Site", "same-origin"),
                ("Origin", own.as_str()),
                ("Content-Type", "application/octet-stream"),
            ],
            bytes,
        );
        assert_eq!(reply.status, 200, "PUT: {}", reply.text());
        reply.text().to_owned()
    };
    let b3 = |stored: &str| -> String {
        serde_json::from_str::<serde_json::Value>(stored).expect("JSON")["b3"]
            .as_str()
            .expect("a b3")
            .to_owned()
    };
    post(
        "cards",
        serde_json::json!({"title": "Write the sprint foreword", "target": ["MEC-SPRINT"]}),
    );
    post(
        "references",
        serde_json::json!({"on": "C-0001", "url": "https://example.org/board", "title": "Moodboard"}),
    );
    let fixtures = repository_root().join("fixtures/blob-types");
    let image = put(&fs::read(fixtures.join("harbour.png")).expect("png"));
    let copy = put(&refs_common::png(1568, 1176, 0x5A, None));
    let sound = put(&fs::read(fixtures.join("sound.wav")).expect("wav"));
    post(
        "references",
        serde_json::json!({"on": "C-0001", "b3": b3(&image), "agent_b3": b3(&copy),
            "name": "harbour.png", "title": "Harbour at dusk",
            "matters": "the light on the water"}),
    );
    let gone = post(
        "references",
        serde_json::json!({"on": "C-0001", "b3": b3(&sound), "name": "hum.wav",
            "matters": "the hum"}),
    );
    let removed = server.unstage(&format!(
        "{project}/references/{}",
        gone["id"].as_str().expect("an ID")
    ));
    assert_eq!(removed.status, 200, "{}", removed.text());
    let list = server
        .get(&format!("{project}/references?on=C-0001"))
        .status(200)
        .text()
        .to_owned();
    (list, vec![image, copy, sound])
}

/// docs/features/auto-feed.md FD3: `GET .../feed?since=0&needs_me=1` over a
/// git copy of `fixtures/auto-mini` with `rules/on.toml` committed, on a
/// daemon of its own, every `needs_me` list holding a row; its body raw
/// (the keys' order kept).
fn feed_document() -> String {
    let scratch = Scratch::new("daemon-keys-feed");
    let root = scratch.repo("auto-mini", "a", "main");
    let home = scratch.home("h");
    let cwd = scratch.dir("cwd");
    let git = scratch.git();
    git.run(&root, &["config", "user.name", "Owner"]);
    git.run(&root, &["config", "user.email", "owner@example.org"]);
    let config = read_text(&root, "specengine.toml");
    let rule = read_text(
        &repository_root().join("fixtures/auto-mini/rules"),
        "on.toml",
    );
    write(
        &root,
        "specengine.toml",
        format!("{}\n\n{rule}", config.trim_end()),
    );
    git.run(&root, &["commit", "-q", "-am", "the rule"]);
    let plan = scratch.join("plan.md");
    fs::write(&plan, "1. Do it.\n").unwrap();
    let plan = plan.to_str().unwrap().to_owned();
    let ok = |dir: &std::path::Path, args: &[&str]| {
        let run = spec(&home, dir, args);
        assert_eq!(run.code, 0, "{args:?}: {}", run.show());
        run
    };
    for (task, title) in [("T-0001", "Held"), ("T-0002", "Done"), ("T-0003", "Failed")] {
        ok(&root, &["task", "new", "--nodes", "R-02", "--title", title]);
        ok(&root, &["task", "plan", task, "--plan-file", &plan]);
    }
    let env = specengine_cli::Env {
        cwd: root.clone(),
        home: Some(home.clone().into_os_string()),
        xdg_data_home: None,
    };
    let started = specengine_cli::auto_start(
        &env,
        &specengine_cli::Globals::default(),
        &specengine_cli::AutoStartRequest {
            tasks: vec!["T-0001".into(), "T-0002".into(), "T-0003".into()],
            lines: None,
            until: None,
            now: "2026-11-15T00:00:00Z".to_owned(),
            git: specengine_cli::GitEnv::new(root.as_path(), common::product_env(&home)),
        },
        &mut |_, _| true,
    )
    .expect("the pack starts");
    assert_eq!(started.exit, specengine_cli::Exit::Answered, "{started:?}");
    ok(
        &root,
        &["auto", "hold", "T-0001", "--reason", "agent-error"],
    );
    for (task, outcome) in [("T-0002", "completed"), ("T-0003", "failed")] {
        let wt = scratch.join(&format!("wt-{task}"));
        git.run(
            &root,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                &format!("auto-{task}"),
                wt.to_str().unwrap(),
                "auto",
            ],
        );
        let wt = fs::canonicalize(wt).unwrap();
        let wt_text = wt.to_str().unwrap().to_owned();
        ok(&wt, &["auto", "approve", task, "--root", &wt_text]);
        ok(
            &wt,
            &[
                "task",
                "claim",
                task,
                "--role",
                "developer",
                "--worktree",
                &wt_text,
            ],
        );
        ok(
            &wt,
            &[
                "task",
                "report",
                task,
                "--outcome",
                outcome,
                "--summary",
                "Ran.",
                "--changed",
                "src/lib.rs",
            ],
        );
        if outcome == "completed" {
            ok(&wt, &["task", "complete", task]);
        }
    }
    // An observed gate write: `src/` is the gate's `code`, no task claimed
    // in the main worktree, `[gate] mode = "observe"`.
    let root_text = root.to_str().unwrap().to_owned();
    ok(
        &root,
        &["gate", "--worktree", &root_text, "--path", "src/x.rs"],
    );
    // An open proposal.
    let shown = spec(&home, &root, &["--json", "show", "R-01"]);
    let node = shown.json()["nodes"][0].clone();
    let base = node["span_hash"].as_str().unwrap().to_owned();
    let text = spec(&home, &root, &["show", "R-01"]).stdout;
    let text = text
        .split_once('\n')
        .unwrap()
        .1
        .replacen("three", "four", 1);
    let run = run_product(
        &spec_bin(),
        &home,
        &root,
        &[
            "propose",
            "update",
            "R-01",
            "--base",
            &base,
            "--text-file",
            "-",
            "--rationale",
            "Four.",
        ],
        text.as_bytes(),
    );
    assert_eq!(run.code, 0, "{}", run.show());
    let server = Server::serve(&home, &cwd, &[&root]);
    server
        .get("/api/projects/auto-mini/feed?since=0&needs_me=1")
        .status(200)
        .text()
        .to_owned()
}

fn daemon_key_sets() -> Vec<(&'static str, Vec<String>)> {
    // docs/features/delivery-analytics.md DA-11: C-0001's late row holds
    // one of each reason.
    let delivery = delivery_document();
    let late = delivery_late(&delivery, "C-0001");
    // docs/features/delivery-timeline.md DT6: the scenario's timeline, its
    // markers and rows (a `null` among each one's values).
    let timeline = raw_object(&delivery, "timeline");
    // docs/features/department-overview.md DO10: the scenario's counts; its
    // rows after `flows`, whose each flow holds `columns` of its own.
    let counts = counts_document();
    let counts_rows = counts[counts
        .find("}],\"columns\":[")
        .expect("the rows after flows")
        + 3..]
        .to_owned();
    // docs/features/scope-rings.md SR4: the rings document, its two rings
    // and their six sectors.
    let rings = rings_document();
    let ring_items = raw_items(&rings, "rings");
    assert_eq!(ring_items.len(), 2, "{rings}");
    let ring_sectors: Vec<String> = ring_items
        .iter()
        .flat_map(|ring| raw_items(ring, "sectors"))
        .collect();
    assert_eq!(ring_sectors.len(), 6, "{rings}");
    // docs/features/corpus-map.md CM3: the map, its counts, nodes, edges,
    // parents and its one ghost.
    let map = map_document();
    let map_ghosts = raw_items(&map, "ghosts");
    assert_eq!(map_ghosts.len(), 1, "{map}");
    // docs/features/hub-auto.md HA7: a delegated row's review, its mark.
    let delegated = delegated_review();
    let delegated_mark = raw_object(&delegated, "delegated");
    // docs/features/auto-feed.md FD3: the feed, its entries, its needs-me
    // lists, each holding a row.
    let feed = feed_document();
    let feed_needs = raw_object(&feed, "needs_me");
    let feed_rows = |list: &str| {
        let rows = raw_items(&feed_needs, list);
        assert!(!rows.is_empty(), "no {list} row: {feed}");
        rows
    };
    // docs/features/doc-library.md DL2: the library, its counts, its 15
    // rows, their three decisions and every last change of both.
    let library = library_document();
    let library_rows = raw_items(&library, "rows");
    assert_eq!(library_rows.len(), 15, "{library}");
    let library_decisions: Vec<String> = library_rows
        .iter()
        .flat_map(|row| raw_items(row, "decisions"))
        .collect();
    assert_eq!(library_decisions.len(), 3, "{library}");
    // docs/features/department-practices.md DP14: a card's practices and
    // citations, and a review document's citations.
    let (practices_card, practices_review) = practices_documents();
    let card_practices = raw_items(&practices_card, "practices");
    assert_eq!(card_practices.len(), 2, "{practices_card}");
    let mut citations = raw_items(&practices_card, "cited");
    assert_eq!(citations.len(), 1, "{practices_card}");
    let review_citations = raw_items(&practices_review, "cited");
    assert_eq!(review_citations.len(), 1, "{practices_review}");
    citations.extend(review_citations);
    // docs/features/specengine-guide.md GU6: the index, its ten topics,
    // the ten pages, every page's rules and every rule read's `rule`.
    // docs/features/comments.md "HTTP": the thread, its comments (a
    // tombstone among them), their targets and items, and the mentions.
    let (comment_list, mention_list) = comment_documents();
    let thread = raw_items(&comment_list, "comments");
    assert_eq!(thread.len(), 3, "{comment_list}");
    let comment_on: Vec<String> = thread.iter().map(|item| raw_object(item, "on")).collect();
    let comment_deleted: Vec<String> = thread
        .iter()
        .filter(|item| !item.contains("\"deleted\":null"))
        .map(|item| raw_object(item, "deleted"))
        .collect();
    assert_eq!(comment_deleted.len(), 1, "{comment_list}");
    let comment_items: Vec<String> = thread
        .iter()
        .flat_map(|item| raw_items(item, "items"))
        .collect();
    assert_eq!(comment_items.len(), 1, "{comment_list}");
    // docs/features/work-references.md "Documents": the list, its three
    // references (a link, a file, a tombstone), the file's facts, the
    // tombstone's `deleted`, and the three PUTs' answers.
    let (reference_list, blobs_stored) = reference_documents();
    let references = raw_items(&reference_list, "references");
    assert_eq!(references.len(), 3, "{reference_list}");
    let reference_meta: Vec<String> = references
        .iter()
        .filter(|item| !item.contains("\"meta\":null"))
        .map(|item| raw_object(item, "meta"))
        .collect();
    assert_eq!(reference_meta.len(), 1, "{reference_list}");
    let reference_deleted: Vec<String> = references
        .iter()
        .filter(|item| !item.contains("\"deleted\":null"))
        .map(|item| raw_object(item, "deleted"))
        .collect();
    assert_eq!(reference_deleted.len(), 1, "{reference_list}");
    // docs/canon/work-references-promotion-surfaces.md "Documents and text": the list's
    // two `in_spec` rows.
    let in_spec = raw_items(&reference_list, "in_spec");
    assert_eq!(in_spec.len(), 2, "{reference_list}");
    let (guide_index, guide_pages, guide_rule_reads) = guide_documents();
    let guide_topics = raw_items(&guide_index, "topics");
    assert_eq!(guide_topics.len(), 10, "{guide_index}");
    let mut guide_rules: Vec<String> = guide_pages
        .iter()
        .flat_map(|page| raw_items(page, "rules"))
        .collect();
    guide_rules.extend(guide_rule_reads.iter().map(|read| raw_object(read, "rule")));
    assert!(!guide_rule_reads.is_empty(), "proposals holds rules");
    let library_changes: Vec<String> = library_rows
        .iter()
        .chain(&library_decisions)
        .map(|item| raw_object(item, "last_change"))
        .collect();
    // docs/features/direction-catalog.md DC-9: both rows hold a last change.
    let catalog = catalog_document();
    // docs/features/collision-pairs.md PP8: the example's review, its pair
    // and the pair's two sides.
    let paired = pair_review();
    let pair = raw_object(&paired, "pair");
    let pair_sides = vec![raw_object(&pair, "left"), raw_object(&pair, "right")];
    let catalog_rows = raw_items(&catalog, "rows");
    let catalog_changes: Vec<String> = catalog_rows
        .iter()
        .map(|row| raw_object(row, "last_change"))
        .collect();
    let scratch = Scratch::new("daemon-keys");
    let a = scratch.repo("spec-a", "a", "main");
    let home = scratch.home("h");
    let cwd = scratch.dir("cwd");
    let question = ask(
        &home,
        &a,
        &["MEC-SPRINT", "EDGE-STAM-ZERO"],
        "Does a sprint end at zero?",
    );
    let update = propose_update(
        &home,
        &cwd,
        &a,
        "EDGE-STAM-ZERO",
        "## Depletion {#EDGE-STAM-ZERO}\n- Stamina reaches 0: `Exhausted` after 0.2 s.\n",
    );
    let input = serde_json::json!({
        "node_ids": ["MEC-SPRINT"], "summary": "Walking drains stamina in the build.",
        "gap_type": "contradicts", "severity": "high",
        "evidence": [{"file": "src/stamina.rs", "qpath": "stamina::drain", "lines": "3-9",
            "observed": "drains while walking", "documented": "only while sprinting"}],
        "options": [{"label": "code", "effect": "fix the code", "price": "1 item"},
            {"label": "spec", "effect": "allow walking", "price": "a rebalance"}],
        "recommendation": 0
    })
    .to_string();
    let run = run_product(
        &spec_bin(),
        &home,
        &a,
        &[
            "--root",
            a.to_str().unwrap(),
            "propose",
            "discrepancy",
            "--input",
            "-",
        ],
        input.as_bytes(),
    );
    run.code(0);
    let report = run.stdout.lines().next().unwrap().to_owned();
    // kind-interpretation: an interpretation of RULE-STAM-REGEN carrying
    // DEC-0023 (its review's `interpretation` an object).
    let interpretation = interpret(&home, &cwd, &a);

    // The check corpora (ui-live): A observed, with debt and a stale
    // entry; A that cannot be checked.
    let observed = check_copy(&scratch, "observed", "lk-observed", |root| {
        let config = fs::read_to_string(root.join("specengine.toml")).expect("config");
        fs::write(
            root.join("specengine.toml"),
            format!("{config}\n[check]\nmode = \"observe\"\n"),
        )
        .expect("config");
        let game = fs::read_to_string(root.join("docs/spec/game.md")).expect("game.md");
        fs::write(
            root.join("docs/spec/game.md"),
            format!("{game}\n## Look {{#{LOOKALIKE}}}\n\nA look-alike section ID.\n"),
        )
        .expect("game.md");
        fs::write(
            root.join(".spec-debt.toml"),
            format!(
                "[[debt]]\ncode = \"homoglyph\"\npath = \"docs/spec/game.md\"\n\
                 subject = \"{LOOKALIKE}\"\nreason = \"kept for the importer\"\n\
                 expires = \"2999-01-01\"\n\n\
                 [[debt]]\ncode = \"unknown-key\"\npath = \"docs/features/stamina-tuning.md\"\n\
                 subject = \"playtest\"\nreason = \"kept for the playtest\"\n\
                 expires = \"2998-06-30\"\n\n\
                 [[debt]]\ncode = \"ref-dangling\"\npath = \"docs/none.md\"\n\
                 subject = \"X-9\"\nreason = \"the file is gone\"\nexpires = \"2997-03-15\"\n"
            ),
        )
        .expect("baseline");
    });
    let cannot = check_copy(&scratch, "cannot", "lk-cannot", |root| {
        fs::write(root.join(".spec-debt.toml"), "this is [ not toml\n").expect("baseline");
    });
    // health-left: A holding amendments written in.
    let amended = check_copy(&scratch, "amended", "lk-amended", |root| {
        for (path, text) in AMENDMENTS {
            fs::write(root.join(path), text).expect("an amendment");
        }
    });

    // drift-queue: fixtures/code-a with its golden lock committed, `CAP`
    // edited and committed, its drift raised (a drift item's review has a
    // `drift` object).
    let code = drift_repo(&scratch, &home);

    // health-code: fixtures/code-a served as `code-health`, rows 4-5
    // measured with every nested object.
    let health_code = health_code_repo(&scratch, &home);

    // flow-read: the planted corpus, served as its own slug.
    let flow_gaps = scratch.repo("flow-gaps", "flow-gaps", "main");

    // board-ui: the print shop, served as its own slug.
    let press = scratch.repo("card-press", "card-press", "main");

    // trace-views: the almanac, the corpus that sets a lane.
    let almanac = scratch.repo("trace-almanac", "trace-almanac", "main");

    let server = Server::serve(
        &home,
        &cwd,
        &[
            &a,
            &observed,
            &cannot,
            &amended,
            &code.0,
            &health_code,
            &flow_gaps,
            &press,
            &almanac,
        ],
    );
    let p = "/api/projects/lantern-keep";
    // decision-staging: each proposal staged, as a same-origin page stages,
    // before the inbox and the reviews are read.
    for (id, fields) in [
        (&update, "\"decision\":\"approve\""),
        (
            &report,
            "\"decision\":\"approve\",\"option\":1,\"note\":\"keep the cap\"",
        ),
        (
            &question,
            "\"decision\":\"reject\",\"reason\":\"asked before\"",
        ),
    ] {
        let read = server
            .get(&format!("{p}/proposals/{id}"))
            .status(200)
            .json();
        let updated_at = read["updated_at"].as_str().expect("updated_at");
        server
            .stage(
                &format!("{p}/proposals/{id}/decision"),
                &format!("{{{fields},\"updated_at\":\"{updated_at}\"}}"),
            )
            .status(200);
    }
    let projects = server.get("/api/projects").status(200).text().to_owned();
    let identity = server.get("/api/identity").status(200).text().to_owned();
    let teams = team_rows();
    let confirms = confirm_reads();
    let syncs = hub_syncs();
    let workspace_docs = workspace_documents();
    let workspace_items: Vec<String> = workspace_docs
        .iter()
        .flat_map(|doc| raw_items(doc, "workspaces"))
        .collect();
    let workspace_modules: Vec<String> = workspace_docs
        .iter()
        .flat_map(|doc| raw_items(doc, "modules"))
        .collect();
    let inbox = server
        .get(&format!("{p}/inbox"))
        .status(200)
        .text()
        .to_owned();
    let reviews: Vec<String> = [&question, &update, &report]
        .iter()
        .map(|id| {
            server
                .get(&format!("{p}/proposals/{id}"))
                .status(200)
                .text()
                .to_owned()
        })
        .collect();
    let interpretations = vec![
        server
            .get(&format!("{p}/proposals/{interpretation}"))
            .status(200)
            .text()
            .to_owned(),
    ];
    let drift_reviews: Vec<String> = code
        .1
        .iter()
        .map(|id| {
            server
                .get(&format!("/api/projects/code-a/proposals/{id}"))
                .status(200)
                .text()
                .to_owned()
        })
        .collect();
    // rev-discipline: the entries of the reviews whose `revisions` is an
    // array (the update's and the interpretation's; the question's and the
    // discrepancy's are `null`).
    let revision_rows: Vec<String> = [&reviews[1], &interpretations[0]]
        .iter()
        .flat_map(|text| raw_items(text, "revisions"))
        .collect();
    assert_eq!(revision_rows.len(), 2, "one entry each: {revision_rows:?}");
    let nodes: Vec<String> = ["MEC-STAMINA", "NOPE-1"]
        .iter()
        .map(|reference| {
            server
                .get(&format!("{p}/nodes/{reference}"))
                .text()
                .to_owned()
        })
        .collect();
    // docs/features/usage-orphans.md UO9: MEC-STAMINA with its links block.
    let linked = vec![
        server
            .get(&format!("{p}/nodes/MEC-STAMINA?with=links"))
            .status(200)
            .text()
            .to_owned(),
    ];
    let search = server
        .get(&format!("{p}/search?query=stamina"))
        .status(200)
        .text()
        .to_owned();
    let bundles: Vec<String> = ["MEC-STAMINA", "NOPE-1"]
        .iter()
        .map(|reference| {
            server
                .get(&format!("{p}/bundle?node_ids={reference}"))
                .text()
                .to_owned()
        })
        .collect();
    let graphs: Vec<String> = [
        "ref=MEC-SPRINT",
        "ref=MEC-STAMINA&impact=true&depth=2",
        "ref=NOPE-1",
    ]
    .iter()
    .map(|query| server.get(&format!("{p}/graph?{query}")).text().to_owned())
    .collect();
    let checks: Vec<String> = ["lantern-keep", "lk-observed", "lk-cannot"]
        .iter()
        .map(|slug| {
            server
                .get(&format!("/api/projects/{slug}/check"))
                .status(200)
                .text()
                .to_owned()
        })
        .collect();
    // health-left: the amended copy's unapplied amendments, and A's none;
    // health-code: code-health's rows 4-5.
    let healths: Vec<String> = ["lk-amended", "lantern-keep", "code-health"]
        .iter()
        .map(|slug| {
            server
                .get(&format!("/api/projects/{slug}/health"))
                .status(200)
                .text()
                .to_owned()
        })
        .collect();
    // bundle-bindings: code-health's task, its package's binding rows.
    let code_package = vec![
        server
            .get("/api/projects/code-health/tasks/T-0001")
            .status(200)
            .text()
            .to_owned(),
    ];
    // ui-node-bindings: the Bindings tab's read, code-health's GOAL-01
    // with its rows and its `[[tested]]` entry.
    let bound_view = vec![
        server
            .get("/api/projects/code-health/nodes/GOAL-01?with=bindings")
            .status(200)
            .text()
            .to_owned(),
    ];
    // node-history (NH12): A's MEC-STAMINA with its history, the commit
    // that made the copy.
    let history_view = vec![
        server
            .get(&format!("{p}/nodes/MEC-STAMINA?with=history"))
            .status(200)
            .text()
            .to_owned(),
    ];
    // lock-diff (TE-2): code-a's LAW-BOUND after the drift reviews, its
    // sentence edited uncommitted over the committed `CAP`: a `conflict`
    // row with both sides, the spec side's `diff` null (the golden's
    // `commit` names no object here); then the exit-1 document.
    common::replace(
        &code.0,
        "docs/spec/counter.md",
        "The count never exceeds the cap.",
        "The count never exceeds the cap, twelve by default.",
    );
    let lock_diffs: Vec<String> = [("LAW-BOUND", 200), ("NOPE-1", 404)]
        .iter()
        .map(|(reference, status)| {
            server
                .get(&format!("/api/projects/code-a/lock-diff?ref={reference}"))
                .status(*status)
                .text()
                .to_owned()
        })
        .collect();
    // flow-read: a whole read, the fold whose `inner` lists hold entries,
    // and the exit-1 document; trace-views: the fold with its `rollup`.
    let flows: Vec<String> = [
        ("", 200),
        ("?root=WING-LIBRARY&depth=1", 200),
        ("?root=NOPE-1", 404),
        ("?root=WING-LIBRARY&depth=1&trace=true", 200),
    ]
    .iter()
    .map(|(query, status)| {
        server
            .get(&format!("/api/projects/flow-gaps/flow{query}"))
            .status(*status)
            .text()
            .to_owned()
    })
    .collect();
    // board-ui: an accepted card with evidence and a cancelled one, through
    // the routes, each write's answer kept, then a refusal's. card-tasks:
    // `C-0001` links `T-0001`, made by `spec task new` in the print shop.
    spec(
        &home,
        &press,
        &[
            "task",
            "new",
            "--nodes",
            "SHT-FRONT",
            "--title",
            "Set the masthead",
        ],
    )
    .code(0);
    let cards = "/api/projects/card-press/cards";
    let mut card_writes: Vec<String> = [
        (
            "",
            serde_json::json!({"title": "Lead story", "discipline": "copy", "assignee": "ana"}),
        ),
        (
            "/C-0001/edit",
            serde_json::json!({"evidence": ["note=first pass"]}),
        ),
        ("/C-0001/edit", serde_json::json!({"task": ["T-0001"]})),
        ("/C-0001/assign", serde_json::json!({"reviewer": "ben"})),
        (
            "/C-0001/move",
            serde_json::json!({"to": "edit", "as": "desk"}),
        ),
        ("/C-0001/move", serde_json::json!({"to": "proof"})),
        (
            "/C-0001/accept",
            serde_json::json!({"briefed": true, "as": "ben", "note": "Read twice."}),
        ),
        (
            "",
            serde_json::json!({"title": "Back page", "discipline": "plates"}),
        ),
        ("/C-0002/cancel", serde_json::json!({"reason": "Pulled."})),
    ]
    .iter()
    .map(|(path, body)| {
        server
            .stage(&format!("{cards}{path}"), &body.to_string())
            .status(200)
            .text()
            .to_owned()
    })
    .collect();
    card_writes.push(
        server
            .stage(&format!("{cards}/C-0002/move"), "{\"to\":\"checked\"}")
            .status(409)
            .text()
            .to_owned(),
    );
    // docs/features/card-questions.md: `C-0001` takes a question and a
    // decision through its route; the question again is a hit, not stored.
    let raise = |body: serde_json::Value| {
        server
            .stage(&format!("{cards}/C-0001/items"), &body.to_string())
            .status(200)
            .text()
            .to_owned()
    };
    let card_question = serde_json::json!({"kind": "question", "node_ids": ["SHT-BACK"],
        "text": "Does the tide table keep its rule?", "working_answer": "Yes.",
        "price_of_other": "A page reset.", "why": null, "severity": null,
        "distinct_from": null, "as": "desk"});
    let intake_documents = vec![
        raise(card_question.clone()),
        raise(
            serde_json::json!({"kind": "decision", "node_ids": ["SHT-BACK"],
            "text": "Does the back page print the moon?", "working_answer": "No.",
            "price_of_other": "A plate redone.", "why": "The tide table is enough.",
            "severity": null, "distinct_from": null, "as": "desk"}),
        ),
        raise(card_question),
    ];
    let card_lists = vec![
        server
            .get(&format!("{cards}?with_cancelled=true"))
            .status(200)
            .text()
            .to_owned(),
    ];
    let card_shows: Vec<String> = ["C-0001", "C-0002"]
        .iter()
        .map(|id| {
            server
                .get(&format!("{cards}/{id}"))
                .status(200)
                .text()
                .to_owned()
        })
        .collect();
    let mut card_missing: Vec<String> = ["C-0099", "foo"]
        .iter()
        .map(|id| {
            server
                .get(&format!("{cards}/{id}"))
                .status(404)
                .text()
                .to_owned()
        })
        .collect();
    card_missing.push(
        server
            .stage(
                &format!("{cards}/C-0099/accept"),
                "{\"as\":\"ben\",\"briefed\":true}",
            )
            .status(404)
            .text()
            .to_owned(),
    );
    // card-trace: a card on a section of the front sheet, departing from it,
    // so `uses` and a discrepancy's keys stand; the trace's documents; a
    // group's clear with nothing suspect, its document all the same.
    let trace_base = "/api/projects/card-press/trace";
    for (path, body) in [
        (
            "",
            serde_json::json!({"title": "Masthead", "discipline": "copy",
                "target": ["SHT-FRONT-HEAD"]}),
        ),
        ("/C-0003/assign", serde_json::json!({"reviewer": "ben"})),
        (
            "/C-0003/move",
            serde_json::json!({"to": "edit", "as": "desk"}),
        ),
        ("/C-0003/move", serde_json::json!({"to": "proof"})),
        (
            "/C-0003/accept",
            serde_json::json!({"as": "ben", "departs": ["SHT-FRONT-HEAD"],
                "summary": "It left the brief.", "observed": "Short.",
                "documented": "Long."}),
        ),
    ] {
        server
            .stage(&format!("{cards}{path}"), &body.to_string())
            .status(200);
    }
    let card_on_a_target = vec![
        server
            .get(&format!("{cards}/C-0003"))
            .status(200)
            .text()
            .to_owned(),
    ];
    let traces: Vec<String> = [
        (trace_base.to_owned(), 200),
        (format!("{trace_base}?ref=PRN-WEEKLY"), 200),
        (format!("{trace_base}?ref=SHT-FRONT-HEAD"), 200),
        (format!("{trace_base}?ref=NOPE-1"), 404),
        (format!("{trace_base}?summary=true"), 200),
        (format!("{trace_base}?stage=-"), 200),
    ]
    .iter()
    .map(|(path, status)| server.get(path).status(*status).text().to_owned())
    .collect();
    // trace-views: a lane, with the rows beside it and without.
    let lanes: Vec<String> = ["", "?summary=true", "?stage=-", "?stage=print"]
        .iter()
        .map(|query| {
            server
                .get(&format!("/api/projects/trace-almanac/trace{query}"))
                .status(200)
                .text()
                .to_owned()
        })
        .collect();
    // trace-views: the list with its marks, the card on a section departed.
    let card_marked = vec![
        server
            .get(&format!("{cards}?with_cancelled=true&marks=true"))
            .status(200)
            .text()
            .to_owned(),
    ];
    let group_writes = vec![
        server
            .stage(
                &format!("{trace_base}/clear"),
                "{\"group\":\"PRN-WEEKLY\",\"reason\":\"A reprint.\",\"as\":\"ben\"}",
            )
            .status(409)
            .text()
            .to_owned(),
    ];
    // docs/features/department-split.md "Acceptance criteria", S7: a split
    // of PRN-WEEKLY (a new parent, `copy` by kind, `plates` by kind), a dry
    // run of STY-0001 (its children on the task's targets), a split under
    // the stored parent, and a refusal (`parent` null, no child): every key
    // of the three sets, after every other read of card-press.
    let splits: Vec<String> = [
        (
            serde_json::json!({"target": ["PRN-WEEKLY"], "title": "The weekly run",
                "discipline": "copy", "child": ["copy", "plates"], "reviewer": "ben",
                "as": "desk"}),
            200,
        ),
        (
            serde_json::json!({"target": ["STY-0001"], "title": "A ruling", "discipline": "copy",
                "dry_run": true}),
            200,
        ),
        (
            serde_json::json!({"parent": "C-0004", "child": ["plates"]}),
            200,
        ),
        (
            serde_json::json!({"target": ["PRN-WEEKLY"], "title": "The weekly run",
                "child": ["nowhere"], "reviewer": "ben"}),
            409,
        ),
    ]
    .iter()
    .map(|(body, status)| {
        server
            .stage(&format!("{cards}/split"), &body.to_string())
            .status(*status)
            .text()
            .to_owned()
    })
    .collect();
    // docs/features/task-mandate.md M7, set 122: a question on the split's
    // child `C-0005`, then its parent `C-0004`'s read.
    let subtask_question = serde_json::json!({"kind": "question", "node_ids": ["SHT-FRONT"],
        "text": "Which ink takes the front page masthead?", "working_answer": "Black.",
        "price_of_other": "A plate redone.", "why": null, "severity": null,
        "distinct_from": ["STY-0001"], "as": "desk"});
    let raised = server
        .stage(
            &format!("{cards}/C-0005/items"),
            &subtask_question.to_string(),
        )
        .status(200)
        .json();
    assert_eq!(raised["created"], serde_json::json!(true), "{raised}");
    let subtask_shows = vec![
        server
            .get(&format!("{cards}/C-0004"))
            .status(200)
            .text()
            .to_owned(),
    ];
    // docs/features/upstream-signal.md US-12, sets 125 and 126: the split
    // parent `C-0004`'s goal edited through its route, then its child
    // `C-0005`'s read: what changed above it, the one edit.
    server
        .stage(
            &format!("{cards}/C-0004/edit"),
            &serde_json::json!({"goal": "Every plate of the run checked.", "as": "desk"})
                .to_string(),
        )
        .status(200);
    let upstream_shows = vec![
        server
            .get(&format!("{cards}/C-0005"))
            .status(200)
            .text()
            .to_owned(),
    ];
    // ui-round: A's sheet, then its answers (after every other read of A).
    let round_a = server
        .get(&format!("{p}/round"))
        .status(200)
        .text()
        .to_owned();
    let shown = serde_json::from_str::<serde_json::Value>(&round_a).expect("the sheet")["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["id"] == serde_json::json!(question))
        .expect("the question on the sheet")["updated_at"]
        .as_str()
        .expect("updated_at")
        .to_owned();
    let answers = vec![
        server
            .stage(
                &format!("{p}/round/answers"),
                &serde_json::json!({"project": "lantern-keep", "answers": [
                    {"id": question, "stage": {"decision": "approve", "option": null,
                        "answer": "Yes.", "canon": null, "note": null, "updated_at": shown}},
                    {"id": "PR-0099", "stage": {"decision": "reject", "reason": "gone",
                        "updated_at": shown}}]})
                .to_string(),
            )
            .status(200)
            .text()
            .to_owned(),
    ];
    let items = |texts: &[String], key: &str| -> Vec<String> {
        texts.iter().flat_map(|text| raw_items(text, key)).collect()
    };
    let objects = |texts: &[String], key: &str| -> Vec<String> {
        texts.iter().map(|text| raw_object(text, key)).collect()
    };

    // ui-live-tasks: A in state S, its own HOME and daemon.
    let home_s = scratch.home("s");
    let s = task_state::repo_in_s(&scratch, &task_state::A, "s", &home_s);
    let tasks_server = Server::serve(&home_s, &cwd, &[&s]);
    let list = vec![
        tasks_server
            .get(&format!("{p}/tasks"))
            .status(200)
            .text()
            .to_owned(),
    ];
    let not_found: Vec<String> = ["T-0099", "foo"]
        .iter()
        .map(|id| {
            tasks_server
                .get(&format!("{p}/tasks/{id}"))
                .status(404)
                .text()
                .to_owned()
        })
        .collect();
    let packages: Vec<String> = ["T-0001", "T-0002", "T-0003", "T-0004"]
        .iter()
        .map(|id| {
            tasks_server
                .get(&format!("{p}/tasks/{id}"))
                .status(200)
                .text()
                .to_owned()
        })
        .collect();
    let round_s = tasks_server
        .get(&format!("{p}/round"))
        .status(200)
        .text()
        .to_owned();
    drop(tasks_server);
    let sheets = vec![round_a, round_s];
    let round_items = items(&sheets, "items");
    // The packages whose `key` holds an object (or an array): not `null`.
    let holding = |key: &str, open: char| -> Vec<String> {
        packages
            .iter()
            .filter(|text| text.contains(&format!("\"{key}\":{open}")))
            .cloned()
            .collect()
    };
    let snapshots = objects(&holding("spec_snapshot", '{'), "spec_snapshot");
    let amendments = items(&healths, "amendments");
    assert_eq!(amendments.len(), 2, "the amended copy's two: {healths:?}");
    // health-code: the documents whose rows 4-5 are measured (`code` an
    // object), their rows, and the rows holding a nested object.
    let measured: Vec<String> = healths
        .iter()
        .filter(|text| text.contains("\"code\":{"))
        .cloned()
        .collect();
    assert_eq!(measured.len(), 1, "code-health's alone: {healths:?}");
    let assumes_measured = objects(&measured, "assumes");
    let unbound_measured = objects(&measured, "unbound");
    let assumes_rows = items(&assumes_measured, "rows");
    let unbound_rows = items(&unbound_measured, "rows");
    let with_object = |texts: &[String], key: &str| -> Vec<String> {
        texts
            .iter()
            .filter(|text| text.contains(&format!("\"{key}\":{{")))
            .cloned()
            .collect()
    };
    let assumed_proposals = objects(&with_object(&assumes_rows, "proposal"), "proposal");
    // docs/features/usage-orphans.md UO9: the links block's usage, every
    // health document's row 8 and their rows (A's A-102 among them).
    let link_usages = objects(&objects(&items(&linked, "nodes"), "links"), "usage");
    assert_eq!(link_usages.len(), 1, "MEC-STAMINA's usage: {linked:?}");
    let health_orphans = objects(&healths, "orphans");
    let orphan_rows = items(&health_orphans, "rows");
    assert!(
        orphan_rows
            .iter()
            .any(|row| row.contains("\"id\":\"A-102\"")),
        "A-102 is an orphan of A: {health_orphans:?}"
    );
    let assumed_nodes = objects(&with_object(&assumes_rows, "node"), "node");
    let unbound_markers = items(&unbound_rows, "markers");
    // docs/features/claims-coverage.md CV3: row 5's coverage and its one
    // group that is an object (code-health lists `configures` alone).
    let unbound_coverages = objects(&objects(&unbound_measured, "counts"), "coverage");
    assert!(
        unbound_coverages
            .iter()
            .all(|coverage| coverage.ends_with(",\"tests\":null}")),
        "code-health's rule lists no tests relation: {unbound_coverages:?}"
    );
    let coverage_groups = objects(&unbound_coverages, "code");
    let binding_rows = items(&code_package, "bindings");
    assert!(
        !binding_rows.is_empty(),
        "BindingRow: code-health's package lists rows: {code_package:?}"
    );
    let tested_rows = items(&code_package, "tested");
    assert!(
        !tested_rows.is_empty(),
        "TestedRow: code-health's package lists GOAL-01's block: {code_package:?}"
    );
    // health-drift: code-health's row 6, measured over the golden lock and
    // the `CAP` edit (every nested object of a row).
    let drifts = objects(&healths, "drift");
    let drift_measured: Vec<String> = drifts
        .iter()
        .filter(|text| text.starts_with("{\"state\":\"measured\""))
        .cloned()
        .collect();
    assert_eq!(drift_measured.len(), 1, "code-health's alone: {drifts:?}");
    let drift_rows = items(&drift_measured, "rows");
    let drift_markers = items(&drift_rows, "markers");
    let drift_locks = objects(&with_object(&drift_rows, "lock"), "lock");
    let drift_levels = objects(&with_object(&drift_rows, "levels"), "levels");
    let drift_tested = items(&drift_measured, "tested");
    for (name, found) in [
        ("DriftRow", &drift_rows),
        ("DriftMarker", &drift_markers),
        ("DriftLock", &drift_locks),
        ("DriftLevels", &drift_levels),
        ("TestedRow (row 6)", &drift_tested),
    ] {
        assert!(
            !found.is_empty(),
            "{name}: code-health's row 6 serves one: {drift_measured:?}"
        );
    }
    // ui-node-bindings: the shown nodes of A's plain reads and of the
    // Bindings tab's read; that read's `bindings` objects, their rows and
    // their entries (more `BindingRow` and `TestedRow` instances).
    let bound_nodes = items(&bound_view, "nodes");
    let history_nodes = items(&history_view, "nodes");
    let shown_nodes = [
        items(&nodes, "nodes"),
        bound_nodes.clone(),
        history_nodes.clone(),
    ]
    .concat();
    // node-history (NH12): the history object of that read and its entries.
    let shown_histories = objects(&with_object(&history_nodes, "history"), "history");
    let history_entries = items(&shown_histories, "entries");
    assert!(
        !shown_histories.is_empty() && !history_entries.is_empty(),
        "ShownHistory, HistoryEntry: A's MEC-STAMINA lists its commit: {history_view:?}"
    );
    for text in &shown_histories {
        let value: serde_json::Value = serde_json::from_str(text).expect("JSON");
        assert_eq!(value["omitted"], 0, "the daemon's view is uncut: {text}");
    }
    // docs/features/flow-scenario.md FS-11: MEC-STAMINA's path from the top.
    let shown_ancestors = items(&shown_nodes, "ancestors");
    assert!(
        !shown_ancestors.is_empty(),
        "ShownAncestor: a shown node stands under another: {shown_nodes:?}"
    );
    let shown_bindings = objects(&with_object(&bound_nodes, "bindings"), "bindings");
    assert!(
        !shown_bindings.is_empty(),
        "ShownBindings: GOAL-01's read holds an object: {bound_view:?}"
    );
    for text in &shown_bindings {
        let value: serde_json::Value = serde_json::from_str(text).expect("JSON");
        assert_eq!(value["omitted"], 0, "the daemon's view is uncut: {text}");
    }
    let shown_rows = items(&shown_bindings, "rows");
    let shown_tested = items(
        &shown_bindings
            .iter()
            .filter(|text| text.contains("\"tested\":["))
            .cloned()
            .collect::<Vec<_>>(),
        "tested",
    );
    assert!(
        !shown_rows.is_empty() && !shown_tested.is_empty(),
        "GOAL-01's read lists rows and the made-up block: {shown_bindings:?}"
    );
    let binding_rows = [binding_rows, shown_rows].concat();
    let tested_rows = [tested_rows, drift_tested, shown_tested].concat();
    // lock-diff: the view's holders, their kept rows, each row's sides;
    // every `row` one more `DriftRow`.
    let flow_gap_rows = items(&flows, "gaps");
    let flow_nodes = items(&flows, "nodes");
    let flow_edges = items(&flows, "edges");
    let flow_inners = items(&flow_nodes, "inner");
    assert_eq!(
        flow_gap_rows.len(),
        30,
        "ten rows a read, none on the exit-1 document: {flows:?}"
    );
    assert!(
        !flow_nodes.is_empty() && !flow_edges.is_empty() && !flow_inners.is_empty(),
        "FlowNode, FlowEdge, FlowInner: the fold lists each: {flows:?}"
    );
    let card_flows = items(&card_lists, "flows");
    let card_columns = items(&card_flows, "columns");
    let card_moves = items(&card_flows, "moves");
    let mut card_rows = items(&card_lists, "cards");
    let card_evidence = items(&card_shows, "evidence");
    let card_acceptances = objects(&card_shows[..1], "acceptance");
    let card_cancellations = objects(&card_shows[1..], "cancellation");
    let card_events = items(&card_shows, "history");
    let card_tasks = items(&card_shows, "tasks");
    assert_eq!(card_tasks.len(), 1, "C-0001's T-0001: {card_shows:?}");
    let card_items = items(&card_shows, "items");
    assert_eq!(card_items.len(), 2, "C-0001's question and decision");
    let intake_matches = items(&intake_documents, "hits");
    assert_eq!(
        intake_matches.len(),
        1,
        "the question again: {intake_documents:?}"
    );
    // department-split: the parents of the three splits that make or plan
    // one, every child of each.
    let split_parents = objects(&splits[..3], "parent");
    assert_eq!(split_parents.len(), 3, "{splits:?}");
    let split_children = items(&splits, "children");
    assert_eq!(split_children.len(), 5, "two, two, one: {splits:?}");
    let subtask_items = items(&subtask_shows, "subtask_items");
    let card_upstreams = objects(&upstream_shows, "upstream");
    let upstream_changes = items(&card_upstreams, "changes");
    assert_eq!(
        upstream_changes.len(),
        1,
        "C-0004's goal edit above C-0005: {upstream_shows:?}"
    );
    assert_eq!(
        subtask_items.len(),
        1,
        "C-0005's question: {subtask_shows:?}"
    );
    assert_eq!(card_flows.len(), 2, "copy, plates: {card_lists:?}");
    assert_eq!(card_rows.len(), 2, "both endings: {card_lists:?}");
    card_rows.extend(items(&card_marked, "cards"));
    assert_eq!(card_evidence.len(), 1, "{card_shows:?}");
    assert!(card_events.len() >= 7, "every write: {card_shows:?}");
    // No set of their own ("Types"): a flow's `accept`, an `allowed` entry.
    assert_eq!(
        one_key_set("accept", &objects(&card_flows, "accept"), keys_of),
        ["from", "to"]
    );
    assert_eq!(
        one_key_set("allowed", &items(&card_writes, "allowed"), keys_of),
        ["to", "by"]
    );
    // docs/canon/cards.md "Documents and events": card-press names no
    // `return` column, so both flows serve the key as `null`.
    for flow in &card_flows {
        let flow: serde_json::Value = serde_json::from_str(flow).expect("a flow");
        assert_eq!(flow["return"], serde_json::Value::Null, "{flow}");
        assert!(
            flow.as_object()
                .is_some_and(|keys| keys.contains_key("return")),
            "{flow}"
        );
    }
    let trace_nodes = items(&traces, "nodes");
    let trace_cards = items(&trace_nodes, "cards");
    let trace_uses = items(&trace_nodes, "uses");
    assert_eq!(
        items(&traces, "stages").len(),
        0,
        "card-press has no step and no stage: {traces:?}"
    );
    let trace_stages = items(&lanes, "stages");
    let mut trace_counts = objects(&traces, "counts");
    trace_counts.extend(objects(&trace_nodes, "counts"));
    trace_counts.extend(objects(&trace_stages, "counts"));
    let traced_flow_nodes = items(&flows[3..], "nodes");
    assert!(
        !trace_stages.is_empty() && !traced_flow_nodes.is_empty(),
        "TraceStage, a traced FlowNode: {traces:?}"
    );
    trace_counts.extend(objects(&traced_flow_nodes, "counts"));
    let card_frozen = items(&card_on_a_target, "snapshot");
    assert!(
        !trace_cards.is_empty() && !trace_uses.is_empty() && !card_frozen.is_empty(),
        "TraceCard, TraceUse, CardFrozen: {traces:?}"
    );
    let lock_diff_nodes = items(&lock_diffs, "nodes");
    let lock_diff_rows = items(&lock_diff_nodes, "rows");
    let lock_diff_specs = objects(&with_object(&lock_diff_rows, "spec"), "spec");
    let lock_diff_codes = objects(&with_object(&lock_diff_rows, "code"), "code");
    assert!(
        !lock_diff_specs.is_empty() && !lock_diff_codes.is_empty(),
        "LAW-BOUND's conflict serves both sides: {lock_diffs:?}"
    );
    for side in &lock_diff_specs {
        assert!(
            side.ends_with(",\"diff\":null}"),
            "the golden's commit is no object here: {side}"
        );
    }
    assert!(
        lock_diff_codes
            .iter()
            .any(|side| side.contains(",\"diff\":\"@@")),
        "CAP's code side holds hunks: {lock_diff_codes:?}"
    );
    let drift_rows = [drift_rows, objects(&lock_diff_rows, "row")].concat();
    for (name, found) in [
        ("AssumedProposal", &assumed_proposals),
        ("AssumedNode", &assumed_nodes),
        ("UnboundMarker", &unbound_markers),
    ] {
        assert!(
            !found.is_empty(),
            "{name}: code-health serves one: {measured:?}"
        );
    }

    // roadmap-screen: tide-runner's plan, the exit-1 document and the item
    // task's package, from a daemon of its own.
    let (roadmaps, tide_package) = tide_runner(&scratch, &cwd);
    let roadmap_groups = items(&roadmaps, "groups");
    let roadmap_items = items(&roadmap_groups, "items");
    let roadmap_sums = [objects(&roadmaps, "total"), objects(&roadmap_groups, "sum")].concat();
    let estimates = objects(&with_object(&roadmap_items, "estimate"), "estimate");
    let item_tasks = items(&roadmap_items, "tasks");
    let pool_tasks = items(&roadmaps, "pool_tasks");
    let task_roadmaps = objects(std::slice::from_ref(&tide_package), "roadmap");
    assert_eq!(
        roadmap_groups.len(),
        5,
        "alpha, beta, launch, pool, unplaced on the plain read alone: {roadmaps:?}"
    );
    assert_eq!(
        item_tasks,
        ["{\"id\":\"T-0001\",\"status\":\"draft\"}"],
        "T-0001 on RM-0012's line alone: {roadmaps:?}"
    );
    assert_eq!(pool_tasks.len(), 1, "T-0002 alone: {roadmaps:?}");
    assert!(
        pool_tasks[0].starts_with("{\"id\":\"T-0002\",")
            && pool_tasks[0].ends_with("\"targets\":[\"BAY-HARBOR\"]}"),
        "{pool_tasks:?}"
    );
    assert!(
        task_roadmaps[0].starts_with("{\"item\":\"RM-0012\",\"group\":\"release\","),
        "{task_roadmaps:?}"
    );

    vec![
        (
            "Project",
            one_key_set(
                "Project",
                &raw_items(&format!("{{\"all\":{projects}}}"), "all"),
                keys_of,
            ),
        ),
        (
            "InboxEntry",
            one_key_set("InboxEntry", &raw_items(&inbox, "proposals"), keys_of),
        ),
        (
            "Proposal",
            one_key_set(
                "Proposal",
                &[
                    reviews.clone(),
                    interpretations.clone(),
                    drift_reviews.clone(),
                    vec![paired.clone()],
                ]
                .concat(),
                keys_of,
            ),
        ),
        (
            "NodeView",
            one_key_set("NodeView", &[nodes.clone(), bound_view].concat(), keys_of),
        ),
        (
            "SearchHit",
            one_key_set("SearchHit", &raw_items(&search, "hits"), keys_of),
        ),
        ("BundleView", one_key_set("BundleView", &bundles, keys_of)),
        ("GraphView", one_key_set("GraphView", &graphs, keys_of)),
        (
            "GraphNode",
            one_key_set("GraphNode", &items(&graphs, "nodes"), keys_of),
        ),
        (
            "GraphEdge",
            one_key_set("GraphEdge", &items(&graphs, "edges"), keys_of),
        ),
        (
            "FollowedType",
            one_key_set("FollowedType", &items(&graphs, "types"), keys_of),
        ),
        ("CheckReport", one_key_set("CheckReport", &checks, keys_of)),
        (
            "CheckCounts",
            one_key_set("CheckCounts", &objects(&checks, "counts"), keys_of),
        ),
        (
            "CheckFinding",
            union_key_set("CheckFinding", &items(&checks, "findings"), keys_of),
        ),
        (
            "DebtEntry",
            one_key_set("DebtEntry", &items(&checks, "stale"), keys_of),
        ),
        (
            "CheckCause",
            one_key_set("CheckCause", &items(&checks, "cannot_check"), keys_of),
        ),
        ("TaskList", one_key_set("TaskList", &list, keys_of)),
        (
            "TaskListEntry",
            one_key_set("TaskListEntry", &items(&list, "tasks"), keys_of),
        ),
        (
            "TaskNotFound",
            one_key_set("TaskNotFound", &not_found, keys_of),
        ),
        (
            "TaskPackage",
            // roadmap-screen: tide-runner's package (its `roadmap` an
            // object) has A's keys too.
            one_key_set(
                "TaskPackage",
                &[packages.clone(), vec![tide_package.clone()]].concat(),
                keys_of,
            ),
        ),
        (
            "TaskTarget",
            one_key_set("TaskTarget", &items(&packages, "targets"), keys_of),
        ),
        (
            "TaskCriterion",
            one_key_set("TaskCriterion", &items(&packages, "criteria"), keys_of),
        ),
        (
            "TaskAssumption",
            one_key_set("TaskAssumption", &items(&packages, "assumptions"), keys_of),
        ),
        (
            "TaskProposal",
            one_key_set("TaskProposal", &items(&packages, "open_proposals"), keys_of),
        ),
        (
            "OwnerNote",
            one_key_set("OwnerNote", &items(&packages, "owner_notes"), keys_of),
        ),
        (
            "SpecSnapshot",
            one_key_set("SpecSnapshot", &snapshots, keys_of),
        ),
        (
            "SnapshotPlace",
            one_key_set("SnapshotPlace", &objects(&snapshots, "place"), keys_of),
        ),
        (
            "SnapshotNode",
            one_key_set("SnapshotNode", &items(&snapshots, "nodes"), keys_of),
        ),
        (
            "SnapshotDiff",
            one_key_set(
                "SnapshotDiff",
                &items(&holding("snapshot_diff", '['), "snapshot_diff"),
                keys_of,
            ),
        ),
        (
            "TaskClaim",
            one_key_set(
                "TaskClaim",
                &objects(&holding("claim", '{'), "claim"),
                keys_of,
            ),
        ),
        (
            "TaskRun",
            one_key_set("TaskRun", &items(&packages, "runs"), keys_of),
        ),
        (
            "TaskBundle",
            one_key_set(
                "TaskBundle",
                &objects(&holding("bundle", '{'), "bundle"),
                keys_of,
            ),
        ),
        (
            "Author",
            one_key_set("Author", &objects(&packages, "author"), keys_of),
        ),
        (
            "StagedApprove",
            one_key_set("StagedApprove", &objects(&reviews[1..], "staged"), keys_of),
        ),
        (
            "StagedReject",
            one_key_set("StagedReject", &objects(&reviews[..1], "staged"), keys_of),
        ),
        ("RoundSheet", one_key_set("RoundSheet", &sheets, keys_of)),
        ("RoundItem", one_key_set("RoundItem", &round_items, keys_of)),
        (
            "RoundTarget",
            one_key_set("RoundTarget", &items(&round_items, "targets"), keys_of),
        ),
        (
            "RoundTask",
            one_key_set("RoundTask", &items(&round_items, "tasks"), keys_of),
        ),
        (
            "RoundAnswersOutcome",
            one_key_set("RoundAnswersOutcome", &answers, keys_of),
        ),
        (
            "RoundAnswerEntry",
            one_key_set("RoundAnswerEntry", &items(&answers, "answers"), keys_of),
        ),
        (
            "Interpretation",
            one_key_set(
                "Interpretation",
                &objects(&interpretations, "interpretation"),
                keys_of,
            ),
        ),
        (
            "HealthReport",
            one_key_set("HealthReport", &healths, keys_of),
        ),
        (
            "UnappliedAmendment",
            one_key_set("UnappliedAmendment", &amendments, keys_of),
        ),
        (
            "ShownLink",
            one_key_set("ShownLink", &items(&amendments, "links"), keys_of),
        ),
        (
            "RevisionRow",
            one_key_set("RevisionRow", &revision_rows, keys_of),
        ),
        (
            "DriftEvidence",
            one_key_set("DriftEvidence", &objects(&drift_reviews, "drift"), keys_of),
        ),
        (
            "HealthCode",
            one_key_set("HealthCode", &objects(&measured, "code"), keys_of),
        ),
        (
            "HealthAssumes",
            one_key_set("HealthAssumes", &objects(&healths, "assumes"), keys_of),
        ),
        (
            "HealthUnbound",
            one_key_set("HealthUnbound", &objects(&healths, "unbound"), keys_of),
        ),
        (
            "AssumesCounts",
            one_key_set(
                "AssumesCounts",
                &objects(&assumes_measured, "counts"),
                keys_of,
            ),
        ),
        (
            "AssumesRow",
            one_key_set("AssumesRow", &assumes_rows, keys_of),
        ),
        (
            "AssumedProposal",
            one_key_set("AssumedProposal", &assumed_proposals, keys_of),
        ),
        (
            "AssumedNode",
            one_key_set("AssumedNode", &assumed_nodes, keys_of),
        ),
        (
            "UnboundCounts",
            one_key_set(
                "UnboundCounts",
                &objects(&unbound_measured, "counts"),
                keys_of,
            ),
        ),
        (
            "UnboundRow",
            one_key_set("UnboundRow", &unbound_rows, keys_of),
        ),
        (
            "UnboundMarker",
            one_key_set("UnboundMarker", &unbound_markers, keys_of),
        ),
        (
            "RoadmapDocument",
            one_key_set("RoadmapDocument", &roadmaps, keys_of),
        ),
        (
            "RoadmapCounts",
            one_key_set("RoadmapCounts", &objects(&roadmaps, "counts"), keys_of),
        ),
        (
            "RoadmapCut",
            one_key_set("RoadmapCut", &objects(&roadmaps, "cut"), keys_of),
        ),
        (
            "RoadmapSum",
            one_key_set("RoadmapSum", &roadmap_sums, keys_of),
        ),
        (
            "RoadmapGroup",
            one_key_set("RoadmapGroup", &roadmap_groups, keys_of),
        ),
        (
            "RoadmapItem",
            one_key_set("RoadmapItem", &roadmap_items, keys_of),
        ),
        (
            "RoadmapEstimate",
            one_key_set("RoadmapEstimate", &estimates, keys_of),
        ),
        (
            "RoadmapItemTask",
            one_key_set("RoadmapItemTask", &item_tasks, keys_of),
        ),
        (
            "RoadmapPoolTask",
            one_key_set("RoadmapPoolTask", &pool_tasks, keys_of),
        ),
        (
            "TaskRoadmap",
            one_key_set("TaskRoadmap", &task_roadmaps, keys_of),
        ),
        (
            "BindingRow",
            one_key_set("BindingRow", &binding_rows, keys_of),
        ),
        ("TestedRow", one_key_set("TestedRow", &tested_rows, keys_of)),
        ("HealthDrift", one_key_set("HealthDrift", &drifts, keys_of)),
        (
            "DriftCounts",
            one_key_set("DriftCounts", &objects(&drift_measured, "counts"), keys_of),
        ),
        ("DriftRow", one_key_set("DriftRow", &drift_rows, keys_of)),
        (
            "DriftMarker",
            one_key_set("DriftMarker", &drift_markers, keys_of),
        ),
        ("DriftLock", one_key_set("DriftLock", &drift_locks, keys_of)),
        (
            "DriftLevels",
            one_key_set("DriftLevels", &drift_levels, keys_of),
        ),
        ("ShownNode", one_key_set("ShownNode", &shown_nodes, keys_of)),
        (
            "ShownBindings",
            one_key_set("ShownBindings", &shown_bindings, keys_of),
        ),
        (
            "LockDiffView",
            one_key_set("LockDiffView", &lock_diffs, keys_of),
        ),
        (
            "LockDiffNode",
            one_key_set("LockDiffNode", &lock_diff_nodes, keys_of),
        ),
        (
            "LockDiffRow",
            one_key_set("LockDiffRow", &lock_diff_rows, keys_of),
        ),
        (
            "LockDiffSpecSide",
            one_key_set("LockDiffSpecSide", &lock_diff_specs, keys_of),
        ),
        (
            "LockDiffCodeSide",
            one_key_set("LockDiffCodeSide", &lock_diff_codes, keys_of),
        ),
        ("FlowView", one_key_set("FlowView", &flows, keys_of)),
        ("FlowGap", one_key_set("FlowGap", &flow_gap_rows, keys_of)),
        ("FlowNode", one_key_set("FlowNode", &flow_nodes, keys_of)),
        ("FlowEdge", one_key_set("FlowEdge", &flow_edges, keys_of)),
        ("FlowInner", one_key_set("FlowInner", &flow_inners, keys_of)),
        ("CardList", one_key_set("CardList", &card_lists, keys_of)),
        ("CardFlow", one_key_set("CardFlow", &card_flows, keys_of)),
        (
            "CardColumn",
            one_key_set("CardColumn", &card_columns, keys_of),
        ),
        ("CardMove", one_key_set("CardMove", &card_moves, keys_of)),
        ("CardRow", one_key_set("CardRow", &card_rows, keys_of)),
        ("Card", one_key_set("Card", &card_shows, keys_of)),
        (
            "CardEvidence",
            one_key_set("CardEvidence", &card_evidence, keys_of),
        ),
        (
            "CardAcceptance",
            one_key_set("CardAcceptance", &card_acceptances, keys_of),
        ),
        (
            "CardCancellation",
            one_key_set("CardCancellation", &card_cancellations, keys_of),
        ),
        ("CardEvent", one_key_set("CardEvent", &card_events, keys_of)),
        ("CardWrite", one_key_set("CardWrite", &card_writes, keys_of)),
        (
            "CardNotFound",
            one_key_set("CardNotFound", &card_missing, keys_of),
        ),
        (
            "TraceDocument",
            one_key_set("TraceDocument", &traces, keys_of),
        ),
        (
            "TraceCounts",
            one_key_set("TraceCounts", &trace_counts, keys_of),
        ),
        ("TraceNode", one_key_set("TraceNode", &trace_nodes, keys_of)),
        ("TraceCard", one_key_set("TraceCard", &trace_cards, keys_of)),
        ("TraceUse", one_key_set("TraceUse", &trace_uses, keys_of)),
        (
            "CardFrozen",
            one_key_set("CardFrozen", &card_frozen, keys_of),
        ),
        (
            "CardClearGroupWrite",
            one_key_set("CardClearGroupWrite", &group_writes, keys_of),
        ),
        (
            "TraceStage",
            one_key_set("TraceStage", &trace_stages, keys_of),
        ),
        (
            "Identity",
            one_key_set("Identity", std::slice::from_ref(&identity), keys_of),
        ),
        ("Team", one_key_set("Team", &teams, keys_of)),
        (
            "ConfirmRead",
            one_key_set("ConfirmRead", &confirms, keys_of),
        ),
        ("HubSync", one_key_set("HubSync", &syncs, keys_of)),
        (
            "WorkspaceDocument",
            one_key_set("WorkspaceDocument", &workspace_docs, keys_of),
        ),
        (
            "Workspace",
            one_key_set("Workspace", &workspace_items, keys_of),
        ),
        (
            "WorkspaceModule",
            one_key_set("WorkspaceModule", &workspace_modules, keys_of),
        ),
        ("CardTask", one_key_set("CardTask", &card_tasks, keys_of)),
        (
            "ShownAncestor",
            one_key_set("ShownAncestor", &shown_ancestors, keys_of),
        ),
        ("CardItem", one_key_set("CardItem", &card_items, keys_of)),
        (
            "IntakeDocument",
            one_key_set("IntakeDocument", &intake_documents, keys_of),
        ),
        (
            "IntakeMatch",
            one_key_set("IntakeMatch", &intake_matches, keys_of),
        ),
        // docs/features/department-split.md S7, sets 119 to 121.
        ("CardSplit", one_key_set("CardSplit", &splits, keys_of)),
        (
            "CardSplitParent",
            one_key_set("CardSplitParent", &split_parents, keys_of),
        ),
        (
            "CardSplitChild",
            one_key_set("CardSplitChild", &split_children, keys_of),
        ),
        // docs/features/task-mandate.md M7, set 122.
        (
            "CardSubtaskItem",
            one_key_set("CardSubtaskItem", &subtask_items, keys_of),
        ),
        // docs/features/node-history.md NH12, sets 123 and 124.
        (
            "ShownHistory",
            one_key_set("ShownHistory", &shown_histories, keys_of),
        ),
        (
            "HistoryEntry",
            one_key_set("HistoryEntry", &history_entries, keys_of),
        ),
        // docs/features/upstream-signal.md US-12, sets 125 and 126.
        (
            "CardUpstream",
            one_key_set("CardUpstream", &card_upstreams, keys_of),
        ),
        (
            "CardUpstreamChange",
            one_key_set("CardUpstreamChange", &upstream_changes, keys_of),
        ),
        // docs/features/delivery-analytics.md DA-11, sets 127 to 137.
        (
            "Delivery",
            one_key_set("Delivery", std::slice::from_ref(&delivery), keys_of),
        ),
        (
            "DeliveryRelease",
            one_key_set(
                "DeliveryRelease",
                &raw_items(&delivery, "releases"),
                keys_of,
            ),
        ),
        (
            "DeliveryDepartment",
            one_key_set(
                "DeliveryDepartment",
                &raw_items(&delivery, "departments"),
                keys_of,
            ),
        ),
        (
            "DeliveryTotal",
            one_key_set("DeliveryTotal", &[raw_object(&delivery, "total")], keys_of),
        ),
        (
            "LeadDays",
            one_key_set(
                "LeadDays",
                &[
                    raw_object(&delivery, "lead_days"),
                    raw_object(&raw_object(&delivery, "total"), "lead_days"),
                ],
                keys_of,
            ),
        ),
        (
            "DeliveryLate",
            one_key_set("DeliveryLate", &raw_items(&delivery, "late"), keys_of),
        ),
        (
            "DeliveryReturn",
            one_key_set("DeliveryReturn", &raw_items(&late, "returns"), keys_of),
        ),
        (
            "DeliveryReestimate",
            one_key_set(
                "DeliveryReestimate",
                &raw_items(&late, "reestimates"),
                keys_of,
            ),
        ),
        (
            "DeliveryCancelled",
            one_key_set(
                "DeliveryCancelled",
                &raw_items(&late, "cancelled_subtasks"),
                keys_of,
            ),
        ),
        (
            "DeliveryItem",
            one_key_set("DeliveryItem", &raw_items(&late, "items"), keys_of),
        ),
        (
            "DeliveryMore",
            one_key_set(
                "DeliveryMore",
                &[raw_object(&late, "more"), raw_object(&delivery, "more")],
                keys_of,
            ),
        ),
        // docs/features/direction-catalog.md DC-9, sets 138 to 140.
        (
            "Catalog",
            one_key_set("Catalog", std::slice::from_ref(&catalog), keys_of),
        ),
        (
            "CatalogRow",
            one_key_set("CatalogRow", &catalog_rows, keys_of),
        ),
        (
            "CatalogChange",
            one_key_set("CatalogChange", &catalog_changes, keys_of),
        ),
        // docs/features/department-overview.md DO10, sets 141 to 143.
        (
            "CardCounts",
            one_key_set("CardCounts", std::slice::from_ref(&counts), keys_of),
        ),
        (
            "CardColumnCount",
            one_key_set(
                "CardColumnCount",
                &raw_items(&counts_rows, "columns"),
                keys_of,
            ),
        ),
        (
            "CardFlowCount",
            one_key_set(
                "CardFlowCount",
                &raw_items(&counts_rows, "by_flow"),
                keys_of,
            ),
        ),
        // docs/features/collision-pairs.md PP8, sets 144 and 145.
        (
            "Pair",
            one_key_set("Pair", std::slice::from_ref(&pair), keys_of),
        ),
        ("PairSide", one_key_set("PairSide", &pair_sides, keys_of)),
        // docs/features/delivery-timeline.md DT6, sets 146 to 148.
        (
            "DeliveryTimeline",
            one_key_set("DeliveryTimeline", std::slice::from_ref(&timeline), keys_of),
        ),
        (
            "DeliveryMarker",
            one_key_set("DeliveryMarker", &raw_items(&timeline, "markers"), keys_of),
        ),
        (
            "DeliveryTask",
            one_key_set("DeliveryTask", &raw_items(&timeline, "tasks"), keys_of),
        ),
        // docs/features/usage-orphans.md UO9, sets 149 to 151.
        ("LinkUsage", one_key_set("LinkUsage", &link_usages, keys_of)),
        (
            "HealthOrphans",
            one_key_set("HealthOrphans", &health_orphans, keys_of),
        ),
        (
            "HealthOrphan",
            one_key_set("HealthOrphan", &orphan_rows, keys_of),
        ),
        // docs/features/scope-rings.md SR4, sets 152 to 154.
        (
            "Rings",
            one_key_set("Rings", std::slice::from_ref(&rings), keys_of),
        ),
        ("Ring", one_key_set("Ring", &ring_items, keys_of)),
        (
            "RingSector",
            one_key_set("RingSector", &ring_sectors, keys_of),
        ),
        // docs/features/corpus-map.md CM3, sets 155 to 160.
        (
            "MapDocument",
            one_key_set("MapDocument", std::slice::from_ref(&map), keys_of),
        ),
        (
            "MapCounts",
            one_key_set(
                "MapCounts",
                std::slice::from_ref(&raw_object(&map, "counts")),
                keys_of,
            ),
        ),
        (
            "MapNode",
            one_key_set("MapNode", &raw_items(&map, "nodes"), keys_of),
        ),
        (
            "MapEdge",
            one_key_set("MapEdge", &raw_items(&map, "edges"), keys_of),
        ),
        (
            "MapParent",
            one_key_set("MapParent", &raw_items(&map, "parents"), keys_of),
        ),
        ("MapGhost", one_key_set("MapGhost", &map_ghosts, keys_of)),
        // docs/features/auto-feed.md FD3, sets 161 to 168.
        (
            "Feed",
            one_key_set("Feed", std::slice::from_ref(&feed), keys_of),
        ),
        (
            "FeedEntry",
            one_key_set("FeedEntry", &raw_items(&feed, "entries"), keys_of),
        ),
        (
            "FeedNeedsMe",
            one_key_set("FeedNeedsMe", std::slice::from_ref(&feed_needs), keys_of),
        ),
        (
            "FeedHeld",
            one_key_set("FeedHeld", &feed_rows("held"), keys_of),
        ),
        (
            "FeedOpen",
            one_key_set("FeedOpen", &feed_rows("open"), keys_of),
        ),
        (
            "FeedFailedRun",
            one_key_set("FeedFailedRun", &feed_rows("failed_runs"), keys_of),
        ),
        (
            "FeedGateObserved",
            one_key_set("FeedGateObserved", &feed_rows("gate_observed"), keys_of),
        ),
        (
            "FeedUnlanded",
            one_key_set("FeedUnlanded", &feed_rows("unlanded"), keys_of),
        ),
        // docs/features/hub-auto.md HA7, set 169.
        (
            "Delegated",
            one_key_set("Delegated", std::slice::from_ref(&delegated_mark), keys_of),
        ),
        // docs/features/doc-library.md DL2, sets 170 to 174.
        (
            "Library",
            one_key_set("Library", std::slice::from_ref(&library), keys_of),
        ),
        (
            "LibraryCounts",
            one_key_set("LibraryCounts", &[raw_object(&library, "counts")], keys_of),
        ),
        (
            "LibraryRow",
            one_key_set("LibraryRow", &library_rows, keys_of),
        ),
        (
            "LibraryDecision",
            one_key_set("LibraryDecision", &library_decisions, keys_of),
        ),
        (
            "LibraryChange",
            one_key_set("LibraryChange", &library_changes, keys_of),
        ),
        // docs/features/department-practices.md DP14, sets 175 and 176.
        (
            "CardPractice",
            one_key_set("CardPractice", &card_practices, keys_of),
        ),
        ("Cited", one_key_set("Cited", &citations, keys_of)),
        // docs/features/specengine-guide.md GU6, sets 177 to 181.
        (
            "GuideIndex",
            one_key_set("GuideIndex", std::slice::from_ref(&guide_index), keys_of),
        ),
        (
            "GuideTopic",
            one_key_set("GuideTopic", &guide_topics, keys_of),
        ),
        ("GuidePage", one_key_set("GuidePage", &guide_pages, keys_of)),
        ("GuideRule", one_key_set("GuideRule", &guide_rules, keys_of)),
        (
            "GuideRuleRead",
            one_key_set("GuideRuleRead", &guide_rule_reads, keys_of),
        ),
        // docs/features/comments.md "HTTP", sets 182 to 187.
        (
            "CommentList",
            one_key_set("CommentList", std::slice::from_ref(&comment_list), keys_of),
        ),
        ("Comment", one_key_set("Comment", &thread, keys_of)),
        ("CommentOn", one_key_set("CommentOn", &comment_on, keys_of)),
        (
            "CommentDeleted",
            one_key_set("CommentDeleted", &comment_deleted, keys_of),
        ),
        (
            "CommentItem",
            one_key_set("CommentItem", &comment_items, keys_of),
        ),
        (
            "MentionList",
            one_key_set("MentionList", std::slice::from_ref(&mention_list), keys_of),
        ),
        // docs/features/work-references.md "Documents", sets 188 to 192.
        ("Reference", one_key_set("Reference", &references, keys_of)),
        (
            "ReferenceMeta",
            one_key_set("ReferenceMeta", &reference_meta, keys_of),
        ),
        (
            "ReferenceDeleted",
            one_key_set("ReferenceDeleted", &reference_deleted, keys_of),
        ),
        (
            "ReferenceList",
            one_key_set(
                "ReferenceList",
                std::slice::from_ref(&reference_list),
                keys_of,
            ),
        ),
        (
            "BlobStored",
            one_key_set("BlobStored", &blobs_stored, keys_of),
        ),
        // docs/canon/work-references-promotion-surfaces.md "Documents and text", set 193.
        ("InSpec", one_key_set("InSpec", &in_spec, keys_of)),
        // docs/features/claims-coverage.md "Data", sets 194 and 195.
        (
            "UnboundCoverage",
            one_key_set("UnboundCoverage", &unbound_coverages, keys_of),
        ),
        (
            "CoverageGroup",
            one_key_set("CoverageGroup", &coverage_groups, keys_of),
        ),
    ]
}

/// roadmap-screen, TE-1 (`docs/features/roadmap-screen.md`): a git copy of
/// `fixtures/roadmap-a` served as `tide-runner` with a `HOME` and a daemon
/// of its own; T-0001 (`draft`) on the open item RM-0012 (beta, waiting on
/// RM-0011), T-0002 (`draft`) on BAY-HARBOR, a document that is no item (a
/// pool task). Its plain `GET roadmap` (200) and `GET roadmap?release=nope`
/// (404, the exit-1 document), then T-0001's package.
fn tide_runner(scratch: &Scratch, cwd: &std::path::Path) -> (Vec<String>, String) {
    let home = scratch.home("r");
    let root = scratch.repo("roadmap-a", "tide", "main");
    let calls = task_state::Calls::new(scratch, &root, &home);
    let on_item = calls.new_task("RM-0012", "Crane controls pass", false);
    let in_pool = calls.new_task("BAY-HARBOR", "Harbor zone pass", false);
    assert_eq!([on_item.as_str(), in_pool.as_str()], ["T-0001", "T-0002"]);
    let server = Server::serve(&home, cwd, &[&root]);
    let r = "/api/projects/tide-runner";
    let plain = server
        .get(&format!("{r}/roadmap"))
        .status(200)
        .text()
        .to_owned();
    let missing = server
        .get(&format!("{r}/roadmap?release=nope"))
        .status(404)
        .text()
        .to_owned();
    let document: serde_json::Value = serde_json::from_str(&missing).expect("the exit-1 document");
    assert!(
        document["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("\"nope\"")),
        "{missing}"
    );
    assert_eq!(document["groups"], serde_json::json!([]), "{missing}");
    let package = server
        .get(&format!("{r}/tasks/{on_item}"))
        .status(200)
        .text()
        .to_owned();
    drop(server);
    (vec![plain, missing], package)
}

/// drift-queue, TE-11
/// (`docs/features/drift-queue.md` "Review, inbox, round, stage"):
/// `fixtures/code-a` as a repository, the golden lock
/// (`fixtures/spec-lock/code-a.lock`) committed, `CAP` edited and committed;
/// `spec propose drift` raised there with `HOME` `home`: the root and the
/// IDs it created (the fixture's own `PIECE-COUNTER` and `LAW-BOUND`).
fn drift_repo(scratch: &Scratch, home: &std::path::Path) -> (std::path::PathBuf, Vec<String>) {
    let root = scratch.repo("code-a", "code", "main");
    let git = scratch.git();
    fs::copy(
        common::fixture("spec-lock").join("code-a.lock"),
        root.join("spec.lock"),
    )
    .expect("the golden lock");
    git.run(&root, &["add", "-A"]);
    git.run(&root, &["commit", "-q", "-m", "the lock"]);
    common::replace(
        &root,
        "crates/tally/src/counter.rs",
        "CAP: u32 = 10;",
        "CAP: u32 = 12;",
    );
    git.run(&root, &["commit", "-q", "-a", "-m", "the cap"]);
    let run = run_product(
        &spec_bin(),
        home,
        &root,
        &["propose", "drift", "--json"],
        b"",
    );
    run.code(0);
    let document = run.json();
    let ids: Vec<String> = document["created"]
        .as_array()
        .expect("created")
        .iter()
        .map(|created| created["id"].as_str().expect("an ID").to_owned())
        .collect();
    assert_eq!(ids, ["PR-0001", "PR-0002"], "{document}");
    (root, ids)
}

/// health-code, AC-9 (`docs/features/health-code.md` "The document"):
/// `fixtures/code-a` as a repository served as `code-health`, a
/// `[[health.bound]]` on its objectives by `configures` alone (`GOAL-01`
/// unbound, its markers listed), `// @assumes PR-0001` appended to
/// `crates/tally/src/lib.rs`, committed; `PR-0001` a question on
/// `PREM-001` raised with `HOME` `home` (`counter.rs:37` assumes
/// `PREM-001`: `in_question` with its node; `PR-0001`'s marker `pending`
/// with its proposal; `PR-7` `unknown`).
fn health_code_repo(scratch: &Scratch, home: &std::path::Path) -> std::path::PathBuf {
    let root = scratch.copy("code-a", "code-health");
    let config = fs::read_to_string(root.join("specengine.toml")).expect("config");
    assert_eq!(config.matches("slug = \"code-a\"").count(), 1);
    fs::write(
        root.join("specengine.toml"),
        format!(
            "{}\n[[health.bound]]\nkinds = [\"objective\"]\nrelations = [\"configures\"]\n",
            config.replace("slug = \"code-a\"", "slug = \"code-health\"")
        ),
    )
    .expect("config");
    let lib = fs::read_to_string(root.join("crates/tally/src/lib.rs")).expect("lib.rs");
    fs::write(
        root.join("crates/tally/src/lib.rs"),
        format!("{lib}// @assumes PR-0001\n"),
    )
    .expect("lib.rs");
    let git = scratch.git();
    git.run(
        &root,
        &["init", "-q", "--template=", "--initial-branch=main"],
    );
    git.quiet(&root);
    git.run(&root, &["add", "-A"]);
    git.run(&root, &["commit", "-q", "-m", "fixture"]);
    let id = ask(
        home,
        &root,
        &["PREM-001"],
        "Is the count shared between threads?",
    );
    assert_eq!(id, "PR-0001");
    // bundle-bindings: a task on GOAL-01, whose package lists its rows.
    let made = spec(
        home,
        &root,
        &[
            "--root",
            root.to_str().expect("UTF-8 root"),
            "task",
            "new",
            "--nodes",
            "GOAL-01",
            "--title",
            "Check the cap",
            "--goal",
            "Read the code bound to the objective.",
        ],
    );
    made.code(0);
    // tested-reads (TE-5): code-a's golden lock, format 3 with a made-up
    // block on GOAL-01 (a node of T-0001's set), committed.
    let golden = fs::read_to_string(repository_root().join("fixtures/spec-lock/code-a.lock"))
        .expect("code-a's golden lock");
    assert_eq!(
        golden.matches("\nformat = 2\n").count(),
        1,
        "a format-2 golden"
    );
    let head = git.run(&root, &["rev-parse", "HEAD"]).trim().to_owned();
    let made_up = format!("b3:{}", "7".repeat(64));
    fs::write(
        root.join("spec.lock"),
        format!(
            "{}\n[[tested]]\nnode = \"GOAL-01\"\nrev = 1\nspec_hash = \"{made_up}\"\nbound_hash = \"{made_up}\"\ntests = [\n  {{ file = \"tests/made_up.rs\", symbol = \"made_up::a_test\" }},\n]\ncommit = \"{head}\"\nverified_at = \"2026-10-16\"\n",
            golden.replacen("\nformat = 2\n", "\nformat = 3\n", 1)
        ),
    )
    .expect("the lock");
    git.run(&root, &["add", "-A"]);
    git.run(&root, &["commit", "-q", "-m", "the lock and its evidence"]);
    // health-drift (TE-5): "Data"'s example edit, uncommitted, so a row 6
    // row holds `lock` and `levels`.
    common::replace(
        &root,
        "crates/tally/src/counter.rs",
        "CAP: u32 = 10;",
        "CAP: u32 = 12;",
    );
    root
}

/// health-left's amendments, written into a copy of A: a spec draft and
/// an accepted decision whose links are resolved, an alias written raw,
/// dangling and a node in a Tier 3 file.
const AMENDMENTS: [(&str, &str); 2] = [
    (
        "docs/features/regen-delay.md",
        "---\nclass: spec\nstatus: draft\nscope: [movement]\nlinks:\n  amends: \
         [RULE-STAM-REGEN]\n---\n\n# Regeneration waits after a sprint\n\n## Delay \
         {#AC-01}\n\nRegeneration starts 1.5 s after the last sprint.\n",
    ),
    (
        "docs/records/DEC/DEC-0031.md",
        "---\nid: DEC-0031\nclass: decision\nstatus: accepted\ndate: 2026-10-01\n\
         links:\n  amends: [EDGE-STAM-ZERO, QST-031, RULE-NOPE, DEC-0007]\n---\n\n\
         # Amber light at zero stamina\n",
    ),
];

/// `spec --root <root> propose interpretation RULE-STAM-REGEN --decision
/// DEC-0023 …` against its current span hash, stored (exit 0): its ID.
fn interpret(home: &std::path::Path, cwd: &std::path::Path, root: &std::path::Path) -> String {
    let shown = spec_json(home, cwd, root, &["show", "RULE-STAM-REGEN"]).json();
    let node = &shown["nodes"][0];
    let base = node["span_hash"].as_str().expect("span_hash").to_owned();
    let text = node["text"].as_str().expect("text").replacen(
        "Base rate 10 units/s,",
        "Base rate 10 units/s at rest,",
        1,
    );
    let root = root.to_str().expect("UTF-8 root");
    let run = run_product(
        &spec_bin(),
        home,
        cwd,
        &[
            "--root",
            root,
            "propose",
            "interpretation",
            "RULE-STAM-REGEN",
            "--base",
            &base,
            "--decision",
            "DEC-0023",
            "--how",
            "Rest is any speed under 40 % of walking.",
            "--why",
            "DEC-0023 says rest; the rule names no speed.",
            "--text-file",
            "-",
            "--rationale",
            "Carry DEC-0023 into the rule.",
            "--author-role",
            "spec-author",
        ],
        text.as_bytes(),
    );
    run.code(0);
    let id = run.stdout.lines().next().unwrap_or_default().to_owned();
    assert!(id.starts_with("PR-"), "not stored: {}", run.show());
    id
}

/// A section ID with a Cyrillic capital A (U+0410) among Latin letters.
const LOOKALIKE: &str = "RULE-LOOK\u{0410}LIKE";

/// A git copy of A at `dir` served as `slug`, `change` applied before the
/// commit.
fn check_copy(
    scratch: &Scratch,
    dir: &str,
    slug: &str,
    change: impl FnOnce(&std::path::Path),
) -> std::path::PathBuf {
    let root = scratch.copy("spec-a", dir);
    let config = fs::read_to_string(root.join("specengine.toml")).expect("config");
    assert_eq!(config.matches("slug = \"lantern-keep\"").count(), 1);
    fs::write(
        root.join("specengine.toml"),
        config.replace("slug = \"lantern-keep\"", &format!("slug = \"{slug}\"")),
    )
    .expect("config");
    change(&root);
    let git = scratch.git();
    git.run(
        &root,
        &["init", "-q", "--template=", "--initial-branch=main"],
    );
    git.quiet(&root);
    git.run(&root, &["add", "-A"]);
    git.run(&root, &["commit", "-q", "-m", "fixture"]);
    root
}

/// The file's text: one line per type, in the order above.
fn render(sets: &[(&str, Vec<String>)]) -> String {
    let mut out = String::from("{\n");
    for (index, (name, keys)) in sets.iter().enumerate() {
        let list: Vec<String> = keys.iter().map(|key| format!("\"{key}\"")).collect();
        out.push_str(&format!("  \"{name}\": [{}]", list.join(", ")));
        out.push_str(if index + 1 < sets.len() { ",\n" } else { "\n" });
    }
    out.push_str("}\n");
    out
}

#[test]
fn ac09_the_daemons_key_sets_are_fixtures_daemon_keys_json() {
    let sets = daemon_key_sets();
    let text = render(&sets);
    // The counts the spec names: 4 project keys, 12 inbox-entry keys
    // (decision-staging: `staged_at` after `record_id`, never `staged`).
    assert_eq!(sets[0].1, ["slug", "name", "root", "branch"]);
    // docs/features/plain-questions.md "Acceptance criteria" PQ10: 13,
    // `gist` after `summary`.
    assert_eq!(sets[1].1.len(), 13, "{:?}", sets[1].1);
    assert!(!sets[1].1.contains(&"task_id".to_owned()));
    assert!(!sets[1].1.contains(&"staged".to_owned()));
    assert_eq!(
        sets[1].1[9..],
        ["summary", "gist", "record_id", "staged_at"]
    );
    // docs/features/task-package.md "Data", AC-10: the review document
    // gains `task_id` after `choice`; decision-staging `staged`,
    // `staged_at` after it, before `notes`; docs/features/kind-interpretation.md
    // `interpretation` after `staged_at`: 46 keys; docs/features/rev-discipline.md
    // `revisions` after `conflict`: 47; docs/features/drift-queue.md `drift`
    // after `revisions`: 48.
    // docs/features/card-questions.md: `card_id`, `why` after
    // `interpretation`: 50.
    // docs/features/intake-similar.md "Acceptance criteria" IS10: `similar`
    // after `why` (null on every route), 51 keys, no set added.
    // docs/features/plain-questions.md "Acceptance criteria" PQ10: `gist`,
    // `matters` after `summary`, 53 keys, no set added.
    // docs/features/collision-pairs.md "Acceptance criteria" PP8: `pair`
    // after `evidence`, 54 keys.
    // docs/features/department-practices.md "Proposals: `cited`": `cited` last, 55
    // keys. docs/features/comments.md "HTTP": `comment_id` after
    // `why`, 56 keys.
    assert_eq!(sets[2].0, "Proposal");
    assert_eq!(sets[2].1.len(), 57, "{:?}", sets[2].1);
    let evidence = sets[2].1.iter().position(|key| key == "evidence");
    assert_eq!(
        sets[2].1[evidence.expect("evidence")..evidence.expect("evidence") + 3],
        ["evidence", "pair", "options"],
        "{:?}",
        sets[2].1
    );
    let summary = sets[2].1.iter().position(|key| key == "summary");
    assert_eq!(
        sets[2].1[summary.expect("summary")..summary.expect("summary") + 4],
        ["summary", "gist", "matters", "working_answer"],
        "{:?}",
        sets[2].1
    );
    let conflict = sets[2].1.iter().position(|key| key == "conflict");
    assert_eq!(
        sets[2].1[conflict.expect("conflict") + 1..conflict.expect("conflict") + 3],
        ["revisions", "drift"],
        "{:?}",
        sets[2].1
    );
    assert_eq!(
        sets[2].1[45..],
        [
            "choice",
            "task_id",
            "staged",
            "staged_at",
            "interpretation",
            "card_id",
            "why",
            "comment_id",
            "ref_id",
            "similar",
            "notes",
            "cited"
        ]
    );
    // ui-live's nine: 11, 7, 8, 2; 6, 7, 8, 6, 2 keys; a finding's `fix`
    // and `debt` both there; a plain check never sends a base's keys.
    let names: Vec<&str> = sets.iter().map(|(name, _)| *name).collect();
    assert_eq!(
        names.len(),
        195,
        "{names:?} (health-left: 41 -> 44; rev-discipline: 45; drift-queue: 46; \
         health-code: 56; roadmap-screen: 66; bundle-bindings: 67; tested-reads: 68; \
         health-drift: 74; ui-node-bindings: 76; lock-diff: 81; flow-read: 86; \
         board-ui: 98; card-trace: 105; trace-views: 106; hub-identity: 107; hub-team: 108; \
         hub-confirm: 109; hub-git: 110; workspaces: 113; card-tasks: 114; \
         flow-scenario: 115; card-questions: 118; department-split: 121; task-mandate: 122; \
         node-history: 124; upstream-signal: 126; delivery-analytics: 137; \
         direction-catalog: 140; department-overview: 143; collision-pairs: 145; \
         delivery-timeline: 148; usage-orphans: 151; scope-rings: 154; corpus-map: 160; \
         auto-feed: 168; hub-auto: 169; doc-library: 174; department-practices: 176; \
         specengine-guide: 181; comments: 187; work-references: 192; \
         reference-promotion: 193; claims-coverage: 195)"
    );
    let counts: Vec<(&str, usize)> = sets[6..15]
        .iter()
        .map(|(name, keys)| (*name, keys.len()))
        .collect();
    assert_eq!(
        counts,
        [
            // docs/features/corpus-map.md CM4, CM5: `both`, `kinds`.
            ("GraphView", 13),
            ("GraphNode", 7),
            ("GraphEdge", 8),
            ("FollowedType", 2),
            ("CheckReport", 6),
            ("CheckCounts", 7),
            ("CheckFinding", 8),
            ("DebtEntry", 6),
            ("CheckCause", 2),
        ]
    );
    let finding = &sets[12].1;
    assert!(finding.contains(&"fix".to_owned()) && finding.contains(&"debt".to_owned()));
    for (name, keys) in &sets[10..13] {
        assert!(
            !keys.contains(&"new_debt".to_owned()) && !keys.contains(&"introduced".to_owned()),
            "{name}: {keys:?}"
        );
    }
    // ui-live-tasks' seventeen (docs/features/ui-live-tasks.md
    // "Key sets"), in that order, with their counts; the package's 26 keys in
    // the canon's order (`roadmap` after `bundle` since
    // docs/features/roadmap-surfaces.md, Q-D, Q-H: no set of its own until
    // 3a), its `runs` items the seven of a run; 29 since
    // docs/features/comments.md (`comments` after `practices`); 30 since
    // docs/features/work-references.md (`references` after `comments`).
    let counts: Vec<(&str, usize)> = sets[15..32]
        .iter()
        .map(|(name, keys)| (*name, keys.len()))
        .collect();
    assert_eq!(
        counts,
        [
            ("TaskList", 2),
            ("TaskListEntry", 6),
            ("TaskNotFound", 2),
            // docs/features/department-practices.md: `practices` after
            // `bundle`, 28.
            // 31 since docs/features/reference-promotion.md
            // (`spec_references`).
            ("TaskPackage", 31),
            ("TaskTarget", 4),
            ("TaskCriterion", 2),
            ("TaskAssumption", 2),
            ("TaskProposal", 6),
            ("OwnerNote", 2),
            ("SpecSnapshot", 3),
            ("SnapshotPlace", 4),
            ("SnapshotNode", 3),
            ("SnapshotDiff", 5),
            ("TaskClaim", 4),
            ("TaskRun", 7),
            // docs/features/department-practices.md: `disciplines`, 4.
            ("TaskBundle", 4),
            ("Author", 4),
        ]
    );
    assert_eq!(sets[18].1[..2], ["schema_version", "id"]);
    // docs/features/tested-reads.md "Daemon and UI": `tested` the 17th,
    // after `bindings`.
    assert_eq!(sets[18].1[15..17], ["bindings", "tested"]);
    // `comments` after `practices` since docs/features/comments.md,
    // `references` after it since docs/features/work-references.md,
    // `spec_references` after that since
    // docs/features/reference-promotion.md.
    assert_eq!(
        sets[18].1[21..27],
        [
            "bundle",
            "practices",
            "comments",
            "references",
            "spec_references",
            "roadmap"
        ]
    );
    assert_eq!(sets[18].1[30], "notes");
    assert_eq!(
        sets[29].1,
        [
            "run",
            "role",
            "started_at",
            "ended_at",
            "outcome",
            "summary",
            "changed_files"
        ]
    );
    // decision-staging's two, last: the stage's shapes, keys in the canon's
    // order ("The stage").
    assert_eq!(sets[32].0, "StagedApprove");
    // docs/features/rev-discipline.md: `editorial` after `canon`, 7 keys.
    assert_eq!(
        sets[32].1,
        [
            "decision",
            "option",
            "answer",
            "canon",
            "editorial",
            "note",
            "span_hash"
        ]
    );
    assert_eq!(sets[33].0, "StagedReject");
    assert_eq!(sets[33].1, ["decision", "reason"]);
    // ui-round's six, last (docs/features/ui-round.md "Data", T-04): the
    // sheet and its parts as `docs/canon/round.md` "JSON" sends them, the
    // answers document and its entry.
    let round: Vec<&str> = sets[34..40].iter().map(|(name, _)| *name).collect();
    assert_eq!(
        round,
        [
            "RoundSheet",
            "RoundItem",
            "RoundTarget",
            "RoundTask",
            "RoundAnswersOutcome",
            "RoundAnswerEntry"
        ]
    );
    // docs/features/plain-questions.md "Acceptance criteria" PQ10: 21,
    // `gist` and `matters` after `summary`; docs/features/collision-pairs.md
    // PP8: 22, `pair` after `evidence`.
    assert_eq!(sets[35].1.len(), 22, "{:?}", sets[35].1);
    let evidence = sets[35].1.iter().position(|key| key == "evidence");
    assert_eq!(
        sets[35].1[evidence.expect("evidence")..evidence.expect("evidence") + 3],
        ["evidence", "pair", "targets"],
        "{:?}",
        sets[35].1
    );
    assert_eq!(
        sets[35].1[4..7],
        ["summary", "gist", "matters"],
        "{:?}",
        sets[35].1
    );
    assert_eq!(sets[37].1, ["id", "status", "title"]);
    assert_eq!(sets[38].1, ["project", "answers", "notes"]);
    assert_eq!(
        sets[39].1,
        ["id", "outcome", "stage", "staged_at", "replaced", "reason"]
    );
    // kind-interpretation's one ("Data", "Daemon keys").
    assert_eq!(sets[40].0, "Interpretation");
    assert_eq!(sets[40].1, ["decision", "how", "why"]);
    // health-left's three (docs/features/health-left.md "Data"); the health
    // document gains `code`, `assumes`, `unbound` after `notes`
    // (docs/features/health-code.md "The document"), then `drift`
    // (docs/features/health-drift.md "Data"), then `orphans`
    // (docs/features/usage-orphans.md UO9).
    assert_eq!(sets[41].0, "HealthReport");
    assert_eq!(
        sets[41].1,
        [
            "documents",
            "amendments",
            "notes",
            "code",
            "assumes",
            "unbound",
            "drift",
            "orphans"
        ]
    );
    assert_eq!(sets[42].0, "UnappliedAmendment");
    assert_eq!(
        sets[42].1,
        ["path", "id", "title", "class", "status", "links"]
    );
    // docs/features/doc-modal.md DM-2: the other end's `title` and
    // `end_kind`, after `name`.
    assert_eq!(sets[43].0, "ShownLink");
    assert_eq!(
        sets[43].1,
        [
            "type", "origin", "at", "name", "title", "end_kind", "written", "path", "line",
            "state", "reason"
        ]
    );
    // rev-discipline's one: docs/features/rev-discipline.md
    // "Review document, stage, queue" ("5 keys", `refused` last).
    assert_eq!(sets[44].0, "RevisionRow");
    assert_eq!(sets[44].1, ["id", "rev", "to", "lock_entries", "refused"]);
    // drift-queue's one:
    // `docs/features/drift-queue.md` "Review, inbox, round, stage"
    // (`{hash, rows, more}` as stored, rows untyped).
    assert_eq!(sets[45].0, "DriftEvidence");
    assert_eq!(sets[45].1, ["hash", "rows", "more"]);
    // health-code's ten, in "The document"'s order (AC-9).
    let ten: Vec<(&str, Vec<String>)> = sets[46..56].to_vec();
    let want: [(&str, &[&str]); 10] = [
        ("HealthCode", &["files", "rs", "ron", "skipped"]),
        ("HealthAssumes", &["state", "causes", "counts", "rows"]),
        ("HealthUnbound", &["state", "causes", "counts", "rows"]),
        (
            "AssumesCounts",
            &[
                "markers",
                "rows",
                "pending",
                "as_assumed",
                "otherwise",
                "applied",
                "rejected",
                "unknown",
                "archived",
                "in_question",
            ],
        ),
        (
            "AssumesRow",
            &[
                "id", "state", "path", "line", "column", "relation", "proposal", "node",
            ],
        ),
        (
            "AssumedProposal",
            &[
                "kind",
                "status",
                "choice",
                "record_id",
                "record_path",
                "reason",
            ],
        ),
        (
            "AssumedNode",
            &["id", "path", "line", "status", "successor", "proposals"],
        ),
        // docs/features/claims-coverage.md "Data": `coverage` last.
        (
            "UnboundCounts",
            &["rules", "selected", "bound", "unbound", "coverage"],
        ),
        (
            "UnboundRow",
            &[
                "id", "kind", "title", "path", "line", "rules", "mentions", "markers",
            ],
        ),
        (
            "UnboundMarker",
            &[
                "path", "line", "column", "relation", "id_state", "binding", "reason",
            ],
        ),
    ];
    assert_eq!(ten.len(), want.len(), "{names:?}");
    for ((name, keys), (want_name, want_keys)) in ten.iter().zip(want) {
        assert_eq!(*name, want_name);
        assert_eq!(keys, want_keys, "{name}");
    }
    // roadmap-screen's ten, last (TE-1): `docs/canon/spec-roadmap.md`
    // "Command"'s JSON, every key present, in order; the package's
    // `roadmap` as `docs/canon/task-package.md` "Package" sends it.
    let roadmap: Vec<(&str, Vec<String>)> = sets[56..66].to_vec();
    let want: [(&str, &[&str]); 10] = [
        (
            "RoadmapDocument",
            &[
                "release",
                "pool",
                "reason",
                "prefix",
                "dir",
                "unit",
                "current",
                "counts",
                "cut",
                "total",
                "groups",
                "pool_tasks",
                "notes",
                "truncated",
                "omitted",
            ],
        ),
        ("RoadmapCounts", &["open", "done"]),
        ("RoadmapCut", &["release", "min", "max", "unestimated"]),
        ("RoadmapSum", &["min", "max", "unestimated"]),
        (
            "RoadmapGroup",
            &[
                "group", "name", "current", "mvp_cut", "open", "done", "sum", "items",
            ],
        ),
        (
            "RoadmapItem",
            &[
                "position", "id", "title", "path", "status", "release", "priority", "estimate",
                "waits_on", "cycle", "tasks",
            ],
        ),
        ("RoadmapEstimate", &["min", "max"]),
        ("RoadmapItemTask", &["id", "status"]),
        ("RoadmapPoolTask", &["id", "status", "title", "targets"]),
        (
            "TaskRoadmap",
            &[
                "item", "group", "release", "position", "of", "priority", "waits_on",
            ],
        ),
    ];
    assert_eq!(roadmap.len(), want.len(), "{names:?}");
    for ((name, keys), (want_name, want_keys)) in roadmap.iter().zip(want) {
        assert_eq!(*name, want_name);
        assert_eq!(keys, want_keys, "{name}");
    }
    assert_eq!(
        roadmap
            .iter()
            .map(|(_, keys)| keys.len())
            .collect::<Vec<_>>(),
        [15, 2, 4, 3, 8, 11, 2, 2, 4, 7]
    );
    // bundle-bindings' one, last (RD-8): the binding row's 14 keys in
    // `docs/canon/code-reads.md` "The binding row"'s order; the package
    // keeps its 26.
    assert_eq!(sets[66].0, "BindingRow");
    assert_eq!(
        sets[66].1,
        [
            "node",
            "relation",
            "file",
            "kind",
            "symbol",
            "item_kind",
            "line",
            "end_line",
            "signature",
            "layer",
            "sync",
            "category",
            "detail",
            "anchor",
        ]
    );
    // tested-reads' one, last (TE-5): 8b-1's entry, its seven keys in
    // order.
    assert_eq!(sets[67].0, "TestedRow");
    assert_eq!(
        sets[67].1,
        [
            "node",
            "state",
            "category",
            "rev",
            "node_rev",
            "commit",
            "verified_at",
        ]
    );
    // health-drift's six, last (TE-5): "Daemon keys"' order and keys.
    let six: Vec<(&str, Vec<String>)> = sets[68..74].to_vec();
    let want: [(&str, &[&str]); 6] = [
        (
            "HealthDrift",
            &["state", "causes", "counts", "rows", "tested", "notes"],
        ),
        (
            "DriftCounts",
            &[
                "rows",
                "ok",
                "fix",
                "check",
                "cannot",
                "pre_existing",
                "skipped",
            ],
        ),
        (
            "DriftRow",
            &[
                "node",
                "relation",
                "file",
                "kind",
                "symbol",
                "item_kind",
                "state",
                "category",
                "detail",
                "class",
                "pre_existing",
                "markers",
                "node_rev",
                "lock",
                "compared",
                "levels",
                "anchor",
            ],
        ),
        ("DriftMarker", &["line", "rev"]),
        ("DriftLock", &["rev", "commit", "verified_at"]),
        ("DriftLevels", &["lock", "markers", "changed"]),
    ];
    for ((name, keys), (want_name, want_keys)) in six.iter().zip(want) {
        assert_eq!(*name, want_name);
        assert_eq!(keys, want_keys, "{name}");
    }
    // ui-node-bindings' two, last (TE-1): a shown node's keys in `spec show
    // --json`'s order, `bindings` after `links`, and its bindings object's
    // three. docs/features/flow-scenario.md FS-11: 20 since `ancestors`,
    // before `links`; docs/features/node-history.md NH12: 21 since
    // `history`, after `bindings`.
    assert_eq!(sets[74].0, "ShownNode");
    assert_eq!(
        sets[74].1,
        [
            "id",
            "kind",
            "title",
            "path",
            "line",
            "end_line",
            "status",
            "rev",
            "tokens_est",
            "archived",
            "utf8",
            "sections",
            "norm_hash",
            "span_hash",
            "text",
            "truncated",
            "omitted",
            "ancestors",
            "links",
            "bindings",
            "history",
        ]
    );
    assert_eq!(sets[75].0, "ShownBindings");
    assert_eq!(sets[75].1, ["rows", "omitted", "tested"]);
    // lock-diff's five, last (TE-2): "Daemon keys"' order and keys.
    let five: Vec<(&str, Vec<String>)> = sets[76..81].to_vec();
    let want: [(&str, &[&str]); 5] = [
        ("LockDiffView", &["ref", "reason", "notes", "nodes"]),
        ("LockDiffNode", &["id", "path", "line", "rows"]),
        ("LockDiffRow", &["row", "spec", "code"]),
        ("LockDiffSpecSide", &["commit", "path", "diff"]),
        ("LockDiffCodeSide", &["blob", "file", "diff"]),
    ];
    for ((name, keys), (want_name, want_keys)) in five.iter().zip(want) {
        assert_eq!(*name, want_name);
        assert_eq!(keys, want_keys, "{name}");
    }
    // flow-read's five, last: "Output"'s order and keys;
    // docs/features/flow-scenario.md FS-11: `FlowView` 13 with `not_in_flow`
    // and `types`, `FlowNode` 16 with `in_flow`.
    let five: Vec<(&str, Vec<String>)> = sets[81..86].to_vec();
    let want: [(&str, &[&str]); 5] = [
        (
            "FlowView",
            &[
                "root",
                "reason",
                "depth",
                "notes",
                "left_out",
                "truncated",
                "omitted_nodes",
                "omitted_edges",
                "not_in_flow",
                "types",
                "gaps",
                "nodes",
                "edges",
            ],
        ),
        // docs/features/doc-modal.md DM-3: `titles`, parallel to `items`.
        (
            "FlowGap",
            &["code", "state", "count", "items", "titles", "cause"],
        ),
        (
            "FlowNode",
            &[
                "id", "kind", "title", "path", "line", "distance", "group", "stage", "start",
                "end", "in_flow", "holds", "inner", "gaps", "rollup", "counts",
            ],
        ),
        (
            "FlowEdge",
            &[
                "from", "to", "type", "kind", "when", "count", "path", "line",
            ],
        ),
        ("FlowInner", &["type", "count"]),
    ];
    for ((name, keys), (want_name, want_keys)) in five.iter().zip(want) {
        assert_eq!(*name, want_name);
        assert_eq!(keys, want_keys, "{name}");
    }
    // board-ui's twelve, last: docs/features/board-ui.md "Types" gives their
    // order, docs/canon/cards.md "Documents and events" their keys.
    let twelve: Vec<(&str, Vec<String>)> = sets[86..98].to_vec();
    let want: [(&str, &[&str]); 12] = [
        (
            "CardList",
            &["flows", "cards", "notes", "truncated", "omitted"],
        ),
        (
            "CardFlow",
            // docs/canon/cards.md "Documents and events": `return` after
            // `accept`, `null` on card-press, whose flows name none;
            // docs/features/departments.md DP-4: `title` after `name`.
            &[
                "name",
                "title",
                "disciplines",
                "columns",
                "moves",
                "accept",
                "return",
            ],
        ),
        ("CardColumn", &["id", "title"]),
        ("CardMove", &["from", "to", "by"]),
        (
            "CardRow",
            &[
                "id",
                "flow",
                "column",
                "position",
                "title",
                "discipline",
                "targets",
                "assignee",
                "reviewer",
                // docs/features/task-mandate.md M7.
                "mandate",
                "estimate",
                "due",
                "parent",
                "corrects",
                "updated_at",
                "revision",
                "accepted",
                "cancelled",
                "mark",
                "on",
                "discrepancy",
                "correction",
                // docs/features/upstream-signal.md US-12: after `correction`.
                "upstream",
            ],
        ),
        (
            "Card",
            &[
                "id",
                "flow",
                "column",
                "position",
                "title",
                "goal",
                "discipline",
                "targets",
                "mark",
                "on",
                "discrepancy",
                "correction",
                // docs/features/upstream-signal.md US-12: after `correction`.
                "upstream",
                "snapshot",
                "criteria",
                "assignee",
                "reviewer",
                // docs/features/task-mandate.md M7.
                "mandate",
                "estimate",
                "due",
                "parent",
                "corrects",
                "evidence",
                // docs/canon/cards.md "Documents and events".
                "tasks",
                // docs/features/card-questions.md D4: after `tasks`.
                "items",
                // docs/features/task-mandate.md M7: after `items`.
                "subtask_items",
                "acceptance",
                "cancellation",
                "created_by",
                "created_at",
                "updated_at",
                "revision",
                "allowed",
                "history",
                // docs/features/card-context.md CC10: after `history`,
                // `null` from the daemon, which never asks it.
                "context",
                // docs/features/department-practices.md DP14: after
                // `context`, `null` unless `?practices=true`.
                "practices",
                "cited",
                "notes",
            ],
        ),
        ("CardEvidence", &["kind", "value", "by", "at"]),
        (
            "CardAcceptance",
            &["by", "at", "note", "verdict", "departs", "discrepancy"],
        ),
        ("CardCancellation", &["by", "at", "reason"]),
        ("CardEvent", &["seq", "type", "at", "payload"]),
        (
            "CardWrite",
            &[
                "id", "flow", "column", "position", "revision", "allowed", "notes",
            ],
        ),
        ("CardNotFound", &["id", "reason"]),
    ];
    for ((name, keys), (want_name, want_keys)) in twelve.iter().zip(want) {
        assert_eq!(*name, want_name);
        assert_eq!(keys, want_keys, "{name}");
    }
    // card-trace's seven, last: docs/features/card-trace.md "Data" gives
    // their keys, in order.
    let seven: Vec<(&str, Vec<String>)> = sets[98..105].to_vec();
    let want: [(&str, &[&str]); 7] = [
        (
            "TraceDocument",
            &[
                "ref",
                "reason",
                "notes",
                "counts",
                "stages",
                "nodes",
                "truncated",
                "omitted",
            ],
        ),
        (
            "TraceCounts",
            &["no_card", "in_work", "suspect", "departed", "confirmed"],
        ),
        (
            "TraceNode",
            &[
                "id", "title", "path", "stage", "distance", "rollup", "counts", "cards", "uses",
            ],
        ),
        (
            "TraceCard",
            &[
                "id",
                "flow",
                "column",
                "title",
                "mark",
                "on",
                "discrepancy",
                "correction",
            ],
        ),
        ("TraceUse", &["id", "rollup", "cards"]),
        (
            "CardFrozen",
            &["id", "rev", "norm_hash", "within_hash", "also"],
        ),
        ("CardClearGroupWrite", &["group", "cleared", "notes"]),
    ];
    for ((name, keys), (want_name, want_keys)) in seven.iter().zip(want) {
        assert_eq!(*name, want_name);
        assert_eq!(keys, want_keys, "{name}");
    }
    // trace-views' one, last: docs/features/trace-views.md "Routes and types".
    assert_eq!(sets[105].0, "TraceStage");
    assert_eq!(sets[105].1, ["stage", "distance", "counts"]);
    // hub-identity's one, last: docs/features/hub-identity.md "Data".
    assert_eq!(sets[106].0, "Identity");
    assert_eq!(sets[106].1, ["login"]);
    // hub-team's one, last: docs/features/hub-team.md "Data".
    assert_eq!(sets[107].0, "Team");
    assert_eq!(sets[107].1, ["login", "name", "allowed"]);
    // hub-confirm's one, last: docs/features/hub-confirm.md "Data".
    assert_eq!(sets[108].0, "ConfirmRead");
    assert_eq!(sets[108].1, ["id", "question", "updated_at"]);
    // hub-git's one, last: docs/features/hub-git.md "Data".
    assert_eq!(sets[109].0, "HubSync");
    assert_eq!(sets[109].1, ["ahead", "behind", "state", "error", "at"]);
    // workspaces' three, last: docs/features/workspaces.md "The daemon".
    assert_eq!(sets[110].0, "WorkspaceDocument");
    // docs/features/hub-department.md: `default` last.
    assert_eq!(
        sets[110].1,
        ["source", "notes", "workspaces", "modules", "default"]
    );
    assert_eq!(sets[111].0, "Workspace");
    // docs/features/departments.md DP-4: `disciplines` after `flows`.
    assert_eq!(
        sets[111].1,
        [
            "name",
            "title",
            "landing",
            "sections",
            "flows",
            "disciplines",
            "module"
        ]
    );
    assert_eq!(sets[112].0, "WorkspaceModule");
    // docs/features/departments.md DP-4: `kinds` after `root`.
    assert_eq!(sets[112].1, ["name", "title", "root", "kinds"]);
    // card-tasks' one: docs/canon/cards.md "Documents and events".
    assert_eq!(sets[113].0, "CardTask");
    assert_eq!(sets[113].1, ["id", "status", "title", "stale"]);
    // docs/features/flow-scenario.md FS-11, set 115, last: a shown node's
    // `ancestors` entry.
    assert_eq!(sets[114].0, "ShownAncestor");
    assert_eq!(sets[114].1, ["id", "kind", "title", "path"]);
    // docs/features/card-questions.md K1, sets 116 to
    // 118.
    // docs/features/plain-questions.md "Acceptance criteria" PQ10: 18,
    // `gist` and `matters` after `summary`.
    assert_eq!(sets[115].0, "CardItem");
    assert_eq!(
        sets[115].1,
        [
            "id",
            "kind",
            "status",
            "summary",
            "gist",
            "matters",
            "working_answer",
            "why",
            "author",
            "created_at",
            "updated_at",
            "staged_at",
            "decided_by",
            "decided_at",
            "decision_note",
            "record_id",
            "record_path",
            "record_title"
        ]
    );
    assert_eq!(sets[116].0, "IntakeDocument");
    assert_eq!(
        sets[116].1,
        [
            "id",
            "created",
            "hits",
            "related",
            "linked",
            "diagnostics",
            "notes"
        ]
    );
    assert_eq!(sets[117].0, "IntakeMatch");
    assert_eq!(
        sets[117].1,
        ["id", "source", "status", "path", "answer", "record"]
    );
    // docs/features/department-split.md "Acceptance criteria", S7: sets 119
    // to 121, last. M: a key missing from the fixture.
    assert_eq!(sets[118].0, "CardSplit");
    assert_eq!(
        sets[118].1,
        ["dry_run", "parent", "children", "reviewer", "notes"]
    );
    assert_eq!(sets[119].0, "CardSplitParent");
    assert_eq!(
        sets[119].1,
        [
            "id",
            "created",
            "title",
            "discipline",
            "flow",
            "flow_title",
            "column",
            "targets"
        ]
    );
    assert_eq!(sets[120].0, "CardSplitChild");
    // docs/features/task-mandate.md M7: `mandate` last.
    assert_eq!(
        sets[120].1,
        [
            "id",
            "discipline",
            "flow",
            "flow_title",
            "column",
            "targets",
            "from",
            "suggested",
            "mandate"
        ]
    );
    // docs/features/task-mandate.md M7: set 122, last: `card_id`, then
    // `CardItem`'s 16 (18 since docs/features/plain-questions.md PQ10, so
    // 19). M: a key missing from the fixture.
    assert_eq!(sets[121].0, "CardSubtaskItem");
    let mut subtask_item = vec!["card_id".to_owned()];
    subtask_item.extend(sets[115].1.iter().cloned());
    assert_eq!(sets[121].1, subtask_item);
    assert_eq!(sets[121].1.len(), 19);
    // docs/features/node-history.md NH12: sets 123 and 124, last: the
    // spec's keys in its order. M: `history` out of the fixture.
    assert_eq!(sets[122].0, "ShownHistory");
    assert_eq!(sets[122].1, ["entries", "truncated", "omitted"]);
    assert_eq!(sets[123].0, "HistoryEntry");
    assert_eq!(
        sets[123].1,
        [
            "source",
            "at",
            "id",
            "change",
            "created",
            "rev",
            "rev_before",
            "by",
            "by_name",
            "proposal",
            "proposed_by",
            "proposer",
            "record",
            "title",
            "rationale",
        ]
    );
    // docs/features/upstream-signal.md US-12: sets 125 and 126, last: the
    // spec's keys in its order. M: `upstream` out of the fixture.
    assert_eq!(sets[124].0, "CardUpstream");
    assert_eq!(
        sets[124].1,
        ["parent", "mark", "on", "correction", "changes", "more"]
    );
    assert_eq!(sets[125].0, "CardUpstreamChange");
    assert_eq!(
        sets[125].1,
        [
            "seq", "at", "source", "by", "fields", "item", "kind", "record", "on"
        ]
    );
    // docs/features/delivery-analytics.md DA-11: sets 127 to 137, in the
    // document's order, each the spec's keys in its order. M: a set left out
    // of the fixture.
    let delivery: Vec<(&str, Vec<&str>)> = sets[126..137]
        .iter()
        .map(|(name, keys)| (*name, keys.iter().map(String::as_str).collect()))
        .collect();
    let counts = [
        "tasks",
        "delivered",
        "delivered_late",
        "open",
        "overdue",
        "cancelled",
        "lead_days",
    ];
    let with = |head: &[&'static str]| -> Vec<&'static str> {
        head.iter().copied().chain(counts).collect()
    };
    assert_eq!(
        delivery,
        [
            (
                "Delivery",
                vec![
                    "as_of",
                    "notes",
                    "releases",
                    "departments",
                    "total",
                    "late",
                    "timeline",
                    "truncated",
                    "omitted"
                ]
            ),
            ("DeliveryRelease", with(&["group", "release"])),
            ("DeliveryDepartment", with(&["name", "title"])),
            ("DeliveryTotal", with(&[])),
            ("LeadDays", vec!["median", "max"]),
            (
                "DeliveryLate",
                vec![
                    "id",
                    "title",
                    "flow",
                    "column",
                    "parent",
                    "group",
                    "release",
                    "departments",
                    "created_at",
                    "taken_at",
                    "accepted_at",
                    "due",
                    "days_late",
                    "lead_days",
                    "estimate",
                    "returns",
                    "reestimates",
                    "cancelled_subtasks",
                    "items",
                    "more"
                ]
            ),
            ("DeliveryReturn", vec!["at", "from", "note"]),
            ("DeliveryReestimate", vec!["at", "old", "new", "reason"]),
            ("DeliveryCancelled", vec!["id", "title", "at", "reason"]),
            ("DeliveryItem", vec!["id", "kind", "status"]),
            (
                "DeliveryMore",
                vec!["returns", "reestimates", "cancelled_subtasks", "items"]
            ),
        ]
    );
    // docs/features/direction-catalog.md DC-9: sets 138 to 140, in the
    // document's order, each the spec's keys in its order: a row the tree's
    // eight keys, then its five. M: a set left out of the fixture.
    let catalog: Vec<(&str, Vec<&str>)> = sets[137..140]
        .iter()
        .map(|(name, keys)| (*name, keys.iter().map(String::as_str).collect()))
        .collect();
    assert_eq!(
        catalog,
        [
            (
                "Catalog",
                vec!["kinds", "archive", "notes", "rows", "truncated", "omitted"]
            ),
            (
                "CatalogRow",
                vec![
                    "id",
                    "kind",
                    "title",
                    "path",
                    "line",
                    "rev",
                    "status",
                    "archived",
                    "state",
                    "open_items",
                    "tasks",
                    "tasks_open",
                    "used_by",
                    "mentioned_by",
                    "orphan",
                    "last_change"
                ]
            ),
            (
                "CatalogChange",
                vec!["at", "by", "by_name", "commit", "proposal", "of_file"]
            ),
        ]
    );
    // docs/features/department-overview.md DO10: sets 141 to 143, last, in
    // the document's order, each the spec's keys in its order; DO5: none an
    // age. M: a set left out of the fixture; an `oldest_open_item_days` key.
    let counts: Vec<(&str, Vec<&str>)> = sets[140..143]
        .iter()
        .map(|(name, keys)| (*name, keys.iter().map(String::as_str).collect()))
        .collect();
    assert_eq!(
        counts,
        [
            (
                "CardCounts",
                vec![
                    "flows",
                    "columns",
                    "by_flow",
                    "agent_tasks",
                    "notes",
                    "truncated",
                    "omitted"
                ]
            ),
            (
                "CardColumnCount",
                vec![
                    "flow",
                    "column",
                    "open",
                    "accepted",
                    "cancelled",
                    "open_subtasks"
                ]
            ),
            (
                "CardFlowCount",
                vec![
                    "flow",
                    "open_items",
                    "oldest_open_item",
                    "ready_parents",
                    "review_agent_tasks"
                ]
            ),
        ]
    );
    for (name, keys) in &counts {
        for key in keys {
            assert!(
                !key.split('_')
                    .any(|word| ["age", "days", "ago"].contains(&word)),
                "DO5: {name} serves an age: `{key}`"
            );
        }
    }
    // docs/features/collision-pairs.md PP8: sets 144 and 145, each the
    // spec's keys in its order. M: a set left out of the fixture.
    let pairs: Vec<(&str, Vec<&str>)> = sets[143..145]
        .iter()
        .map(|(name, keys)| (*name, keys.iter().map(String::as_str).collect()))
        .collect();
    assert_eq!(
        pairs,
        [
            ("Pair", vec!["left", "right", "other"]),
            ("PairSide", vec!["id", "title", "path", "evidence"]),
        ]
    );
    // docs/features/delivery-timeline.md DT6: sets 146 to 148, in the
    // document's order, each the spec's keys in its order; no key
    // names a person or an estimate. M: a set left out of the fixture.
    let timeline: Vec<(&str, Vec<&str>)> = sets[145..148]
        .iter()
        .map(|(name, keys)| (*name, keys.iter().map(String::as_str).collect()))
        .collect();
    assert_eq!(
        timeline,
        [
            ("DeliveryTimeline", vec!["from", "to", "markers", "tasks"]),
            (
                "DeliveryMarker",
                vec!["group", "release", "first_taken_at", "last_accepted_at"]
            ),
            (
                "DeliveryTask",
                vec![
                    "id",
                    "title",
                    "flow",
                    "group",
                    "release",
                    "departments",
                    "created_at",
                    "taken_at",
                    "accepted_at",
                    "due",
                    "days_late"
                ]
            ),
        ]
    );
    for (name, keys) in &timeline {
        for key in keys {
            assert!(
                ![
                    "assignee",
                    "reviewer",
                    "created_by",
                    "estimate",
                    "by",
                    "actor"
                ]
                .iter()
                .any(|banned| key.contains(banned)),
                "{name} serves `{key}`"
            );
        }
    }
    // docs/features/usage-orphans.md UO9: sets 149 to 151, last, in "Data"'s
    // order, each the spec's keys in its order. M: a set left out of the
    // fixture.
    let usage: Vec<(&str, Vec<&str>)> = sets[148..151]
        .iter()
        .map(|(name, keys)| (*name, keys.iter().map(String::as_str).collect()))
        .collect();
    assert_eq!(
        usage,
        [
            ("LinkUsage", vec!["used_by", "mentioned_by"]),
            ("HealthOrphans", vec!["live", "rows", "notes"]),
            (
                "HealthOrphan",
                vec![
                    "name",
                    "id",
                    "kind",
                    "title",
                    "path",
                    "line",
                    "status",
                    "tasks",
                    "tasks_open"
                ]
            ),
        ]
    );
    // docs/features/scope-rings.md SR4 and docs/features/corpus-map.md CM3:
    // sets 152 to 160, in "Data"'s order, each the spec's keys in its
    // order. M: a set left out of the fixture.
    let added: Vec<(&str, Vec<&str>)> = sets[151..160]
        .iter()
        .map(|(name, keys)| (*name, keys.iter().map(String::as_str).collect()))
        .collect();
    assert_eq!(
        added,
        [
            ("Rings", vec!["notes", "rings"]),
            ("Ring", vec!["title", "root", "kinds", "sectors"]),
            (
                "RingSector",
                vec![
                    "name", "id", "kind", "title", "path", "line", "status", "state"
                ]
            ),
            (
                "MapDocument",
                vec![
                    "archive", "notes", "counts", "nodes", "edges", "parents", "ghosts"
                ]
            ),
            (
                "MapCounts",
                vec![
                    "documents",
                    "sections",
                    "edges",
                    "parents",
                    "ghosts",
                    "orphans"
                ]
            ),
            (
                "MapNode",
                vec![
                    "name",
                    "id",
                    "kind",
                    "title",
                    "path",
                    "line",
                    "of",
                    "status",
                    "archived",
                    "used_by",
                    "mentioned_by",
                    "orphan"
                ]
            ),
            ("MapEdge", vec!["src", "dst", "type", "weak", "places"]),
            ("MapParent", vec!["child", "parent"]),
            ("MapGhost", vec!["written", "reason", "sources", "places"]),
        ]
    );
    // docs/features/auto-feed.md FD3: sets 161 to 168, each "Data"'s keys
    // in its order. M: a set left out of the fixture.
    let feed: Vec<(&str, Vec<&str>)> = sets[160..168]
        .iter()
        .map(|(name, keys)| (*name, keys.iter().map(String::as_str).collect()))
        .collect();
    assert_eq!(
        feed,
        [
            (
                "Feed",
                vec![
                    "auto", "after", "last_seq", "more", "entries", "needs_me", "notes"
                ]
            ),
            (
                "FeedEntry",
                vec![
                    "seq", "at", "type", "task", "proposal", "card", "line", "title", "status",
                    "by", "outcome", "summary", "commit", "reason", "detail", "path", "lane"
                ]
            ),
            (
                "FeedNeedsMe",
                vec!["held", "open", "failed_runs", "gate_observed", "unlanded"]
            ),
            (
                "FeedHeld",
                vec![
                    "seq", "at", "pack", "task", "line", "proposal", "act", "reason", "detail"
                ]
            ),
            (
                "FeedOpen",
                vec!["id", "kind", "target_id", "task_id", "created_at"]
            ),
            (
                "FeedFailedRun",
                vec!["task", "run", "outcome", "summary", "ended_at"]
            ),
            (
                "FeedGateObserved",
                vec!["seq", "at", "path", "zone", "branch"]
            ),
            ("FeedUnlanded", vec!["task", "status", "pack"]),
        ]
    );
    // docs/features/hub-auto.md HA7: set 169; `Proposal` without it.
    assert_eq!(sets[168].0, "Delegated");
    assert_eq!(sets[168].1, ["by", "rule", "commit"]);
    // docs/features/department-practices.md DP14: sets 175 and 176.
    assert_eq!(sets[174].0, "CardPractice");
    assert_eq!(
        sets[174].1,
        ["name", "title", "path", "disciplines", "rules"]
    );
    assert_eq!(sets[175].0, "Cited");
    assert_eq!(sets[175].1, ["written", "name", "title", "path"]);
    // docs/features/specengine-guide.md GU6: sets 177 to 181, last, each
    // "Data"'s keys in order.
    let guide: Vec<(&str, Vec<&str>)> = sets[176..181]
        .iter()
        .map(|(name, keys)| (*name, keys.iter().map(String::as_str).collect()))
        .collect();
    assert_eq!(
        guide,
        [
            ("GuideIndex", vec!["topics"]),
            ("GuideTopic", vec!["topic", "title", "summary", "rules"]),
            (
                "GuidePage",
                vec![
                    "topic",
                    "title",
                    "summary",
                    "summarises",
                    "reviewed",
                    "rules",
                    "text"
                ]
            ),
            ("GuideRule", vec!["id", "title", "line"]),
            ("GuideRuleRead", vec!["topic", "rule", "text"]),
        ]
    );
    // docs/features/comments.md "HTTP": sets 182 to 187, last,
    // each "Data"'s keys in order.
    let comments: Vec<(&str, Vec<&str>)> = sets[181..187]
        .iter()
        .map(|(name, keys)| (*name, keys.iter().map(String::as_str).collect()))
        .collect();
    assert_eq!(
        comments,
        [
            (
                "CommentList",
                vec!["on", "total", "comments", "next_before", "notes"]
            ),
            (
                "Comment",
                vec![
                    "id",
                    "on",
                    "on_rev",
                    "reply_to",
                    "actor",
                    "author",
                    "version",
                    "body",
                    "mentions",
                    "created_at",
                    "updated_at",
                    "deleted",
                    "items"
                ]
            ),
            ("CommentOn", vec!["kind", "id"]),
            ("CommentDeleted", vec!["by", "at"]),
            ("CommentItem", vec!["id", "kind", "status"]),
            (
                "MentionList",
                vec!["login", "comments", "next_before", "notes"]
            ),
        ]
    );
    // docs/features/work-references.md "Documents": sets 188 to 192, last,
    // each "Data"'s keys in order.
    let references: Vec<(&str, Vec<&str>)> = sets[187..192]
        .iter()
        .map(|(name, keys)| (*name, keys.iter().map(String::as_str).collect()))
        .collect();
    assert_eq!(
        references,
        [
            (
                "Reference",
                vec![
                    "id",
                    "on",
                    "on_rev",
                    "actor",
                    "author",
                    "kind",
                    "title",
                    "matters",
                    "url",
                    "name",
                    "b3",
                    "agent_b3",
                    "size",
                    "media",
                    "class",
                    "inline",
                    "meta",
                    "file",
                    "warning",
                    "created_at",
                    "deleted"
                ]
            ),
            (
                "ReferenceMeta",
                vec!["width", "height", "duration_ms", "triangles"]
            ),
            ("ReferenceDeleted", vec!["by", "at"]),
            (
                "ReferenceList",
                // `in_spec` after `notes` since docs/features/reference-promotion.md.
                vec![
                    "on",
                    "total",
                    "references",
                    "next_before",
                    "notes",
                    "in_spec"
                ]
            ),
            (
                "BlobStored",
                vec![
                    "b3",
                    "size",
                    "media",
                    "class",
                    "inline",
                    "meta",
                    "agent_ready",
                    "needs_matters",
                    "warning",
                    "stored"
                ]
            ),
        ]
    );
    // docs/canon/work-references-promotion-surfaces.md "Documents and text": `InSpec`,
    // set 193.
    assert_eq!(
        sets[192],
        (
            "InSpec",
            vec![
                "node".to_owned(),
                "document".to_owned(),
                "path".to_owned(),
                "matters".to_owned()
            ]
        )
    );
    // docs/features/claims-coverage.md "Data", CV3: `UnboundCounts` gains
    // `coverage` last; `UnboundCoverage` and `CoverageGroup`, sets 194 and
    // 195, last.
    let unbound_counts = sets
        .iter()
        .find(|(name, _)| *name == "UnboundCounts")
        .expect("UnboundCounts");
    assert_eq!(
        unbound_counts.1,
        ["rules", "selected", "bound", "unbound", "coverage"]
    );
    let coverage: Vec<(&str, Vec<&str>)> = sets[193..]
        .iter()
        .map(|(name, keys)| (*name, keys.iter().map(String::as_str).collect()))
        .collect();
    assert_eq!(
        coverage,
        [
            ("UnboundCoverage", vec!["code", "tests"]),
            ("CoverageGroup", vec!["selected", "bound", "percent"]),
        ]
    );
    assert_eq!(sets.len(), 195);
    // docs/features/doc-library.md DL2: sets 170 to 174, each "Data"'s
    // keys in order.
    let library: Vec<(&str, Vec<&str>)> = sets[169..174]
        .iter()
        .map(|(name, keys)| (*name, keys.iter().map(String::as_str).collect()))
        .collect();
    assert_eq!(
        library,
        [
            (
                "Library",
                vec!["archive", "notes", "counts", "rows", "truncated", "omitted"]
            ),
            (
                "LibraryCounts",
                vec!["documents", "archived", "decisions", "behind", "orphans"]
            ),
            (
                "LibraryRow",
                vec![
                    "name",
                    "id",
                    "path",
                    "title",
                    "class",
                    "kind",
                    "status",
                    "archived",
                    "tier",
                    "owner",
                    "reviewed",
                    "scope",
                    "tags",
                    "disciplines",
                    "rev",
                    "parent",
                    "modules",
                    "used_by",
                    "mentioned_by",
                    "orphan",
                    "last_change",
                    "decisions",
                    "behind"
                ]
            ),
            (
                "LibraryDecision",
                vec![
                    "name",
                    "id",
                    "title",
                    "path",
                    "status",
                    "group",
                    "date",
                    "section",
                    "last_change",
                    "newer"
                ]
            ),
            (
                "LibraryChange",
                vec!["at", "by", "by_name", "commit", "proposal"]
            ),
        ]
    );
    let proposal = &sets.iter().find(|(name, _)| *name == "Proposal").unwrap().1;
    assert!(
        !proposal.iter().any(|key| key == "delegated"),
        "{proposal:?}"
    );
    // docs/features/corpus-map.md CM4, CM5: `both` and `kinds` right after
    // `impact`.
    assert_eq!(
        sets[6].1[..6],
        ["ref", "reason", "impact", "both", "kinds", "types"],
        "{:?}",
        sets[6].1
    );
    assert_eq!(sets[91].0, "Card");
    // docs/features/card-context.md CC10: 35, `context` right after
    // `history`; docs/features/upstream-signal.md US-12: 36, `upstream`
    // right after `correction`; docs/features/department-practices.md
    // DP14: 38, `practices` and `cited` right after `context`. M: `context`
    // out of the fixture.
    assert_eq!(sets[91].1.len(), 38);
    let context_at = sets[91].1.iter().position(|key| key == "context");
    assert_eq!(
        sets[91].1[context_at.expect("context") + 1..context_at.expect("context") + 3],
        ["practices", "cited"],
        "{:?}",
        sets[91].1
    );
    let correction = sets[91].1.iter().position(|key| key == "correction");
    assert_eq!(
        sets[91].1[correction.expect("correction") + 1],
        "upstream",
        "{:?}",
        sets[91].1
    );
    let history = sets[91].1.iter().position(|key| key == "history");
    assert_eq!(
        sets[91].1[history.expect("history") + 1],
        "context",
        "{:?}",
        sets[91].1
    );
    let reviewer = sets[91].1.iter().position(|key| key == "reviewer");
    let items_at = sets[91].1.iter().position(|key| key == "items");
    assert_eq!(
        sets[91].1[reviewer.expect("reviewer") + 1],
        "mandate",
        "{:?}",
        sets[91].1
    );
    assert_eq!(
        sets[91].1[items_at.expect("items") + 1],
        "subtask_items",
        "{:?}",
        sets[91].1
    );
    assert_eq!(sets[90].0, "CardRow");
    // docs/features/upstream-signal.md US-12: 23, `upstream` last, right
    // after `correction`.
    assert_eq!(sets[90].1.len(), 23);
    assert_eq!(sets[90].1[21..], ["correction", "upstream"]);
    let reviewer = sets[90].1.iter().position(|key| key == "reviewer");
    assert_eq!(sets[90].1[reviewer.expect("reviewer") + 1], "mandate");
    let path = repository_root().join("fixtures").join("daemon-keys.json");
    if std::env::var_os("SPECENGINE_WRITE_DAEMON_KEYS").is_some_and(|value| value == "1") {
        fs::write(&path, &text).expect("write fixtures/daemon-keys.json");
        return;
    }
    let written = fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "{}: {error}; regenerate it with SPECENGINE_WRITE_DAEMON_KEYS=1 \
             cargo nextest run -p specengine-http --test daemon_keys",
            path.display()
        )
    });
    assert_eq!(
        written, text,
        "fixtures/daemon-keys.json is the daemon's key sets on A (regenerate with \
         SPECENGINE_WRITE_DAEMON_KEYS=1 only when the documents change on purpose)"
    );
}

/// docs/features/kind-decision.md AC-T4 ("Data": `fixtures/daemon-keys.json`
/// unchanged, no new key): the fixture holds 181 sets (41 until
/// docs/features/health-left.md added its three, AC-T2,
/// docs/features/rev-discipline.md its `RevisionRow`, TE-3,
/// docs/features/drift-queue.md its `DriftEvidence`, TE-11,
/// docs/features/health-code.md its ten, AC-9,
/// docs/features/roadmap-screen.md its ten, TE-1, and
/// docs/features/bundle-bindings.md its `BindingRow`, RD-8, and
/// docs/features/tested-reads.md its `TestedRow`, TE-5,
/// docs/features/health-drift.md its six, TE-5,
/// docs/features/ui-node-bindings.md its two, TE-1, and
/// docs/features/lock-diff.md its five, TE-2, and
/// docs/features/flow-read.md its five, and
/// docs/features/board-ui.md its twelve, AC-09, and
/// docs/features/card-trace.md its seven, and
/// docs/features/trace-views.md its `TraceStage`, and
/// docs/features/hub-identity.md its `Identity`, and
/// docs/features/hub-team.md its `Team`, and
/// docs/features/hub-confirm.md its `ConfirmRead`, and
/// docs/features/hub-git.md its `HubSync`, and
/// docs/features/workspaces.md its three, and
/// docs/features/card-tasks.md its `CardTask`, and
/// docs/features/flow-scenario.md its `ShownAncestor`, and
/// docs/features/card-questions.md its three, and
/// docs/features/department-split.md its three, and
/// docs/features/task-mandate.md its `CardSubtaskItem`, and
/// docs/features/node-history.md its two, NH12, and
/// docs/features/upstream-signal.md its two, US-12, and
/// docs/features/delivery-analytics.md its eleven, DA-11, and
/// docs/features/direction-catalog.md its three, DC-9, and
/// docs/features/department-overview.md its three, DO10, and
/// docs/features/collision-pairs.md its two, PP8, and
/// docs/features/delivery-timeline.md its three, DT6, and
/// docs/features/usage-orphans.md its three, UO9, and
/// docs/features/scope-rings.md its three, SR4, and
/// docs/features/corpus-map.md its six, CM3, and
/// docs/features/auto-feed.md its eight, FD3, and
/// docs/features/hub-auto.md its `Delegated`, HA7, and
/// docs/features/doc-library.md its five, DL2, and
/// docs/features/department-practices.md its two, DP14, and
/// docs/features/specengine-guide.md its five, GU6); a decision
/// raised through `spec propose decision` (with its patch's linked update,
/// a staged answer) is served with the fixture's `Proposal` keys in order
/// (its update's review too), its stage with `StagedApprove`'s, its inbox
/// entries with `InboxEntry`'s, its round item with `RoundItem`'s and
/// `RoundTarget`'s. M: a review key added.
#[test]
fn kind_decision_ac_t4_a_decision_is_served_with_the_fixture_key_sets() {
    let text = fs::read_to_string(repository_root().join("fixtures/daemon-keys.json"))
        .expect("fixtures/daemon-keys.json");
    let fixture: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    let sets = fixture.as_object().expect("an object of sets");
    assert_eq!(
        sets.len(),
        195,
        "195 sets: 41, health-left's three (docs/features/health-left.md AC-T2), \
         rev-discipline's `RevisionRow` (TE-3), drift-queue's `DriftEvidence`, \
         health-code's ten (AC-9), roadmap-screen's ten (TE-1), \
         bundle-bindings' `BindingRow` (RD-8), tested-reads' `TestedRow` (TE-5), \
         health-drift's six (TE-5), ui-node-bindings' two (TE-1), \
         lock-diff's five (TE-2), flow-read's five, board-ui's twelve (AC-09), \
         card-trace's seven, trace-views' `TraceStage`, hub-identity's `Identity`, \
         hub-team's `Team`, hub-confirm's `ConfirmRead`, hub-git's `HubSync`, \
         workspaces' three (WS-12), card-tasks' `CardTask`, flow-scenario's \
         `ShownAncestor` (FS-11), card-questions' three, department-split's three, \
         task-mandate's `CardSubtaskItem`, node-history's two (NH12), \
         upstream-signal's two (US-12), delivery-analytics' eleven (DA-11), \
         direction-catalog's three (DC-9), department-overview's three (DO10), \
         collision-pairs' two (PP8), delivery-timeline's three (DT6), \
         usage-orphans' three (UO9), scope-rings' three (SR4), corpus-map's six (CM3) and \
         auto-feed's eight (FD3) and \
         hub-auto's `Delegated` (HA7) and doc-library's five (DL2) and \
         department-practices' two (DP14) and specengine-guide's five (GU6) and \
         comments' six (docs/features/comments.md, HTTP) and work-references' five \
         (docs/features/work-references.md, Documents) and reference-promotion's `InSpec` \
         (docs/canon/work-references-promotion-surfaces.md, Documents and text) and \
         claims-coverage's two (docs/features/claims-coverage.md, CV3)"
    );
    let set = |name: &str| -> Vec<String> {
        sets[name]
            .as_array()
            .unwrap_or_else(|| panic!("no set {name}"))
            .iter()
            .map(|key| key.as_str().expect("a key").to_owned())
            .collect()
    };
    // 48 since docs/features/drift-queue.md added `drift`; 50 since
    // docs/features/card-questions.md L1 (`card_id`, `why`); 51 since
    // docs/features/intake-similar.md "Acceptance criteria" IS10; 53 since
    // docs/features/plain-questions.md "Acceptance criteria" PQ10; 54 since
    // collision-pairs PP8, 55 since docs/features/department-practices.md
    // (`cited`), 56 since docs/features/comments.md (`comment_id`), 57 since
    // docs/features/reference-promotion.md (`ref_id`).
    assert_eq!(set("Proposal").len(), 57);

    let scratch = Scratch::new("daemon-keys-kd");
    let a = scratch.repo("spec-a", "a", "main");
    let home = scratch.home("h");
    let cwd = scratch.dir("cwd");
    let shown = spec_json(&home, &cwd, &a, &["show", "RULE-STAM-REGEN"]).json();
    let node = &shown["nodes"][0];
    let rest = node["text"].as_str().expect("text").replacen(
        "Base rate 10 units/s,",
        "Base rate 10 units/s at rest,",
        1,
    );
    let input = serde_json::json!({
        "node_ids": ["RULE-STAM-REGEN"], "text": "Does regeneration wait for rest?",
        "working_answer": "Yes: it starts 1.5 s after the last stamina use.",
        "price_of_other": "Without the wait R-28 is rebalanced.",
        "proposed_patch": {"target": "RULE-STAM-REGEN", "base": node["span_hash"],
            "text": rest, "rationale": "Rest only."},
        "distinct_from": ["DEC-0023"]
    })
    .to_string();
    let run = run_product(
        &spec_bin(),
        &home,
        &a,
        &[
            "--root",
            a.to_str().unwrap(),
            "propose",
            "decision",
            "--input",
            "-",
            "--author-role",
            "developer",
        ],
        input.as_bytes(),
    );
    run.code(0);
    assert!(
        run.stdout.starts_with("PR-0001\nlinked: PR-0002\n"),
        "{}",
        run.show()
    );

    let server = Server::serve(&home, &cwd, &[&a]);
    let p = "/api/projects/lantern-keep";
    let read = server
        .get(&format!("{p}/proposals/PR-0001"))
        .status(200)
        .json();
    let updated_at = read["updated_at"].as_str().expect("updated_at");
    server
        .stage(
            &format!("{p}/proposals/PR-0001/decision"),
            &format!(
                "{{\"decision\":\"approve\",\"answer\":\"No.\",\"updated_at\":\"{updated_at}\"}}"
            ),
        )
        .status(200);
    let decision = server
        .get(&format!("{p}/proposals/PR-0001"))
        .status(200)
        .text()
        .to_owned();
    let update = server
        .get(&format!("{p}/proposals/PR-0002"))
        .status(200)
        .text()
        .to_owned();
    assert!(decision.contains("\"kind\":\"decision\""), "{decision}");
    assert_eq!(keys_of(&decision), set("Proposal"), "the decision's review");
    assert_eq!(keys_of(&update), set("Proposal"), "its update's review");
    assert_eq!(
        keys_of(&raw_object(&decision, "staged")),
        set("StagedApprove")
    );
    let inbox = server
        .get(&format!("{p}/inbox"))
        .status(200)
        .text()
        .to_owned();
    let entries = raw_items(&inbox, "proposals");
    assert_eq!(entries.len(), 2, "{inbox}");
    for entry in &entries {
        assert_eq!(keys_of(entry), set("InboxEntry"), "{entry}");
    }
    let round = server
        .get(&format!("{p}/round"))
        .status(200)
        .text()
        .to_owned();
    let items = raw_items(&round, "items");
    assert_eq!(items.len(), 1, "the decision alone: {round}");
    assert!(items[0].contains("\"kind\":\"decision\""), "{}", items[0]);
    assert_eq!(keys_of(&items[0]), set("RoundItem"));
    for target in raw_items(&items[0], "targets") {
        assert_eq!(keys_of(&target), set("RoundTarget"), "{target}");
    }
    drop(server);
}

/// docs/features/kind-amendment.md AC-T4 ("Row": `fixtures/daemon-keys.json`
/// unchanged, no new key) and AC-R8's HTTP half: the fixture holds 181 sets
/// (41 until docs/features/health-left.md added its three, AC-T2,
/// docs/features/rev-discipline.md its `RevisionRow`, TE-3,
/// docs/features/drift-queue.md its `DriftEvidence`, TE-11,
/// docs/features/health-code.md its ten, AC-9,
/// docs/features/roadmap-screen.md its ten, TE-1, the key sets of
/// docs/canon/spec-roadmap-screen.md "Rules", and
/// docs/features/bundle-bindings.md its `BindingRow`, RD-8, and
/// docs/features/tested-reads.md its `TestedRow`, TE-5,
/// docs/features/health-drift.md its six, TE-5,
/// docs/features/ui-node-bindings.md its two, TE-1, and
/// docs/features/lock-diff.md its five, TE-2, and
/// docs/features/trace-views.md its `TraceStage`, and
/// docs/features/hub-identity.md its `Identity`, and
/// docs/features/hub-team.md its `Team`, and
/// docs/features/hub-confirm.md its `ConfirmRead`, and
/// docs/features/hub-git.md its `HubSync`, and
/// docs/features/workspaces.md its three, and
/// docs/features/card-tasks.md its `CardTask`, and
/// docs/features/flow-scenario.md its `ShownAncestor`, and
/// docs/features/card-questions.md its three, and
/// docs/features/department-split.md its three, and
/// docs/features/task-mandate.md its `CardSubtaskItem`, and
/// docs/features/node-history.md its two, NH12, and
/// docs/features/upstream-signal.md its two, US-12, and
/// docs/features/delivery-analytics.md its eleven, DA-11, and
/// docs/features/direction-catalog.md its three, DC-9, and
/// docs/features/department-overview.md its three, DO10, and
/// docs/features/collision-pairs.md its two, PP8, and
/// docs/features/delivery-timeline.md its three, DT6, and
/// docs/features/usage-orphans.md its three, UO9, and
/// docs/features/scope-rings.md its three, SR4, and
/// docs/features/corpus-map.md its six, CM3, and
/// docs/features/auto-feed.md its eight, FD3, and
/// docs/features/hub-auto.md its `Delegated`, HA7, and
/// docs/features/doc-library.md its five, DL2, and
/// docs/features/department-practices.md its two, DP14, and
/// docs/features/specengine-guide.md its five, GU6); the amendment of
/// docs/features/kind-amendment.md "Data", raised through `spec propose
/// amendment`, is served with the fixture's `Proposal` keys in order (`kind`
/// `amendment`, `base_hash` null, `target_ids` the file and its own new
/// ID), its inbox entry with `InboxEntry`'s; a same-origin `POST
/// .../decision` with `option`, `answer` or `canon` is 400 naming the
/// amendment, nothing staged; an approve stages with `StagedApprove`'s
/// keys, `span_hash` null; the round lists no item. M: a key renamed in
/// Rust.
#[test]
fn kind_amendment_ac_t4_an_amendment_is_served_with_the_fixture_key_sets() {
    let text = fs::read_to_string(repository_root().join("fixtures/daemon-keys.json"))
        .expect("fixtures/daemon-keys.json");
    let fixture: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    let sets = fixture.as_object().expect("an object of sets");
    assert_eq!(
        sets.len(),
        195,
        "195 sets: 41, health-left's three (docs/features/health-left.md AC-T2), \
         rev-discipline's `RevisionRow` (TE-3), drift-queue's `DriftEvidence`, \
         health-code's ten (AC-9), roadmap-screen's ten (TE-1), \
         bundle-bindings' `BindingRow` (RD-8), tested-reads' `TestedRow` (TE-5), \
         health-drift's six (TE-5), ui-node-bindings' two (TE-1), \
         lock-diff's five (TE-2), flow-read's five, board-ui's twelve (AC-09), \
         card-trace's seven, trace-views' `TraceStage`, hub-identity's `Identity`, \
         hub-team's `Team`, hub-confirm's `ConfirmRead`, hub-git's `HubSync`, \
         workspaces' three (WS-12), card-tasks' `CardTask`, flow-scenario's \
         `ShownAncestor` (FS-11), card-questions' three, department-split's three, \
         task-mandate's `CardSubtaskItem`, node-history's two (NH12), \
         upstream-signal's two (US-12), delivery-analytics' eleven (DA-11), \
         direction-catalog's three (DC-9), department-overview's three (DO10), \
         collision-pairs' two (PP8), delivery-timeline's three (DT6), \
         usage-orphans' three (UO9), scope-rings' three (SR4), corpus-map's six (CM3) and \
         auto-feed's eight (FD3) and \
         hub-auto's `Delegated` (HA7) and doc-library's five (DL2) and \
         department-practices' two (DP14) and specengine-guide's five (GU6) and \
         comments' six (docs/features/comments.md, HTTP) and work-references' five \
         (docs/features/work-references.md, Documents) and reference-promotion's `InSpec` \
         (docs/canon/work-references-promotion-surfaces.md, Documents and text) and \
         claims-coverage's two (docs/features/claims-coverage.md, CV3)"
    );
    let set = |name: &str| -> Vec<String> {
        sets[name]
            .as_array()
            .unwrap_or_else(|| panic!("no set {name}"))
            .iter()
            .map(|key| key.as_str().expect("a key").to_owned())
            .collect()
    };
    // 48 since docs/features/drift-queue.md added `drift`; 50 since
    // docs/features/card-questions.md L1 (`card_id`, `why`); 51 since
    // docs/features/intake-similar.md "Acceptance criteria" IS10; 53 since
    // docs/features/plain-questions.md "Acceptance criteria" PQ10; 54 since
    // collision-pairs PP8, 55 since docs/features/department-practices.md
    // (`cited`), 56 since docs/features/comments.md (`comment_id`), 57 since
    // docs/features/reference-promotion.md (`ref_id`).
    assert_eq!(set("Proposal").len(), 57);

    let scratch = Scratch::new("daemon-keys-ka");
    let a = scratch.repo("spec-a", "a", "main");
    let home = scratch.home("h");
    let cwd = scratch.dir("cwd");
    let path = "docs/features/regen-delay.md";
    let amendment = "---\nclass: spec\nstatus: draft\nscope: [movement]\nlinks:\n  amends: \
                     [RULE-STAM-REGEN]\n---\n\n# Regeneration waits after a sprint\n\n## Delay \
                     {#AC-01}\n\nRegeneration starts 1.5 s after the last sprint, not after any \
                     stamina use.\n";
    let run = run_product(
        &spec_bin(),
        &home,
        &a,
        &[
            "--root",
            a.to_str().unwrap(),
            "propose",
            "amendment",
            path,
            "--text-file",
            "-",
            "--rationale",
            "Regeneration waits after a sprint.",
            "--author-role",
            "spec-author",
        ],
        amendment.as_bytes(),
    );
    run.code(0);
    assert_eq!(run.stdout, "PR-0001\nintroduced: 0\n", "{}", run.show());

    let server = Server::serve(&home, &cwd, &[&a]);
    let p = "/api/projects/lantern-keep";
    let review = server
        .get(&format!("{p}/proposals/PR-0001"))
        .status(200)
        .text()
        .to_owned();
    assert_eq!(keys_of(&review), set("Proposal"), "the amendment's review");
    let document: serde_json::Value = serde_json::from_str(&review).expect("JSON");
    assert_eq!(document["kind"], serde_json::json!("amendment"));
    assert_eq!(document["base_hash"], serde_json::Value::Null);
    assert_eq!(
        document["target_ids"],
        serde_json::json!([path, "regen-delay/AC-01"])
    );
    let updated_at = document["updated_at"].as_str().expect("updated_at");
    let inbox = server
        .get(&format!("{p}/inbox"))
        .status(200)
        .text()
        .to_owned();
    let entries = raw_items(&inbox, "proposals");
    assert_eq!(entries.len(), 1, "{inbox}");
    assert_eq!(keys_of(&entries[0]), set("InboxEntry"));
    assert!(
        entries[0].contains("\"kind\":\"amendment\""),
        "{}",
        entries[0]
    );

    for field in [
        "\"option\":0",
        "\"answer\":\"yes\"",
        "\"canon\":\"MEC-STAMINA\"",
    ] {
        let reply = server.stage(
            &format!("{p}/proposals/PR-0001/decision"),
            &format!("{{\"decision\":\"approve\",{field},\"updated_at\":\"{updated_at}\"}}"),
        );
        assert_eq!(reply.status, 400, "{field}: {}", reply.text());
        let message = reply.error_message();
        assert!(
            message.contains("`PR-0001` is an amendment"),
            "{field}: {message}"
        );
    }
    let unstaged = server
        .get(&format!("{p}/proposals/PR-0001"))
        .status(200)
        .json();
    assert_eq!(
        unstaged["staged"],
        serde_json::Value::Null,
        "nothing staged"
    );
    server
        .stage(
            &format!("{p}/proposals/PR-0001/decision"),
            &format!("{{\"decision\":\"approve\",\"updated_at\":\"{updated_at}\"}}"),
        )
        .status(200);
    let staged = server
        .get(&format!("{p}/proposals/PR-0001"))
        .status(200)
        .text()
        .to_owned();
    assert_eq!(keys_of(&staged), set("Proposal"));
    let stage = raw_object(&staged, "staged");
    assert_eq!(keys_of(&stage), set("StagedApprove"));
    let stage: serde_json::Value = serde_json::from_str(&stage).expect("JSON");
    assert_eq!(stage["span_hash"], serde_json::Value::Null, "a new file");
    let round = server
        .get(&format!("{p}/round"))
        .status(200)
        .text()
        .to_owned();
    assert!(
        raw_items(&round, "items").is_empty(),
        "never on the sheet: {round}"
    );
    drop(server);
}

/// docs/features/tested-reads.md TE-1, the daemon's half: over the kiln
/// (`fixtures/verify-tests`) with its golden format-3 lock committed
/// (four blocks, each `verified`) and a task on KILN-RAMP, served as
/// `kiln-works`: `GET nodes/{*ref}?with=bindings` (the document KILN-FIRING,
/// the criterion `glaze-check/GLZ-01`), `GET bundle?node_ids=KILN-HOLD&budget=10000`
/// and `GET tasks/T-0001` answer the CLI's `--json` documents byte for
/// byte, each holding its entries (`verified`). M: the daemon's own view of
/// the evidence.
#[test]
fn tested_reads_daemon_equals_the_cli() {
    let scratch = Scratch::new("daemon-tested-reads");
    let home = scratch.home("h");
    let cwd = scratch.dir("cwd");
    let root = scratch.copy("verify-tests", "kiln");
    let _ = fs::remove_file(root.join("expected.json"));
    fs::copy(
        repository_root().join("fixtures/spec-lock/verify-tests.tested.lock"),
        root.join("spec.lock"),
    )
    .expect("the golden lock");
    let git = scratch.git();
    git.run(
        &root,
        &["init", "-q", "--template=", "--initial-branch=main"],
    );
    git.quiet(&root);
    git.run(&root, &["add", "-A"]);
    git.run(&root, &["commit", "-q", "-m", "the kiln and its evidence"]);
    let made = spec(
        &home,
        &root,
        &[
            "--root",
            root.to_str().expect("UTF-8 root"),
            "task",
            "new",
            "--nodes",
            "KILN-RAMP",
            "--title",
            "Fire the glaze",
            "--goal",
            "A glaze that survives the hold.",
        ],
    );
    made.code(0);
    let server = Server::serve(&home, &cwd, &[&root]);
    let base = "/api/projects/kiln-works";
    let pairs: [(String, Vec<&str>); 4] = [
        (
            format!("{base}/nodes/KILN-FIRING?with=bindings"),
            vec!["show", "KILN-FIRING", "--bindings"],
        ),
        (
            format!(
                "{base}/nodes/{}?with=bindings",
                common::encode_component("glaze-check/GLZ-01")
            ),
            vec!["show", "glaze-check/GLZ-01", "--bindings"],
        ),
        (
            format!("{base}/bundle?node_ids=KILN-HOLD&budget=10000"),
            vec!["bundle", "KILN-HOLD", "--budget", "10000"],
        ),
        (
            format!("{base}/tasks/T-0001"),
            vec!["task", "show", "T-0001"],
        ),
    ];
    for (path, args) in &pairs {
        let run = spec_json(&home, &cwd, &root, args);
        assert_eq!(run.code, 0, "{args:?}\n{}", run.show());
        let reply = server.get(path).status(200).text().to_owned();
        assert_eq!(reply, run.document(), "{path}: the CLI's document");
        assert!(
            reply.contains("\"state\":\"verified\"") || reply.contains("tested | verified | "),
            "{path}: the evidence shows: {reply}"
        );
    }
    drop(server);
}
