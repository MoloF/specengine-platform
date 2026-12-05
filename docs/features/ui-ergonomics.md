---
class: spec
status: shipped
shipped: 2026-12-05
scope: [ui]
ref: RM-0148; the owner's word of 2026-12-05 on the hosted hub's web UI, items 2-9 of his nine; the analyst's breakdown of that day; the patch 0.52.3
adrs: []
---

# ui-ergonomics: one dialog frame, a still Board, Find and collapsible columns, a Questions item modal, ID search (RM-0148)

## Why

The owner decides 100+ proposals a day on his hosted hub and on 2026-12-05 named what slows him (08 s2 Phase 7, "Owner's word, 2026-12-05: hub ergonomics"): dialogs grew from their centre as content landed, so the button he aimed at moved; closing a card he had just accepted scrolled the Board 100+ tiles down to Done; the Board had no search by card number, and a long column could not be put away; Questions' "Open in Inbox" left the sheet; a pasted `PR-10001.` found nothing in the Inbox, and the next ID had to be typed; on a hub, Questions said each answer is asked again on a terminal. Item 1, a faster approve and confirm, is RM-0149 (`docs/features/inbox-fast-confirm.md`), built on this frame. No ADR: nothing here contradicts one.

## Description and interactions

By item, in the canon: (1) one dialog frame, items 2-3: `docs/canon/ui-dialogs.md`, `ui/README.md` "Screen rules"; (2) a still Board on close, item 4: `board-screen.md` "The card modal and page"; (3) Board Find, item 5: `board-lanes.md` "Find"; (4) collapsible columns, item 8: `board-lanes.md` "Columns"; (5) Inbox search, item 7: `proposal-review.md` "Inbox"; (6) Questions' item modal, item 6: `round-ui.md` "Screen", `doc-view.md` "The hash"; (7) wording, item 9: `round-ui.md` "Screen" and the guide's `features.md` "How".

## Data

Tokens: `ui-design.md` "Type, space and size". Stored choice, `specengine.board.columns.<p>`: `board-lanes.md` "Columns". The hash pair, `proposal`: `round-ui.md` "Screen". ID text: `proposal-review.md` "Inbox". Board filters, `find`: `board-lanes.md` "Find".

## Rules and edge cases

In the canon pages above, their known limits too.

## Acceptance criteria

Vitest under `ui/` unless marked; each names the mutation that must turn it red.

- [x] UE1 — **Frame structure.** `expectFrame(dialog)` (`src/test/frame.ts`), in each form dialog's test file: one `.dialog-head`, one `.dialog-body`, one `.dialog-actions` where it has acts, in that order, none inside the body. `src/styles/dialog.test.ts` on `app.css`: outside the under-36rem queries `.dialog` sets `width`, `height`, `overflow: hidden`, `.dialog-body` `overflow-y: auto`; no rule naming `.decision-dialog`, `.confirm-dialog`, `.confirm-body`, `.card-modal`, `.doc-modal`, `.split-dialog`, `.reference-dialog` or `.dialog` with another class sets a size, its maximum or an overflow. Mutation: `.dialog` back to `max-height`; `DecisionDialog`'s acts inside its body.
- [ ] UE2 — **[look] The owner's look check**, Chrome on the mock or his hub, 1440×900 and 2560×1440: a staged item's Confirm dialog and Accept's keep their `getBoundingClientRect()` from open through the question's arrival, with and without a refusal; both one box; a long review scrolls in the body, head and acts still; under 36rem every dialog as before. Open until he reports it.
- [x] UE3 — **A still Board** (`src/board/BoardView.test.tsx`). Opened from Proof and accepted into Filed: on close the heading's `focus` is called, the tile's not, `scrollIntoView` never; opened and closed unmoved: the tile's `focus({preventScroll: true})`. Mutation: drop `preventScroll`; focus the tile in its new column. **Chrome**, the orchestrator's, on the mock's `large`: `.board-region`'s `scrollTop` and `scrollLeft` equal before the open and after the close, a moved card and an unmoved one.
- [x] UE4 — **Board Find** (`src/board/filter.test.ts`, `BoardView.test.tsx`). `C-0003`, `c-0003`, `0003`, a title fragment in another case and a pasted `C-0003.` each draw only matching tiles; with Discipline or Assignee set both hold; Show "Subtasks only" hides a matching task; on `large` a match past a cell's 200th tile is drawn; the heads keep their order; Clear filters empties the field; the text survives a switch to the Inbox and back. Mutation: compare unfolded; filter after the cap.
- [x] UE5 — **Questions' item modal** (`src/round/ProposalModal.test.tsx`, `src/app/routes.test.ts`). A plain click on "Open in Inbox" pushes `#/<p>/questions?proposal=<ID>` and shows one `[role="dialog"]` with the item's title and lozenge, no Accept, Reject, Stage, Unstage, Confirm, References or Comments; a draft on the sheet stays; Esc, Close and Back each close it, focus back on the link; that hash on load opens it; a Meta-click is not prevented, `href` `#/<p>/inbox/<ID>`; `parseHash` reads `proposal` on `questions` alone; an unknown ID shows `inbox.unknown`. Mutation: navigate on a plain click; draw the decision bar.
- [x] UE6 — **Cleaning** (`src/ui/idText.test.ts`, `src/inbox/InboxView.test.tsx`). `cleanId` over its table; a pasted `PR-10001.` leaves `PR-10001` and lists PR-10001; a pasted `PR-` or `cap.` stays as pasted; a typed `PR-10001.` lists PR-10001. Mutation: trim only.
- [x] UE7 — **The step** (`idText.test.ts`, `InboxView.test.tsx`). `stepId` over its table; ArrowUp on `PR-100095` gives `PR-100096`, default prevented; ArrowDown on `PR-0001` changes nothing, default kept; Shift, Alt, Ctrl or Meta, `isComposing` and non-ID text keep value and default; the list's selection never moves. Mutation: drop the zero padding; prevent the default with no step.
- [x] UE8 — **Collapsed columns** (`src/board/columns.test.ts`, `BoardView.test.tsx`). Each head of the `copy` flow has a button named by its title with `aria-expanded`; collapsing Edit hides its tiles in every lane, lozenge and count staying, and `specengine.board.columns.harbor-sim` holds `["copy/edit"]`; a remount reads it back; another project's key is neither read nor written; a stale key or a non-array collapses nothing more; a throwing `localStorage` keeps the choice until unmount; ArrowRight from a Draft tile lands in Proof; a Move from Draft into Edit focuses the heading, the polite region saying `board.column.collapsedMove`; a drop on its cell moves the card there. Mutation: one key for every project; arrows into a collapsed column.
- [x] UE9 — **Wording** (`src/round/RoundScreen.test.tsx`). With `confirm` allowed, Questions' about line is `round.aboutHub` in en and ru; without, `round.about`; both keys in both catalogs; the guide's Screen paragraph written at ship, `spec check` green. Mutation: the hub line shown locally.
- [x] UE10 — **Gates.** In `ui/`: `pnpm lint`, `pnpm build`, `pnpm test`; from the root `cargo nextest run -p specengine-eval --test ui_policy --test anonymity --test doc_pointers` and `spec check`; first-load JS under 845 kB.

