import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ClientError } from "../api/client";
import { HttpClient } from "../api/http";
import type { Proposal, Team } from "../api/types";
import { en } from "../i18n/en";
import { ru } from "../i18n/ru";
import { aProposal } from "../test/builders";
import { stubFetch, type Answering } from "../test/daemonStub";
import { doorAnswer, doorBody, HUB_ORIGIN, standAt, TEST_ORIGIN } from "../test/doorStub";
import { expectFrame } from "../test/frame";
import { renderApp } from "../test/render";
import { argsOf, STAGED_AT, stubClient, type StubClient } from "../test/stubClient";
import { listed, toastWords } from "../test/toasts";
import { readNotifications } from "../ui/notify";

// docs/features/inbox-fast-confirm.md "Acceptance criteria", FC1-FC10, over the stub client as a hub
// (a login whose `[team]` row lists `confirm`) and as a local daemon: Shift+A, Shift+R or a Shift+click
// opens one dialog per item; it stages (one POST), reads the question (one GET) and, on the person's
// Enter, confirms with the read's two strings; then shows the next item, nothing sent for it until the
// person acts. Each test names the mutation that turns it red.

/** `allowed` as a hub's `lead` or `owner` gets it: Confirm among the acts. */
const LEAD: Team = { login: "mira", name: "Mira K", allowed: ["stage", "accept", "clear", "group_clear", "confirm"] };

const DIFF = "--- base hold.md\n+++ proposed hold.md\n@@ -1,1 +1,1 @@\n-The old rule.\n+The new rule.";

/** The read's `updated_at` as the review documents of this file hold it before a stage. */
const READ_AT = "2026-10-01T10:00:00Z";

/** An update with a diff, created at `minute` past 08:00, so the queue's order is the IDs'. */
function update(id: string, minute: number, fields: Partial<Omit<Proposal, "id">> = {}): Proposal {
  return aProposal({ id, summary: `Summary of ${id}`, target_id: "R-1", diff: DIFF, new_text: "The new rule.", created_at: `2026-10-01T08:${String(minute).padStart(2, "0")}:00Z`, updated_at: READ_AT, ...fields });
}

/** A drift item: its review carries `drift`, decided on a terminal only. */
function driftItem(id: string, minute: number): Proposal {
  return update(id, minute, { kind: "drift", diff: null, new_text: null, drift: { hash: `b3:${"0".repeat(64)}`, rows: [], more: 0 } });
}

/** What a terminal would ask of `id`. */
function questionOf(id: string): string {
  return `staged ${STAGED_AT}: spec approve ${id}\napply ${id} to docs/spec/maps/hold.md on main in /work/alpha (applies, staged)? [y/N]`;
}

/**
 * A hub serving `proposals`: the read of what is stored, a POST applying it out of the queue with a
 * commit and the notes `notes` names for its ID. `login` null: a local daemon, whose stub answers
 * neither the team nor the confirm route.
 */
function daemon(proposals: Proposal[], { login = "mira", notes = {} }: { login?: string | null; notes?: Record<string, string[]> } = {}): StubClient {
  const client = stubClient(proposals);
  if (login === null) {
    return client;
  }
  client.getIdentity.mockResolvedValue({ login });
  client.getTeam.mockResolvedValue(LEAD);
  client.getConfirm.mockImplementation((_project, id) => {
    const proposal = client.state.proposals.find((candidate) => candidate.id === id);
    return Promise.resolve({ id, question: questionOf(id), updated_at: proposal?.updated_at ?? STAGED_AT });
  });
  client.confirmProposal.mockImplementation((_project, id) => {
    const proposal = client.state.proposals.find((candidate) => candidate.id === id);
    client.state.proposals = client.state.proposals.filter((candidate) => candidate.id !== id);
    return Promise.resolve({ ...(proposal ?? aProposal({ id })), status: "applied", staged: null, staged_at: null, applied_commit: "1a2b3c4", notes: notes[id] ?? [] });
  });
  return client;
}

async function tick() {
  await act(() => new Promise((settle) => setTimeout(settle, 0)));
}

/** The Inbox on `id`, its card read and, on a hub, the team read in: its decision buttons. */
async function openOn(client: StubClient, id: string, hub = true) {
  renderApp(client, `#/alpha/inbox/${id}`);
  const list = await screen.findByRole("listbox");
  const bar = await screen.findByRole("group", { name: `Decide ${id}` });
  const accept = within(bar).getByRole("button", { name: "Accept" });
  const reject = within(bar).getByRole("button", { name: "Reject" });
  await waitFor(() => {
    expect(accept.getAttribute("aria-disabled")).toBe("false");
  });
  // What the dialog is told it may do is known: a hub's team read in, a local daemon's identity.
  await waitFor(() => {
    expect((hub ? client.getTeam : client.getIdentity).mock.calls.length).toBeGreaterThan(0);
  });
  await tick();
  return { list, accept, reject };
}

