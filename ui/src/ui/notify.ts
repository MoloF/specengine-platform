import { useSyncExternalStore } from "react";
import { doorRefusalOf } from "../api/door";
import type { ApiError } from "../api/types";
import type { Said } from "./said";

export type { Said } from "./said";

// The notifications (docs/features/ui-notifications.md "Data", "Rules and edge cases"): one store for
// the page, a module of its own so a write answered after its view unmounted still lands. `notify`
// is the one call a view makes for a write's outcome: it lists the outcome for this tab, toasts it
// when the screen no longer shows it, and has the region speak it once. The list lives in
// `sessionStorage`, per tab and login, as catalog keys, values and the daemon's verbatim words, the
// newest KEPT; nothing rendered is ever stored. Bounded (ADR-0086): DRAWN toasts drawn, KEPT entries.

/** A success's time on screen, paused while pointed at, focused or the tab is hidden. */
export const TOAST_MS = 6000;
/** The toasts drawn at most: newest first. */
export const DRAWN = 3;
/** The entries kept: the newest. */
export const KEPT = 200;

/** The stored list's key; on a hub `.<login>` follows (`docs/canon/ui-client.md` "Stored choices"). */
export const NOTIFICATIONS_KEY = "specengine.notifications";

/** Marks the toast region's container: a dialog never makes it inert (`ui/Dialog.tsx`). */
export const TOAST_REGION_ATTRIBUTE = "data-toast-region";

export type Tone = "success" | "notice" | "warning" | "error";

/** A toast a new one of the same slot replaces: the outside change, the drafts a re-read dropped. */
export type Slot = "outside-stage" | "dropped-drafts";

/** What a view says of a write's outcome (docs/features/ui-notifications.md "Data"). */
export interface Notice {
  project: string;
  /** Today's sentence, as keys. */
  words: readonly Said[];
  /** `toneOf(answer)`, or "warning" for a dropped draft and an outside change. */
  tone: Tone;
  /** False: listed only, the outcome shown in place or in its form. */
  toast: boolean;
  /** False only for the outside change: no entry. */
  listed?: boolean;
  /** Said already where it stands (a form's alert, a dialog's own result): not spoken again. */
  silent?: boolean;
  /** The daemon's notes or refusal, verbatim. */
  daemon?: readonly string[];
  commit?: string | null;
  /** The terminal's command, with Copy. */
  command?: string | null;
  /** A routes.ts hash. */
  link?: string | null;
  /** The link's words where "Open" says too little: the outside change's Show. */
  linkLabel?: Said | null;
  /** The door's login page on a step-up 401: on the live toast only, never stored. */
  door?: string | null;
  slot?: Slot;
}

/** One listed outcome, as stored. */
export interface Entry {
  readonly id: string;
  /** When it was answered, ISO 8601. */
  readonly at: string;
  readonly project: string;
  readonly tone: Tone;
  readonly words: readonly Said[];
  readonly daemon: readonly string[];
  readonly commit: string | null;
  readonly command: string | null;
  readonly link: string | null;
  readonly read: boolean;
}

/** A toast on the stack: its entry's words, whether it waits for Dismiss, and what only the live toast holds. */
export interface Toast {
  readonly entry: Entry;
  readonly sticky: boolean;
  readonly listed: boolean;
  readonly slot: Slot | null;
  readonly linkLabel: Said | null;
  readonly door: string | null;
}

/** What the store holds: the list, newest first; the stack, newest first; asks to open the list; the dialogs open. */
export interface Notifications {
  readonly entries: readonly Entry[];
  readonly toasts: readonly Toast[];
  /** Bumped by "+N more": the header's button opens the list. */
  readonly listAsked: number;
  /** Dialogs open now (`ui/Dialog.tsx`): the region draws one toast between the top one's head and acts. */
  readonly dialogs: number;
  /** The list's panel hangs open: what arrives is listed there, read, and the stack waits under it. */
  readonly listOpen: boolean;
  /** The panel is drawn (its chunk in): the region measures under it. */
  readonly panelDrawn: boolean;
}

