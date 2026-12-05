---
class: canon
tier: 2
scope: [ui]
owner: owner
reviewed: 2026-12-06
---

# Hub fast confirm: one dialog per item, stage, confirm, then the next

The Inbox's fast path, built by `inbox-fast-confirm` (RM-0149), UI-only, no ADR: it stays inside ADR-0061 and `hub-confirm.md` "Rules" (Consent, One click per item, Terminal only). The question starts with the stage line, so the stage must exist before it can be read: the dialog stages, reads, then confirms; each item takes its own stage and its own Confirm on a question this dialog drew; no call takes a set. The calls are today's (`hub-confirm.md` "Routes", `decision-staging.md` "Daemon"). Code: UI `src/inbox/FastDecision.tsx` (lazy), `src/api/fastQueries.ts` `useNextReads`, `src/inbox/InboxView.tsx` `openDialog`, `closeFast`; parts shared with `ConfirmDialog` and `DecisionDialog`.

## Opening

In the Inbox region outside a text field, with no Alt, Ctrl or Meta: `A` or `R` by `ui/keys.ts` `letterOf` with `shiftKey` true, or a click with Shift held on the decision bar's Accept or Reject, opens it on the selected item, keeping the list's IDs in their shown order and filter. A decision letter with no Shift opens today's dialog in either case, so Caps Lock's `A`, `R`, `C`, `D` do; Shift with another letter opens nothing. A drift item and the closed view announce as `a` and `r` do; nothing opens while a dialog is open or a decision is out. `?` lists Shift+A and Shift+R.

## The dialog

One frame (`ui-dialogs.md`), its `h2` "Accept PR-…" or "Reject PR-…".
- **Choose.** The review's diff or record as `ConfirmDialog` shows it, and `DecisionDialog`'s form: Accept the item's options, none checked, the recommended one marked, never preselected, the working answer or an own answer where offered, a note (one differing from the working answer it is accepted with is no answer: `plain-questions.md` "UI"), an interpretation's line (`proposal-interpretation.md` "UI"); Reject the reason, required. No Editorial. It says when it replaces a staged choice; labels escape as `DecisionDialog`'s (`shownSlot`, `shownText`); where it stages only, the terminal's effect line. Focus: the reason, else the first option, else Stage. Stage (Accept primary, Reject danger), by Enter on it or an option or Cmd/Ctrl+Enter in a text field, sends one `POST …/decision` against the shown `updated_at`, `as` as today; a refusal keeps the fields, a 409 showing the changed version.
- **Confirm.** After the stage's 200, where `allowed` lists `confirm` and `task_id` is null: one `GET …/confirm`, the question, login and effect line as `ConfirmDialog` shows them (`shownConfirmText`). Confirm (primary; a staged reject's danger) turns on once the question is drawn and the read's `updated_at` equals the stage answer's, and takes focus; else it stays off, `inbox.fast.replaced`. Enter or a click sends one `POST …/confirm`, the read's `{question, updated_at}`. Esc or Cancel closes and keeps the stage, which the pane shows with its Confirm and Unstage.
- **Notes.** A 200 with notes: "Confirmed.", the notes as text, Confirm gone, focus on Next; Enter goes on, Esc closes (the owner, 2026-12-05: "important information must be read").
- **Stage only.** On a local daemon, for a login whose `allowed` lacks `confirm`, or an item with an agent task: the stage's 200 goes on.

## The walk

After a confirm's 200 with no notes, Next, or a stage-only 200, the dialog walks the list as it stood at the click, from the decided item: an ID the inbox no longer lists or a review gone is skipped silently; a drift item and, where it confirms, an item with an agent task are passed and named. A cached review with `drift` or `task_id` set passes unread; any other is read anew (`useNextReads`, the card's cache), never judged by `kind` (`policy.test.ts`). The first other item shows in phase 1, nothing sent for it until the person's own act; the route becomes `#/<p>/inbox/<next>` by `replaceHash` and the list selects it. None left: it closes, a confirmed routed ID leaves the route (`#/<p>/inbox`), focus goes to the list. A failed read stops it on that item: a Refusal headed `inbox.fast.walkFailed`, Read again (primary, focused) and Close, nothing sent.

## What it says

Through `notify` (`ui-notifications.md`), one toast per item at most. A stage it goes on to confirm: a `silent` list-only entry. A confirm without notes, or a stage-only item: a success toast linking the item, read-only once decided, the stage-only one with `inbox.fast.stage` (today's staged sentence without the time) and the terminal's command in Details; its words then name the items passed (`inbox.fast.passed`) and, after the last, `inbox.fast.none`. A confirm with notes: a `silent` notice entry, no toast; the walk then speaks what it found through the announcer. A stopped walk makes that toast a notice ending in the failure's words; a door's 401 (an HTML body) in the step-up words and the door's link instead, never a byte of the body (`ui-client.md` "The door's link"). A refusal the dialog keeps: `listRefusal`. A read refusal has no entry of its own.

## Refusals

A refused stage keeps the choice and its fields. A 404 or 409 on the read or the confirm keeps the dialog on the item in the daemon's words (`role="alert"`), Confirm off until Read again, nothing sent next; status 0 on the confirm: `No answer: read again to see whether it was confirmed.`; a 401 the step-up refusal (`ui/Refusal.tsx`, `hub-confirm.md` "Screen"); a 403 its body.

## Keys and clicks

The reflex guards (`decision-staging.md` "Threat model"): a keydown with `repeat: true` is dropped in every step, its default prevented (in a text field only Enter's), so a held Enter stages at most one item and confirms none; a click with `detail` over 1 on Stage, Confirm, Next or Read again does nothing, so a double click never lands on the next step or item; one call at a time, and while a call or the walk is out no key or click acts and Esc does nothing; Esc never mid-IME.

## Known limits

- Two writers staging one item in one second share an `updated_at` the compare cannot tell apart: the question, which shows the choice, stays the guard, compared by value on the daemon (`hub-confirm.md` "Rules"); the outside-change toast still outranks any other over the dialog.
- One `GET` per uncached passed item.
- A held Shift+R can type "RRR" into the reason.
- An item decided elsewhere that the cached inbox still lists opens in phase 1; its stage is refused.
- A run is a burst of writes in the project's turn, as single confirms are (`serve-slow.md`).

## Tests

UI `src/inbox/FastDecision.test.tsx` (FC1-FC10, 21 tests), `InboxView.test.tsx` (the `?` list), `policy.test.ts`.
