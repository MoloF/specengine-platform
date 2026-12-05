---
class: spec
status: shipped
shipped: 2026-12-05
scope: [ui]
ref: RM-0150; the owner's word of 2026-12-05 on notices that push the hub's content, item 10 of that day, and his answers that day; the analyst's breakdown of that day; the patch 0.52.3, after RM-0148, before RM-0149
adrs: []
---

# ui-notifications: toasts top right and a list of his own acts, no line pushing the page (RM-0150)

## Why

On 2026-12-05 the owner said (translated): "In the Inbox, when I confirm, the blocks with the confirmation info pop up and push the whole content down. Put this into a notification block instead — don't move the content; usually it's top right. Everywhere there are blocks that move content and are notifying in nature, make them standard notifications that can be read in more detail. Also make a notification list and pour all my own actions into it — but printing an action notice on the page is definitely not needed." The Inbox's `.decision-result` line, Questions', Flow's, Trace's and a document's lines and the outside-stage alert pushed the page; some outcomes were only spoken, and none was kept.

**His decisions, 2026-12-05:** the order RM-0148 → RM-0150 → RM-0149; the list in `sessionStorage`, per tab and login; a confirm whose answer carries notes stays in its dialog, "important information must be read, skipping is not allowed"; no "keep until I close" switch. UI-only, no ADR: it keeps ADR-0011, ADR-0036, ADR-0061, ADR-0072, ADR-0086 and `ui/README.md` "Screen rules".

## Description and interactions

By item, in the canon `docs/canon/ui-notifications.md`: (1) the region, "The region"; (2) "Stack and timing"; (3) "A toast"; (4) "Speech"; (5) "The list"; (6) what each surface becomes, rows 1-16, and (7) what stays in its form or is no notification, "What becomes what"; the rule, "The rule". Pointers: `ui-design.md` "The header", `hub-confirm.md` "Screen", `decision-staging.md` "UI", `round-ui.md` "Screen", `board-screen.md` "Writes and dialogs", `doc-view.md` "The view", the guide's `hub.md` "How".

## Data

`Notice`, `toneOf`, `refusalOf`, `listRefusal`, the constants and tokens: "The calls"; the stored list: "Stored list", `ui-client.md` "Stored choices"; the panel's chunk: "The list", `ui-languages.md` "Size".

## Rules and edge cases

In the canon page above, "Known limits" too.

## Acceptance criteria

Vitest under `ui/` over the hub mock unless marked; each names the mutation that must turn it red.