const TONES: readonly Tone[] = ["success", "notice", "warning", "error"];

/** The tone from the answer's shape, never a status word: refused, an error; notes, a notice; else a success. */
export function toneOf(answer: { refused: boolean; notes: readonly string[] }): Tone {
  if (answer.refused) {
    return "error";
  }
  return answer.notes.length > 0 ? "notice" : "success";
}

/** A refusal and how to name it: the daemon's words in `daemon`; a door's 401 its step-up words and login page instead, never a byte of its body. */
export function refusalOf(error: ApiError, words: readonly Said[]): Pick<Notice, "words" | "daemon" | "door"> {
  const door = doorRefusalOf(error, window.location.href);
  if (door !== null && "link" in door) {
    return { words: [{ key: "ui.stepUp.title" }, { key: "ui.stepUp.text" }], daemon: [], door: door.link };
  }
  return { words, daemon: [error.message] };
}

const EMPTY: Notifications = { entries: [], toasts: [], listAsked: 0, dialogs: 0, listOpen: false, panelDrawn: false };

/**
 * A refusal its form or dialog keeps and says: one entry, the daemon's words in Details, no toast,
 * not spoken again (docs/features/ui-notifications.md "Description and interactions", 7).
 */
export function listRefusal(project: string, error: ApiError, words: readonly Said[], link: string | null = null): void {
  notify({ project, ...refusalOf(error, words), tone: "error", toast: false, silent: true, link });
}

let state: Notifications = EMPTY;
const listeners = new Set<() => void>();
/** Where the list is kept: a key once the login is known, null while it is not (kept for the page alone). */
let storageKey: string | null = null;
/** The region's voice: speaks an entry's words once, assertive or not. */
let speaker: ((entry: Entry, assertive: boolean) => void) | null = null;
let made = 0;

/**
 * The stack as the list bounds it (ADR-0086): a listed toast whose entry has left the list goes with
 * it, so "+N more" never counts more than the list holds; KEPT at most whatever happens.
 */
function trimmed(toasts: readonly Toast[], entries: readonly Entry[]): readonly Toast[] {
  const kept = new Set(entries.map((entry) => entry.id));
  const left = toasts.filter((toast) => !toast.listed || kept.has(toast.entry.id));
  return left.length > KEPT ? left.slice(0, KEPT) : left;
}

function set(next: Partial<Notifications>, store = false): void {
  state = { ...state, ...next };
  if (next.toasts !== undefined || next.entries !== undefined) {
    const toasts = trimmed(state.toasts, state.entries);
    if (toasts.length !== state.toasts.length) {
      state = { ...state, toasts };
    }
  }
  if (store) {
    write();
  }
  for (const listener of [...listeners]) {
    listener();
  }
}

function write(): void {
  if (storageKey === null) {
    return;
  }
  try {
    window.sessionStorage.setItem(storageKey, JSON.stringify({ v: 1, entries: state.entries }));
  } catch {
    // Kept for the page only.
  }
}

function isSaid(value: unknown, depth: number): value is Said {
  if (typeof value !== "object" || value === null || depth > 4) {
    return false;
  }
  const { key, values } = value as { key?: unknown; values?: unknown };
  if (typeof key !== "string" || (values !== undefined && (typeof values !== "object" || values === null || Array.isArray(values)))) {
    return false;
  }
  return Object.values(values ?? {}).every((item: unknown) => typeof item === "string" || typeof item === "number" || isSaid(item, depth + 1));
}

function nullableText(value: unknown): value is string | null {
  return value === null || typeof value === "string";
}