function selectedOption(list: HTMLElement): HTMLElement {
  const selected = within(list)
    .getAllByRole("option")
    .find((option) => option.getAttribute("aria-selected") === "true");
  if (selected === undefined) {
    throw new Error("no option is selected");
  }
  return selected;
}

/** The fast dialog on `id`, named by its act. */
async function fastDialog(id: string, verb = "Accept"): Promise<HTMLElement> {
  const dialog = await screen.findByRole("dialog", { name: `${verb} ${id}` });
  expect(dialog.classList.contains("fast-decision")).toBe(true);
  return dialog;
}

function actIn(dialog: HTMLElement): HTMLElement {
  return within(dialog).getByRole("button", { name: /^(Stage (accept|reject)|Staging)$/ });
}

function confirmIn(dialog: HTMLElement): HTMLElement {
  return within(dialog).getByRole("button", { name: /^Confirm(ing)? PR-/ });
}

/** Confirm once on: the question drawn, the stage this dialog's. */
async function ready(dialog: HTMLElement): Promise<HTMLElement> {
  await waitFor(() => {
    expect(confirmIn(dialog).getAttribute("aria-disabled")).toBe("false");
  });
  return confirmIn(dialog);
}

function enter(target: Element, init: { repeat?: boolean; ctrlKey?: boolean } = {}) {
  fireEvent.keyDown(target, { key: "Enter", ...init });
}

function focused(): Element {
  if (document.activeElement === null) {
    throw new Error("nothing has focus");
  }
  return document.activeElement;
}

/** The page's polite live region (src/ui/announcer.tsx). */
function politeText(): string {
  return document.querySelector('[aria-live="polite"]')?.textContent ?? "";
}

/** The most `[role="dialog"]` elements the page held at once while it ran. */
function watchDialogs(): () => number {
  let most = document.querySelectorAll('[role="dialog"]').length;
  const observer = new MutationObserver(() => {
    most = Math.max(most, document.querySelectorAll('[role="dialog"]').length);
  });
  observer.observe(document.body, { childList: true, subtree: true });
  return () => {
    observer.disconnect();
    return most;
  };
}

/** The IDs a client method was asked, in order. */
function idsOf(method: { mock: { calls: readonly (readonly unknown[])[] } }): unknown[] {
  return argsOf(method).map((args) => args[1]);
}

describe("FC1 one dialog, the calls in order", () => {
  it("a Shift+click on Accept stages once, reads once, and confirms on Enter with the read's two strings; an Enter before the question sends nothing (M: send the confirm before the read is drawn)", async () => {
    const client = daemon([update("PR-0001", 1), update("PR-0002", 2)]);
    let releaseRead: () => void = () => undefined;
    client.getConfirm.mockImplementationOnce(
      (_project, id) =>
        new Promise((resolve) => {
          releaseRead = () => {
            resolve({ id, question: questionOf(id), updated_at: STAGED_AT });
          };
        }),
    );
    const { accept } = await openOn(client, "PR-0001");
    const most = watchDialogs();
    fireEvent.click(accept, { shiftKey: true });
    const dialog = await fastDialog("PR-0001");
    expectFrame(dialog);
    const act = actIn(dialog);
    expect(focused()).toBe(act);
    enter(act);
    await waitFor(() => {
      expect(client.getConfirm).toHaveBeenCalledTimes(1);
    });
    expect(argsOf(client.stageDecision)).toEqual([
      ["alpha", "PR-0001", { decision: "approve", option: null, answer: null, canon: null, editorial: null, note: null }, READ_AT, "mira"],
    ]);
    // The question is not drawn yet: Confirm is off and an Enter or a click on it sends nothing.
    const early = confirmIn(dialog);
    expect(early.getAttribute("aria-disabled")).toBe("true");
    enter(early);
    fireEvent.click(early);
    enter(focused());
    await tick();
    expect(client.confirmProposal).not.toHaveBeenCalled();
    releaseRead();
    const confirm = await ready(dialog);
    expectFrame(dialog);
    expect(within(dialog).getByRole("figure", { name: "The question a terminal would ask" }).textContent).toBe(questionOf("PR-0001"));
    expect(within(dialog).getByText("mira")).toBeTruthy();
    await waitFor(() => {
      expect(focused()).toBe(confirm);
    });
    enter(confirm);
    await fastDialog("PR-0002");
    expect(argsOf(client.confirmProposal)).toEqual([["alpha", "PR-0001", { question: questionOf("PR-0001"), updated_at: STAGED_AT }]]);
    expect(client.stageDecision).toHaveBeenCalledTimes(1);
    expect(client.getConfirm).toHaveBeenCalledTimes(1);
    expect(most()).toBe(1);
  });
});

