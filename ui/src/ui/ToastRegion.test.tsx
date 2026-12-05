import { act, fireEvent, render, screen, within } from "@testing-library/react";
import { useState } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { Announcer } from "./announcer";
import { Dialog } from "./Dialog";
import { notify, readNotifications, TOAST_MS, type Notice } from "./notify";
import { ToastRegion } from "./ToastRegion";
import regionSource from "./ToastRegion.tsx?raw";

// docs/features/ui-notifications.md "Acceptance criteria", NT2 to NT5: the region spoken through the
// announcer once per notification, never a live role or focus; a success's 6 s, paused by a pointer,
// focus and a hidden tab; the stack of three, one over a dialog; Esc and a pointer on a toast.

/** A success of `alpha`, its words today's for a moved card. */
function success(id: string, extra: Partial<Notice> = {}): Notice {
  return { project: "alpha", words: [{ key: "board.said.moved", values: { id, column: "Done" } }], tone: "success", toast: true, link: `#/alpha/board/${id}`, ...extra };
}

function refused(id: string): Notice {
  return { project: "alpha", words: [{ key: "inbox.unstageRefusedSaid", values: { id, message: "stage changed meanwhile" } }], tone: "error", toast: true, daemon: ["stage changed meanwhile"] };
}

function outside(id: string): Notice {
  return { project: "alpha", words: [{ key: "inbox.outside.changed", values: { id } }], tone: "warning", toast: true, listed: false, slot: "outside-stage", link: `#/alpha/inbox/${id}`, linkLabel: { key: "inbox.outside.show", values: { id } } };
}

/** The page: a button outside the region, the region, and a dialog when asked. */
function Page({ dialog = false }: { dialog?: boolean }) {
  const [open, setOpen] = useState(dialog);
  return (
    <Announcer>
      <main id="main">
        <h1 tabIndex={-1}>Board</h1>
        <button type="button">Outside</button>
      </main>
      {open && (
        <Dialog
          title="Decide"
          onClose={() => {
            setOpen(false);
          }}
        >
          <div className="dialog-body">
            <button type="button">Inside</button>
          </div>
        </Dialog>
      )}
      <ToastRegion project="alpha" />
    </Announcer>
  );
}

/** Whether the element sits in an inert subtree, read from the property jsdom keeps. */
function inert(element: Element): boolean {
  for (let node: Element | null = element; node !== null; node = node.parentElement) {
    if (node instanceof HTMLElement && node.inert) {
      return true;
    }
  }
  return false;
}

function region(): HTMLElement {
  const found = document.querySelector<HTMLElement>("[data-toast-region]");
  if (found === null) {
    throw new Error("no toast region");
  }
  return found;
}

function toasts(): HTMLElement[] {
  return Array.from(region().querySelectorAll<HTMLElement>(".toast"));
}

function toastText(): string[] {
  return toasts().map((toast) => toast.querySelector(".toast-words")?.textContent ?? "");
}

function say(notice: Notice) {
  act(() => {
    notify(notice);
  });
}

/** Every announcement, in order, each with its urgency: a new `<p>` in a live region per call. */
function listen(): { said: { text: string; urgency: string }[]; stop: () => void } {
  const said: { text: string; urgency: string }[] = [];
  const live = document.querySelector("[data-live-region]");
  if (live === null) {
    throw new Error("no live region");
  }
  const observer = new MutationObserver((records) => {
    for (const record of records) {
      for (const node of record.addedNodes) {
        if (node instanceof HTMLParagraphElement && record.target instanceof Element) {
          said.push({ text: node.textContent, urgency: record.target.getAttribute("aria-live") ?? "" });
        }
      }
    }
  });
  observer.observe(live, { childList: true, subtree: true });
  return {
    said,
    stop: () => {
      observer.takeRecords();
      observer.disconnect();
    },
  };
}

/** Lets `ms` of fake time pass, its timers' effects committed. */
function pass(ms: number) {
  act(() => {
    vi.advanceTimersByTime(ms);
  });
}

