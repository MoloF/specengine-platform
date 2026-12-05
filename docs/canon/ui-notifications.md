---
class: canon
tier: 2
scope: [ui]
owner: owner
reviewed: 2026-12-06
---

# UI notifications: toasts and the list of a tab's writes

A person's own write said without moving the page: a toast top right, and the list of a tab's writes behind the header's bell. Built by `ui-notifications` (RM-0150), UI-only, no ADR: it keeps ADR-0011, ADR-0036 (text only), ADR-0061 (no act in a toast), ADR-0072 and ADR-0086 (bounded). Code: UI `src/ui/{notify,said}.ts`, `src/ui/{ToastRegion,NoticeParts}.tsx`, `src/app/Notifications{Button,Panel}.tsx`, `src/inbox/outside.ts`.

## The rule

A write is an act sent to the daemon; reads, Retry, Read again, Copy, filters, a collapse, theme, language and opening the list are not. Each answered write is one entry in the list. It toasts when the screen no longer shows its outcome; it is listed only when the outcome stands in place (a tile, `StagedChoice`, a comment) or in its form or dialog, which keeps its refusal (`role="alert"`, the typed text) and its own result. No write draws a line in the content for its outcome. One toast is no act of the tab: a stage made outside it ("What becomes what").

## The calls

`notify(n: Notice)`, a module function, so an answer arriving after its view unmounted still lands, is the one call a view makes per answered write. A `Notice`: `project`; `words`, `Said[]`, each a `CatalogKey` and its values, a value data (an ID, a count, the daemon's words) or a nested `Said` (a word the catalog translates); `tone`; `toast` (false: listed only); `listed` (false for the outside change alone); `silent` (said where it stands, a form's alert or a dialog's own result: not spoken again); `daemon` (notes or a refusal, verbatim); `commit`; `command` (the terminal's, with Copy); `link` (a `routes.ts` hash); `linkLabel` (where Open says too little); `door` (a step-up 401's login page, on the live toast only, never stored); `slot` (`outside-stage`, `dropped-drafts`: a new one replaces its slot's toast, that entry read).
- `toneOf({refused, notes})`: refused, an error; notes, a notice; else a success: the answer's shape, never a status word (`policy.test.ts`).
- `refusalOf(error, words)`: the words and the daemon's message; a door's 401 the step-up words (`ui.stepUp.*`) and its link instead, never a byte of its body (`ui-client.md` "The door's link").
- `listRefusal(project, error, words, link?)`: a refusal its form or dialog keeps and says: one error entry, no toast, silent.
- `ConfirmDialog` tells every answer itself, for the Inbox, Questions and a card's Answer…: a 200 without notes, a success toast linking the item; with notes the dialog stays (`hub-confirm.md` "Screen"), a silent notice entry, read; a refusal `listRefusal`, or, once the dialog has unmounted, an error toast naming the project.

`notify.ts` constants, retunable: `TOAST_MS` 6000, `DRAWN` 3, `KEPT` 200. Tokens: `--z-toast` above `--z-dialog`; `--toast-width: min(24rem, 100vw - 2 * var(--space-200))`.

## The region

`ToastRegion`, mounted once by the Shell, portals `div[data-toast-region]` onto `document.body` beside the announcer, outside the app root; `ui/Dialog.tsx`'s inert pass skips it. While a toast shows it holds a `section` labelled Notifications around an `ol`; fixed, `z-index: var(--z-toast)`.
- From 36rem up: right gap `--space-200`; top the header's bottom edge (wrapped or not) plus `--space-100`; width `--toast-width`. One `ResizeObserver` measures the header, the top dialog or the list's open panel, disconnected as they change and on unmount.
- A dialog open: the region stands `--space-100` below the top dialog's head and above its `.dialog-actions` (the panel's bottom without them), one toast drawn, an outside change outranking the rest.
- Under 36rem: full width under the header, `--space-100` side gaps, one toast; a dialog open, none drawn, still listed, spoken and counted.
- The list open: the stack waits under its panel. Reduced motion: no slide or fade.