describe("FC2 nothing picked (PQ12 of plain-questions)", () => {
  it("an item with options opens with no radio checked, the recommendation marked only; nothing is sent until a pick (M: preselect it)", async () => {
    const options = [
      { label: "Code to spec", effect: "Fix the code", price: "One test" },
      { label: "Spec to code", effect: "Edit the rule", price: "Balance changes" },
    ];
    const client = daemon([update("PR-0001", 1, { kind: "discrepancy", diff: null, new_text: null, options, recommendation: 1 })]);
    const { list } = await openOn(client, "PR-0001");
    fireEvent.keyDown(selectedOption(list), { key: "A", code: "KeyA", shiftKey: true });
    const dialog = await fastDialog("PR-0001");
    const radios = within(dialog).getAllByRole<HTMLInputElement>("radio");
    expect(radios.map((radio) => radio.checked)).toEqual([false, false]);
    expect(focused()).toBe(radios[0]);
    expect(within(dialog).getByText("Recommended by the asker")).toBeTruthy();
    enter(actIn(dialog));
    enter(radios[0] as HTMLInputElement);
    fireEvent.click(actIn(dialog));
    await tick();
    expect(client.stageDecision).not.toHaveBeenCalled();
    fireEvent.click(radios[1] as HTMLInputElement);
    enter(radios[1] as HTMLInputElement);
    await waitFor(() => {
      expect(client.stageDecision).toHaveBeenCalledTimes(1);
    });
    expect((argsOf(client.stageDecision)[0]?.[2] as { option: number | null }).option).toBe(1);
  });
});

describe("FC3 only this dialog's stage", () => {
  it("a read answering another version keeps Confirm off and says the stage was replaced; Enter sends nothing (M: drop the compare)", async () => {
    const client = daemon([update("PR-0001", 1)]);
    client.getConfirm.mockResolvedValue({ id: "PR-0001", question: questionOf("PR-0001"), updated_at: "2026-10-06T09:15:00Z" });
    const { accept } = await openOn(client, "PR-0001");
    fireEvent.click(accept, { shiftKey: true });
    const dialog = await fastDialog("PR-0001");
    enter(actIn(dialog));
    await within(dialog).findByRole("figure", { name: "The question a terminal would ask" });
    expect((await within(dialog).findByRole("alert")).textContent).toBe(en.inbox.fast.replaced);
    await tick();
    const confirm = confirmIn(dialog);
    expect(confirm.getAttribute("aria-disabled")).toBe("true");
    enter(confirm);
    fireEvent.click(confirm);
    await tick();
    expect(client.confirmProposal).not.toHaveBeenCalled();
  });
});

describe("FC4 no key repeat", () => {
  it("a repeated Enter on the act and on Confirm sends nothing; a held Enter stages once and confirms nothing (M: drop the guard)", async () => {
    const client = daemon([update("PR-0001", 1), update("PR-0002", 2)]);
    const { accept } = await openOn(client, "PR-0001");
    fireEvent.click(accept, { shiftKey: true });
    const dialog = await fastDialog("PR-0001");
    enter(actIn(dialog), { repeat: true });
    await tick();
    expect(client.stageDecision).not.toHaveBeenCalled();
    // Held: one keydown, then repeats wherever focus goes, past the moment Confirm turns on.
    enter(actIn(dialog));
    for (let index = 0; index < 5; index += 1) {
      enter(focused(), { repeat: true });
      await tick();
    }
    const confirm = await ready(dialog);
    await waitFor(() => {
      expect(focused()).toBe(confirm);
    });
    for (let index = 0; index < 5; index += 1) {
      enter(focused(), { repeat: true });
    }
    await tick();
    expect(client.stageDecision).toHaveBeenCalledTimes(1);
    expect(client.confirmProposal).not.toHaveBeenCalled();
    expect(screen.getByRole("dialog", { name: "Accept PR-0001" })).toBe(dialog);
  });
});

