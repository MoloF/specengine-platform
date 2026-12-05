import { useMemo, useSyncExternalStore } from "react";

// A media query as React state: a view that lays itself out by the viewport's width and must also
// act by it (Flow's panes; the Board's collapsed columns, docs/features/ui-ergonomics.md
// "Description and interactions", 4). jsdom has no `matchMedia`: no query holds there.

function subscribeMedia(query: string) {
  return (listener: () => void) => {
    if (typeof window.matchMedia !== "function") {
      return () => undefined;
    }
    const list = window.matchMedia(query);
    if (typeof list.addEventListener !== "function") {
      return () => undefined;
    }
    list.addEventListener("change", listener);
    return () => {
      list.removeEventListener("change", listener);
    };
  };
}

/** Whether `query` holds now, following its changes; never where the page has no `matchMedia`. */
export function useMedia(query: string): boolean {
  const subscribe = useMemo(() => subscribeMedia(query), [query]);
  return useSyncExternalStore(subscribe, () => typeof window.matchMedia === "function" && window.matchMedia(query).matches);
}