/** One stored entry, or null when it is not one: a link not a routes.ts hash is dropped, never drawn. */
function entryOf(value: unknown): Entry | null {
  if (typeof value !== "object" || value === null) {
    return null;
  }
  const raw = value as Record<string, unknown>;
  const { id, at, project, tone, words, daemon, commit, command, link, read } = raw;
  if (
    typeof id !== "string" ||
    typeof at !== "string" ||
    typeof project !== "string" ||
    !TONES.some((known) => known === tone) ||
    !Array.isArray(words) ||
    !words.every((said: unknown) => isSaid(said, 0)) ||
    !Array.isArray(daemon) ||
    !daemon.every((line: unknown) => typeof line === "string") ||
    !nullableText(commit) ||
    !nullableText(command) ||
    !nullableText(link) ||
    typeof read !== "boolean"
  ) {
    return null;
  }
  return {
    id,
    at,
    project,
    tone: tone as Tone,
    words,
    daemon,
    commit,
    command,
    link: typeof link === "string" && link.startsWith("#/") ? link : null,
    read,
  };
}

/** The stored list: not that shape, or `v` not 1, an empty one. */
export function storedEntries(text: string | null): Entry[] {
  if (text === null) {
    return [];
  }
  try {
    const value: unknown = JSON.parse(text);
    if (typeof value !== "object" || value === null || (value as { v?: unknown }).v !== 1) {
      return [];
    }
    const listed = (value as { entries?: unknown }).entries;
    if (!Array.isArray(listed)) {
      return [];
    }
    const entries = listed.map(entryOf);
    return entries.every((entry) => entry !== null) ? entries.slice(0, KEPT) : [];
  } catch {
    return [];
  }
}

/**
 * Binds the list to whose it is, once the identity is read: a hub's login, null for a local daemon;
 * undefined while unknown (or failed), the list then kept for the page. A key bound reads what it
 * holds, the entries made meanwhile on top; another login's key is neither read nor written.
 */
export function bindNotifications(login: string | null | undefined): void {
  const key = login === undefined ? null : login === null ? NOTIFICATIONS_KEY : `${NOTIFICATIONS_KEY}.${login}`;
  if (key === storageKey) {
    return;
  }
  const before = storageKey;
  storageKey = key;
  if (key === null) {
    return;
  }
  let stored: Entry[] = [];
  try {
    stored = storedEntries(window.sessionStorage.getItem(key));
  } catch {
    // Unreadable: what this page holds stands.
  }
  // Made before any key was known: this login's, on top; another login's list is not carried over.
  const meanwhile = before === null ? state.entries : [];
  set({ entries: [...meanwhile, ...stored].slice(0, KEPT) }, true);
}

/** The region's voice; null when it unmounts. */
export function setSpeaker(next: ((entry: Entry, assertive: boolean) => void) | null): void {
  speaker = next;
}

/**
 * A write's outcome: listed (but the outside change), toasted where `toast`, spoken once (but where
 * `silent`). A slot's toast replaces the one it holds; past DRAWN a timed toast leaves the stack, a
 * sticky one waits behind "+N more".
 */
export function notify(notice: Notice): void {
  made += 1;
  // The list hangs open: it shows the outcome at once, read; only the outside change still toasts.
  const toasted = notice.toast && (!state.listOpen || notice.slot === "outside-stage");
  const entry: Entry = {
    id: `${String(Date.now())}-${String(made)}`,
    at: new Date().toISOString(),
    project: notice.project,
    tone: notice.tone,
    words: notice.words,
    daemon: notice.daemon ?? [],
    commit: notice.commit ?? null,
    command: notice.command ?? null,
    link: notice.link?.startsWith("#/") === true ? notice.link : null,
    // A list-only entry is read from the start: its outcome stands where it was made.
    read: !toasted,
  };
  const listed = notice.listed !== false;
  const slot = notice.slot ?? null;
  let entries = listed ? [entry, ...state.entries].slice(0, KEPT) : state.entries;
  let toasts = state.toasts;
  if (toasted) {
    const replaced = slot === null ? undefined : toasts.find((toast) => toast.slot === slot);
    if (replaced !== undefined) {
      entries = readIn(entries, replaced.entry.id);
    }
    const toast: Toast = { entry, sticky: notice.tone !== "success", listed, slot, linkLabel: notice.linkLabel ?? null, door: notice.door ?? null };
    // Past DRAWN a timed toast leaves the stack (its entry listed, unread); a sticky one stays behind "+N more".
    toasts = [toast, ...toasts.filter((other) => other !== replaced)].filter((other, index) => index < DRAWN || other.sticky);
  }
  set({ entries, toasts }, listed);
  if (notice.silent !== true) {
    speaker?.(entry, notice.tone === "error" || slot === "outside-stage");
  }
}

