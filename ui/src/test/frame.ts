import { expect } from "vitest";

// The dialogs' one frame (docs/features/ui-ergonomics.md "Acceptance criteria", UE1), as far as a DOM
// shows it: jsdom lays nothing out, so the rows are pinned here and the box is the look's (UE2).

/**
 * A form dialog's frame: one `.dialog-head` holding the dialog's `h2`, one `.dialog-body`, and, where
 * it has acts, one `.dialog-actions`, each a row of the panel itself, in that DOM order; the action
 * row never inside the body, the one scroller.
 */
export function expectFrame(dialog: HTMLElement, { acts = true }: { acts?: boolean } = {}): void {
  const rows = (selector: string) => Array.from(dialog.querySelectorAll<HTMLElement>(selector));
  const heads = rows(".dialog-head");
  const bodies = rows(".dialog-body");
  const actions = rows(".dialog-actions");
  expect([heads.length, bodies.length, actions.length]).toEqual([1, 1, acts ? 1 : 0]);
  const [head, body] = [heads[0] as HTMLElement, bodies[0] as HTMLElement];
  expect([head.parentElement, body.parentElement]).toEqual([dialog, dialog]);
  expect(head.querySelector(".dialog-title")).not.toBeNull();
  expect(head.compareDocumentPosition(body) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  const row = actions[0];
  if (row !== undefined) {
    expect(row.parentElement).toBe(dialog);
    expect(body.contains(row)).toBe(false);
    expect(body.compareDocumentPosition(row) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  }
}