describe("FC5 advance", () => {
  it("shows the successor past a drift item, named in the one toast; waits for the person's act; notes stay until Enter; after the last it closes onto the list (M: stage the successor at once; route #/<p>/inbox; toast a 200 with notes)", async () => {
    const notes = ["gap: docs/spec/maps/hold.md has no reader"];
    const client = daemon([update("PR-0000", 0), update("PR-0001", 1), driftItem("PR-0002", 2), update("PR-0003", 3), update("PR-0004", 4)], { notes: { "PR-0003": notes } });
    const { list, accept } = await openOn(client, "PR-0001");
    const most = watchDialogs();
    fireEvent.click(accept, { shiftKey: true });
    let dialog = await fastDialog("PR-0001");
    enter(actIn(dialog));
    let confirm = await ready(dialog);
    // The stage is listed, never toasted.
    expect(readNotifications().toasts).toEqual([]);
    expect(listed().map((entry) => [entry.words[0]?.key, entry.words[0]?.values?.id])).toEqual([["inbox.stagedSaidAt", "PR-0001"]]);
    enter(confirm);

    dialog = await fastDialog("PR-0003");
    expectFrame(dialog);
    expect(window.location.hash).toBe("#/alpha/inbox/PR-0003");
    await waitFor(() => {
      expect(selectedOption(list).dataset.proposal).toBe("PR-0003");
    });
    expect(focused()).toBe(actIn(dialog));
    await tick();
    expect(idsOf(client.stageDecision)).toEqual(["PR-0001"]);
    expect(idsOf(client.getConfirm)).toEqual(["PR-0001"]);
    expect(toastWords()).toEqual(["Confirmed PR-0001: applied as commit 1a2b3c4, in this hub's checkout; this click pushes nothing. Passed PR-0002: a terminal decides them."]);
    expect(readNotifications().toasts).toHaveLength(1);

    // A confirm with notes: read here, listed as a notice, no toast; Enter on Next goes on.
    enter(actIn(dialog));
    enter(await ready(dialog));
    const next = await within(dialog).findByRole("button", { name: "Next" });
    expect(within(dialog).getByText("Confirmed.")).toBeTruthy();
    expect(within(dialog).getByRole("list", { name: "The daemon's notes" }).textContent).toBe(notes[0]);
    expect(within(dialog).queryByRole("button", { name: /^Confirm/ })).toBeNull();
    await waitFor(() => {
      expect(focused()).toBe(next);
    });
    expect(readNotifications().toasts).toHaveLength(1);
    expect(listed()[0]).toMatchObject({ tone: "notice", daemon: notes, words: [{ key: "inbox.confirmedCommit", values: { id: "PR-0003" } }] });
    expect(window.location.hash).toBe("#/alpha/inbox/PR-0003");
    enter(next, { repeat: true });
    await tick();
    expect(screen.getByRole("dialog", { name: "Accept PR-0003" })).toBe(dialog);
    enter(next);

    dialog = await fastDialog("PR-0004");
    expect(window.location.hash).toBe("#/alpha/inbox/PR-0004");
    enter(actIn(dialog));
    confirm = await ready(dialog);
    enter(confirm);
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect(window.location.hash).toBe("#/alpha/inbox");
    await waitFor(() => {
      expect(focused()).toBe(selectedOption(screen.getByRole("listbox")));
    });
    expect(selectedOption(screen.getByRole("listbox")).dataset.proposal).toBe("PR-0000");
    expect(politeText()).toContain(en.inbox.fast.none);
    expect(idsOf(client.confirmProposal)).toEqual(["PR-0001", "PR-0003", "PR-0004"]);
    expect(most()).toBe(1);
  });
});

describe("FC5 an Enter during the walk to the next item", () => {
  /** Enter as a browser delivers it: the keydown, then, on a button whose keydown kept its default, the click. */
  function pressEnter(target: Element) {
    const kept = fireEvent.keyDown(target, { key: "Enter" });
    if (kept && target instanceof HTMLButtonElement) {
      fireEvent.click(target);
    }
  }

  it("an Enter right after a confirm's 200, while the dialog walks to the next item, neither stages nor confirms that item (Q1)", async () => {
    const client = daemon([update("PR-0001", 1), update("PR-0002", 2)]);
    const { accept } = await openOn(client, "PR-0001");
    fireEvent.click(accept, { shiftKey: true });
    const dialog = await fastDialog("PR-0001");
    enter(actIn(dialog));
    const confirm = await ready(dialog);
    // Hold the walk: the next item's review read waits until released.
    const reading = client.getProposal.getMockImplementation();
    if (reading === undefined) {
      throw new Error("the stub reads no proposal");
    }
    let releaseWalk: () => void = () => undefined;
    const walking = new Promise<void>((resolve) => {
      releaseWalk = resolve;
    });
    const readsOfNext = () => idsOf(client.getProposal).filter((id) => id === "PR-0002").length;
    const readsBefore = readsOfNext();
    client.getProposal.mockImplementation(async (project, id, signal) => {
      if (id === "PR-0002") {
        await walking;
      }
      return reading(project, id, signal);
    });
    enter(confirm);
    // The confirm answered 200 and the walk is out, reading the next item; the dialog is still on the first.
    await waitFor(() => {
      expect(readsOfNext()).toBeGreaterThan(readsBefore);
    });
    expect(idsOf(client.confirmProposal)).toEqual(["PR-0001"]);
    expect(screen.getByRole("dialog", { name: "Accept PR-0001" })).toBe(dialog);
    // Plain Enters, no repeat, wherever they land while the walk is out.
    pressEnter(focused());
    pressEnter(confirmIn(dialog));
    for (const button of within(dialog).getAllByRole("button")) {
      pressEnter(button);
    }
    pressEnter(focused());
    await tick();
    expect(screen.getByRole("dialog", { name: "Accept PR-0001" })).toBe(dialog);
    releaseWalk();
    const next = await fastDialog("PR-0002");
    expect(window.location.hash).toBe("#/alpha/inbox/PR-0002");
    await waitFor(() => {
      expect(focused()).toBe(actIn(next));
    });
    await tick();
    await tick();
    expect(idsOf(client.stageDecision)).toEqual(["PR-0001"]);
    expect(idsOf(client.getConfirm)).toEqual(["PR-0001"]);
    expect(idsOf(client.confirmProposal)).toEqual(["PR-0001"]);
  });
});

