import type { CardFlow } from "../api/types";

// The Board's collapsed columns (docs/features/ui-ergonomics.md "Description and interactions", 4;
// "Data", Stored choice): the viewer's per project in `localStorage`, a JSON array of `<flow>/<column>`
// keys, the served flow `name` and column `id`, so a choice survives a reload and a tab switch. A
// value that is no array of strings collapses nothing; a key naming no served column is ignored and
// dropped at the next write; a read or a write that throws leaves the choice for the page. Keys are
// the read's own values, never a word of a project (`src/policy.test.ts`).

/** Where a project's collapsed columns are kept, per viewer. */
export function columnsKey(project: string): string {
  return `specengine.board.columns.${project}`;
}

/** A column's key: its flow's served name and its served id. */
export function columnKeyOf(flow: string, column: string): string {
  return `${flow}/${column}`;
}

/** The keys stored for `project`: none for a value that is not an array of strings, or storage that refuses. */
export function recallColumns(project: string): string[] {
  try {
    const stored = window.localStorage.getItem(columnsKey(project));
    if (stored === null) {
      return [];
    }
    const value: unknown = JSON.parse(stored);
    return Array.isArray(value) && value.every((entry): entry is string => typeof entry === "string") ? value : [];
  } catch {
    return [];
  }
}

/** The keys of every column the read serves, any flow. */
export function servedColumns(flows: readonly CardFlow[]): Set<string> {
  return new Set(flows.flatMap((flow) => flow.columns.map((column) => columnKeyOf(flow.name, column.id))));
}

/**
 * Keeps `keys` for `project`: each once, those naming a served column alone. Storage that refuses
 * keeps the choice for this page alone (the caller's state).
 */
export function rememberColumns(project: string, keys: Iterable<string>, served: ReadonlySet<string>): void {
  const kept = Array.from(new Set(keys)).filter((key) => served.has(key));
  try {
    window.localStorage.setItem(columnsKey(project), JSON.stringify(kept));
  } catch {
    // The choice holds in the Board's state until a reload.
  }
}