## Implementation

| Module (`ui/src/`) | What it does |
|---|---|
| `styles/{tokens,app}.css`, `ui/Dialog.tsx`, the eight form dialogs, `palette/Palette.tsx` | the frame and its rows; the palette outside it |
| `board/{BoardView,BoardColumn}.tsx`, `board/{filter,columns}.ts` | the still close, Find, collapsible columns |
| `ui/idText.ts`, `inbox/{filter.ts,InboxView.tsx}` | ID cleaning and stepping |
| `app/{routes,location}.ts`, `app/Shell.tsx`, `round/`, `inbox/ProposalCard.tsx` | the `proposal` pair, the lazy read-only modal, `round.aboutHub` |
| `ui/useMedia.ts`, `flow/FlowView.tsx`, `i18n/` | a media query shared with Flow; four keys |

**Gates.** `pnpm test` 268 files, 6 819 passed; lint, build clean; `ui_policy`, `anonymity`, `doc_pointers` 64/64; first-load JS 821 702 B (gzip ≈ 245.75 kB), the modal's chunk 1.99 kB (gzip 0.97 kB). Each named mutation turned red (the developer); the tester re-ran six. UE3 in Chrome, 2026-12-05, `large`, 2056×1086 CSS px (width-free), the region at `scrollTop` 3000: C-1022 Edit → Proof kept 3000 and `scrollLeft` 0, focus on the `h1`; C-1023 unmoved kept 3000, focus on its tile.

**Deviations, settled by the orchestrator:** (a) `round.aboutHub`: "{{about}} Pick an answer per item and stage them at once, then confirm them here one at a time, each with its own Confirm, or on a terminal. Nothing waits on them: agents work on with their working answer." (ru alike), so `ConfirmDialog.test.tsx`'s guard naming no set stays unbent; (b) a third token, `--board-column-open`; (c) Confirm's refusal and "moved" notice stand between body and acts; (d) under 36rem a stored collapse is not applied, the choice kept; (e) the modal's breadcrumbs: Project, Questions, ID; (f) UE9 ran on the stub client with a `Team`, not the hub mock (an ESLint import rule); (g) `board-handoff.md` BH-4 follows UE3, `handoff-progress.md` M-1's size pins moved to `.dialog`; (h) the guide's paragraph is cited by "How", its `### Screen` part.

**Process.** Two iterations, ACCEPT on the second. Open: UE2, the owner's. Q2 and Q3 settled on their working answers (`docs/features/inbox-fast-confirm.md`).