describe("FC6 a terminal's items", () => {
  it("on a drift item Shift+A opens nothing and says what `a` says", async () => {
    const client = daemon([update("PR-0001", 1), driftItem("PR-0002", 2)]);
    renderApp(client, "#/alpha/inbox/PR-0002");
    const list = await screen.findByRole("listbox");
    await screen.findByRole("heading", { name: en.inbox.drift.terminalTitle });
    await waitFor(() => {
      expect(client.getTeam).toHaveBeenCalled();
    });
    await tick();
    fireEvent.keyDown(selectedOption(list), { key: "A", code: "KeyA", shiftKey: true });
    await tick();
    expect(screen.queryByRole("dialog")).toBeNull();
    const said = politeText();
    expect(said).toBe("PR-0002 is a drift item, decided on a terminal only; nothing is staged here. Its details list the commands.");
    fireEvent.keyDown(selectedOption(list), { key: "a", code: "KeyA" });
    await tick();
    expect(politeText()).toBe(said);
    expect(client.stageDecision).not.toHaveBeenCalled();
  });

  it("an item with an agent task is staged, never confirmed here, then the dialog goes on; neither act offers Editorial (M: confirm a task-bound item)", async () => {
    const revisions = [{ id: "R-1", rev: 3, to: 4, lock_entries: 1, refused: null }];
    const client = daemon([update("PR-0001", 1, { task_id: "T-0107", revisions }), update("PR-0002", 2, { revisions })]);
    const { accept } = await openOn(client, "PR-0001");
    fireEvent.click(accept, { shiftKey: true });
    let dialog = await fastDialog("PR-0001");
    expect(within(dialog).queryByRole("checkbox")).toBeNull();
    enter(actIn(dialog));
    dialog = await fastDialog("PR-0002");
    expect(client.getConfirm).not.toHaveBeenCalled();
    expect(toastWords()).toEqual(["Staged Accept on PR-0001; nothing is applied yet. Confirm it on a terminal: spec approve PR-0001."]);
    expect(within(dialog).queryByRole("checkbox")).toBeNull();
    fireEvent.click(within(dialog).getByRole("button", { name: "Cancel" }));
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    const bar = await screen.findByRole("group", { name: "Decide PR-0002" });
    fireEvent.click(within(bar).getByRole("button", { name: "Reject" }), { shiftKey: true });
    dialog = await fastDialog("PR-0002", "Reject");
    expect(within(dialog).queryByRole("checkbox")).toBeNull();
  });
});

describe("FC7 a local daemon stages only", () => {
  it("Shift+A stages and goes on, a success toast holding the terminal's command; no confirm route is asked (M: request the read)", async () => {
    const client = daemon([update("PR-0001", 1), update("PR-0002", 2)], { login: null });
    const { list } = await openOn(client, "PR-0001", false);
    fireEvent.keyDown(selectedOption(list), { key: "A", code: "KeyA", shiftKey: true });
    const dialog = await fastDialog("PR-0001");
    expect(within(dialog).getByText(en.inbox.decision.accept.effect)).toBeTruthy();
    enter(actIn(dialog));
    await fastDialog("PR-0002");
    expect(window.location.hash).toBe("#/alpha/inbox/PR-0002");
    expect(client.getConfirm).not.toHaveBeenCalled();
    expect(client.confirmProposal).not.toHaveBeenCalled();
    expect(toastWords()).toEqual(["Staged Accept on PR-0001; nothing is applied yet. Confirm it on a terminal: spec approve PR-0001."]);
    expect(readNotifications().toasts[0]?.entry).toMatchObject({ tone: "success", command: "spec approve PR-0001" });
    const toast = document.querySelector<HTMLElement>("[data-toast-region] .toast");
    if (toast === null) {
      throw new Error("no toast");
    }
    fireEvent.click(within(toast).getByRole("button", { name: "Details" }));
    expect(within(toast).getByText("spec approve PR-0001")).toBeTruthy();
  });
});

