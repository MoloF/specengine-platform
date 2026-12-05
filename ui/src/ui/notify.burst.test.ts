import { act, fireEvent, render } from "@testing-library/react";
import { createElement } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { Announcer } from "./announcer";
import { bindNotifications, DRAWN, KEPT, NOTIFICATIONS_KEY, notify, readNotifications, TOAST_MS, type Notice } from "./notify";
import { ToastRegion } from "./ToastRegion";

// ADR-0086 and docs/features/ui-notifications.md "Rules and edge cases", Bounded: a burst of 250
// notifications keeps the newest 200 and at most one timer per drawn timed toast; once every toast
// has expired or been dismissed, and after the region unmounts, no timer is left running.

/** The `index`-th write of the burst: every fifth a refusal (sticky), the rest confirms (timed). */
function burstOf(index: number): Notice {
  const id = `PR-${String(index).padStart(4, "0")}`;
  return index % 5 === 0
    ? { project: "alpha", words: [{ key: "inbox.unstageRefusedSaid", values: { id, message: "nothing changed" } }], tone: "error", toast: true, daemon: ["nothing changed"], link: `#/alpha/inbox/${id}` }
    : { project: "alpha", words: [{ key: "inbox.confirmedCommit", values: { id, state: "applied", commit: "4f2a9c1" } }], tone: "success", toast: true, commit: "4f2a9c1", link: `#/alpha/inbox/${id}` };
}

/** jsdom's sessionStorage queues a 0 ms timer per write for its `storage` event (1 ms when written inside a timer's callback, as an expiry is): let those run, so only the app's timers are counted. */
function flushStorageEvents() {
  act(() => {
    vi.advanceTimersByTime(1);
  });
}

function drawn(): number {
  return document.querySelectorAll("[data-toast-region] .toast").length;
}

describe("a burst of notifications (ADR-0086)", () => {
  afterEach(() => {
    vi.useRealTimers();
  });

  it("keeps 200 of 250, one timer per drawn timed toast, and none once all expired or were dismissed and the region unmounted", () => {
    vi.useFakeTimers();
    bindNotifications("pat");
    const page = render(createElement(Announcer, null, createElement(ToastRegion, { project: "alpha" })));
    // Each write its own commit: every success pushed off the stack unmounts with its timer running.
    for (let index = 1; index <= 250; index += 1) {
      act(() => {
        notify(burstOf(index));
      });
    }
    flushStorageEvents();
    expect(readNotifications().entries).toHaveLength(KEPT);
    expect(drawn()).toBeLessThanOrEqual(DRAWN);
    // M: leave a timeout running (every overflowed success's timer would still count here).
    expect(vi.getTimerCount()).toBeLessThanOrEqual(DRAWN);

    // The timed ones expire; every sticky one is dismissed, one press each.
    act(() => {
      vi.advanceTimersByTime(TOAST_MS);
    });
    let presses = 0;
    for (let dismiss = document.querySelector<HTMLElement>("[data-toast-region] .toast-dismiss"); dismiss !== null && presses < 300; dismiss = document.querySelector<HTMLElement>("[data-toast-region] .toast-dismiss")) {
      fireEvent.click(dismiss);
      presses += 1;
    }
    flushStorageEvents();
    expect(drawn()).toBe(0);
    expect(readNotifications().toasts).toHaveLength(0);
    expect(vi.getTimerCount()).toBe(0);

    // One more success, its timer running when the region goes.
    act(() => {
      notify(burstOf(251));
    });
    flushStorageEvents();
    expect(vi.getTimerCount()).toBe(1);
    page.unmount();
    expect(vi.getTimerCount()).toBe(0);

    // The store, in memory and in the tab's storage, holds the newest 200 (M: drop the cap).
    const { entries } = readNotifications();
    expect(entries).toHaveLength(KEPT);
    expect([entries[0]?.words[0]?.values?.id, entries.at(-1)?.words[0]?.values?.id]).toEqual(["PR-0251", "PR-0052"]);
    const stored = JSON.parse(window.sessionStorage.getItem(`${NOTIFICATIONS_KEY}.pat`) ?? "null") as { entries: unknown[] } | null;
    expect(stored?.entries).toHaveLength(KEPT);
  });

  it("trims the stack to the list: 1 000 sticky errors leave at most 200 toasts, and +N more never counts more than the list holds (M: drop the trim)", () => {
    bindNotifications("pat");
    render(createElement(Announcer, null, createElement(ToastRegion, { project: "alpha" })));
    for (let index = 1; index <= 1000; index += 1) {
      const id = `PR-${String(index).padStart(4, "0")}`;
      act(() => {
        notify({ project: "alpha", words: [{ key: "inbox.unstageRefusedSaid", values: { id, message: "nothing changed" } }], tone: "error", toast: true, daemon: ["nothing changed"] });
      });
    }
    const { entries, toasts } = readNotifications();
    expect(entries).toHaveLength(KEPT);
    expect(toasts.length).toBeLessThanOrEqual(KEPT);
    // Every toast stands for an entry still listed.
    const listed = new Set(entries.map((entry) => entry.id));
    expect(toasts.filter((toast) => !listed.has(toast.entry.id))).toEqual([]);
    const more = /^\+(\d+) more$/.exec(document.querySelector("[data-toast-region] .toast-more button")?.textContent ?? "");
    expect(Number(more?.[1] ?? Number.NaN) + drawn()).toBeLessThanOrEqual(entries.length);
    expect(drawn()).toBe(DRAWN);
  });

  it("drops a sticky toast once list-only writes push its entry off the list: 10 errors, then 200 list-only successes leave no toast and no +N more (M: drop the trim of stale sticky toasts, the KEPT cap kept)", () => {
    bindNotifications("pat");
    render(createElement(Announcer, null, createElement(ToastRegion, { project: "alpha" })));
    for (let index = 1; index <= 10; index += 1) {
      const id = `PR-${String(index).padStart(4, "0")}`;
      act(() => {
        notify({ project: "alpha", words: [{ key: "inbox.unstageRefusedSaid", values: { id, message: "nothing changed" } }], tone: "error", toast: true, daemon: ["nothing changed"] });
      });
    }
    for (let index = 11; index <= 210; index += 1) {
      const id = `PR-${String(index).padStart(4, "0")}`;
      act(() => {
        notify({ project: "alpha", words: [{ key: "inbox.unstagedSaid", values: { id } }], tone: "success", toast: false });
      });
    }
    const { entries, toasts } = readNotifications();
    expect(entries).toHaveLength(KEPT);
    // The ten errors' entries are off the list; no toast stands for one of them.
    const listed = new Set(entries.map((entry) => entry.id));
    expect(toasts.filter((toast) => !listed.has(toast.entry.id))).toEqual([]);
    expect(drawn()).toBe(0);
    expect(document.querySelector("[data-toast-region] .toast-more")).toBeNull();
  });
});
