---
class: spec
status: shipped
shipped: 2026-12-06
scope: [ui]
ref: RM-0149; the owner's word of 2026-12-05 on the hosted hub's web UI, item 1 of his nine, and his decision on it that day; the analyst's breakdown of that day; the patch 0.52.3, after RM-0148 and RM-0150
adrs: []
---

# inbox-fast-confirm: one dialog per item, stage then confirm, then the next (RM-0149)

## Why

The owner decides 100+ proposals a day on his hub; each took two dialogs (Accept stages, Confirm confirms), and after a confirm the selection fell to the first item (08 s2 Phase 7, "Owner's word, 2026-12-05: hub ergonomics", item 1). His decision that day: one modal per item, within ADR-0061, no new ADR.

## Description and interactions

In the canon: `docs/canon/hub-fast-confirm.md` (Opening, the phases, Advance as "The walk", Keys as "Keys and clicks", its known limits); the Inbox's keys and route: `proposal-review.md` "Inbox"; outcomes: `ui-notifications.md` "What becomes what"; the guide's `proposals.md` "Screen".

## Data

No route, store or MCP change. Catalog keys, en and ru: `app.shortcuts.inbox.{fastAccept, fastReject}`; `inbox.fast.{stage, replaced, next, passed, none, walkFailed, walkFailedSaid}`, all but `replaced` and `next` a notification's words.

## Rules and edge cases

The canon page, its known limits too.

## Acceptance criteria

Vitest, `ui/src/inbox/FastDecision.test.tsx`, hub and local mocks; each names its mutation.

- [x] FC1 — **One dialog, the calls in order.** Shift+click Accept: one `[role="dialog"]`; one stage, one read, one confirm on Enter equal to the read's `{question, updated_at}`; an Enter before the question sends nothing. M: confirm before the read is drawn.
- [x] FC2 — **Nothing picked.** No radio checked, nothing sent until a pick. M: preselect the recommendation.
- [x] FC3 — **Only this dialog's stage.** A read with another `updated_at`: Confirm off, `inbox.fast.replaced`, Enter sends nothing. M: drop the compare.
- [x] FC4 — **No key repeat.** A repeated Enter on Stage or Confirm sends nothing; a held Enter stages once, confirms none. M: drop the guard.
- [x] FC5 — **Advance.** The successor shown and routed, nothing sent for it before its act, an Enter during the walk included; a drift item passed and named in the one toast; the stage listed, no toast; notes go on only on Enter, a notice entry, no toast; after the last the dialog closes onto the list, `inbox.fast.none` said. M: stage the successor at once; route `#/<p>/inbox`; toast a 200 with notes.
- [x] FC6 — **A terminal's items.** Shift+A on a drift item opens nothing, announces as `a`; a task-bound item staged, never read or confirmed; no Editorial. M: confirm a task-bound item.
- [x] FC7 — **A local daemon stages only.** Stage, a success toast with the command, no read. M: request the read.
- [x] FC8 — **Reject.** Shift+R focuses the reason; blank sends nothing; Cmd/Ctrl+Enter stages; Enter confirms. M: send a blank reason.
- [x] FC9 — **Refusals keep the item.** 409, 404 on the confirm: daemon's words, Confirm off until Read again; status 0 the canon's words; a 401 the step-up. M: advance after a refusal.
- [x] FC10 — **Caps Lock, today's paths, gates.** `A` without Shift opens `DecisionDialog`; today's dialog tests pass; `?` lists Shift+A, Shift+R in en and ru; UE10's gates. M: open the fast dialog on Caps Lock.

## Implementation

| Module (`ui/src/`) | What it does |
|---|---|
| `inbox/FastDecision.tsx` (lazy) | the dialog's steps (choose, confirm, notes, stuck), the walk, the guards |
| `api/fastQueries.ts` | `useNextReads`: the walk's reads through the card's cache |
| `inbox/{InboxView,ProposalCard}.tsx` | Shift+A, Shift+R, the Shift+click; `closeFast`, the route |
| `inbox/{ConfirmDialog,DecisionDialog}.tsx`, `inbox/decisions.ts` | parts it shares |
| `app/shortcuts.tsx`, `i18n/{en,ru}.ts` | `?`'s two rows, the keys |

**Gates** (iteration 2): `pnpm test` 273 files, 6 888 passed; lint, build clean; eval 64/64; first-load JS 836 006 B (gzip ≈ 250.85 kB, bar 845 kB), the dialog's chunk 16.64 kB (gzip 5.27 kB), pulling the lazy `ConfirmDialog` and `DecisionDialog`. 21 tests; `InboxView.test.tsx`'s `?` list changed. Each mutation red (the developer); the tester re-ran 10 in two rounds. **Chrome**, the orchestrator's, 2026-12-05, hub mock, ru: PR-0047 Shift+A, nothing picked; Space, Enter staged, the same 1200×960 dialog asked, focus on Confirm; Enter: a toast with `0d347eae` and PR-0045 (drift) passed, the dialog on PR-0055, routed, nothing sent; Enter, Esc: the stage kept, focus on the list.

**Deviations**, accepted, canon now: the walk's reads and silent skips, its stuck step; the `silent` stage entry; the `h2`; a reject's danger Confirm; the effect line; the note, interpretation and double-click guards; Caps Lock's `c` and `d`.

**Process.** Three iterations, ACCEPT on the second; the third: a walk read the door refuses says the step-up words and link (a notice), never the body. Q1-Q4 settled: Q4 and the notes by his word of 2026-12-05; Q1 (wait for his act), Q2, Q3 on their working answers.