function readIn(entries: readonly Entry[], id: string): readonly Entry[] {
  return entries.map((entry) => (entry.id === id && !entry.read ? { ...entry, read: true } : entry));
}

/** A toast dismissed or expired on screen: off the stack, its entry read. */
export function dismissToast(id: string): void {
  const toast = state.toasts.find((candidate) => candidate.entry.id === id);
  if (toast === undefined) {
    return;
  }
  set({ toasts: state.toasts.filter((candidate) => candidate !== toast), entries: readIn(state.entries, id) }, toast.listed);
}

/** Details opened: the toast waits for Dismiss. */
export function stickToast(id: string): void {
  if (state.toasts.some((toast) => toast.entry.id === id && !toast.sticky)) {
    set({ toasts: state.toasts.map((toast) => (toast.entry.id === id ? { ...toast, sticky: true } : toast)) });
  }
}

/** The list's panel opened (every entry read, the stack cleared but the outside change) or closed. */
export function setListOpen(open: boolean): void {
  if (open) {
    set({ listOpen: true, entries: state.entries.map((entry) => (entry.read ? entry : { ...entry, read: true })), toasts: state.toasts.filter((toast) => toast.slot === "outside-stage") }, true);
  } else if (state.listOpen) {
    set({ listOpen: false });
  }
}

/** Clear: the list and its storage emptied. */
export function clearList(): void {
  set({ entries: [] });
  if (storageKey !== null) {
    try {
      window.sessionStorage.removeItem(storageKey);
    } catch {
      // Nothing stored to clear, or nothing that can be: the page's list is empty all the same.
    }
  }
}

/** "+N more": the list opens, its heading taking the focus. */
export function askList(): void {
  set({ listAsked: state.listAsked + 1 });
  setListOpen(true);
}

/** The list's panel drawn or gone: the region measures under it while it stands. */
export function notePanel(drawn: boolean): void {
  if (state.panelDrawn !== drawn) {
    set({ panelDrawn: drawn });
  }
}

/**
 * A dialog opened (+1) or closed (-1): the region draws one toast between its head and acts. One
 * opening closes the list's panel, inert beneath it now: what a dialog's act comes to is a toast again,
 * never an entry read unseen.
 */
export function noteDialog(change: 1 | -1): void {
  set({ dialogs: Math.max(0, state.dialogs + change), ...(change === 1 ? { listOpen: false } : {}) });
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

function snapshot(): Notifications {
  return state;
}

/** The store as it stands now, outside any render (a test's read). */
export function readNotifications(): Notifications {
  return state;
}

/** The store, the component rendering again on each change. */
export function useNotifications(): Notifications {
  return useSyncExternalStore(subscribe, snapshot);
}

/** The entries not yet read: the header's count. */
export function unreadOf(entries: readonly Entry[]): number {
  return entries.filter((entry) => !entry.read).length;
}

/** For tests: a new page's store, no key bound, no voice; what storage holds stays. */
export function resetNotifications(): void {
  state = EMPTY;
  storageKey = null;
  speaker = null;
  made = 0;
  for (const listener of [...listeners]) {
    listener();
  }
}
