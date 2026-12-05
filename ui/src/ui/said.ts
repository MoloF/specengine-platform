import type { CatalogKey, Translate } from "../i18n";

// What a notification keeps of its words (docs/features/ui-notifications.md "Data"): a catalog key and
// its values, never the text they render to, so the list reads in the language shown whenever it is
// drawn, and a language switch draws every entry again. A value is data (an ID, a count, the daemon's
// words) or another key with its own values: a word the catalog translates inside the sentence.

/** A catalog key and its values; a value a nested key where the sentence holds a translated word. */
export interface Said {
  readonly key: CatalogKey;
  readonly values?: Readonly<Record<string, string | number | Said>>;
}

/** How a value of data is written into the sentence: as stored, unless the caller escapes or shortens it. */
export type Shown = (value: string) => string;

const AS_STORED: Shown = (value) => value;

/** The words of `said` in the language `t` reads, each nested key rendered first, each data value as `shown` writes it. */
export function sayIn(said: Said, t: Translate, shown: Shown = AS_STORED): string {
  const values: Record<string, string | number> = {};
  for (const [name, value] of Object.entries(said.values ?? {})) {
    values[name] = typeof value === "object" ? sayIn(value, t, shown) : typeof value === "string" ? shown(value) : value;
  }
  return t(said.key, values);
}

/** A notification's sentence: its words, one after another. */
export function sayAll(words: readonly Said[], t: Translate, shown: Shown = AS_STORED): string {
  return words.map((said) => sayIn(said, t, shown)).join(" ");
}

/** A commit in a sentence: its first 8 characters; the whole one stands in Details, with Copy. */
export function shortCommit(commit: string): string {
  return commit.slice(0, 8);
}
