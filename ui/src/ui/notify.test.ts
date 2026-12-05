import { act, fireEvent, render, screen, within } from "@testing-library/react";
import { createElement } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { NotificationsPanel } from "../app/NotificationsPanel";
import { switchLanguage } from "../i18n";
import { ruT } from "../test/text";
import { Announcer } from "./announcer";
import { bindNotifications, KEPT, NOTIFICATIONS_KEY, notify, readNotifications, resetNotifications, storedEntries, toneOf, type Notice } from "./notify";
import { ToastRegion } from "./ToastRegion";

// docs/features/ui-notifications.md "Acceptance criteria", NT12 and NT14: the list per tab and login in
// sessionStorage as keys, values and the daemon's verbatim words, never a rendered sentence; restored,
// read in the language shown, bounded, safe to a broken store; no timer left running; the tone by the
// answer's shape alone.

const KEY = `${NOTIFICATIONS_KEY}.pat`;

/** A confirm of `alpha` with its commit, as the Inbox lists it. */
function confirmed(id: string): Notice {
  return {
    project: "alpha",
    words: [{ key: "inbox.confirmedCommit", values: { id, state: "applied", commit: "4f2a9c1" } }],
    tone: "success",
    toast: true,
    commit: "4f2a9c1",
    link: `#/alpha/inbox/${id}`,
  };
}

function stored(): unknown {
  return JSON.parse(window.sessionStorage.getItem(KEY) ?? "null");
}

/** The list's panel and the region, as a page draws them. */
function Page() {
  return createElement(Announcer, null, createElement(ToastRegion, { project: "alpha" }), createElement(NotificationsPanel, { id: "panel", project: "alpha", focusHeading: false, onFocused: () => undefined, onFollow: () => undefined }));
}

function rows(): HTMLElement[] {
  return Array.from(document.querySelectorAll<HTMLElement>(".notifications-row"));
}

