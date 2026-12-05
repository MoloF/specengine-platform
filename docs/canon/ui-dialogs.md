---
class: canon
tier: 2
scope: [ui]
owner: owner
reviewed: 2026-12-05
---

# Dialogs: one frame, its rows, the focus trap

Every in-app dialog is `src/ui/Dialog.tsx`; how dialogs behave (the trap, Esc, a pending submit, a refusal): `ui/README.md` "Screen rules". The frame is `ui-ergonomics` (RM-0148, no ADR), on the owner's word of 2026-12-05: a button he aims at never moves as a dialog's content lands. The work item inside a dialog: `ui-design.md` "The work item". Code: `src/ui/Dialog.tsx`, `src/styles/app.css`, the tokens `--modal-width-xl`, `--modal-height`.

## The frame

From 36rem up every `Dialog` but the palette draws one panel, `.dialog`, of one size whatever it holds: `width: min(var(--modal-width-xl), 100vw - 2rem)` (1200 px), `height: min(var(--modal-height), 100dvh - 2rem)` (960 px), `overflow: hidden`, a flex column. No other rule sets a panel's width, height, their maxima or an overflow, so nothing that loads, grows or is refused moves a button. The owner's look check (UE2) may retune the two tokens.

- **Form dialogs**, eight files: `app/shortcuts.tsx`, `board/CardDialogs.tsx` (each card write's dialog), `comments/DeleteDialog.tsx`, `flow/FlowRecords.tsx`, `inbox/ConfirmDialog.tsx`, `inbox/DecisionDialog.tsx` (Accept, Reject), `references/DeleteDialog.tsx`, `references/ReferenceTile.tsx` (a stored image). Three rows: `.dialog-head`, where `Dialog` without `frame` puts the `h2`, the caller's tools and Close after it; `.dialog-body`, the one scroller (`overflow-y: auto`, `overscroll-behavior: contain`, padded by `--space-050` inside as much negative margin, so a focus ring stays whole); `.dialog-actions` where it has acts, after the body, never inside it. A `<form>` around body and acts is `display: contents`, or the submit names it (`<button form>`). Accept, Reject and Confirm so share one structure; `.decision-dialog`, `.confirm-dialog`, `.confirm-body` keep content styles only.
- **Between body and acts**, outside the scroller: Confirm's refusal and its "moved" notice, so the daemon's words stand next to Read again.
- **Work items**, three: a card's (`CardModal`), a document's (`DocModal`), a proposal's over Questions (`ProposalModal`, `round-ui.md` "Screen"). They take the frame's size alone; their head stays and their columns scroll apart.
- **The palette** keeps its own box, near the top, as tall as it holds up to the viewport less twice `--space-200`, scrolling whole, so its field stays put.

**Under 36rem** every dialog is as before the frame: `.dialog` is `min(var(--modal-width-s), 100%)` wide and as tall as it holds, up to the viewport less twice `--space-200`, scrolling whole; `.dialog-body` scrolls nothing; Confirm's body alone scrolls, its refusal and acts below it; a work item is the screen.

## The focus trap

`Dialog.tsx` `focusables(root)` lists drawn stops only: `isTabStop(element, root)` skips one inside `[hidden]` or `[inert]`, `display: none`, `visibility: hidden`, or boxless while the dialog has a box. From the title focused by script, Tab goes to the next stop after it in the DOM and Shift+Tab to the last; elsewhere both wrap. `frame?: (heading) => ReactNode` lays the `h2` among the caller's parts (a work item's breadcrumbs and columns, the palette's field).

## Known limits

- The frame's box is a look in Chrome: jsdom lays nothing out. Seen 2026-12-05 at 2056×1086 CSS px: Accept's dialog a fixed 1200×960 box from first paint, its action row at the foot. The owner's look check, UE2, is open.
- On a very short viewport a long Confirm refusal can push the action row past the clip.
- A delete dialog's `aria-busy` (a comment's, a reference's) covers its body, no longer its action row.

## Tests

UI `src/test/frame.ts` `expectFrame(dialog, {acts?})`, called in each form dialog's test file: one `.dialog-head`, one `.dialog-body` and, with acts, one `.dialog-actions`, in that order, none inside the body. `src/styles/dialog.test.ts` reads `app.css`: outside the under-36rem queries `.dialog` sets `width`, `height` and `overflow: hidden`, `.dialog-body` `overflow-y: auto`, and no rule naming another dialog class sets a size or an overflow. `src/ui/Dialog.test.tsx` (the trap).