- [x] NT1 — **No inline line** (`src/inbox/InboxView.test.tsx`, `src/round/RoundScreen.test.tsx`). After an Inbox stage, unstage and confirm and a Questions Stage and confirm: no `.decision-result` and no success `.round-stage-outcome` in the document; `.view.inbox`'s child elements equal before and after each; the confirm's `confirmedLine` words stand in a toast inside `[data-toast-region]`, not inside the app root. Mutation: render `.decision-result` again; mount the region in `main`.
- [x] NT2 — **Spoken once, never focused** (`src/ui/ToastRegion.test.tsx`). Each `notify` sets the announcer exactly once, polite for success and notice, assertive for an error and an outside change, a list-only one too; no element in the region has `aria-live`, `role="status"` or `role="alert"`; `document.activeElement` is the same before and after a toast appears. Mutation: a toast `role="status"`; announce in the view and the region; focus the toast.
- [x] NT3 — **Timing** (fake timers). A success present at 5 999 ms, gone at 6 000; hovered from 3 s to 20 s, present at 22 s, gone at 23 s; focus inside from 3 s to 20 s and `visibilityState` hidden from 3 s to 20 s the same; Details opened at 3 s, present at 10 min; an error, a notice with notes and an outside-change warning present at 10 min. Mutation: drop the pause; time out errors.
- [x] NT4 — **Stack.** Five successes: 3 drawn newest first, 5 listed; four errors: 3 drawn and a "+1 more" button that opens the list; with a dialog open an outside-change warning then a success: only the warning drawn. Mutation: draw five; let the newest outrank the warning.
- [x] NT5 — **Keys and pointer.** Focus on a toast's Dismiss, Esc removes that toast, focus returns to the element focused before, never `body`; Esc with focus outside the region removes no toast and with `DecisionDialog` open closes it; with a dialog open `mousedown` on a toast is default-prevented, focus stays in the dialog, `closest("[inert]")` on the region is null; following a toast's link removes it. Mutation: a `document` Esc listener in the region; drop the inert exemption.
- [ ] NT6 — **Placement [Chrome, the orchestrator's; then the owner's look].** Hub mock at 1440×900, 1920×1080, 2560×1440 and 375×812, both themes, a success and an error showing: with no dialog, then `DecisionDialog`, `ConfirmDialog` and a card modal open, no toast's rect intersects an `.app-header` control, the open `.dialog-head` or `.dialog-actions`; the first Inbox item's rect and the pane's rect equal before a stage, after it and after the confirm; at 375×812 with a dialog open no toast drawn; at 1100×800 the header with the new button stays one row. Then the owner's look on his hub, open until he reports it.
- [x] NT7 — **Forms keep their outcome** (`src/inbox/ConfirmDialog.test.tsx`, `src/board/CardModal.test.tsx`). A 409 on Confirm keeps the dialog with Read again and its `role="alert"`, adds one error entry, draws no toast; a refused card write keeps its dialog and typed text, one entry, no toast; a confirm whose 200 carries notes keeps the dialog with the notes and focus on Close, one read notice entry, no toast; field errors, `StagedChoice`, EmptyStates and read failures render as before. Mutation: a dialog refusal as a toast; toast a confirm with notes.
- [x] NT8 — **Converted** (each view's test). Each raises its toast with today's words and nothing inline, links from `routes.ts`: the Board's refused move (drop, Move menu) and its write notes in Details; the card modal's refused Move and notes; the Inbox's and Questions' refused Unstage; dropped drafts, one warning replaced by the next drop; a card made in Flow and Trace and a document's split, each linking the card; a question raised on a card, linking its proposal; a 401 with no form (a Confirm refused after its dialog unmounted), the step-up words and the door's link, a card's Accept, Clear and Clear all keeping theirs in the dialog (`hub-confirm.md` "Screen"); a refusal arriving after the Inbox unmounted, naming its project. Mutation: keep any one inline.
- [x] NT9 — **In place, list only.** A Move-menu move whose tile stays drawn, a comment added, a reference attached and an Inbox stage each add one read entry and no toast, their line spoken once; a Move into a collapsed column raises a success toast linking the card. Mutation: toast every write.
- [x] NT10 — **Outside change.** A stage event this tab did not make raises one sticky warning toast on every screen of the project, Show `#/<p>/inbox/<ID>` and Dismiss, spoken assertively once; a second replaces it; it adds no entry and opening the list leaves it; no `.notice-outside-stage` in `main`. Mutation: auto-dismiss it; clear it with the list.
- [x] NT11 — **The list** (`src/app/NotificationsPanel.test.tsx`). The button's name carries the unread count; it opens a panel with no `aria-modal`, the page not inert; Esc closes it, focus on the button; rows newest first with Details and `routes.ts` links; opening marks all read, the name drops the count, the stack empties; Clear empties the list and its key; an entry of another project names it. Mutation: opening keeps the count.
- [x] NT12 — **Stored and bounded** (`src/ui/notify.test.ts`). Entries stand in `sessionStorage` `specengine.notifications.<login>` as keys, values and the daemon's words, no rendered sentence; a remount restores them; Russian renders them in Russian; another login's key is neither read nor written; `localStorage` unchanged; 250 writes keep the newest 200; a malformed value starts empty; a throwing storage keeps the list for the page; a stored `link` not starting with `#/` is not drawn; with every toast expired or dismissed, and after unmount, `vi.getTimerCount()` is 0. Mutation: store rendered text; drop the cap; leave a timeout running.
- [x] NT13 — **Words.** Every new key in en and ru; ru plurals render 1, 2, 5 and 21 right for the count and "+N more". Mutation: remove a ru key.
- [x] NT14 — **Tone by shape.** `policy.test.ts` passes; `toneOf` gives success for an unknown status without notes, notice with notes, error on a refusal. Mutation: tone by `status === "applied"`.
- [x] NT15 — **Gates and size.** In `ui/`: `pnpm lint`, `pnpm build`, `pnpm test`; from the root `cargo nextest run -p specengine-eval --test ui_policy --test anonymity --test doc_pointers` and `spec check`. "Implementation" prints first-load JS, its gzip and the panel's chunk; first load under 845 kB; no first-load module imports `NotificationsPanel`. Mutation: import the panel eagerly.

## Implementation

| Module (`ui/src/`) | What it does |
|---|---|
| `ui/{notify,said}.ts` | the store: `notify`, `toneOf`, `refusalOf`, `listRefusal`, the stack, the list per tab and login |
| `ui/{ToastRegion,NoticeParts,Dialog}.tsx` | the region, its placement, timers and voice; a toast's and a row's parts; the inert exemption |
| `app/Notifications{Button,Panel}.tsx`, `app/Shell.tsx` | the bell, the lazy list; the mount, the outside change once per project and `seq` |
| `inbox/{InboxView,ConfirmDialog}.tsx`, `inbox/outside.ts`, `round/RoundScreen.tsx` | the Inbox's and Questions' outcomes; `OutsideStageAlert` gone |
| `board/`, `flow/FlowView.tsx`, `trace/CardsBlock.tsx`, `doc/DocBody.tsx`, `comments/`, `references/` | card, comment and reference writes; cards made and split |
| `styles/{tokens,app}.css`, `i18n/{en,ru}.ts` | `--z-toast`, `--toast-width`; `notifications.*` |

**Gates.** `pnpm test` 272 files, 6 867 passed; lint, build clean; eval 64/64; first-load JS 834 284 B (gzip ≈ 250.43 kB), the panel 1.81 kB (gzip 0.80 kB). Each named mutation red (the developer), 7 re-run by the tester. NT6 in Chrome, 2026-12-05, at 2056×1086, narrower in a same-origin iframe: the Inbox's item and pane still through a stage and a confirm; the toast clear of `.app-header`, `.dialog-head` and `.dialog-actions`; at 375×812 full width, none over a dialog; one 48 px header row at 1100-1920. Unchecked: both themes, 2560, the card modal.

**Deviations, settled:** (1) a card's Accept, Clear, Clear all keep a step-up 401 in the dialog (NT8 amended); (2) `Notice` adds `silent`, `linkLabel`, `door`; `Said` nests, typed by `CatalogKey`; (3) `round.{saidOf,failedOf,refusedSaid,noAnswerSaid}` removed; (4) Trace's Clear with notes and the card page toast a notice; (5) a project named once, only when not in view; (6) an error's speech holds the daemon's words; (7) NT11 on the stub as `mira`; (8) `ReferencesProps.place`; (9) `ConfirmDialog` tells every answer. Iteration 2: the outside guard by project and `seq`, the `KEPT` stack cap, `useFocusKept`, a dialog closing the list, escaping, the short commit.

**Process.** Two iterations, ACCEPT on the second. Open: NT6's rest, the owner's look.