describe("the stored list (NT12)", () => {
  afterEach(() => {
    vi.useRealTimers();
  });

  it("stores keys, values and the daemon's words under the login's key, no rendered sentence, localStorage untouched", () => {
    window.localStorage.setItem("specengine.theme", "dark");
    const local = JSON.stringify(Object.entries(window.localStorage));
    bindNotifications("pat");
    notify({ ...confirmed("PR-0007"), tone: "notice", daemon: ["gap warning: DOC-A lost a link"] });
    const value = stored() as { v: number; entries: Record<string, unknown>[] };
    expect(value.v).toBe(1);
    expect(value.entries).toHaveLength(1);
    expect(value.entries[0]).toMatchObject({
      project: "alpha",
      tone: "notice",
      words: [{ key: "inbox.confirmedCommit", values: { id: "PR-0007", state: "applied", commit: "4f2a9c1" } }],
      daemon: ["gap warning: DOC-A lost a link"],
      commit: "4f2a9c1",
      command: null,
      link: "#/alpha/inbox/PR-0007",
      read: false,
    });
    // Nothing rendered: neither sentence is in the store (M: store rendered text).
    const text = window.sessionStorage.getItem(KEY) ?? "";
    expect(text).not.toContain("Confirmed PR-0007");
    expect(text).not.toContain("this click pushes nothing");
    expect(JSON.stringify(Object.entries(window.localStorage))).toBe(local);
  });

  it("restores the list on a new page's mount, and reads it in Russian once Russian is shown", () => {
    bindNotifications("pat");
    notify(confirmed("PR-0007"));
    // A reload: a new store, the same tab's storage.
    resetNotifications();
    render(createElement(Page));
    expect(rows()).toHaveLength(0);
    act(() => {
      bindNotifications("pat");
    });
    expect(rows().map((row) => row.querySelector(".notifications-row-words")?.textContent)).toEqual(["Confirmed PR-0007: applied as commit 4f2a9c1, in this hub's checkout; this click pushes nothing."]);
    act(() => {
      switchLanguage("ru");
    });
    expect(rows()[0]?.querySelector(".notifications-row-words")?.textContent).toBe(ruT("inbox.confirmedCommit", { id: "PR-0007", state: "applied", commit: "4f2a9c1" }));
  });

  it("neither reads nor writes another login's key", () => {
    const theirs = JSON.stringify({ v: 1, entries: [{ id: "1-1", at: "2026-12-05T09:00:00.000Z", project: "alpha", tone: "success", words: [{ key: "inbox.unstagedSaid", values: { id: "PR-0001" } }], daemon: [], commit: null, command: null, link: null, read: false }] });
    window.sessionStorage.setItem(`${NOTIFICATIONS_KEY}.sam`, theirs);
    window.sessionStorage.setItem(NOTIFICATIONS_KEY, theirs);
    bindNotifications("pat");
    expect(readNotifications().entries).toHaveLength(0);
    notify(confirmed("PR-0007"));
    expect(readNotifications().entries).toHaveLength(1);
    expect(window.sessionStorage.getItem(`${NOTIFICATIONS_KEY}.sam`)).toBe(theirs);
    expect(window.sessionStorage.getItem(NOTIFICATIONS_KEY)).toBe(theirs);
  });

  it("keeps the newest 200 of 250 writes", () => {
    bindNotifications("pat");
    for (let index = 1; index <= 250; index += 1) {
      notify({ ...confirmed(`PR-${String(index).padStart(4, "0")}`), toast: false });
    }
    const value = stored() as { entries: { words: { values: { id: string } }[] }[] };
    expect(KEPT).toBe(200);
    expect(value.entries).toHaveLength(200);
    expect(value.entries[0]?.words[0]?.values.id).toBe("PR-0250");
    expect(value.entries.at(-1)?.words[0]?.values.id).toBe("PR-0051");
  });

  it("starts empty on a value of another shape or version, and drops a stored link that is not one of the app's hashes", () => {
    for (const text of ["not json", "[]", JSON.stringify({ v: 2, entries: [] }), JSON.stringify({ v: 1, entries: [{ id: 1 }] }), JSON.stringify({ v: 1, entries: [{ id: "1-1", words: "rendered text" }] })]) {
      expect(storedEntries(text)).toEqual([]);
    }
    const hostile = JSON.stringify({
      v: 1,
      entries: [{ id: "1-1", at: "2026-12-05T09:00:00.000Z", project: "alpha", tone: "error", words: [{ key: "board.view.refused" }], daemon: ["<b>no</b>"], commit: null, command: null, link: "javascript:void(0)", read: false }],
    });
    window.sessionStorage.setItem(KEY, hostile);
    render(createElement(Page));
    act(() => {
      bindNotifications("pat");
    });
    expect(rows()).toHaveLength(1);
    const row = rows()[0] ?? document.body;
    expect(within(row).queryByRole("link")).toBeNull();
    // The daemon's words as text.
    fireEvent.click(within(row).getByRole("button", { name: "Details" }));
    expect(within(row).getByText("<b>no</b>")).toBeTruthy();
  });

  it("keeps the list for the page when storage throws", () => {
    vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => {
      throw new Error("denied");
    });
    vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
      throw new Error("denied");
    });
    bindNotifications("pat");
    notify(confirmed("PR-0007"));
    notify(confirmed("PR-0008"));
    expect(readNotifications().entries).toHaveLength(2);
  });

  it("leaves no timer running once every toast expired or was dismissed, nor after the region unmounts", () => {
    vi.useFakeTimers();
    const page = render(createElement(Page));
    act(() => {
      notify(confirmed("PR-0007"));
      notify({ ...confirmed("PR-0008"), tone: "error" });
    });
    expect(vi.getTimerCount()).toBe(1);
    act(() => {
      vi.advanceTimersByTime(6000);
    });
    fireEvent.click(within(document.querySelector(".toast") ?? document.body).getByRole("button", { name: "Dismiss notification" }));
    expect(document.querySelectorAll(".toast")).toHaveLength(0);
    expect(vi.getTimerCount()).toBe(0);
    act(() => {
      notify(confirmed("PR-0009"));
    });
    expect(vi.getTimerCount()).toBe(1);
    page.unmount();
    // M: leave a timeout running.
    expect(vi.getTimerCount()).toBe(0);
    expect(screen.queryByText(/PR-0009/)).toBeNull();
  });
});

describe("the tone (NT14)", () => {
  it("comes from the answer's shape, never a status word: refused an error, notes a notice, else a success", () => {
    expect(toneOf({ refused: false, notes: [] })).toBe("success");
    expect(toneOf({ refused: false, notes: ["a gap warning"] })).toBe("notice");
    expect(toneOf({ refused: true, notes: [] })).toBe("error");
    expect(toneOf({ refused: true, notes: ["a note"] })).toBe("error");
  });
});