describe("speech and focus (NT2)", () => {
  it("speaks each notification once through the announcer, polite for a success and a notice, assertive for an error and an outside change, a list-only one too", async () => {
    render(<Page />);
    const listened = listen();
    say(success("C-0001"));
    say({ ...success("C-0002"), tone: "notice", daemon: ["a note"] });
    say(refused("PR-0001"));
    say(outside("PR-0002"));
    say({ ...success("C-0003"), toast: false });
    await act(async () => {
      await Promise.resolve();
    });
    listened.stop();
    expect(listened.said).toEqual([
      { text: "C-0001 moved to Done", urgency: "polite" },
      { text: "C-0002 moved to Done", urgency: "polite" },
      { text: "The daemon refused to unstage PR-0001; nothing changed. stage changed meanwhile", urgency: "assertive" },
      { text: "The staged decision on PR-0002 changed outside this tab", urgency: "assertive" },
      { text: "C-0003 moved to Done", urgency: "polite" },
    ]);
  });

  it("names the project when the notification is not the one in view", () => {
    render(<Page />);
    say({ ...success("C-0009"), project: "beta" });
    expect(document.querySelector('[data-live-region] [aria-live="polite"]')?.textContent).toBe("beta: C-0009 moved to Done");
    expect(within(toasts()[0] ?? region()).getByText("beta")).toBeTruthy();
  });

  it("holds no live role, never takes focus, and stands outside the app's root", () => {
    render(<Page />);
    const outsideButton = screen.getByRole("button", { name: "Outside" });
    outsideButton.focus();
    say(success("C-0001"));
    say(refused("PR-0001"));
    say(outside("PR-0002"));
    expect(toasts()).toHaveLength(3);
    expect(region().querySelectorAll("[aria-live], [role='status'], [role='alert']")).toHaveLength(0);
    expect(document.activeElement).toBe(outsideButton);
    expect(region().parentElement).toBe(document.body);
    expect(region().closest("main")).toBeNull();
    // The region's source sets no live role, whatever it draws (M: a toast with role="status").
    expect(regionSource).not.toMatch(/role="(status|alert)"|aria-live/);
  });
});

describe("timing (NT3)", () => {
  afterEach(() => {
    vi.useRealTimers();
  });

  it("keeps a success 6 s: there at 5 999 ms, gone at 6 000", () => {
    vi.useFakeTimers();
    render(<Page />);
    say(success("C-0001"));
    pass(5999);
    expect(toastText()).toEqual(["C-0001 moved to Done"]);
    pass(1);
    expect(toasts()).toHaveLength(0);
  });

  it("pauses while the pointer is over the region, resuming with the time left", () => {
    vi.useFakeTimers();
    render(<Page />);
    say(success("C-0001"));
    pass(3000);
    fireEvent.mouseEnter(region().querySelector(".toast-stack") ?? region());
    pass(17_000);
    fireEvent.mouseLeave(region().querySelector(".toast-stack") ?? region());
    pass(2000);
    expect(toasts()).toHaveLength(1);
    pass(1000);
    expect(toasts()).toHaveLength(0);
  });

  it("pauses while focus is inside the region", () => {
    vi.useFakeTimers();
    render(<Page />);
    say(success("C-0001"));
    pass(3000);
    act(() => {
      within(toasts()[0] ?? region()).getByRole("button", { name: "Dismiss notification" }).focus();
    });
    pass(17_000);
    act(() => {
      screen.getByRole("button", { name: "Outside" }).focus();
    });
    pass(2000);
    expect(toasts()).toHaveLength(1);
    pass(1000);
    expect(toasts()).toHaveLength(0);
  });

  it("pauses while the tab is hidden", () => {
    vi.useFakeTimers();
    let state: DocumentVisibilityState = "visible";
    vi.spyOn(document, "visibilityState", "get").mockImplementation(() => state);
    render(<Page />);
    say(success("C-0001"));
    pass(3000);
    act(() => {
      state = "hidden";
      document.dispatchEvent(new Event("visibilitychange"));
    });
    pass(17_000);
    act(() => {
      state = "visible";
      document.dispatchEvent(new Event("visibilitychange"));
    });
    pass(2000);
    expect(toasts()).toHaveLength(1);
    pass(1000);
    expect(toasts()).toHaveLength(0);
  });

  it("keeps a success whose Details were opened, and every error, notice with notes and outside change, at 10 min", () => {
    vi.useFakeTimers();
    render(<Page />);
    say(success("C-0001"));
    pass(3000);
    fireEvent.click(within(toasts()[0] ?? region()).getByRole("button", { name: "Details" }));
    say(refused("PR-0001"));
    say({ ...success("C-0002"), tone: "notice", daemon: ["a gap warning"] });
    pass(600_000);
    expect(toasts()).toHaveLength(3);
    say(outside("PR-0002"));
    pass(600_000);
    expect(toasts().map((toast) => toast.className)).toEqual(["toast toast-warning", "toast toast-notice", "toast toast-error"]);
    // The first still waits behind "+1 more".
    expect(within(region()).getByRole("button", { name: "+1 more" })).toBeTruthy();
  });
});

