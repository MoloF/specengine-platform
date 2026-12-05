import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { switchLanguage } from "../i18n";
import { en } from "../i18n/en";
import { ru } from "../i18n/ru";
import { renderApp } from "../test/render";
import { stubClient } from "../test/stubClient";
import { ruT } from "../test/text";
import { toastsShown } from "../test/toasts";
import { NOTIFICATIONS_KEY, notify, readNotifications, type Notice } from "../ui/notify";

// docs/features/ui-notifications.md "Acceptance criteria", NT11 and NT13, on a hub as the hub mock serves
// one (mira's login; the mock itself is the bootstrap's alone in app code, `eslint.config.js`): the
// header's bell named with the unread count, its list a panel and no dialog, rows newest first with
// Details and routes.ts links, opening it reads every entry and clears the stack, Clear empties it and
// its key; ru plurals for the count and "+N more".

function renderHub(hash: string) {
  const client = stubClient();
  client.getIdentity.mockResolvedValue({ login: "mira" });
  renderApp(client, hash);
}

function confirmedOf(project: string, id: string): Notice {
  return { project, words: [{ key: "inbox.confirmedCommit", values: { id, state: "applied", commit: "4f2a9c1" } }], tone: "success", toast: true, commit: "4f2a9c1", link: `#/${project}/inbox/${id}` };
}

/** The bell, by its name as it stands now. */
function bell(name: string | RegExp = /^Notifications/): HTMLElement {
  return within(document.querySelector<HTMLElement>(".app-header") ?? document.body).getByRole("button", { name });
}

/** The header's bell, once mira's identity is read and the list is hers. */
async function ready(): Promise<void> {
  await screen.findByRole("heading", { level: 1 });
  await waitFor(() => {
    expect(bell()).toBeTruthy();
  });
  // The list is bound to the login once the identity is read: the key is mira's.
  await act(async () => {
    await new Promise((settle) => setTimeout(settle, 0));
  });
}

function say(notice: Notice) {
  act(() => {
    notify(notice);
  });
}

describe("the list of this tab's acts (NT11)", () => {
  it("names the bell with the unread count; opens a panel, not a dialog, rows newest first with Details and links; reading clears the stack", async () => {
    renderHub("#/alpha/inbox");
    await ready();
    expect(bell("Notifications")).toBeTruthy();
    say(confirmedOf("alpha", "PR-0041"));
    say({ ...confirmedOf("beta", "PR-0101"), tone: "error", words: [{ key: "inbox.unstageRefusedSaid", values: { id: "PR-0101", message: "stage changed meanwhile" } }], daemon: ["stage changed meanwhile"], commit: null });
    say({ ...confirmedOf("alpha", "PR-0048"), toast: false, words: [{ key: "inbox.unstagedSaid", values: { id: "PR-0048" } }], commit: null });
    // Two toasts unread; the list-only entry read from the start. The badge is hidden from speech.
    const named = bell("Notifications, 2 unread");
    expect(named.querySelector(".notifications-count")?.getAttribute("aria-hidden")).toBe("true");
    expect(toastsShown()).toHaveLength(2);
    expect(window.sessionStorage.getItem(`${NOTIFICATIONS_KEY}.mira`)).toContain("PR-0041");

    fireEvent.click(named);
    const panel = await screen.findByRole("region", { name: "Notifications" });
    // A panel under the button: no dialog, no aria-modal, nothing made inert.
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(panel.getAttribute("aria-modal")).toBeNull();
    expect(screen.getByRole("main").closest("[inert]")).toBeNull();
    expect(panel.closest(".app-header")).not.toBeNull();
    const rows = within(panel).getAllByRole("listitem").filter((item) => item.classList.contains("notifications-row"));
    expect(rows.map((row) => row.querySelector(".notifications-row-words")?.textContent)).toEqual([
      "Unstaged the decision on PR-0048; nothing is staged for it now.",
      "The daemon refused to unstage PR-0101; nothing changed. stage changed meanwhile",
      "Confirmed PR-0041: applied as commit 4f2a9c1, in this hub's checkout; this click pushes nothing.",
    ]);
    // Links from routes.ts; another project's row names it, the one in view's does not.
    expect(rows.map((row) => within(row).getByRole("link", { name: "Open" }).getAttribute("href"))).toEqual(["#/alpha/inbox/PR-0048", "#/beta/inbox/PR-0101", "#/alpha/inbox/PR-0041"]);
    expect(rows.map((row) => row.querySelector(".notifications-row-head bdi")?.textContent ?? null)).toEqual([null, "beta", null]);
    // Details as on a toast: the daemon's words, the commit with Copy.
    const third = rows[2] ?? panel;
    fireEvent.click(within(third).getByRole("button", { name: "Details" }));
    expect(within(third).getByRole("button", { name: /^Copy/ })).toBeTruthy();
    expect(third.textContent).toContain("Commit 4f2a9c1");
    // Opening read every entry: the name drops the count, the stack is empty (M: opening keeps the count).
    expect(bell("Notifications")).toBe(named);
    expect(readNotifications().entries.every((entry) => entry.read)).toBe(true);
    expect(toastsShown()).toHaveLength(0);

    // Esc in it closes it, focus on the button.
    fireEvent.keyDown(within(third).getByRole("button", { name: "Details" }), { key: "Escape" });
    expect(screen.queryByRole("region", { name: "Notifications" })).toBeNull();
    expect(document.activeElement).toBe(named);
  });

  it("closes on the button again and on a press outside; Clear empties the list and its key", async () => {
    renderHub("#/alpha/inbox");
    await ready();
    say(confirmedOf("alpha", "PR-0041"));
    fireEvent.click(bell());
    await screen.findByRole("region", { name: "Notifications" });
    fireEvent.click(bell());
    expect(screen.queryByRole("region", { name: "Notifications" })).toBeNull();
    fireEvent.click(bell());
    await screen.findByRole("region", { name: "Notifications" });
    fireEvent.pointerDown(screen.getByRole("main"));
    expect(screen.queryByRole("region", { name: "Notifications" })).toBeNull();
    fireEvent.click(bell());
    const panel = await screen.findByRole("region", { name: "Notifications" });
    fireEvent.click(within(panel).getByRole("button", { name: "Clear" }));
    expect(await within(panel).findByRole("heading", { name: "No notifications on this tab" })).toBeTruthy();
    expect(document.activeElement).toBe(within(panel).getByRole("heading", { name: "Notifications" }));
    expect(readNotifications().entries).toEqual([]);
    expect(window.sessionStorage.getItem(`${NOTIFICATIONS_KEY}.mira`)).toBeNull();
  });

  it("closes as a dialog opens over it, so a later outcome is a toast again, not an entry read unseen (review)", async () => {
    renderHub("#/alpha/inbox");
    await ready();
    fireEvent.click(bell());
    await screen.findByRole("region", { name: "Notifications" });
    expect(readNotifications().listOpen).toBe(true);
    // The palette by its chord, from anywhere.
    fireEvent.keyDown(document.activeElement ?? document.body, { key: "k", code: "KeyK", ctrlKey: true });
    await screen.findByRole("dialog", { name: "Jump to" });
    expect(readNotifications().listOpen).toBe(false);
    expect(screen.queryByRole("region", { name: "Notifications" })).toBeNull();
    say(confirmedOf("alpha", "PR-0041"));
    expect(toastsShown()).toHaveLength(1);
    expect(readNotifications().entries[0]?.read).toBe(false);
  });

  it("opens from +N more, focus on its heading", async () => {
    renderHub("#/alpha/inbox");
    await ready();
    for (const id of ["PR-0001", "PR-0002", "PR-0003", "PR-0004"]) {
      say({ ...confirmedOf("alpha", id), tone: "error" });
    }
    const more = screen.getByRole("button", { name: "+1 more" });
    more.focus();
    fireEvent.click(more);
    const panel = await screen.findByRole("region", { name: "Notifications" });
    await waitFor(() => {
      expect(document.activeElement).toBe(within(panel).getByRole("heading", { name: "Notifications" }));
    });
  });
});