## Stack and timing

Newest on top, `DRAWN` at most. A success leaves after `TOAST_MS`; a notice, a warning and an error stay until dismissed. Past `DRAWN` a timed toast leaves the stack, its entry unread; sticky ones wait behind a last row "+N more", a button opening the list, its heading focused. The timer pauses while the pointer is over the region, focus is inside it or the tab is hidden, and resumes with the time left; opening Details makes a toast sticky; following its link dismisses it. One timer per drawn timed toast, cleared on dismissal, expiry and unmount. A listed toast whose entry left the list goes with it, and the stack never holds more than `KEPT` (ADR-0086). Nothing is time-limited (WCAG 2.2.1): the list keeps every word.

## A toast

The tone's icon and word (`notifications.tone.*`), never colour alone; the sentence; the project when not the one in view, once; a link, Open or its `linkLabel`; a step-up 401's door link (`rel="noopener noreferrer"`); Details, a `Disclosure`: the daemon's words (`lang="en"`), the commit and the command each with Copy, the local time as Activity shows it; Dismiss, an `×` named "Dismiss notification". No Undo, Confirm or other act (ADR-0061). On screen the sentence escapes the daemon's words as `ui/text.ts` `shownConfirmText`, any other value as `shownSlot`, and shows a commit's first 8 characters (Details keeps it whole, Copy copies it); speech takes them raw. A pointer press on a toast has its default prevented, so focus stays where it was; its click acts. Esc on an element in a toast dismisses it, handled on the toast (the shell's keydown listener stays the only one on `document`). A row leaving with focus in it (dismissed, replaced, pushed off) first hands focus back (`useFocusKept`) to the element focused before it entered the region, else the view's `h1`, never `body`.

## Speech

Live regions sit outside any inert subtree. The region speaks each notification once through `useAnnounce` (`ui/announcer.tsx`): polite; assertive for an error and the outside change; a list-only one too, the view's own announce for that act gone; a `silent` one not. It names the project when not the one in view, says a commit short, and an error the daemon's words its sentence lacks. No element in the region holds `aria-live`, `role="status"` or `role="alert"`, and none takes focus (WCAG 4.1.3).

## The list