describe("the stack (NT4)", () => {
  it("draws three successes of five, newest first, all five listed", () => {
    render(<Page />);
    for (const id of ["C-0001", "C-0002", "C-0003", "C-0004", "C-0005"]) {
      say(success(id));
    }
    expect(toastText()).toEqual(["C-0005 moved to Done", "C-0004 moved to Done", "C-0003 moved to Done"]);
    expect(readNotifications().entries).toHaveLength(5);
    expect(within(region()).queryByRole("button", { name: /more/ })).toBeNull();
  });

  it("draws three errors of four and a +1 more that opens the list", () => {
    render(<Page />);
    for (const id of ["PR-0001", "PR-0002", "PR-0003", "PR-0004"]) {
      say(refused(id));
    }
    expect(toasts()).toHaveLength(3);
    fireEvent.click(within(region()).getByRole("button", { name: "+1 more" }));
    expect(readNotifications().listOpen).toBe(true);
    // Opening the list reads every entry and clears the stack.
    expect(toasts()).toHaveLength(0);
  });

  it("draws one toast over a dialog, an outside change before a newer success", () => {
    render(<Page dialog />);
    say(outside("PR-0002"));
    say(success("C-0001"));
    expect(toasts()).toHaveLength(1);
    expect(toastText()).toEqual(["The staged decision on PR-0002 changed outside this tab"]);
    expect(region().classList.contains("toast-region-dialog")).toBe(true);
  });
});