describe("the words (NT13)", () => {
  it("holds every new key in both catalogs", () => {
    const keys = (catalog: object, prefix = ""): string[] =>
      Object.entries(catalog).flatMap(([key, value]) => (typeof value === "string" ? [`${prefix}${key}`] : keys(value as object, `${prefix}${key}.`)));
    const english = keys(en.notifications).filter((key) => !/_(one|other)$/.test(key));
    const russian = new Set(keys(ru.notifications));
    expect(english.filter((key) => !russian.has(key))).toEqual([]);
    // M: remove a ru key.
    expect(["button_one", "button_few", "button_many", "button_other", "more_one", "more_few", "more_many", "more_other"].filter((key) => !russian.has(key))).toEqual([]);
  });

  it("renders Russian plurals right at 1, 2, 5 and 21 for the count and +N more", async () => {
    renderHub("#/alpha/inbox");
    await ready();
    act(() => {
      switchLanguage("ru");
    });
    const form = (template: string, count: number) => template.replace("{{count}}", String(count));
    const named: string[] = [];
    let made = 0;
    for (const count of [1, 2, 5, 21]) {
      while (made < count) {
        made += 1;
        say({ ...confirmedOf("alpha", `PR-${String(made).padStart(4, "0")}`), toast: true, tone: "error" });
      }
      named.push(document.querySelector(".notifications-button .sr-only")?.textContent ?? "");
    }
    expect(named).toEqual([form(ru.notifications.button_one, 1), form(ru.notifications.button_few, 2), form(ru.notifications.button_many, 5), form(ru.notifications.button_one, 21)]);
    expect([1, 2, 5, 21].map((count) => ruT("notifications.more", { count }))).toEqual([
      form(ru.notifications.more_one, 1),
      form(ru.notifications.more_few, 2),
      form(ru.notifications.more_many, 5),
      form(ru.notifications.more_one, 21),
    ]);
    // Drawn: 21 sticky errors, three shown, eighteen behind the last row.
    expect(screen.getByRole("button", { name: form(ru.notifications.more_many, 18) })).toBeTruthy();
  });
});