describe("FC8 Reject", () => {
  it("Shift+R focuses the reason; a blank one sends nothing; Ctrl+Enter in it stages; Enter on Confirm confirms (M: send a blank reason)", async () => {
    const client = daemon([update("PR-0001", 1)]);
    const { list } = await openOn(client, "PR-0001");
    fireEvent.keyDown(selectedOption(list), { key: "R", code: "KeyR", shiftKey: true });
    const dialog = await fastDialog("PR-0001", "Reject");
    const reason = within(dialog).getByRole("textbox", { name: "Reason (required)" });
    expect(focused()).toBe(reason);
    enter(actIn(dialog));
    enter(reason, { ctrlKey: true });
    fireEvent.change(reason, { target: { value: "   " } });
    enter(reason, { ctrlKey: true });
    await tick();
    expect(client.stageDecision).not.toHaveBeenCalled();
    expect(within(dialog).getByRole("alert").textContent).toBe(en.inbox.decision.reject.missing);
    fireEvent.change(reason, { target: { value: "Not this way" } });
    enter(reason, { ctrlKey: true });
    const confirm = await ready(dialog);
    expect(argsOf(client.stageDecision)).toEqual([["alpha", "PR-0001", { decision: "reject", reason: "Not this way" }, READ_AT, "mira"]]);
    enter(confirm);
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect(idsOf(client.confirmProposal)).toEqual(["PR-0001"]);
  });
});

describe("FC9 refusals keep the item (M: advance after a refusal)", () => {
  it.each([
    [409, "`PR-0001` changed since the question: its staged choice was replaced or removed; nothing changed"],
    [404, "no proposal `PR-0001` in this project's queue"],
  ])("a %i on the confirm shows the daemon's words, Confirm off until Read again", async (status, message) => {
    const client = daemon([update("PR-0001", 1), update("PR-0002", 2)]);
    client.confirmProposal.mockRejectedValueOnce(new ClientError({ status, message }));
    const { accept } = await openOn(client, "PR-0001");
    fireEvent.click(accept, { shiftKey: true });
    const dialog = await fastDialog("PR-0001");
    enter(actIn(dialog));
    enter(await ready(dialog));
    const alert = await within(dialog).findByRole("alert");
    expect(alert.querySelector(".verbatim")?.textContent).toBe(message);
    expect(confirmIn(dialog).getAttribute("aria-disabled")).toBe("true");
    enter(confirmIn(dialog));
    await tick();
    expect(client.confirmProposal).toHaveBeenCalledTimes(1);
    expect(screen.getByRole("dialog", { name: "Accept PR-0001" })).toBe(dialog);
    expect(window.location.hash).toBe("#/alpha/inbox/PR-0001");
    expect(listed()[0]).toMatchObject({ tone: "error", daemon: [message] });
    expect(readNotifications().toasts).toEqual([]);
    fireEvent.click(within(dialog).getByRole("button", { name: "Read again" }));
    await ready(dialog);
    expect(within(dialog).queryByRole("alert")).toBeNull();
  });

  it("status 0 on the confirm says to read again, never that nothing was confirmed, and does not go on", async () => {
    const client = daemon([update("PR-0001", 1), update("PR-0002", 2)]);
    client.confirmProposal.mockRejectedValueOnce(new ClientError({ status: 0, message: "POST /api/projects/alpha/proposals/PR-0001/confirm: no response from the daemon (Failed to fetch)" }));
    const { accept } = await openOn(client, "PR-0001");
    fireEvent.click(accept, { shiftKey: true });
    const dialog = await fastDialog("PR-0001");
    enter(actIn(dialog));
    enter(await ready(dialog));
    const alert = await within(dialog).findByRole("alert");
    expect(alert.querySelector(".refusal-title")?.textContent).toBe("No answer: read again to see whether it was confirmed.");
    expect(confirmIn(dialog).getAttribute("aria-disabled")).toBe("true");
    expect(screen.getByRole("dialog", { name: "Accept PR-0001" })).toBe(dialog);
  });

  describe("the door's 401", () => {
    afterEach(() => {
      vi.unstubAllGlobals();
      standAt(TEST_ORIGIN);
    });

    it("shows the step-up refusal and stays on the item", async () => {
      standAt(HUB_ORIGIN);
      const client = daemon([update("PR-0001", 1), update("PR-0002", 2)]);
      const http = new HttpClient();
      client.confirmProposal.mockImplementation((project, id, body) => http.confirmProposal(project, id, body));
      const answering: Answering = () => doorAnswer(doorBody("/api/projects/alpha/proposals/PR-0001/confirm", "POST"));
      stubFetch(answering);
      const { accept } = await openOn(client, "PR-0001");
      fireEvent.click(accept, { shiftKey: true });
      const dialog = await fastDialog("PR-0001");
      enter(actIn(dialog));
      enter(await ready(dialog));
      const alert = await within(dialog).findByRole("alert");
      expect(alert.querySelector(".refusal-title")?.textContent).toBe("This action needs the second factor");
      expect(confirmIn(dialog).getAttribute("aria-disabled")).toBe("true");
      expect(screen.getByRole("dialog", { name: "Accept PR-0001" })).toBe(dialog);
    });
  });
});

