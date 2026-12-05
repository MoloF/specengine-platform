// ID text in a search field (docs/features/ui-ergonomics.md "Data", ID text): a pasted or typed ID
// cleaned of what clings to it, and an ID's number stepped. No prefix is named here, any project's
// IDs being Latin letters, a hyphen and digits (ADR-0008, ADR-0009).

/** One ID: Latin letters, a hyphen, digits. */
const ID = /^[A-Za-z]+-[0-9]+$/;

/** What clings to an ID's edges: whitespace, Unicode punctuation, backticks. */
const EDGE = /^[\s\p{P}`]+|[\s\p{P}`]+$/gu;

/** The ID `text` holds once whitespace, punctuation and backticks are stripped from both edges; null when what is left is no one ID. */
export function cleanId(text: string): string | null {
  const left = text.replace(EDGE, "");
  return ID.test(left) ? left : null;
}

/** What a search compares: the clean ID a text holds, else the text trimmed. */
export function searchText(text: string): string {
  return cleanId(text) ?? text.trim();
}

/**
 * The ID `delta` from `id`: its digits plus `delta`, zero-padded to their count and longer past all
 * nines, by string arithmetic (no float); null for no ID, or below 1.
 */
export function stepId(id: string, delta: 1 | -1): string | null {
  if (!ID.test(id)) {
    return null;
  }
  const at = id.lastIndexOf("-") + 1;
  const digits = id.slice(at);
  const next = BigInt(digits) + BigInt(delta);
  if (next < 1n) {
    return null;
  }
  return `${id.slice(0, at)}${next.toString().padStart(digits.length, "0")}`;
}

/**
 * A paste into a search field (docs/features/ui-ergonomics.md "Description and interactions", 5):
 * when the pasted text cleans to one ID, the field's value with that ID in place of its selection;
 * null leaves the paste to the field.
 */
export function pastedValue(field: HTMLInputElement, pasted: string): string | null {
  const id = cleanId(pasted);
  if (id === null) {
    return null;
  }
  const { value } = field;
  const start = field.selectionStart ?? value.length;
  const end = field.selectionEnd ?? start;
  return `${value.slice(0, start)}${id}${value.slice(end)}`;
}