`NotificationsButton`, the header's last control, after Shortcuts: a bell, icon only, named `notifications.button` ("Notifications, N unread"; "Notifications" at 0), its count badge `aria-hidden`. It opens a non-modal panel under itself, as the config notes hang (`.config-notes-panel`), not a `Dialog`, its content the lazy chunk `NotificationsPanel` (the region, `notify` and the button are first load: `ui-languages.md` "Size"). Esc in it, the button again or a press outside closes it, focus back on the button from Esc and the button; a dialog opening closes it. Rows newest first: the time, the tone, the words, the project when not in view, Details as on a toast, a link back: a proposal, read-only once decided; a card's modal; a comment's or reference's target (`ReferencesPart`'s `place`); Questions. Opening marks every entry read and clears the stack; while it hangs open what arrives is listed there, read, not toasted; the outside change aside. Clear empties the list and its storage; empty, an `EmptyState`. An entry is read once its toast was dismissed or expired on screen or the list opened; a list-only one from the start.

## Stored list

`sessionStorage` `specengine.notifications`, on a hub `specengine.notifications.<login>`, bound once the identity is read (`bindNotifications`): until then, or if the read fails, kept for the page, and what was made meanwhile goes on top of what the key holds; another login's key is neither read nor written. Newest first, `KEPT` at most:

```json
{"v": 1, "entries": [{"id": "1764925205120-3", "at": "2026-12-05T09:00:05.120Z", "project": "harbor-sim", "tone": "success",
  "words": [{"key": "inbox.confirmedCommit", "values": {"id": "PR-0007", "state": "applied", "commit": "4f2a9c1"}}],
  "daemon": [], "commit": "4f2a9c1", "command": null, "link": "#/harbor-sim/inbox/PR-0007", "read": false}]}
```

Keys, values and the daemon's words, never rendered text: a language switch re-renders every entry. Not that shape, `v` not 1, or any entry malformed (a `Said` nested past depth 4 too): an empty list. A `link` not starting with `#/` is dropped. A storage call that throws keeps the list for the page.

## What becomes what

- **Success toast**, linking its object: a confirm without notes (Inbox, Questions, a card's Answer…); Questions' Stage; a question or decision raised on a card, a comment's Turn into (the new proposal); a card made or split from Flow, Trace or a document; a move into a collapsed column (`board-lanes.md` "Columns"); the fast dialog's confirm or stage-only item, naming the items it passed, a notice when its walk's read failed (`hub-fast-confirm.md` "What it says").
- **Notice toast**, notes in Details: a Board or card page write with notes; Questions' Stage with notes or an item not staged (each item's reason stays on it); Trace's Clear and Clear all with notes.
- **Warning toast**, sticky: drafts a re-read dropped (`dropped-drafts`); a stage made outside this tab (`outside-stage`, `inbox/outside.ts`, `decision-staging.md` "UI"): on every screen of the project, Show `#/<p>/inbox/<ID>` and Dismiss, assertive, the next change replacing it, raised once per project and event `seq`, no entry; opening the list leaves it.
- **Error toast**, a refusal outside any form: the Inbox's and Questions' Unstage; the Board's move (drop, Move menu); a card modal's or page's write outside a dialog; one arriving after its view or dialog unmounted, naming its project; a 401 with no form (a Confirm refused after its dialog unmounted): the step-up words and the door's link.
- **Listed only**: a stage or unstage (Inbox, a card's Answer…), Questions' Unstage; a move whose tile stays drawn; a card's edit, Accept, Return, Assign and Cancel in its modal, New card and Split on the board; Trace's Clear and Clear all without notes; a comment added, replied, edited or deleted; a reference attached or deleted.
- **Kept in its form or dialog**, one silent entry (`listRefusal`): every dialog refusal (`ConfirmDialog`'s with Read again, `DecisionDialog`, `CardDialogs`, with a card's Accept, Clear and Clear all keeping a step-up 401 by `ui/Refusal.tsx`, `Composer`, both `DeleteDialog`s, `AddFileDialog`); a 400 naming `--as` under its field; Questions' refused Stage and per-item reasons; Confirm with notes.
- **No notification**: state (`StagedChoice`, the Staged mark, "Changed since you answered"); "changed meanwhile" alerts, field errors, `RaiseNotice`, Promote's stored proposal, AddFile's progress; read failures, skeletons, `EmptyState`s, cut notices, the Board's list notes; `SyncLine`, the config notes, Copy's "Copied".

## Known limits

- Over a modal dialog a keyboard cannot reach a toast (the trap); a pointer can, and the list holds everything.
- A duplicated tab starts with a copy of the list; another tab's or a terminal's acts never appear (Activity has the project's).
- Unreachable today: 200 newer sticky toasts pushing out the outside change (the `KEPT` cut is positional); an identity lost, then bound to another login, carrying its entries over.
- One malformed stored entry, or a `Said` nested past depth 4, empties the stored list.
- A refused drag-and-drop has no test of its own (the Move menu's path is tested).
- A later `--push` `SyncLine` may appear after confirms, on its 30 s read.
- Placement is a look in Chrome, jsdom laying nothing out: both themes, 2560 px and the card modal unchecked (`ui-notifications` NT6).

## Tests

UI `src/ui/ToastRegion.test.tsx`, `notify.test.ts`, `notify.burst.test.ts` (the leak test: 0 timers, 200 entries, at most 200 toasts), `src/app/NotificationsPanel.test.tsx`, `src/test/toasts.ts`; blocks in `inbox/{InboxView,ConfirmDialog}`, `round/{RoundScreen,QuestionsView}`, `board/{CardModal,BoardView,CardAsk}`, `comments/CommentsPart`, `references/ReferencesPart` and `app/lazy` tests; `policy.test.ts`.