describe("FC10 Caps Lock, today's paths", () => {
  it("`A` with no Shift (Caps Lock) opens today's decision dialog (M: open the fast dialog on Caps Lock)", async () => {
    const client = daemon([update("PR-0001", 1)]);
    const { list } = await openOn(client, "PR-0001");
    fireEvent.keyDown(selectedOption(list), { key: "A", code: "KeyA", shiftKey: false });
    const dialog = await screen.findByRole("dialog", { name: "Accept PR-0001" });
    expect(dialog.classList.contains("decision-dialog")).toBe(true);
    expect(dialog.classList.contains("fast-decision")).toBe(false);
  });

  it("? lists Shift+A and Shift+R in English and in Russian", async () => {
    const client = daemon([update("PR-0001", 1)]);
    const { list } = await openOn(client, "PR-0001");
    fireEvent.keyDown(selectedOption(list), { key: "?" });
    let dialog = await screen.findByRole("dialog", { name: en.app.shortcuts.title });
    let keys = Array.from(dialog.querySelectorAll(".shortcut"), (row) => [row.querySelector("dt")?.textContent, row.querySelector("dd")?.textContent]);
    expect(keys).toEqual(expect.arrayContaining([["Shift+A", en.app.shortcuts.inbox.fastAccept], ["Shift+R", en.app.shortcuts.inbox.fastReject]]));
    fireEvent.click(within(dialog).getByRole("button", { name: en.app.shortcuts.close }));
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    fireEvent.change(screen.getByRole("combobox", { name: en.language.label }), { target: { value: "ru" } });
    await tick();
    fireEvent.keyDown(selectedOption(screen.getByRole("listbox")), { key: "?" });
    dialog = await screen.findByRole("dialog", { name: ru.app.shortcuts.title });
    keys = Array.from(dialog.querySelectorAll(".shortcut"), (row) => [row.querySelector("dt")?.textContent, row.querySelector("dd")?.textContent]);
    expect(keys).toEqual(expect.arrayContaining([["Shift+A", ru.app.shortcuts.inbox.fastAccept], ["Shift+R", ru.app.shortcuts.inbox.fastReject]]));
  });
});

describe("phase 1 keeps today's form (docs/canon/plain-questions.md \"UI\", decision-staging.md \"UI\")", () => {
  it("a note that differs from the working answer it is accepted with: the hint describes the note, the first act stages nothing and warns, Use the note focused; a second act stages (M: drop the guard)", async () => {
    const client = daemon([update("PR-0001", 1, { kind: "question", diff: null, new_text: null, summary: "How high is the cap?", working_answer: "Keep the cap at 100" })]);
    const { list } = await openOn(client, "PR-0001");
    fireEvent.keyDown(selectedOption(list), { key: "A", code: "KeyA", shiftKey: true });
    const dialog = await fastDialog("PR-0001");
    expect(within(dialog).getByRole<HTMLInputElement>("radio", { name: /^Take the working answer/ }).checked).toBe(true);
    const note = within(dialog).getByRole("textbox", { name: en.inbox.decision.accept.noteField });
    const hint = within(dialog).getByText(en.inbox.decision.accept.noteHint);
    expect(note.getAttribute("aria-describedby")?.split(" ")).toContain(hint.id);
    fireEvent.change(note, { target: { value: "Make it 120" } });
    enter(note, { ctrlKey: true });
    await tick();
    expect(client.stageDecision).not.toHaveBeenCalled();
    const use = within(dialog).getByRole("button", { name: en.inbox.dialog.useNoteAsAnswer });
    expect(use.closest('[role="status"]')).not.toBeNull();
    expect(focused()).toBe(use);
    enter(note, { ctrlKey: true });
    await waitFor(() => {
      expect(client.stageDecision).toHaveBeenCalledTimes(1);
    });
    expect(argsOf(client.stageDecision)[0]?.[2]).toEqual({ decision: "approve", option: null, answer: null, canon: null, editorial: null, note: "Make it 120" });
  });

  it("an item carrying an interpretation says which decision it interprets (M: drop the line)", async () => {
    const client = daemon([update("PR-0001", 1, { interpretation: { decision: "DEC-0023", how: "Read as the cap", why: "The rule was silent" } })]);
    const { accept } = await openOn(client, "PR-0001");
    fireEvent.click(accept, { shiftKey: true });
    const dialog = await fastDialog("PR-0001");
    expect(within(dialog).getByText((_text, element) => element?.textContent === "It interprets decision DEC-0023; the proposal's Interpretation section says how and why." && element.tagName === "P")).toBeTruthy();
  });
});

describe("a double click never reaches the next step or item", () => {
  it("the second click of a double click on Confirm lands on the next item's act and stages nothing (M: drop the guard)", async () => {
    const client = daemon([update("PR-0001", 1), update("PR-0002", 2)]);
    const { accept } = await openOn(client, "PR-0001");
    fireEvent.click(accept, { shiftKey: true });
    let dialog = await fastDialog("PR-0001");
    fireEvent.click(actIn(dialog), { detail: 1 });
    const confirm = await ready(dialog);
    fireEvent.click(confirm, { detail: 1 });
    dialog = await fastDialog("PR-0002");
    fireEvent.click(actIn(dialog), { detail: 2 });
    await tick();
    await tick();
    expect(idsOf(client.stageDecision)).toEqual(["PR-0001"]);
    expect(actIn(dialog).textContent).toBe("Stage accept");
  });
});