describe("keys and pointer (NT5)", () => {
  it("dismisses a focused toast on Esc, focus back where it came from, never the body", () => {
    render(<Page />);
    const outsideButton = screen.getByRole("button", { name: "Outside" });
    outsideButton.focus();
    say(refused("PR-0001"));
    say(refused("PR-0002"));
    const dismiss = within(toasts()[1] ?? region()).getByRole("button", { name: "Dismiss notification" });
    act(() => {
      dismiss.focus();
    });
    fireEvent.keyDown(dismiss, { key: "Escape" });
    expect(toastText()).toEqual(["The daemon refused to unstage PR-0002; nothing changed. stage changed meanwhile"]);
    expect(document.activeElement).toBe(outsideButton);
  });

  it("puts focus on the view's heading when what it came from is gone", () => {
    render(<Page />);
    say(refused("PR-0001"));
    const dismiss = within(toasts()[0] ?? region()).getByRole("button", { name: "Dismiss notification" });
    act(() => {
      dismiss.focus();
    });
    fireEvent.click(dismiss);
    expect(toasts()).toHaveLength(0);
    expect(document.activeElement).toBe(screen.getByRole("heading", { name: "Board" }));
  });

  it("leaves every toast to an Esc outside the region, a dialog's own Esc closing it", () => {
    render(<Page dialog />);
    say(refused("PR-0001"));
    fireEvent.keyDown(screen.getByRole("button", { name: "Inside" }), { key: "Escape" });
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(toasts()).toHaveLength(1);
    fireEvent.keyDown(document.body, { key: "Escape" });
    expect(toasts()).toHaveLength(1);
    // The region listens on its toasts alone (M: a `document` Esc listener in the region).
    expect(regionSource).not.toMatch(/addEventListener\("keydown"/);
  });

  it("keeps a pointer press on a toast from taking focus out of an open dialog, the region never inert", () => {
    render(<Page dialog />);
    say(refused("PR-0001"));
    const inside = screen.getByRole("button", { name: "Inside" });
    expect(document.activeElement).toBe(inside);
    // jsdom keeps `inert` as a plain property, never the attribute: walk it up (M: drop the inert exemption).
    expect(inert(region())).toBe(false);
    expect(region().closest("[inert]")).toBeNull();
    const toast = toasts()[0] ?? region();
    expect(fireEvent.mouseDown(within(toast).getByRole("button", { name: "Details" }))).toBe(false);
    expect(document.activeElement).toBe(inside);
    // Its click still acts.
    fireEvent.click(within(toast).getByRole("button", { name: "Details" }));
    expect(within(toast).getByRole("button", { name: "Details" }).getAttribute("aria-expanded")).toBe("true");
  });

  it("dismisses a toast whose link is followed", () => {
    render(<Page />);
    say(success("C-0001"));
    fireEvent.click(within(toasts()[0] ?? region()).getByRole("link", { name: "Open" }));
    expect(toasts()).toHaveLength(0);
  });
});

// The review of iteration 1: focus never falls to the body when a toast leaves by another way than its
// own act, and no timer stays paused for focus that left; daemon text escaped in the sentence; a commit short there.
describe("focus kept when a toast leaves under it (NT5, review)", () => {
  afterEach(() => {
    vi.useRealTimers();
  });

  it("a slot's replacement takes the focused toast: focus goes back where it came from, never the body", () => {
    render(<Page />);
    const outsideButton = screen.getByRole("button", { name: "Outside" });
    outsideButton.focus();
    say(outside("PR-0002"));
    act(() => {
      within(toasts()[0] ?? region()).getByRole("button", { name: "Dismiss notification" }).focus();
    });
    say(outside("PR-0003"));
    expect(toastText()).toEqual(["The staged decision on PR-0003 changed outside this tab"]);
    expect(document.activeElement).toBe(outsideButton);
  });

  it("a toast pushed off the stack takes focus back, and the timers run again", () => {
    vi.useFakeTimers();
    render(<Page />);
    const outsideButton = screen.getByRole("button", { name: "Outside" });
    outsideButton.focus();
    say(success("C-0001"));
    say(success("C-0002"));
    say(success("C-0003"));
    act(() => {
      within(toasts()[2] ?? region()).getByRole("button", { name: "Dismiss notification" }).focus();
    });
    say(success("C-0004"));
    expect(toastText()).toEqual(["C-0004 moved to Done", "C-0003 moved to Done", "C-0002 moved to Done"]);
    expect(document.activeElement).toBe(outsideButton);
    // Focus left: nothing pauses the timers any more.
    pass(TOAST_MS);
    expect(toasts()).toHaveLength(0);
  });

  it("+N more pressed by key: focus goes back where it came from as the stack clears", () => {
    render(<Page />);
    const outsideButton = screen.getByRole("button", { name: "Outside" });
    outsideButton.focus();
    for (const id of ["PR-0001", "PR-0002", "PR-0003", "PR-0004"]) {
      say(refused(id));
    }
    const more = within(region()).getByRole("button", { name: "+1 more" });
    act(() => {
      more.focus();
    });
    fireEvent.click(more);
    expect(toasts()).toHaveLength(0);
    expect(document.activeElement).toBe(outsideButton);
  });
});

describe("the sentence's data (review)", () => {
  it("writes the daemon's words in the sentence escaped as Details does: a format or bidirectional character as \\u{..}", () => {
    render(<Page />);
    const message = `stage ${String.fromCodePoint(0x202e)}changed${String.fromCodePoint(0x200b)} meanwhile`;
    say({ project: "alpha", words: [{ key: "inbox.unstageRefusedSaid", values: { id: "PR-0001", message } }], tone: "error", toast: true, daemon: [message] });
    const words = toasts()[0]?.querySelector(".toast-words")?.textContent ?? "";
    expect(words).toBe("The daemon refused to unstage PR-0001; nothing changed. stage \\u{202e}changed\\u{200b} meanwhile");
    expect(region().textContent).not.toContain(String.fromCodePoint(0x202e));
  });

  it("shows a commit short in the sentence and whole in Details, with Copy", () => {
    render(<Page />);
    const commit = "4f2a9c1e0b7d3a6f5e8c9b0a1d2e3f4a5b6c7d8e";
    say({ project: "alpha", words: [{ key: "inbox.confirmedCommit", values: { id: "PR-0007", state: "applied", commit } }], tone: "success", toast: true, commit, link: "#/alpha/inbox/PR-0007" });
    const toast = toasts()[0] ?? region();
    expect(toast.querySelector(".toast-words")?.textContent).toBe("Confirmed PR-0007: applied as commit 4f2a9c1e, in this hub's checkout; this click pushes nothing.");
    expect(document.querySelector('[data-live-region] [aria-live="polite"]')?.textContent).toContain("as commit 4f2a9c1e,");
    fireEvent.click(within(toast).getByRole("button", { name: "Details" }));
    expect(toast.querySelector(".notice-detail code")?.textContent).toBe(commit);
    expect(within(toast).getByRole("button", { name: /^Copy/ })).toBeTruthy();
  });
});