describe("a read that fails on the walk to the next item", () => {
  it("is said in the outcome's toast in the daemon's words; the dialog stays on it with Read again, nothing sent for that item (M: close silently)", async () => {
    const client = daemon([update("PR-0001", 1), update("PR-0002", 2)]);
    const reading = client.getProposal.getMockImplementation();
    if (reading === undefined) {
      throw new Error("the stub reads no proposal");
    }
    const message = "spec index unavailable: the index is being rebuilt";
    let failing = true;
    client.getProposal.mockImplementation((project, id, signal) => (id === "PR-0002" && failing ? Promise.reject(new ClientError({ status: 503, message })) : reading(project, id, signal)));
    const { accept } = await openOn(client, "PR-0001");
    fireEvent.click(accept, { shiftKey: true });
    const dialog = await fastDialog("PR-0001");
    enter(actIn(dialog));
    enter(await ready(dialog));
    const alert = await within(dialog).findByRole("alert");
    expect(alert.querySelector(".refusal-title")?.textContent).toBe("The next proposal, PR-0002, could not be read; nothing was sent for it.");
    expect(alert.querySelector(".verbatim")?.textContent).toBe(message);
    expect(toastWords()).toEqual([`Confirmed PR-0001: applied as commit 1a2b3c4, in this hub's checkout; this click pushes nothing. The next proposal, PR-0002, could not be read, so the dialog stopped there; nothing was sent for it: ${message}`]);
    const again = within(dialog).getByRole("button", { name: "Read again" });
    await waitFor(() => {
      expect(focused()).toBe(again);
    });
    expect(idsOf(client.stageDecision)).toEqual(["PR-0001"]);
    failing = false;
    fireEvent.click(again);
    await fastDialog("PR-0002");
    expect(window.location.hash).toBe("#/alpha/inbox/PR-0002");
    expect(idsOf(client.stageDecision)).toEqual(["PR-0001"]);
  });
});

describe("a walk read the door refuses (docs/canon/ui-client.md \"The door's link\")", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
    standAt(TEST_ORIGIN);
  });

  it("says the step-up words and links the door live; no byte of the body in the toast, the voice or the stored list; the toast a notice (M: put the message back)", async () => {
    standAt(HUB_ORIGIN);
    const client = daemon([update("PR-0001", 1), update("PR-0002", 2)]);
    const reading = client.getProposal.getMockImplementation();
    if (reading === undefined) {
      throw new Error("the stub reads no proposal");
    }
    const http = new HttpClient();
    client.getProposal.mockImplementation((project, id, signal) => (id === "PR-0002" ? http.getProposal(project, id, signal) : reading(project, id, signal)));
    stubFetch(() => doorAnswer(doorBody("/api/projects/alpha/proposals/PR-0002")));
    const { accept } = await openOn(client, "PR-0001");
    fireEvent.click(accept, { shiftKey: true });
    const dialog = await fastDialog("PR-0001");
    enter(actIn(dialog));
    enter(await ready(dialog));
    const alert = await within(dialog).findByRole("alert");
    expect(alert.querySelector(".refusal-title")?.textContent).toBe("This action needs the second factor");
    const toast = document.querySelector<HTMLElement>("[data-toast-region] .toast");
    if (toast === null) {
      throw new Error("no toast");
    }
    expect(toastWords()[0]).toContain("The next proposal, PR-0002, could not be read; nothing was sent for it. This action needs the second factor");
    expect(within(toast).getByRole("link", { name: "Open the login page" }).getAttribute("href")).toMatch(/^https:\/\/login\.example\.org\/\?rd=/);
    const entry = readNotifications().toasts[0]?.entry;
    expect(entry?.tone).toBe("notice");
    expect(entry?.daemon).toEqual([]);
    const stored = Array.from({ length: window.sessionStorage.length }, (_, index) => window.sessionStorage.getItem(window.sessionStorage.key(index) ?? "") ?? "").join("\n");
    expect(stored).toContain("inbox.fast.walkFailed");
    const spoken = Array.from(document.querySelectorAll("[aria-live]"), (region) => region.textContent).join("\n");
    for (const bytes of ["401 Unauthorized", "&amp;", "/api/projects/", "<a "]) {
      expect([bytes, toast.textContent.includes(bytes)]).toEqual([bytes, false]);
      expect([bytes, spoken.includes(bytes)]).toEqual([bytes, false]);
      expect([bytes, JSON.stringify(listed()).includes(bytes)]).toEqual([bytes, false]);
      expect([bytes, stored.includes(bytes)]).toEqual([bytes, false]);
      expect([bytes, dialog.textContent.includes(bytes)]).toEqual([bytes, false]);
    }
  });
});
