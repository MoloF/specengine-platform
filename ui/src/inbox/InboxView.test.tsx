import { act, createEvent, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { ClientError } from "../api/client";
import type { Proposal, QueueEvent } from "../api/types";
import { aProposal, entryOf, noReview } from "../test/builders";
import { renderApp } from "../test/render";
import { expectFrame } from "../test/frame";
import { argsOf, STAGED_AT, STAGED_SHOWN, stubClient, type StubClient } from "../test/stubClient";
import { listed } from "../test/toasts";

// AC-05, AC-07, AC-12, AC-13, AC-14 of docs/features/ui-shell.md, on a stub client; AC-14 of
// docs/features/decision-staging.md (its UI part): Accept and Reject stage the owner's choice, one
// call with the `updated_at` read, the proposal kept in the queue; the card shows the staged choice,
// its terminal command with Copy (fixed words and a checked ID) and Unstage; a refusal stays in the
// dialog in the daemon's words; Needs clarification and Defer send nothing; a stage changed outside
// this tab is an alert.

const QUEUE: Proposal[] = [
  aProposal({ id: "PR-4", severity: "low", created_at: "2026-10-01T09:00:00Z", summary: "Low one" }),
  aProposal({
    id: "PR-1",
    severity: "high",
    kind: "discrepancy",
    target_ids: ["R-1"],
    created_at: "2026-10-01T10:00:00Z",
    summary: "High one",
    options: [
      { label: "Code to spec", effect: "Fix the code", price: "One test" },
      { label: "Spec to code", effect: "Edit the rule", price: "Balance changes" },
    ],
    recommendation: 1,
    diff: "--- base a.md\n+++ proposed a.md\n@@ -1,2 +1,2 @@\n context\n-old line\n+new line",
  }),
  aProposal({ id: "PR-2", severity: "normal", created_at: "2026-10-01T08:00:00Z", summary: "Normal one", target_ids: ["R-1"] }),
  aProposal({
    id: "PR-3",
    severity: "urgent",
    status: "escalated",
    kind: "reconcile",
    created_at: "2026-09-30T08:00:00Z",
    summary: "Urgent one",
  }),
];

async function openInbox(proposals: Proposal[] = QUEUE, hash = "#/alpha/inbox") {
  const client = stubClient(proposals);
  renderApp(client, hash);
  const list = await screen.findByRole("listbox");
  return { client, list };
}

function optionIds(list: HTMLElement): string[] {
  return within(list)
    .getAllByRole("option")
    .map((option) => option.dataset.proposal ?? "");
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

/** The page's polite live region (src/ui/announcer.tsx), outside the app's root. */
function politeRegion(): HTMLElement {
  const region = document.querySelector<HTMLElement>('[aria-live="polite"]');
  if (region === null) {
    throw new Error("no polite live region");
  }
  return region;
}

function assertiveRegion(): HTMLElement {
  const region = document.querySelector<HTMLElement>('[aria-live="assertive"]');
  if (region === null) {
    throw new Error("no assertive live region");
  }
  return region;
}

/** The toast holding `words` (a text or an element in it), in the region outside the app's root (docs/features/ui-notifications.md). */
function toastOf(words: string | HTMLElement): HTMLElement {
  const inside = typeof words === "string" ? Array.from(document.querySelectorAll<HTMLElement>("[data-toast-region] .toast-words")).find((element) => element.textContent === words) : words;
  const toast = inside?.closest<HTMLElement>("[data-toast-region] .toast");
  if (toast === null || toast === undefined) {
    throw new Error(`no toast says ${typeof words === "string" ? words : words.textContent}`);
  }
  return toast;
}

/** Whether the element sits in an inert subtree (jsdom keeps `inert` as a plain property). */
function isInert(element: Element): boolean {
  for (let node: Element | null = element; node !== null; node = node.parentElement) {
    if (node instanceof HTMLElement && node.inert) {
      return true;
    }
  }
  return false;
}

/** Holds the stub's next stage until `release()`; then it answers as the stub would. */
function holdNextStage(client: StubClient): { release: () => void } {
  const answer = client.stageDecision.getMockImplementation();
  if (answer === undefined) {
    throw new Error("the stub has no stageDecision implementation");
  }
  let release: () => void = () => undefined;
  client.stageDecision.mockImplementationOnce(
    (project, id, stage, updatedAt) =>
      new Promise((resolve, reject) => {
        release = () => {
          answer(project, id, stage, updatedAt).then(resolve, reject);
        };
      }),
  );
  return {
    release: () => {
      release();
    },
  };
}

/** Browser Back; jsdom traverses history in a task of its own, so wait for the hashchange it fires. */
async function goBack() {
  const traversed = new Promise<void>((resolve) => {
    window.addEventListener(
      "hashchange",
      () => {
        resolve();
      },
      { once: true },
    );
  });
  await act(async () => {
    window.history.back();
    await traversed;
  });
}

function tabbables(): HTMLElement[] {
  const all = document.body.querySelectorAll<HTMLElement>("a[href], button, input, select, textarea, [tabindex]");
  return Array.from(all).filter((element) => element.tabIndex >= 0 && !element.hasAttribute("disabled"));
}

describe("the Inbox on a stub client", () => {
  it("shows the stub's data and reads it once (AC-05)", async () => {
    const { client, list } = await openInbox();
    expect(optionIds(list)).toHaveLength(4);
    expect(client.getProjects).toHaveBeenCalledTimes(1);
    expect(client.getInbox).toHaveBeenCalledTimes(1);
    expect(argsOf(client.getInbox)).toContainEqual(["alpha"]);
    expect(await screen.findByRole("heading", { level: 2, name: "High one" })).toBeTruthy();
    await screen.findByText("Title of R-1");
    expect(argsOf(client.getNode)).toContainEqual(["alpha", "R-1"]);
    expect(client.stageDecision).not.toHaveBeenCalled();
    expect(client.unstageDecision).not.toHaveBeenCalled();
  });

  it("orders by severity, then age, unknown severity after low, raw text in a neutral badge (AC-07)", async () => {
    const { list } = await openInbox();
    expect(optionIds(list)).toEqual(["PR-1", "PR-2", "PR-4", "PR-3"]);
    const urgent = within(list).getAllByRole("option")[3];
    if (urgent === undefined) {
      throw new Error("no fourth option");
    }
    const badge = urgent.querySelector('[data-tone="severity-unknown"]');
    expect(badge?.textContent).toContain("urgent");
    expect(within(list).getAllByRole("option")[1]?.querySelector('[data-tone="severity-normal"]')).not.toBeNull();
  });

  it("shows an unknown status verbatim in a neutral lozenge under lang=en, and the kind raw (AC-07; DS5 of design-sweep)", async () => {
    await openInbox(QUEUE, "#/alpha/inbox/PR-3");
    const card = await screen.findByRole("article");
    const status = card.querySelector(".issue-view-meta .lozenge");
    expect([status?.getAttribute("data-appearance"), status?.textContent, status?.querySelector(".lozenge-label")?.getAttribute("lang")]).toEqual(["neutral", "escalated", "en"]);
    expect(within(card).getByText("reconcile")).toBeTruthy();
  });

  it("selects the hash's ID; one the inbox does not list selects nothing and says no proposal has it (inbox-closed-link)", async () => {
    const { list } = await openInbox(QUEUE, "#/alpha/inbox/PR-4");
    expect(await screen.findByRole("heading", { level: 2, name: "Low one" })).toBeTruthy();
    window.history.replaceState(null, "", "/#/alpha/inbox/PR-404");
    await act(async () => {
      window.dispatchEvent(new HashChangeEvent("hashchange"));
      await Promise.resolve();
    });
    expect(await screen.findByText("PR-404: no proposal has this ID in this project.")).toBeTruthy();
    expect(screen.queryByRole("heading", { level: 2 })).toBeNull();
    expect(within(list).getAllByRole("option").filter((option) => option.getAttribute("aria-selected") === "true")).toEqual([]);
  });

  it("renders the attached diff with its signs and says when none is attached", async () => {
    await openInbox();
    const diff = await screen.findByLabelText("Section diff");
    const lines = Array.from(diff.querySelectorAll<HTMLElement>("[data-line]"));
    expect(lines.map((line) => line.dataset.line)).toEqual(["file", "file", "hunk", "context", "removed", "added"]);
    expect(lines[4]?.textContent).toContain("-old line");
    expect(lines[5]?.textContent).toContain("+new line");
    fireEvent.click(within(screen.getByRole("listbox")).getByText("Normal one"));
    expect(await screen.findByText("No section diff attached.")).toBeTruthy();
  });

  it("lists other proposals on the same node as information", async () => {
    await openInbox();
    const card = await screen.findByRole("article");
    const others = within(card).getByRole("heading", { name: "Also open on these nodes" }).closest("section");
    expect(others?.textContent).toContain("PR-2");
  });

  it("links each target as a document, its REF encoded once (ui-tree-node; DM-8 of doc-modal)", async () => {
    await openInbox([aProposal({ id: "PR-7", target_ids: ["R-1", "docs/spec/b.md"] })]);
    const card = await screen.findByRole("article");
    await within(card).findAllByText(/Title of/);
    const links = within(card).getAllByRole("link", { name: /^Open document/ });
    expect(links.map((link) => link.getAttribute("href"))).toEqual(["#/alpha/tree/R-1/page", "#/alpha/tree/docs%2Fspec%2Fb.md/page"]);
    expect(links.map((link) => link.textContent)).toEqual(["Open document: R-1", "Open document: docs/spec/b.md"]);
  });

  it("counts a proposal naming its node only by target_id as open on the same node", async () => {
    await openInbox([...QUEUE, aProposal({ id: "PR-9", target_id: "R-1", summary: "Single target" })]);
    const card = await screen.findByRole("article");
    const others = within(card).getByRole("heading", { name: "Also open on these nodes" }).closest("section");
    expect(others?.textContent).toContain("PR-9");
    expect(others?.textContent).not.toContain("PR-4");
  });

  it("shows the decision keys in lower case, as they are typed", async () => {
    const { list } = await openInbox();
    const card = await screen.findByRole("article");
    const bar = within(card).getByRole("group", { name: "Decide PR-1" });
    expect(Array.from(bar.querySelectorAll("kbd"), (key) => key.textContent)).toEqual(["a", "r", "c", "d"]);
    expect(within(bar).getAllByRole("button").map((button) => button.getAttribute("aria-keyshortcuts"))).toEqual([
      "a",
      "r",
      "c",
      "d",
    ]);
    fireEvent.keyDown(selectedOption(list), { key: "?" });
    const dialog = await screen.findByRole("dialog", { name: "Keyboard shortcuts" });
    // The shortcuts are one more dialog of the one frame (docs/features/ui-ergonomics.md "Acceptance criteria", UE1).
    expectFrame(dialog);
    expect(Array.from(dialog.querySelectorAll("kbd"), (key) => key.textContent)).toEqual([
      "j",
      "Down arrow",
      "k",
      "Up arrow",
      "a",
      "r",
      "c",
      "d",
      // The fast dialog's keys (docs/features/inbox-fast-confirm.md "Acceptance criteria", FC10).
      "Shift+A",
      "Shift+R",
      "Cmd-K",
      "Ctrl-K",
      "?",
      "Esc",
    ]);
    expect(within(dialog).getByText("Needs clarification")).toBeTruthy();
  });
});

describe("the card reads the review document (daemon-read \"Data\")", () => {
  it("lists entries from the inbox and reads the selected one's review by ID, once", async () => {
    const { client } = await openInbox(QUEUE, "#/alpha/inbox/PR-2");
    const card = await screen.findByRole("article");
    await within(card).findByRole("heading", { level: 3, name: "Provenance" });
    expect(argsOf(client.getProposal)).toEqual([["alpha", "PR-2"]]);
    fireEvent.click(within(screen.getByRole("listbox")).getByText("High one"));
    await within(screen.getByRole("article")).findByRole("heading", { level: 3, name: "Options" });
    expect(argsOf(client.getProposal)).toEqual([
      ["alpha", "PR-2"],
      ["alpha", "PR-1"],
    ]);
  });

  it("shows what only the review holds: a question's price, a linked patch, distinct items, the decision record", async () => {
    await openInbox(
      [
        aProposal({
          id: "PR-8",
          kind: "question",
          summary: "Does regeneration wait for rest?",
          working_answer: "Yes, 1.5 s",
          price_of_other: "R-28 rebalanced",
          linked: "PR-9",
          distinct_from: ["DEC-0023", "PR-0003"],
          options: [
            { label: "Wait", effect: "Regeneration waits", price: "None" },
            { label: "Never wait", effect: "Regeneration runs", price: "Balance" },
          ],
          record_id: "DEC-0031",
          record_title: "Regeneration waits for rest",
          record_path: "docs/records/DEC/DEC-0031.md",
          choice: { option: 1 },
        }),
      ],
      "#/alpha/inbox/PR-8",
    );
    const card = await screen.findByRole("article");
    await within(card).findByRole("heading", { level: 3, name: "Provenance" });
    expect(within(card).getByText("R-28 rebalanced")).toBeTruthy();
    expect(within(card).getByRole("link", { name: "PR-9" }).getAttribute("href")).toBe("#/alpha/inbox/PR-9");
    expect(within(card).getByText("DEC-0023, PR-0003")).toBeTruthy();
    const record = within(card).getByRole("heading", { level: 3, name: "Decision record" }).closest("section");
    expect(record?.textContent).toContain("DEC-0031");
    expect(record?.textContent).toContain("docs/records/DEC/DEC-0031.md");
    expect(record?.textContent).toContain("Option 1: Never wait");
    expect(within(card).queryByText(/^T-/)).toBeNull();
  });

  it("does nothing on a decision key or button until the review is read", async () => {
    const client = stubClient(QUEUE);
    let release: () => void = () => undefined;
    const read = client.getProposal.getMockImplementation();
    client.getProposal.mockImplementationOnce(
      (project, id) =>
        new Promise((resolve) => {
          release = () => {
            void read?.(project, id).then(resolve);
          };
        }),
    );
    renderApp(client, "#/alpha/inbox/PR-1");
    const list = await screen.findByRole("listbox");
    const card = await screen.findByRole("article");
    expect(await within(card).findByLabelText("Loading the review of PR-1")).toBeTruthy();
    const accept = within(card).getByRole("button", { name: "Accept" });
    expect(accept.getAttribute("aria-disabled")).toBe("true");
    fireEvent.click(accept);
    fireEvent.keyDown(selectedOption(list), { key: "a" });
    expect(screen.queryByRole("dialog")).toBeNull();
    await act(async () => {
      release();
      await Promise.resolve();
    });
    await waitFor(() => {
      expect(accept.getAttribute("aria-disabled")).toBe("false");
    });
    fireEvent.keyDown(selectedOption(list), { key: "a" });
    expect(await screen.findByRole("dialog", { name: "Accept PR-1" })).toBeTruthy();
  });

  it("shows a review that cannot be read in the daemon's words, Retry reading it again", async () => {
    const client = stubClient(QUEUE);
    const message = "spec: `PR-1` belongs to the repository /work/other (worktree /work/other), which no longer exists";
    client.getProposal.mockRejectedValueOnce(new ClientError({ status: 503, message }));
    renderApp(client, "#/alpha/inbox/PR-1");
    const card = await screen.findByRole("article");
    const alert = await within(card).findByRole("alert");
    expect(alert.textContent).toContain("The review of PR-1 could not be read");
    expect(alert.textContent).toContain(message);
    fireEvent.click(within(card).getByRole("button", { name: "Retry" }));
    await within(card).findByRole("heading", { level: 3, name: "Provenance" });
    expect(client.getProposal).toHaveBeenCalledTimes(2);
  });

  it("shows the exit-1 document's reason when the queue no longer holds the proposal", async () => {
    const client = stubClient(QUEUE);
    client.getProposal.mockResolvedValueOnce(noReview("PR-1"));
    renderApp(client, "#/alpha/inbox/PR-1");
    const card = await screen.findByRole("article");
    expect(await within(card).findByText("PR-1 has no review document in this repository")).toBeTruthy();
    expect(within(card).getByText("no proposal `PR-1` in this project's queue")).toBeTruthy();
    expect(within(card).getByRole("button", { name: "Accept" }).getAttribute("aria-disabled")).toBe("true");
  });

  it("keeps the daemon's 403 in the dialog, in its own words (the fence: not authentication)", async () => {
    const { client } = await openInbox(QUEUE, "#/alpha/inbox/PR-2");
    const message = "a write needs a same-origin page (not authentication: ADR-0034)";
    client.stageDecision.mockRejectedValueOnce(new ClientError({ status: 403, message }));
    const card = await screen.findByRole("article");
    await within(card).findByRole("heading", { level: 3, name: "Provenance" });
    fireEvent.click(within(card).getByRole("button", { name: "Accept" }));
    const dialog = await screen.findByRole("dialog", { name: "Accept PR-2" });
    fireEvent.click(within(dialog).getByRole("button", { name: "Stage accept" }));
    const refusal = await within(dialog).findByRole("alert");
    expect(refusal.textContent).toContain("The daemon refused to stage it; nothing changed.");
    expect(within(refusal).getByText(message)).toBeTruthy();
    expect(screen.getByRole("dialog", { name: "Accept PR-2" })).toBe(dialog);
  });
});

/** The card's facts as shown, its Details list beside the review (DS5 of design-sweep): each label with its value's text. */
function facts(card: HTMLElement): [string, string][] {
  const details = within(card).getByRole("region", { name: "Details" });
  return Array.from(details.querySelectorAll(".property-row"), (row) => [row.querySelector("dt")?.textContent ?? "", row.querySelector("dd")?.textContent ?? ""]);
}

describe("the card's Task fact, from the review document (AC-12 of ui-live-tasks, AC-08 of ui-tasks)", () => {
  const BOUND = aProposal({ id: "PR-0041", kind: "discrepancy", summary: "Entry only inside the tide window, see T-0999", task_id: "T-0107" });
  const UNBOUND = aProposal({ id: "PR-0044", summary: "Unbound" });

  it("links a bound proposal's task by the review's task_id, never by its summary; an inbox entry names none", async () => {
    const { client } = await openInbox([BOUND, UNBOUND], "#/alpha/inbox/PR-0041");
    const card = await screen.findByRole("article");
    await within(card).findByRole("heading", { level: 3, name: "Provenance" });
    expect(facts(card).map(([name]) => name)).toEqual(["Kind", "Gap type", "Severity", "Agent task"]);
    const task = within(card).getByRole("link", { name: "T-0107" });
    expect(task.getAttribute("href")).toBe("#/alpha/tasks/T-0107");
    expect(task.closest(".property-row")?.querySelector("dt")?.textContent).toBe("Agent task");
    expect(within(card).queryByRole("link", { name: "T-0999" })).toBeNull();
    // InboxEntry stays the daemon's 13 keys (`gist` since docs/features/plain-questions.md "Acceptance criteria", PQ10): the task comes only from the review document.
    const inbox = await client.getInbox("alpha");
    expect(inbox.proposals.map((entry) => [entry.id, Object.keys(entry).length, "task_id" in entry])).toEqual([
      ["PR-0041", 13, false],
      ["PR-0044", 13, false],
    ]);
  });

  it("says No task for an unbound proposal", async () => {
    await openInbox([BOUND, UNBOUND], "#/alpha/inbox/PR-0044");
    const card = await screen.findByRole("article");
    await within(card).findByRole("heading", { level: 3, name: "Provenance" });
    expect(facts(card)).toContainEqual(["Agent task", "No agent task"]);
    expect(within(card).queryByRole("link", { name: /^T-/ })).toBeNull();
  });

  it("shows no Task fact before the review arrives, nor for the exit-1 document", async () => {
    const client = stubClient([BOUND, UNBOUND]);
    let release: () => void = () => undefined;
    const read = client.getProposal.getMockImplementation();
    client.getProposal.mockImplementationOnce(
      (project, id) =>
        new Promise((resolve) => {
          release = () => {
            void read?.(project, id).then(resolve);
          };
        }),
    );
    renderApp(client, "#/alpha/inbox/PR-0041");
    const card = await screen.findByRole("article");
    expect(await within(card).findByLabelText("Loading the review of PR-0041")).toBeTruthy();
    expect(facts(card).map(([name]) => name)).toEqual(["Kind", "Severity"]);
    await act(async () => {
      release();
      await Promise.resolve();
    });
    expect(await within(card).findByRole("link", { name: "T-0107" })).toBeTruthy();

    client.getProposal.mockResolvedValueOnce(noReview("PR-0044"));
    fireEvent.click(within(screen.getByRole("listbox")).getByText("Unbound"));
    const gone = await screen.findByRole("article");
    expect(await within(gone).findByText("PR-0044 has no review document in this repository")).toBeTruthy();
    expect(facts(gone).map(([name]) => name)).not.toContain("Agent task");
  });
});

describe("loading, empty and error states (AC-12)", () => {
  it("shows a busy skeleton while the inbox loads", async () => {
    const client = stubClient(QUEUE);
    client.getInbox.mockImplementation(() => new Promise(() => undefined));
    renderApp(client, "#/alpha/inbox");
    const skeleton = await screen.findByLabelText("Loading the inbox of alpha");
    expect(skeleton.getAttribute("aria-busy")).toBe("true");
    expect(screen.getByRole("region", { name: "Inbox" }).getAttribute("aria-busy")).toBe("true");
  });

  it("explains an empty queue and names the next step", async () => {
    renderApp(stubClient([]), "#/alpha/inbox");
    expect(await screen.findByRole("heading", { name: "The queue is clear" })).toBeTruthy();
    expect(screen.getByText(/waits for your decision/)).toBeTruthy();
    const next = screen.getByRole("link", { name: /approve the agent tasks/ });
    expect(next.getAttribute("href")).toBe("#/alpha/tasks");
  });

  it("shows the daemon's message verbatim and Retry reads the inbox again", async () => {
    const client = stubClient(QUEUE);
    const message = "spec index unavailable: the database is locked (code 5)";
    client.getInbox.mockRejectedValue(new ClientError({ status: 503, message }));
    renderApp(client, "#/alpha/inbox");
    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toBe(`The inbox could not be loaded${message}`);
    expect(client.getInbox).toHaveBeenCalledTimes(1);
    const retry = screen.getByRole("button", { name: "Retry" });
    expect(alert.contains(retry)).toBe(false);
    fireEvent.click(retry);
    await waitFor(() => {
      expect(client.getInbox).toHaveBeenCalledTimes(2);
    });
    expect(await screen.findByText(message)).toBeTruthy();
  });

  it("ignores Retry while retrying, and a failed retry leaves focus on Retry", async () => {
    const client = stubClient(QUEUE);
    let fail: () => void = () => undefined;
    client.getInbox
      .mockRejectedValueOnce(new ClientError({ status: 503, message: "index locked" }))
      .mockImplementationOnce(
        () =>
          new Promise((_resolve, reject) => {
            fail = () => {
              reject(new ClientError({ status: 503, message: "index still locked" }));
            };
          }),
      );
    renderApp(client, "#/alpha/inbox");
    const alert = await screen.findByRole("alert");
    const retry = screen.getByRole("button", { name: "Retry" });
    retry.focus();
    fireEvent.click(retry);
    await waitFor(() => {
      expect(retry.getAttribute("aria-disabled")).toBe("true");
    });
    expect(client.getInbox).toHaveBeenCalledTimes(2);
    fireEvent.click(retry);
    fireEvent.click(retry);
    expect(client.getInbox).toHaveBeenCalledTimes(2);
    expect(document.activeElement).toBe(retry);
    // Retrying: the button says so outside the alert, which stays the same node, not spoken again.
    expect(retry.textContent).toBe("Retrying");
    expect(screen.getByRole("alert")).toBe(alert);
    expect(alert.textContent).toBe("The inbox could not be loadedindex locked");
    await act(async () => {
      fail();
      await Promise.resolve();
    });
    expect(await screen.findByText("index still locked")).toBeTruthy();
    expect(retry.getAttribute("aria-disabled")).toBe("false");
    expect(document.activeElement).toBe(retry);
    // The failed retry is a new alert, spoken again.
    expect(alert.isConnected).toBe(false);
    expect(screen.getByRole("alert").textContent).toBe("The inbox could not be loadedindex still locked");
  });

  it("puts focus on the selected item after a successful Retry, where the queue's keys act", async () => {
    const client = stubClient(QUEUE);
    client.getInbox.mockRejectedValueOnce(new ClientError({ status: 503, message: "index locked" }));
    renderApp(client, "#/alpha/inbox");
    await screen.findByRole("alert");
    const retry = screen.getByRole("button", { name: "Retry" });
    retry.focus();
    fireEvent.click(retry);
    const list = await screen.findByRole("listbox");
    await waitFor(() => {
      expect(document.activeElement).toBe(selectedOption(list));
    });
    expect(selectedOption(list).dataset.proposal).toBe("PR-1");
    fireEvent.keyDown(selectedOption(list), { key: "j" });
    await waitFor(() => {
      expect(selectedOption(list).dataset.proposal).toBe("PR-2");
    });
  });

  it("puts focus on the Inbox heading after a successful Retry finds the queue clear", async () => {
    const client = stubClient([]);
    client.getInbox.mockRejectedValueOnce(new ClientError({ status: 503, message: "index locked" }));
    renderApp(client, "#/alpha/inbox");
    await screen.findByRole("alert");
    const retry = screen.getByRole("button", { name: "Retry" });
    retry.focus();
    fireEvent.click(retry);
    expect(await screen.findByRole("heading", { name: "The queue is clear" })).toBeTruthy();
    expect(document.activeElement).toBe(screen.getByRole("heading", { level: 1, name: "Inbox" }));
  });

  it("puts focus on the target's head after a successful Retry of its section", async () => {
    const client = stubClient(QUEUE);
    client.getNode.mockRejectedValueOnce(new ClientError({ status: 503, message: "node index locked" }));
    renderApp(client, "#/alpha/inbox/PR-1");
    const card = await screen.findByRole("article");
    const alert = await within(card).findByRole("alert");
    expect(alert.textContent).toBe("The current section of R-1 could not be readnode index locked");
    const retry = within(card).getByRole("button", { name: "Retry" });
    expect(alert.contains(retry)).toBe(false);
    retry.focus();
    fireEvent.click(retry);
    const head = (await within(card).findByText("Title of R-1")).closest("p");
    await waitFor(() => {
      expect(document.activeElement).toBe(head);
    });
    if (head === null) {
      throw new Error("no target head");
    }
    fireEvent.keyDown(head, { key: "d" });
    expect(await screen.findByRole("dialog", { name: "Defer PR-1" })).toBeTruthy();
  });
});

describe("keyboard (AC-13)", () => {
  it("tabs through skip link, header, nav, list as one stop, then the card", async () => {
    await openInbox();
    await screen.findByRole("article");
    const order = tabbables();
    const at = (element: HTMLElement) => order.indexOf(element);
    const skip = screen.getByRole("link", { name: "Skip to content" });
    const project = screen.getByLabelText("Project");
    const shortcuts = screen.getByRole("button", { name: "Keyboard shortcuts" });
    const nav = within(screen.getByRole("navigation", { name: "Sections" })).getAllByRole("link");
    const filter = screen.getByLabelText("Filter");
    const options = within(screen.getByRole("listbox")).getAllByRole("option");
    const accept = within(screen.getByRole("article")).getByRole("button", { name: "Accept" });
    expect(at(skip)).toBe(0);
    expect(at(project)).toBeGreaterThan(at(skip));
    expect(at(shortcuts)).toBeGreaterThan(at(project));
    const navAt = nav.map(at);
    expect(navAt).toEqual([...navAt].sort((a, b) => a - b));
    expect(navAt[0]).toBeGreaterThan(at(shortcuts));
    expect(at(filter)).toBeGreaterThan(navAt[navAt.length - 1] ?? Infinity);
    const tabbableOptions = options.filter((option) => order.includes(option));
    expect(tabbableOptions).toHaveLength(1);
    const listStop = tabbableOptions[0];
    if (listStop === undefined) {
      throw new Error("no tabbable option");
    }
    expect(at(listStop)).toBeGreaterThan(at(filter));
    expect(at(accept)).toBeGreaterThan(at(listStop));
  });

  it("moves down with j under a Russian layout; ? still lists the keys (LG-7 of ui-languages)", async () => {
    const { list } = await openInbox();
    selectedOption(list).focus();
    fireEvent.keyDown(selectedOption(list), { key: "\u043e", code: "KeyJ" });
    await waitFor(() => {
      expect(selectedOption(list).dataset.proposal).toBe("PR-2");
    });
    fireEvent.keyDown(selectedOption(list), { key: "?", code: "Digit7", shiftKey: true });
    expect(await screen.findByRole("dialog", { name: "Keyboard shortcuts" })).toBeTruthy();
  });

  it("moves with the arrows and with j and k", async () => {
    const { list } = await openInbox();
    selectedOption(list).focus();
    fireEvent.keyDown(document.activeElement ?? list, { key: "ArrowDown" });
    await waitFor(() => {
      expect(selectedOption(list).dataset.proposal).toBe("PR-2");
    });
    expect(document.activeElement).toBe(selectedOption(list));
    fireEvent.keyDown(selectedOption(list), { key: "j" });
    await waitFor(() => {
      expect(selectedOption(list).dataset.proposal).toBe("PR-4");
    });
    fireEvent.keyDown(selectedOption(list), { key: "k" });
    await waitFor(() => {
      expect(selectedOption(list).dataset.proposal).toBe("PR-2");
    });
    fireEvent.keyDown(selectedOption(list), { key: "ArrowUp" });
    await waitFor(() => {
      expect(selectedOption(list).dataset.proposal).toBe("PR-1");
    });
    expect(document.activeElement).toBe(selectedOption(list));
    expect(window.location.hash).toBe("#/alpha/inbox/PR-1");
  });

  it("opens nothing for a letter typed in the filter, or with a modifier", async () => {
    const { list } = await openInbox();
    const filter = screen.getByLabelText("Filter");
    filter.focus();
    fireEvent.keyDown(filter, { key: "a" });
    expect(screen.queryByRole("dialog")).toBeNull();
    fireEvent.keyDown(selectedOption(list), { key: "a", ctrlKey: true });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("acts only with focus in the queue: a key pressed in the header or the nav opens nothing", async () => {
    await openInbox();
    const shortcuts = screen.getByRole("button", { name: "Keyboard shortcuts" });
    shortcuts.focus();
    fireEvent.keyDown(shortcuts, { key: "a" });
    const inbox = within(screen.getByRole("navigation", { name: "Sections" })).getByRole("link", { name: "Inbox" });
    fireEvent.keyDown(inbox, { key: "r" });
    fireEvent.keyDown(document.body, { key: "d" });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("opens a decision with its key; Esc closes it and focus returns; Tab stays inside", async () => {
    const { list } = await openInbox();
    const trigger = selectedOption(list);
    trigger.focus();
    fireEvent.keyDown(trigger, { key: "a" });
    const dialog = await screen.findByRole("dialog", { name: "Accept PR-1" });
    expect(dialog.getAttribute("aria-modal")).toBe("true");
    await waitFor(() => {
      expect(dialog.contains(document.activeElement)).toBe(true);
    });
    // Nothing is picked, the recommended option only marked, and focus on the first (PQ12 of plain-questions).
    const radios = within(dialog).getAllByRole<HTMLInputElement>("radio");
    expect(radios.map((radio) => radio.checked)).toEqual([false, false]);
    const first = within(dialog).getByRole("radio", { name: /Code to spec/ });
    await waitFor(() => {
      expect(document.activeElement).toBe(first);
    });

    const buttons = within(dialog).getAllByRole("button");
    const last = buttons[buttons.length - 1];
    if (last === undefined) {
      throw new Error("the dialog holds no button");
    }
    expect(last.textContent).toBe("Cancel");
    last.focus();
    fireEvent.keyDown(last, { key: "Tab" });
    expect(document.activeElement).toBe(first);
    fireEvent.keyDown(first, { key: "Tab", shiftKey: true });
    expect(document.activeElement).toBe(last);

    fireEvent.keyDown(last, { key: "Escape" });
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect(document.activeElement).toBe(trigger);
  });

  it("lists the shortcuts on ?", async () => {
    const { list } = await openInbox();
    fireEvent.keyDown(selectedOption(list), { key: "?" });
    expect(await screen.findByRole("dialog", { name: "Keyboard shortcuts" })).toBeTruthy();
  });

  it("closes a dialog on Esc pressed anywhere in it, and a press on the scrim keeps focus inside", async () => {
    const { list } = await openInbox();
    const trigger = selectedOption(list);
    trigger.focus();
    fireEvent.keyDown(trigger, { key: "d" });
    const dialog = await screen.findByRole("dialog", { name: "Defer PR-1" });
    const scrim = document.querySelector("[data-dialog-scrim]");
    const host = document.querySelector("[data-dialog-host]");
    if (scrim === null || host === null) {
      throw new Error("no dialog host or scrim");
    }
    const focused = document.activeElement;
    expect(dialog.contains(focused)).toBe(true);
    expect(fireEvent.mouseDown(scrim)).toBe(false);
    fireEvent.keyDown(host, { key: "Escape" });
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect(document.activeElement).toBe(trigger);
  });
});

describe("decisions: Accept and Reject stage (AC-14, AC-14 of decision-staging)", () => {
  async function openDialog(name: string, id = "PR-1") {
    const opened = await openInbox(QUEUE, `#/alpha/inbox/${id}`);
    const card = await screen.findByRole("article");
    await within(card).findByRole("heading", { level: 3, name: "Provenance" });
    fireEvent.click(within(card).getByRole("button", { name }));
    const dialog = await screen.findByRole("dialog");
    return { ...opened, dialog };
  }

  /** Opens Reject on PR-1 with a reason typed. */
  async function openReject(reason = "Duplicate of PR-2") {
    const opened = await openDialog("Reject");
    fireEvent.change(within(opened.dialog).getByLabelText("Reason (required)"), { target: { value: reason } });
    return opened;
  }

  it("refuses an empty reason without calling, with a message", async () => {
    const { client, dialog } = await openDialog("Reject");
    const submit = within(dialog).getByRole("button", { name: "Stage reject" });
    fireEvent.click(submit);
    const missing = await within(dialog).findByText(/Write a reason/);
    const reason = within(dialog).getByLabelText("Reason (required)");
    expect(reason.getAttribute("aria-invalid")).toBe("true");
    expect(client.stageDecision).not.toHaveBeenCalled();
    // The alert speaks the message; the focused field does not repeat it until focus comes back.
    expect(missing.getAttribute("role")).toBe("alert");
    expect(document.activeElement).toBe(reason);
    expect(reason.getAttribute("aria-describedby")).toBeNull();
    act(() => {
      submit.focus();
    });
    act(() => {
      reason.focus();
    });
    expect(reason.getAttribute("aria-describedby")).toBe(missing.id);
  });

  it.each([
    ["Needs clarification", "Needs clarification: PR-1", "c"],
    ["Defer", "Defer PR-1", "d"],
  ])("%s sends nothing: the dialog says it is not built, has no field, and closes (AC-14 of decision-staging)", async (name, title, key) => {
    const { client, dialog, list } = await openDialog(name);
    expect(dialog.querySelector("h2")?.textContent).toBe(title);
    expect(within(dialog).getByText("Not built yet: only Accept and Reject are staged")).toBeTruthy();
    expect(within(dialog).queryByRole("textbox")).toBeNull();
    expect(within(dialog).getAllByRole("button").map((button) => button.textContent)).toEqual(["Close"]);
    fireEvent.click(within(dialog).getByRole("button", { name: "Close" }));
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    fireEvent.keyDown(selectedOption(list), { key });
    fireEvent.keyDown(within(await screen.findByRole("dialog", { name: title })).getByRole("button", { name: "Close" }), { key: "Escape" });
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect(client.stageDecision).not.toHaveBeenCalled();
    expect(client.unstageDecision).not.toHaveBeenCalled();
  });

  it("sends one call for a double click and for two submits in one tick, with the updated_at it read", async () => {
    const { client, dialog } = await openReject();
    const held = holdNextStage(client);
    const submit = within(dialog).getByRole<HTMLButtonElement>("button", { name: "Stage reject" });
    // The submit stands in the frame's action row and names its form (docs/features/ui-ergonomics.md "Acceptance criteria", UE1).
    const form = submit.form;
    if (form === null) {
      throw new Error("no form");
    }
    act(() => {
      fireEvent.submit(form);
      fireEvent.submit(form);
    });
    fireEvent.click(submit);
    fireEvent.click(submit);
    await waitFor(() => {
      expect(client.stageDecision).toHaveBeenCalled();
    });
    expect(submit.getAttribute("aria-disabled")).toBe("true");
    expect(submit.textContent).toBe("Staging");
    fireEvent.click(submit);
    await act(async () => {
      held.release();
      await Promise.resolve();
    });
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    // Everything the extra submits could have started has run by now: still the one call.
    expect(client.stageDecision.mock.calls).toEqual([["alpha", "PR-1", { decision: "reject", reason: "Duplicate of PR-2" }, "2026-10-01T10:00:00Z"]]);
  });

  it("keeps the dialog open while a stage is sent: Esc, Cancel and the scrim do nothing", async () => {
    const { client, dialog } = await openReject();
    const held = holdNextStage(client);
    const submit = within(dialog).getByRole("button", { name: "Stage reject" });
    submit.focus();
    fireEvent.click(submit);
    await waitFor(() => {
      expect(client.stageDecision).toHaveBeenCalledTimes(1);
    });
    const cancel = within(dialog).getByRole("button", { name: "Cancel" });
    expect(submit.getAttribute("aria-disabled")).toBe("true");
    expect(cancel.getAttribute("aria-disabled")).toBe("true");
    expect(document.activeElement).toBe(submit);
    fireEvent.keyDown(submit, { key: "Escape" });
    const host = document.querySelector("[data-dialog-host]");
    const scrim = document.querySelector("[data-dialog-scrim]");
    if (host === null || scrim === null) {
      throw new Error("no dialog host or scrim");
    }
    fireEvent.keyDown(host, { key: "Escape" });
    fireEvent.click(cancel);
    fireEvent.mouseDown(scrim);
    fireEvent.click(scrim);
    expect(screen.getByRole("dialog")).toBe(dialog);
    expect(document.activeElement).toBe(submit);
    expect(politeRegion().textContent).toBe("");
    await act(async () => {
      held.release();
      await Promise.resolve();
    });
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect(politeRegion().textContent).toBe(`Staged Reject on PR-1 at ${STAGED_SHOWN}; nothing is applied yet. Confirm it on a terminal.`);
    expect(client.stageDecision).toHaveBeenCalledTimes(1);
  });

  it("opens no second decision while one is sent: the keys and the decision bar do nothing", async () => {
    const { client, dialog, list } = await openReject();
    const held = holdNextStage(client);
    const bar = within(screen.getByRole("article")).getByRole("group", { name: "Decide PR-1" });
    fireEvent.click(within(bar).getByRole("button", { name: "Accept" }));
    expect(screen.getAllByRole("dialog")).toEqual([dialog]);
    fireEvent.click(within(dialog).getByRole("button", { name: "Stage reject" }));
    await waitFor(() => {
      expect(client.stageDecision).toHaveBeenCalledTimes(1);
    });
    expect(within(bar).getByRole("button", { name: "Accept" }).getAttribute("aria-disabled")).toBe("true");
    fireEvent.keyDown(selectedOption(list), { key: "c" });
    fireEvent.keyDown(selectedOption(list), { key: "a" });
    fireEvent.click(within(bar).getByRole("button", { name: "Defer" }));
    fireEvent.click(within(bar).getByRole("button", { name: "Accept" }));
    expect(screen.getAllByRole("dialog")).toEqual([dialog]);
    expect(dialog.querySelector("h2")?.textContent).toBe("Reject PR-1");
    await act(async () => {
      held.release();
      await Promise.resolve();
    });
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect(client.stageDecision).toHaveBeenCalledTimes(1);
  });

  it("speaks the result from a live region the open dialog leaves out of the inert page", async () => {
    const { dialog, list } = await openReject();
    expect(isInert(list)).toBe(true);
    expect(isInert(politeRegion())).toBe(false);
    expect(isInert(assertiveRegion())).toBe(false);
    expect(dialog.closest("[data-dialog-host]")?.contains(politeRegion())).toBe(false);
    fireEvent.click(within(dialog).getByRole("button", { name: "Stage reject" }));
    await waitFor(() => {
      expect(politeRegion().textContent).toMatch(/^Staged Reject on PR-1 /);
    });
    expect(isInert(politeRegion())).toBe(false);
    expect(isInert(list)).toBe(false);
  });

  it("stages a question's approve with no option: the dialog shows its working answer as the choice", async () => {
    const question = aProposal({ id: "PR-0008", kind: "question", summary: "Does regeneration wait for rest?", working_answer: "Yes, 1.5 s" });
    const { client } = await openInbox([question], "#/alpha/inbox/PR-0008");
    const card = await screen.findByRole("article");
    await within(card).findByRole("heading", { level: 3, name: "Provenance" });
    fireEvent.click(within(card).getByRole("button", { name: "Accept" }));
    const dialog = await screen.findByRole("dialog", { name: "Accept PR-0008" });
    // Checked on open, Own answer beside it (docs/features/question-accept-note.md "Acceptance criteria", QA2).
    expect(within(dialog).getAllByRole<HTMLInputElement>("radio").map((radio) => [radio.value, radio.checked])).toEqual([
      ["working", true],
      ["answer", false],
    ]);
    expect(within(dialog).getByText("Yes, 1.5 s")).toBeTruthy();
    fireEvent.click(within(dialog).getByRole("button", { name: "Stage accept" }));
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect(client.stageDecision.mock.calls).toEqual([
      ["alpha", "PR-0008", { decision: "approve", option: null, answer: null, canon: null, editorial: null, note: null }, "2026-10-01T10:00:00Z"],
    ]);
    const staged = await within(screen.getByRole("article")).findByRole("region", { name: "Staged decision" });
    expect(within(staged).getByText("The working answer")).toBeTruthy();
  });

  it("keeps the dialog and the typed text when the daemon refuses, showing its words", async () => {
    const { client, dialog } = await openDialog("Reject");
    const message = "spec: --reason: over 4096 bytes";
    client.stageDecision.mockRejectedValueOnce(new ClientError({ status: 400, message }));
    const reason = within(dialog).getByRole("textbox");
    fireEvent.change(reason, { target: { value: "Out of scope for T-7" } });
    const submit = within(dialog).getByRole("button", { name: "Stage reject" });
    submit.focus();
    fireEvent.click(submit);
    expect(await within(dialog).findByText(message)).toBeTruthy();
    expect(screen.getByRole("dialog")).toBe(dialog);
    expect((reason as HTMLTextAreaElement).value).toBe("Out of scope for T-7");
    expect(submit.getAttribute("aria-disabled")).toBe("false");
    expect(submit.textContent).toBe("Stage reject");
    // Nothing changed: no read again (only a 409 or a 404 reads the queue again).
    expect(client.getInbox).toHaveBeenCalledTimes(1);
  });

  it("puts focus back in the text field after a refusal, where Esc still closes the dialog", async () => {
    const { client, dialog } = await openDialog("Reject");
    const message = "spec: the queue cannot be read: database is locked";
    client.stageDecision.mockRejectedValueOnce(new ClientError({ status: 503, message }));
    const reason = within(dialog).getByRole("textbox");
    fireEvent.change(reason, { target: { value: "Out of scope" } });
    const submit = within(dialog).getByRole("button", { name: "Stage reject" });
    submit.focus();
    fireEvent.click(submit);
    const refusal = (await within(dialog).findByText(message)).closest('[role="alert"]');
    expect(document.activeElement).toBe(reason);
    // Spoken once, by the alert: the field the focus moved to leaves it out of its description...
    expect(reason.getAttribute("aria-describedby")).toBeNull();
    act(() => {
      submit.focus();
    });
    act(() => {
      reason.focus();
    });
    // ...until the owner comes back to the field.
    expect(reason.getAttribute("aria-describedby")?.split(" ")).toContain(refusal?.id);
    fireEvent.keyDown(reason, { key: "Escape" });
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect(client.stageDecision).toHaveBeenCalledTimes(1);
  });

  it("on 409 keeps the dialog with the daemon's words, reads the inbox and the proposal again, shows the new version; a new submit sends its updated_at", async () => {
    const { client, dialog } = await openReject("Out of scope");
    const message = "`PR-1` changed since it was read (updated 2026-10-06T09:00:00Z): read it again; nothing changed";
    client.stageDecision.mockImplementationOnce(() => {
      // Another page staged an approve on PR-1 meanwhile.
      client.state.proposals = client.state.proposals.map((proposal) =>
        proposal.id === "PR-1"
          ? {
              ...proposal,
              staged: { decision: "approve", option: 0, answer: null, canon: null, editorial: null, note: null, span_hash: null },
              staged_at: "2026-10-06T09:00:00Z",
              updated_at: "2026-10-06T09:00:00Z",
            }
          : proposal,
      );
      return Promise.reject(new ClientError({ status: 409, message }));
    });
    fireEvent.click(within(dialog).getByRole("button", { name: "Stage reject" }));
    const refusal = (await within(dialog).findByText(message)).closest('[role="alert"]');
    expect(refusal?.textContent).toContain("The daemon refused to stage it; nothing changed.");
    expect(await within(dialog).findByText("This proposal changed since you opened it")).toBeTruthy();
    expect(within(dialog).getByText("2026-10-06T09:00:00Z")).toBeTruthy();
    expect(screen.getByRole("dialog")).toBe(dialog);
    expect(client.getInbox).toHaveBeenCalledTimes(2);
    expect(argsOf(client.getProposal).filter(([, id]) => id === "PR-1")).toHaveLength(2);
    expect(within(dialog).getByLabelText("Reason (required)")).toHaveProperty("value", "Out of scope");
    fireEvent.click(within(dialog).getByRole("button", { name: "Stage reject" }));
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect(client.stageDecision.mock.calls.map((call) => call[3])).toEqual(["2026-10-01T10:00:00Z", "2026-10-06T09:00:00Z"]);
    // Never a task or spec read: a stage changes neither.
    expect(client.getTasks).not.toHaveBeenCalled();
    expect(client.getTree).not.toHaveBeenCalled();
  });

  /** From Tasks into the Inbox (a history entry), a reject staged on PR-1, then browser Back to Tasks. */
  async function leaveWhileSending(client: StubClient) {
    renderApp(client, "#/alpha/tasks");
    await screen.findByRole("heading", { level: 1, name: "Agent tasks" });
    const inboxLink = await within(screen.getByRole("navigation", { name: "Sections" })).findByRole("link", { name: "Inbox" });
    fireEvent.click(inboxLink);
    const card = await screen.findByRole("article");
    // A decision needs the review document: its sections are read before the buttons act.
    await within(card).findByRole("heading", { level: 3, name: "Provenance" });
    fireEvent.click(within(card).getByRole("button", { name: "Reject" }));
    const dialog = await screen.findByRole("dialog", { name: "Reject PR-1" });
    fireEvent.change(within(dialog).getByLabelText("Reason (required)"), { target: { value: "No" } });
    fireEvent.click(within(dialog).getByRole("button", { name: "Stage reject" }));
    await waitFor(() => {
      expect(client.stageDecision).toHaveBeenCalledTimes(1);
    });
    expect(window.location.hash).toBe("#/alpha/inbox");
    await goBack();
    const tasks = await screen.findByRole("heading", { level: 1, name: "Agent tasks" });
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(window.location.hash).toBe("#/alpha/tasks");
    await waitFor(() => {
      expect(document.activeElement).toBe(tasks);
    });
    return tasks;
  }

  it("speaks a stage answered after the owner went Back, and neither moves the hash nor focus", async () => {
    const client = stubClient(QUEUE);
    const held = holdNextStage(client);
    const tasks = await leaveWhileSending(client);
    await act(async () => {
      held.release();
      await Promise.resolve();
    });
    await waitFor(() => {
      expect(politeRegion().textContent).toMatch(/^Staged Reject on PR-1 /);
    });
    expect(window.location.hash).toBe("#/alpha/tasks");
    expect(screen.getByRole("heading", { level: 1, name: "Agent tasks" })).toBe(tasks);
    expect(document.activeElement).toBe(tasks);
    expect(client.stageDecision).toHaveBeenCalledTimes(1);
  });

  it("speaks a refusal answered after the owner went Back, in the daemon's words, and raises an error toast linking the item (NT8)", async () => {
    const client = stubClient(QUEUE);
    const message = "spec: the queue cannot be read: database is locked";
    let refuse: () => void = () => undefined;
    client.stageDecision.mockImplementationOnce(
      () =>
        new Promise((_resolve, reject) => {
          refuse = () => {
            reject(new ClientError({ status: 503, message }));
          };
        }),
    );
    const tasks = await leaveWhileSending(client);
    await act(async () => {
      refuse();
      await Promise.resolve();
    });
    await waitFor(() => {
      expect(assertiveRegion().textContent).toBe(`The daemon refused to stage the decision on PR-1; nothing changed. ${message}`);
    });
    const toast = toastOf(`The daemon refused to stage the decision on PR-1; nothing changed. ${message}`);
    expect(toast.classList.contains("toast-error")).toBe(true);
    expect(within(toast).getByRole("link", { name: "Open" }).getAttribute("href")).toBe("#/alpha/inbox/PR-1");
    expect(window.location.hash).toBe("#/alpha/tasks");
    expect(document.activeElement).toBe(tasks);
  });

  it("takes a revision that arrives while the dialog is open: says so, keeps the text, waits for a new submit", async () => {
    const client = stubClient(QUEUE);
    // The live tail: an event on PR-1 reads its review document again while the dialog is open.
    let emit: (event: QueueEvent) => void = () => undefined;
    client.subscribe = (_project, onEvent) => {
      emit = onEvent;
      return () => undefined;
    };
    renderApp(client, "#/alpha/inbox/PR-1");
    const list = await screen.findByRole("listbox");
    const card = await screen.findByRole("article");
    await within(card).findByRole("heading", { level: 3, name: "Provenance" });
    selectedOption(list).focus();
    fireEvent.keyDown(selectedOption(list), { key: "a" });
    const dialog = await screen.findByRole("dialog", { name: "Accept PR-1" });
    // Nothing picked at first (PQ12 of plain-questions): the owner picks the recommended one.
    const opened = within(dialog).getByRole("radio", { name: /Spec to code/ });
    fireEvent.click(opened);
    await waitFor(() => {
      expect((opened as HTMLInputElement).checked).toBe(true);
    });
    const note = within(dialog).getByLabelText("Note for the record (optional)");
    fireEvent.change(note, { target: { value: "Matches the tide table" } });

    // Elsewhere the author revised PR-1: a new updated_at, the options in a new order.
    client.state.proposals = client.state.proposals.map((proposal) =>
      proposal.id === "PR-1"
        ? {
            ...proposal,
            updated_at: "2026-10-01T11:00:00Z",
            summary: "High one, revised",
            options: [
              { label: "Spec to code", effect: "Edit the rule", price: "Balance changes" },
              { label: "Code to spec", effect: "Fix the code", price: "One test" },
              { label: "Drop the rule", effect: "Remove it", price: "A review" },
            ],
            recommendation: 2,
          }
        : proposal,
    );
    act(() => {
      emit({ seq: 7, type: "proposal.apply_failed", payload: { id: "PR-1", step: 3, reason: "elsewhere" } });
    });
    const notice = (await within(dialog).findByText("This proposal changed since you opened it")).closest('[role="alert"]');
    expect(notice).not.toBeNull();
    expect(within(dialog).getByText("High one, revised")).toBeTruthy();
    expect(within(dialog).getAllByRole("radio")).toHaveLength(3);
    expect((note as HTMLTextAreaElement).value).toBe("Matches the tide table");
    // The old choice was index 1 of the old list; the new list starts with nothing picked (PQ12 of
    // plain-questions), focus on its first option, and Accept stays off until a pick.
    expect(within(dialog).getAllByRole<HTMLInputElement>("radio").map((radio) => radio.checked)).toEqual([false, false, false]);
    expect(document.activeElement).toBe(within(dialog).getByRole("radio", { name: /^\[0\] Spec to code/ }));
    expect(within(dialog).getByRole("button", { name: "Stage accept" }).getAttribute("aria-disabled")).toBe("true");
    fireEvent.click(within(dialog).getByRole("button", { name: "Stage accept" }));
    expect(client.stageDecision).not.toHaveBeenCalled();

    fireEvent.click(within(dialog).getByRole("radio", { name: /Drop the rule/ }));
    fireEvent.click(within(dialog).getByRole("button", { name: "Stage accept" }));
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect(client.stageDecision.mock.calls).toEqual([
      ["alpha", "PR-1", { decision: "approve", option: 2, answer: null, canon: null, editorial: null, note: "Matches the tide table" }, "2026-10-01T11:00:00Z"],
    ]);
  });

  it("shows no change notice for a re-read that leaves the open proposal as it was", async () => {
    const client = stubClient(QUEUE);
    let emit: (event: QueueEvent) => void = () => undefined;
    client.subscribe = (_project, onEvent) => {
      emit = onEvent;
      return () => undefined;
    };
    renderApp(client, "#/alpha/inbox/PR-2");
    const list = await screen.findByRole("listbox");
    const card = await screen.findByRole("article");
    await within(card).findByRole("heading", { level: 3, name: "Provenance" });
    selectedOption(list).focus();
    fireEvent.keyDown(selectedOption(list), { key: "r" });
    const dialog = await screen.findByRole("dialog", { name: "Reject PR-2" });
    // Equal proposals, new objects; the note shows that the read has landed.
    client.getInbox.mockImplementationOnce(() => Promise.resolve({ proposals: client.state.proposals.map(entryOf), notes: ["Read again."] }));
    act(() => {
      emit({ seq: 8, type: "proposal.apply_failed", payload: { id: "PR-2", step: 3, reason: "elsewhere" } });
    });
    expect(await screen.findByText("Read again.")).toBeTruthy();
    await waitFor(() => {
      expect(argsOf(client.getProposal).filter(([, id]) => id === "PR-2")).toHaveLength(2);
    });
    await act(async () => {
      await Promise.resolve();
    });
    expect(within(dialog).queryByText("This proposal changed since you opened it")).toBeNull();
    expect(dialog.querySelector('[role="alert"]')).toBeNull();
  });
});

/** A queue of PR-NNNN proposals: a discrepancy with three options, and a plain one. */
const STAGING: Proposal[] = [
  aProposal({
    id: "PR-0004",
    severity: "high",
    kind: "discrepancy",
    summary: "Stamina cap",
    options: [
      { label: "Code to spec", effect: "Fix the code", price: "One test" },
      { label: "Spec to code", effect: "Edit the rule", price: "Balance changes" },
      { label: "Keep the cap", effect: "Both stay", price: "A note" },
    ],
    recommendation: 0,
  }),
  aProposal({ id: "PR-0005", severity: "low", summary: "Plain one" }),
];

const clipboard = Object.getOwnPropertyDescriptor(navigator, "clipboard");

function stubClipboard() {
  const writeText = vi.fn(() => Promise.resolve());
  Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
  return writeText;
}

function restoreClipboard() {
  if (clipboard === undefined) {
    Reflect.deleteProperty(navigator, "clipboard");
  } else {
    Object.defineProperty(navigator, "clipboard", clipboard);
  }
}

/** The selected card's staged-choice region, once shown. */
async function stagedRegion(): Promise<HTMLElement> {
  return within(screen.getByRole("article")).findByRole("region", { name: "Staged decision" });
}

describe("a staged choice on the card (AC-14 of decision-staging)", () => {
  it("accept, option [2], a note: one stage, exactly that choice; the card says Staged <at> and the command, Copy, Unstage; still listed", async () => {
    const writeText = stubClipboard();
    try {
      const { client, list } = await openInbox(STAGING, "#/alpha/inbox/PR-0004");
      const card = await screen.findByRole("article");
      await within(card).findByRole("heading", { level: 3, name: "Provenance" });
      const trigger = within(card).getByRole("button", { name: "Accept" });
      trigger.focus();
      fireEvent.click(trigger);
      const dialog = await screen.findByRole("dialog", { name: "Accept PR-0004" });
      expect(within(dialog).getByText(/Stages your approval; nothing is applied here/)).toBeTruthy();
      fireEvent.click(within(dialog).getByRole("radio", { name: /^\[2\] Keep the cap/ }));
      fireEvent.change(within(dialog).getByLabelText("Note for the record (optional)"), { target: { value: "keep the cap" } });
      fireEvent.click(within(dialog).getByRole("button", { name: "Stage accept" }));
      await waitFor(() => {
        expect(screen.queryByRole("dialog")).toBeNull();
      });
      expect(client.stageDecision.mock.calls).toEqual([
        ["alpha", "PR-0004", { decision: "approve", option: 2, answer: null, canon: null, editorial: null, note: "keep the cap" }, "2026-10-01T10:00:00Z"],
      ]);
      expect(politeRegion().textContent).toBe(`Staged Accept on PR-0004 at ${STAGED_SHOWN}; nothing is applied yet. Confirm it on a terminal: spec approve PR-0004.`);
      // Shown in place: one read entry with its command, no toast (docs/features/ui-notifications.md "Acceptance criteria", NT9).
      expect(document.querySelectorAll("[data-toast-region] .toast")).toHaveLength(0);
      expect(listed().map(({ tone, read, command, link }) => ({ tone, read, command, link }))).toEqual([{ tone: "success", read: true, command: "spec approve PR-0004", link: "#/alpha/inbox/PR-0004" }]);
      const staged = await stagedRegion();
      expect(staged.querySelector(".staged-line")?.textContent).toBe(`Staged ${STAGED_SHOWN}. Confirm on a terminal: spec approve PR-0004`);
      expect(staged.querySelector("time")?.getAttribute("datetime")).toBe(STAGED_AT);
      expect(within(staged).getByText("[2]").closest("dd")?.textContent).toBe("[2] Keep the cap");
      expect(within(staged).getByText("keep the cap")).toBeTruthy();
      fireEvent.click(within(staged).getByRole("button", { name: /^Copy/ }));
      await waitFor(() => {
        expect(writeText).toHaveBeenCalledTimes(1);
      });
      expect(writeText.mock.calls).toEqual([["spec approve PR-0004"]]);
      expect(within(staged).getByRole("button", { name: "Unstage PR-0004" })).toBeTruthy();
      // Still listed, marked Staged; focus back on the button that opened the dialog.
      expect(optionIds(list)).toEqual(["PR-0004", "PR-0005"]);
      const item = within(list).getAllByRole("option")[0];
      expect(item?.querySelector(".staged-mark")?.textContent).toBe("Staged");
      expect(document.activeElement).toBe(trigger);
      expect(client.unstageDecision).not.toHaveBeenCalled();
    } finally {
      restoreClipboard();
    }
  });

  it("keeps a staged proposal in the list at once, before the inbox is read again", async () => {
    const { client, list } = await openInbox(STAGING, "#/alpha/inbox/PR-0004");
    const card = await screen.findByRole("article");
    await within(card).findByRole("heading", { level: 3, name: "Provenance" });
    client.getInbox.mockImplementation(() => new Promise(() => undefined));
    fireEvent.click(within(card).getByRole("button", { name: "Reject" }));
    const dialog = await screen.findByRole("dialog", { name: "Reject PR-0004" });
    fireEvent.change(within(dialog).getByLabelText("Reason (required)"), { target: { value: "duplicate of PR-0003" } });
    fireEvent.click(within(dialog).getByRole("button", { name: "Stage reject" }));
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    await waitFor(() => {
      expect(within(list).getAllByRole("option")[0]?.querySelector(".staged-mark")).not.toBeNull();
    });
    expect(optionIds(list)).toEqual(["PR-0004", "PR-0005"]);
    expect(client.getInbox).toHaveBeenCalledTimes(2);
    const staged = await stagedRegion();
    expect(staged.querySelector(".staged-line")?.textContent).toBe(`Staged ${STAGED_SHOWN}. Confirm on a terminal: spec reject PR-0004`);
    expect(within(staged).getByText("duplicate of PR-0003")).toBeTruthy();
  });

  it("Unstage: one DELETE, the staged choice gone, the proposal still listed, focus on its item", async () => {
    const queue = STAGING.map((proposal) =>
      proposal.id === "PR-0004" ? { ...proposal, staged: { decision: "reject" as const, reason: "dup" }, staged_at: "2026-10-06T08:00:00Z" } : proposal,
    );
    const { client, list } = await openInbox(queue, "#/alpha/inbox/PR-0004");
    const staged = await stagedRegion();
    expect(within(list).getAllByRole("option")[0]?.querySelector(".staged-mark")).not.toBeNull();
    const unstage = within(staged).getByRole("button", { name: "Unstage PR-0004" });
    unstage.focus();
    fireEvent.click(unstage);
    await waitFor(() => {
      expect(within(screen.getByRole("article")).queryByRole("region", { name: "Staged decision" })).toBeNull();
    });
    expect(client.unstageDecision.mock.calls).toEqual([["alpha", "PR-0004"]]);
    expect(client.stageDecision).not.toHaveBeenCalled();
    expect(optionIds(list)).toEqual(["PR-0004", "PR-0005"]);
    await waitFor(() => {
      expect(document.activeElement).toBe(selectedOption(list));
    });
    expect(politeRegion().textContent).toBe("Unstaged the decision on PR-0004; nothing is staged for it now.");
    expect(within(list).getAllByRole("option")[0]?.querySelector(".staged-mark")).toBeNull();
  });

  it("says a refused unstage in an error toast, in the daemon's words, the staged choice left in place (NT8)", async () => {
    const queue = STAGING.map((proposal) =>
      proposal.id === "PR-0004" ? { ...proposal, staged: { decision: "reject" as const, reason: "dup" }, staged_at: "2026-10-06T08:00:00Z" } : proposal,
    );
    const { client } = await openInbox(queue, "#/alpha/inbox/PR-0004");
    const message = "`PR-0004` is approved, not open: nothing changed";
    client.unstageDecision.mockRejectedValueOnce(new ClientError({ status: 409, message }));
    fireEvent.click(within(await stagedRegion()).getByRole("button", { name: "Unstage PR-0004" }));
    const said = `The daemon refused to unstage PR-0004; nothing changed. ${message}`;
    await waitFor(() => {
      expect(assertiveRegion().textContent).toBe(said);
    });
    const toast = toastOf(said);
    expect(toast.classList.contains("toast-error")).toBe(true);
    expect(within(toast).getByRole("link", { name: "Open" }).getAttribute("href")).toBe("#/alpha/inbox/PR-0004");
    // Nothing of it in the pane (M: keep it inline).
    expect(within(await stagedRegion()).queryByRole("alert")).toBeNull();
    expect(within(await stagedRegion()).getByRole("button", { name: "Unstage PR-0004" })).toBeTruthy();
  });

  it("NT5: Esc in an open DecisionDialog closes it and leaves the toasts; a press on a toast keeps focus in the dialog", async () => {
    const queue = STAGING.map((proposal) =>
      proposal.id === "PR-0004" ? { ...proposal, staged: { decision: "reject" as const, reason: "dup" }, staged_at: "2026-10-06T08:00:00Z" } : proposal,
    );
    const { client } = await openInbox(queue, "#/alpha/inbox/PR-0004");
    client.unstageDecision.mockRejectedValueOnce(new ClientError({ status: 409, message: "nothing changed" }));
    fireEvent.click(within(await stagedRegion()).getByRole("button", { name: "Unstage PR-0004" }));
    const toast = await waitFor(() => toastOf("The daemon refused to unstage PR-0004; nothing changed. nothing changed"));
    await within(screen.getByRole("article")).findByRole("heading", { level: 3, name: "Provenance" });
    fireEvent.click(within(screen.getByRole("article")).getByRole("button", { name: "Reject" }));
    const dialog = await screen.findByRole("dialog", { name: "Reject PR-0004" });
    const field = within(dialog).getByLabelText("Reason (required)");
    field.focus();
    expect(isInert(toast)).toBe(false);
    expect(fireEvent.mouseDown(within(toast).getByRole("button", { name: "Details" }))).toBe(false);
    expect(document.activeElement).toBe(field);
    fireEvent.keyDown(field, { key: "Escape" });
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect(toast.isConnected).toBe(true);
  });

  it("offers no command and no Copy for an ID not of the form PR-NNNN: Copy never holds free text", async () => {
    const odd = aProposal({ id: "PR-1; rm -rf ~", summary: "Odd", staged: { decision: "reject", reason: "spec approve PR-0004" }, staged_at: STAGED_AT });
    await openInbox([odd], "#/alpha/inbox/PR-1%3B%20rm%20-rf%20~");
    const staged = await stagedRegion();
    expect(staged.querySelector(".staged-line")?.textContent).toBe(`Staged ${STAGED_SHOWN}. Confirm on a terminal: no command is offered for this ID.`);
    expect(within(staged).queryByRole("button", { name: /^Copy/ })).toBeNull();
    expect(staged.querySelector("code")).toBeNull();
    expect(within(staged).getByRole("button", { name: /^Unstage/ })).toBeTruthy();
  });

  it("a staged approve's dialog names the choice it replaces", async () => {
    const queue = STAGING.map((proposal) =>
      proposal.id === "PR-0004"
        ? { ...proposal, staged: { decision: "approve" as const, option: 0, answer: null, canon: null, editorial: null, note: null, span_hash: null }, staged_at: "2026-10-06T08:00:00Z" }
        : proposal,
    );
    await openInbox(queue, "#/alpha/inbox/PR-0004");
    await stagedRegion();
    fireEvent.click(within(screen.getByRole("article")).getByRole("button", { name: "Reject" }));
    const dialog = await screen.findByRole("dialog", { name: "Reject PR-0004" });
    expect(within(dialog).getByText(/It replaces the choice staged/).textContent).toBe("It replaces the choice staged 2026-10-06T08:00:00Z.");
  });
});

describe("a stage changed outside this tab (AC-14 of decision-staging)", () => {
  function live(proposals: Proposal[]) {
    const client = stubClient(proposals);
    let emit: (event: QueueEvent) => void = () => undefined;
    client.subscribe = (_project, onEvent) => {
      emit = onEvent;
      return () => undefined;
    };
    return {
      client,
      emit: (event: QueueEvent) => {
        act(() => {
          emit(event);
        });
      },
    };
  }

  const OUTSIDE = { decision: "approve", option: 1, answer: null, canon: null, editorial: null, note: "from elsewhere", span_hash: null };

  it("an outside stage raises a sticky warning toast naming the proposal and its time, spoken assertively once; Dismiss takes it away (NT10)", async () => {
    const { client, emit } = live(STAGING);
    renderApp(client, "#/alpha/inbox/PR-0005");
    await screen.findByRole("article");
    emit({ seq: 30, type: "proposal.staged", payload: { id: "PR-0004", staged: OUTSIDE, staged_at: "2026-10-06T09:20:00Z" } });
    const notice = toastOf(await screen.findByText("The staged decision on PR-0004 changed outside this tab"));
    expect(notice.classList.contains("toast-warning")).toBe(true);
    expect(notice.textContent).toContain("2026-10-06 09:20 UTC");
    expect(assertiveRegion().textContent).toContain("The staged decision on PR-0004 changed outside this tab");
    expect(within(notice).getByRole("link", { name: "Show PR-0004 in the Inbox" }).getAttribute("href")).toBe("#/alpha/inbox/PR-0004");
    // No alert above the view any more.
    expect(document.querySelector("main .notice-outside-stage, main [role='alert']")).toBeNull();
    fireEvent.click(within(notice).getByRole("button", { name: "Dismiss notification" }));
    await waitFor(() => {
      expect(screen.queryByText("The staged decision on PR-0004 changed outside this tab")).toBeNull();
    });
  });

  it("an outside unstage raises one too", async () => {
    const { client, emit } = live(STAGING);
    renderApp(client, "#/alpha/inbox");
    await screen.findByRole("article");
    emit({ seq: 31, type: "proposal.unstaged", payload: { id: "PR-0005" } });
    const notice = toastOf(await screen.findByText("The staged decision on PR-0005 was removed outside this tab"));
    expect(notice.textContent).toContain("Nothing is staged for it now.");
  });

  it("raises another project's outside change of the same sequence number: two warnings, each spoken (M: the guard keyed by seq alone)", async () => {
    const { client, emit } = live(STAGING);
    renderApp(client, "#/alpha/inbox");
    await screen.findByRole("article");
    emit({ seq: 30, type: "proposal.staged", payload: { id: "PR-0004", staged: OUTSIDE, staged_at: "2026-10-06T09:20:00Z" } });
    expect(toastOf(await screen.findByText("The staged decision on PR-0004 changed outside this tab")).classList.contains("toast-warning")).toBe(true);
    // beta's tail numbers its own events: its first change may be 30 too.
    window.location.hash = "#/beta/inbox";
    await waitFor(() => {
      expect(client.getInbox.mock.calls.some(([project]) => project === "beta")).toBe(true);
    });
    emit({ seq: 30, type: "proposal.staged", payload: { id: "PR-0005", staged: OUTSIDE, staged_at: "2026-10-06T09:30:00Z" } });
    const second = toastOf(await screen.findByText("The staged decision on PR-0005 changed outside this tab"));
    expect(second.classList.contains("toast-warning")).toBe(true);
    expect(assertiveRegion().textContent).toContain("The staged decision on PR-0005 changed outside this tab");
    // The second replaced the first in its slot: one warning drawn, the newer.
    expect(document.querySelectorAll("[data-toast-region] .toast-warning")).toHaveLength(1);
  });

  it("keeps the outside change on every screen of the project until dismissed, the next one replacing it, listing nothing; opening the list leaves it (NT10)", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const { client, emit } = live(STAGING);
    renderApp(client, "#/alpha/inbox");
    await screen.findByRole("article");
    emit({ seq: 32, type: "proposal.staged", payload: { id: "PR-0004", staged: OUTSIDE, staged_at: "2026-10-06T09:20:00Z" } });
    await screen.findByText("The staged decision on PR-0004 changed outside this tab");
    // Sticky: still there ten minutes on (M: auto-dismiss it).
    act(() => {
      vi.advanceTimersByTime(600_000);
    });
    window.location.hash = "#/alpha/board";
    expect(await screen.findByRole("heading", { level: 1, name: "Board" })).toBeTruthy();
    expect(screen.getByText("The staged decision on PR-0004 changed outside this tab")).toBeTruthy();
    emit({ seq: 33, type: "proposal.unstaged", payload: { id: "PR-0005" } });
    await screen.findByText("The staged decision on PR-0005 was removed outside this tab");
    expect(document.querySelectorAll("[data-toast-region] .toast")).toHaveLength(1);
    // No entry: the list is empty, and opening it leaves the warning (M: clear it with the list).
    const bell = screen.getByRole("button", { name: "Notifications" });
    fireEvent.click(bell);
    expect(await screen.findByRole("heading", { name: "No notifications on this tab" })).toBeTruthy();
    expect(screen.getByText("The staged decision on PR-0005 was removed outside this tab")).toBeTruthy();
    vi.useRealTimers();
  });

  it("this tab's own stage and unstage raise none, their events before or after the answer", async () => {
    const { client, emit } = live(STAGING);
    renderApp(client, "#/alpha/inbox/PR-0004");
    const card = await screen.findByRole("article");
    await within(card).findByRole("heading", { level: 3, name: "Provenance" });
    // The event comes before the answer: held until it has been emitted.
    const held = holdNextStage(client);
    fireEvent.click(within(card).getByRole("button", { name: "Reject" }));
    const dialog = await screen.findByRole("dialog", { name: "Reject PR-0004" });
    fireEvent.change(within(dialog).getByLabelText("Reason (required)"), { target: { value: "dup" } });
    fireEvent.click(within(dialog).getByRole("button", { name: "Stage reject" }));
    await waitFor(() => {
      expect(client.stageDecision).toHaveBeenCalledTimes(1);
    });
    emit({ seq: 40, type: "proposal.staged", payload: { id: "PR-0004", staged: { decision: "reject", reason: "dup" }, staged_at: STAGED_AT } });
    await act(async () => {
      held.release();
      await Promise.resolve();
    });
    await stagedRegion();
    // The unstage's event comes after its answer.
    fireEvent.click(within(await stagedRegion()).getByRole("button", { name: "Unstage PR-0004" }));
    await waitFor(() => {
      expect(client.unstageDecision).toHaveBeenCalledTimes(1);
    });
    await waitFor(() => {
      expect(within(screen.getByRole("article")).queryByRole("region", { name: "Staged decision" })).toBeNull();
    });
    emit({ seq: 41, type: "proposal.unstaged", payload: { id: "PR-0004" } });
    await act(async () => {
      await Promise.resolve();
    });
    expect(screen.queryByText(/outside this tab/)).toBeNull();
    // A later stage of the same choice elsewhere is outside again: each write accounts for one event.
    emit({ seq: 42, type: "proposal.staged", payload: { id: "PR-0004", staged: { decision: "reject", reason: "dup" }, staged_at: "2026-10-06T09:30:00Z" } });
    expect(await screen.findByText("The staged decision on PR-0004 changed outside this tab")).toBeTruthy();
  });

  it("a stage of another choice than this tab sent is outside, even while its own is in flight", async () => {
    const { client, emit } = live(STAGING);
    renderApp(client, "#/alpha/inbox/PR-0004");
    const card = await screen.findByRole("article");
    await within(card).findByRole("heading", { level: 3, name: "Provenance" });
    holdNextStage(client);
    fireEvent.click(within(card).getByRole("button", { name: "Reject" }));
    const dialog = await screen.findByRole("dialog", { name: "Reject PR-0004" });
    fireEvent.change(within(dialog).getByLabelText("Reason (required)"), { target: { value: "dup" } });
    fireEvent.click(within(dialog).getByRole("button", { name: "Stage reject" }));
    await waitFor(() => {
      expect(client.stageDecision).toHaveBeenCalledTimes(1);
    });
    emit({ seq: 50, type: "proposal.staged", payload: { id: "PR-0004", staged: OUTSIDE, staged_at: "2026-10-06T09:20:00Z" } });
    expect(await screen.findByText("The staged decision on PR-0004 changed outside this tab")).toBeTruthy();
  });

  it("an unstage that found nothing staged (200, no event) awaits no event: a later outside unstage still raises an alert", async () => {
    const queue = STAGING.map((proposal) =>
      proposal.id === "PR-0004" ? { ...proposal, staged: { decision: "reject" as const, reason: "dup" }, staged_at: "2026-10-06T08:00:00Z" } : proposal,
    );
    const { client, emit } = live(queue);
    renderApp(client, "#/alpha/inbox/PR-0004");
    await within(await screen.findByRole("article")).findByRole("heading", { level: 3, name: "Provenance" });
    const staged = await stagedRegion();
    // Another page unstages PR-0004; the re-read of it is slow, so the card still shows the stage.
    const read = client.getProposal.getMockImplementation();
    let release: () => void = () => undefined;
    client.getProposal.mockImplementationOnce(
      (project, id) =>
        new Promise((resolve) => {
          release = () => {
            void read?.(project, id).then(resolve);
          };
        }),
    );
    client.state.proposals = client.state.proposals.map((proposal) => (proposal.id === "PR-0004" ? { ...proposal, staged: null, staged_at: null } : proposal));
    emit({ seq: 70, type: "proposal.unstaged", payload: { id: "PR-0004" } });
    expect(await screen.findByText("The staged decision on PR-0004 was removed outside this tab")).toBeTruthy();
    // The owner unstages from the card read before: the daemon finds nothing staged, 200, no event.
    fireEvent.click(within(staged).getByRole("button", { name: "Unstage PR-0004" }));
    await waitFor(() => {
      expect(client.unstageDecision).toHaveBeenCalledTimes(1);
    });
    await act(async () => {
      release();
      await Promise.resolve();
    });
    await waitFor(() => {
      expect(within(screen.getByRole("article")).queryByRole("region", { name: "Staged decision" })).toBeNull();
    });
    // Elsewhere a stage, then its removal: both are outside this tab, both said.
    emit({ seq: 71, type: "proposal.staged", payload: { id: "PR-0004", staged: OUTSIDE, staged_at: "2026-10-06T09:40:00Z" } });
    expect(await screen.findByText("The staged decision on PR-0004 changed outside this tab")).toBeTruthy();
    emit({ seq: 72, type: "proposal.unstaged", payload: { id: "PR-0004" } });
    expect(await screen.findByText("The staged decision on PR-0004 was removed outside this tab")).toBeTruthy();
  });

  it("other events raise none: an approval on a terminal clears a stage without an unstage event", async () => {
    const { client, emit } = live(STAGING);
    renderApp(client, "#/alpha/inbox");
    await screen.findByRole("article");
    emit({ seq: 60, type: "proposal.approved", payload: { id: "PR-0004", staged_at: STAGED_AT } });
    emit({ seq: 61, type: "proposal.created", payload: { id: "PR-0006" } });
    await act(async () => {
      await Promise.resolve();
    });
    expect(screen.queryByText(/outside this tab/)).toBeNull();
  });
});

// DS5 of docs/features/design-sweep.md "Acceptance criteria": the selected proposal is a work item
// beside the queue, its trail, its status a lozenge, its decisions Buttons with one primary, its
// facts a Details list; the queue's empty states are EmptyStates.
describe("the proposal as a pane (DS5 of design-sweep)", () => {
  it("leads with the trail: Project, Inbox, its ID current", async () => {
    await openInbox();
    const card = await screen.findByRole("article");
    // M: no Breadcrumbs.
    const trail = within(card).getByRole("navigation", { name: "Breadcrumbs" });
    expect(within(trail).getAllByRole("listitem").map((item) => item.textContent.replace("/", ""))).toEqual(["Alpha", "Inbox", "PR-1"]);
    expect(within(trail).getByRole("link", { name: "Alpha" }).getAttribute("href")).toBe("#/alpha");
    expect(within(trail).getByRole("link", { name: "Inbox" }).getAttribute("href")).toBe("#/alpha/inbox");
    const current = trail.querySelector('[aria-current="page"]');
    expect([current?.textContent, current?.querySelector(".mono") !== null, current?.closest("a")]).toEqual(["PR-1", true, null]);
    expect(card.querySelector(".issue-view")?.classList.contains("issue-view-pane")).toBe(true);
  });

  it("holds one primary among the decisions, Accept, and Reject as danger", async () => {
    await openInbox();
    const card = await screen.findByRole("article");
    const bar = within(card).getByRole("group", { name: "Decide PR-1" });
    // M: two primaries.
    expect(Array.from(bar.querySelectorAll(".button-primary"), (button) => button.textContent)).toEqual(["Accepta"]);
    expect(within(bar).getByRole("button", { name: "Reject" }).classList.contains("button-danger")).toBe(true);
    expect(card.querySelector(".issue-view-head")?.querySelectorAll(".button-primary")).toHaveLength(1);
  });

  it("shows the status as a lozenge of the one table: changes requested a warning", async () => {
    await openInbox([aProposal({ id: "PR-5", status: "changes_requested", summary: "Asked again" })]);
    const card = await screen.findByRole("article");
    const status = card.querySelector(".issue-view-meta .lozenge");
    expect([status?.getAttribute("data-appearance"), status?.textContent]).toEqual(["warning", "Changes requested"]);
  });

  it("lays its facts in a Details list in the side column, before the review in the DOM", async () => {
    await openInbox();
    const card = await screen.findByRole("article");
    const details = within(card).getByRole("region", { name: "Details" });
    expect(details.closest(".issue-view-side")).not.toBeNull();
    const body = card.querySelector(".issue-view-body");
    expect(Array.from(body?.children ?? [], (child) => child.className)).toEqual(["issue-view-side", "issue-view-main"]);
    expect(card.querySelector(".issue-view-main .card-body")?.getAttribute("tabindex")).toBe("-1");
  });

  it("draws the empty queue as an EmptyState, its next step in the description", async () => {
    renderApp(stubClient([]), "#/alpha/inbox");
    const title = await screen.findByRole("heading", { level: 2, name: "The queue is clear" });
    // M: the empty queue as a div.empty-state.
    const box = title.closest(".empty-state-box");
    expect(box).not.toBeNull();
    expect(box?.querySelector(".empty-state-description a")?.getAttribute("href")).toBe("#/alpha/tasks");
    expect(document.querySelector(".empty-state, .empty-filter")).toBeNull();
  });

  it("draws a filter with no match as an EmptyState whose primary clears it", async () => {
    const { list } = await openInbox();
    expect(optionIds(list)).toHaveLength(4);
    fireEvent.change(screen.getByLabelText("Filter"), { target: { value: "nothing like it" } });
    const title = await screen.findByRole("heading", { level: 2, name: "No proposal matches “nothing like it”." });
    const box = title.closest(".empty-state-box");
    expect(box).not.toBeNull();
    const clear = within(box as HTMLElement).getByRole("button", { name: "Clear the filter" });
    expect(clear.classList.contains("button-primary")).toBe(true);
    fireEvent.click(clear);
    expect(optionIds(await screen.findByRole("listbox"))).toHaveLength(4);
  });
});

// IC1 and IC3-IC8 of docs/features/inbox-closed-link.md "Acceptance criteria": a routed ID the inbox does
// not list is read on its own and shown to read, nothing selected and the route kept. The inbox lists
// PR-0001 and PR-0002, both open; the review of PR-0009 is applied.
describe("a routed proposal the inbox does not list (inbox-closed-link)", () => {
  const SHA = "0123456789abcdef0123456789abcdef01234567";
  const FIRST = aProposal({ id: "PR-0001", severity: "high", summary: "Stamina cap at night", created_at: "2026-11-14T09:00:00Z" });
  const SECOND = aProposal({ id: "PR-0002", severity: "normal", summary: "Berth plan names the basin", created_at: "2026-11-14T10:00:00Z" });
  const APPLIED = aProposal({
    id: "PR-0009",
    kind: "question",
    status: "applied",
    gist: "Does stamina recover at rest?",
    summary: "Stamina recovery is unspecified",
    target_id: "MEC-STAMINA",
    target_ids: ["MEC-STAMINA"],
    decided_by: "molof",
    decided_at: "2026-11-14T13:58:00Z",
    decision_note: "Use <b>the</b> working answer",
    applied_commit: SHA,
    record_id: "DEC-0002",
    record_path: "docs/spec/decisions/stamina.md",
    record_title: "Stamina recovers at rest",
  });

  /** A stub whose inbox lists the open and approved proposals alone, as the daemon's does; a review is served whatever its status. */
  function closedClient(proposals: Proposal[] = [FIRST, SECOND, APPLIED]): StubClient {
    const client = stubClient(proposals);
    client.getInbox.mockImplementation(() =>
      Promise.resolve({ proposals: client.state.proposals.filter((proposal) => proposal.status === "open" || proposal.status === "approved").map((proposal) => entryOf(proposal)), notes: [] }),
    );
    return client;
  }

  function noneSelected(list: HTMLElement) {
    expect(within(list).getAllByRole("option").filter((option) => option.getAttribute("aria-selected") === "true")).toEqual([]);
  }

  /** The Details list's rows, label and value. */
  function detailRows(pane: HTMLElement): [string, string][] {
    const details = within(pane).getByRole("region", { name: "Details" });
    return Array.from(details.querySelectorAll(".property-row")).map((row) => [row.querySelector("dt")?.textContent ?? "", row.querySelector("dd")?.textContent ?? ""]);
  }

  async function closedPane(): Promise<HTMLElement> {
    const heading = await screen.findByRole("heading", { level: 2, name: "Does stamina recover at rest?" });
    return heading.closest("article") as HTMLElement;
  }

  it("shows an applied proposal read on its own, to read only: its gist, Applied, its details and note as text; nothing selected, the route kept (IC1)", async () => {
    const client = closedClient();
    renderApp(client, "#/alpha/inbox/PR-0009");
    const list = await screen.findByRole("listbox");
    const replaced = vi.spyOn(window.history, "replaceState");
    const pane = await closedPane();
    expect(pane.querySelector(".issue-view-meta .lozenge-label")?.textContent).toBe("Applied");
    // The head's notice; the Comments part's own state is no notice (docs/features/comments.md "UI").
    expect(pane.querySelector(".issue-view-actions [role='status']")?.textContent).toBe("This proposal is no longer in the inbox. It is shown to read; nothing here decides it.");
    const trail = within(pane).getByRole("navigation", { name: "Breadcrumbs" });
    expect(within(trail).getAllByRole("listitem").map((item) => item.textContent.replace("/", ""))).toEqual(["Alpha", "Inbox", "PR-0009"]);
    expect(trail.querySelector('[aria-current="page"]')?.textContent).toBe("PR-0009");
    expect(pane.querySelector(".issue-view")?.classList.contains("issue-view-pane")).toBe(true);
    expect(detailRows(pane)).toEqual([
      ["Kind", "question"],
      ["Decided by", "molof"],
      ["Decided at", "2026-11-14 13:58 UTC"],
      ["Commit", SHA],
      ["Record", "Stamina recovers at rest"],
      ["Targets", "MEC-STAMINA"],
    ]);
    expect(within(pane).getByRole("link", { name: "Stamina recovers at rest" }).getAttribute("href")).toContain("DEC-0002");
    expect(within(pane).getByRole("link", { name: "MEC-STAMINA" }).getAttribute("href")).toContain("MEC-STAMINA");
    const note = within(pane).getByRole("heading", { level: 3, name: "Decision note" }).closest("section") as HTMLElement;
    expect(note.querySelector("p")?.textContent).toBe("Use <b>the</b> working answer");
    expect(note.querySelector("b")).toBeNull();
    expect(within(pane).queryAllByRole("button").filter((button) => /^(Accept|Reject|Stage|Unstage|Confirm)\b/.test(button.textContent))).toEqual([]);
    expect(within(pane).queryByRole("group", { name: /Decide/ })).toBeNull();
    noneSelected(list);
    expect(within(list).getAllByRole("option").map((option) => option.tabIndex)).toEqual([0, -1]);
    expect(replaced).not.toHaveBeenCalled();
    expect(window.location.hash).toBe("#/alpha/inbox/PR-0009");
    expect(client.getProposal.mock.calls.map(([, id]) => id)).toEqual(["PR-0009"]);
  });

  it("a clear queue still shows the routed proposal it no longer lists, beside the empty state (IC1)", async () => {
    const client = closedClient([APPLIED]);
    renderApp(client, "#/alpha/inbox/PR-0009");
    expect(await screen.findByRole("heading", { level: 2, name: "The queue is clear" })).toBeTruthy();
    const pane = await closedPane();
    expect(pane.querySelector(".issue-view-meta .lozenge-label")?.textContent).toBe("Applied");
    fireEvent.keyDown(pane, { key: "a" });
    expect(screen.queryByRole("dialog")).toBeNull();
    await waitFor(() => {
      expect(politeRegion().textContent).toContain("PR-0009 is not in the inbox: nothing to decide here.");
    });
    expect(window.location.hash).toBe("#/alpha/inbox/PR-0009");
  });

  it("an unknown ID: the exit-1 document says no proposal has it, with no pane and no selection, the route kept (IC3)", async () => {
    const client = closedClient();
    renderApp(client, "#/alpha/inbox/PR-0404");
    const list = await screen.findByRole("listbox");
    expect(await screen.findByText("PR-0404: no proposal has this ID in this project.")).toBeTruthy();
    expect(screen.queryByRole("article")).toBeNull();
    expect(screen.queryByRole("heading", { level: 2 })).toBeNull();
    noneSelected(list);
    expect(window.location.hash).toBe("#/alpha/inbox/PR-0404");
  });

  it("a failed read: the daemon's words and Retry, whose answer shows the pane; nothing selected throughout (IC4)", async () => {
    const client = closedClient();
    const message = "the index is busy: read again in a moment";
    client.getProposal.mockRejectedValueOnce(new ClientError({ status: 503, message }));
    renderApp(client, "#/alpha/inbox/PR-0009");
    const list = await screen.findByRole("listbox");
    const alert = await screen.findByRole("alert");
    expect(alert.querySelector("[lang='en']")?.textContent).toBe(message);
    noneSelected(list);
    fireEvent.click(screen.getByRole("button", { name: "Retry" }));
    await closedPane();
    expect(client.getProposal.mock.calls.map(([, id]) => id)).toEqual(["PR-0009", "PR-0009"]);
    noneSelected(list);
  });

  it("keys from no selection: j selects the first item and routes to it; the accept letter opens nothing and says why (IC5)", async () => {
    const client = closedClient();
    renderApp(client, "#/alpha/inbox/PR-0009");
    const list = await screen.findByRole("listbox");
    const pane = await closedPane();
    fireEvent.keyDown(pane, { key: "a" });
    expect(screen.queryByRole("dialog")).toBeNull();
    await waitFor(() => {
      expect(politeRegion().textContent).toContain("PR-0009 is not in the inbox: nothing to decide here.");
    });
    expect(client.getProposal.mock.calls.map(([, id]) => id)).toEqual(["PR-0009"]);
    const first = within(list).getAllByRole("option")[0] as HTMLElement;
    first.focus();
    fireEvent.keyDown(first, { key: "j" });
    await waitFor(() => {
      expect(selectedOption(list).dataset.proposal).toBe("PR-0001");
    });
    expect(window.location.hash).toBe("#/alpha/inbox/PR-0001");
    expect(await screen.findByRole("heading", { level: 2, name: "Stamina cap at night" })).toBeTruthy();
  });

  it("leaves the listed routes as they were: none, a listed ID, and one the filter hides (IC6)", async () => {
    const client = closedClient();
    renderApp(client, "#/alpha/inbox");
    const list = await screen.findByRole("listbox");
    expect(selectedOption(list).dataset.proposal).toBe("PR-0001");
    window.history.replaceState(null, "", "/#/alpha/inbox/PR-0002");
    await act(async () => {
      window.dispatchEvent(new HashChangeEvent("hashchange"));
      await Promise.resolve();
    });
    await waitFor(() => {
      expect(selectedOption(list).dataset.proposal).toBe("PR-0002");
    });
    fireEvent.change(screen.getByLabelText("Filter"), { target: { value: "stamina" } });
    await waitFor(() => {
      expect(selectedOption(screen.getByRole("listbox")).dataset.proposal).toBe("PR-0001");
    });
    expect(screen.getByRole("heading", { level: 2, name: "Stamina cap at night" })).toBeTruthy();
    expect(window.location.hash).toBe("#/alpha/inbox/PR-0002");
  });

  it("the view's own confirm on a hub: the route drops the ID, the next item selected and focused, the result line as before (IC7)", async () => {
    const staged: Proposal = { ...FIRST, staged: { decision: "approve", option: null, answer: null, canon: null, editorial: null, note: null, span_hash: null }, staged_at: STAGED_AT, updated_at: STAGED_AT };
    const client = closedClient([staged, SECOND]);
    client.getIdentity.mockResolvedValue({ login: "mira" });
    client.getTeam.mockResolvedValue({ login: "mira", name: "Mira K", allowed: ["stage", "accept", "clear", "group_clear", "confirm"] });
    client.getConfirm.mockImplementation((_project, id) => Promise.resolve({ id, question: `apply ${id}? [y/N]`, updated_at: STAGED_AT }));
    client.confirmProposal.mockImplementation((_project, id) => {
      const applied: Proposal = { ...staged, status: "applied", staged: null, staged_at: null, applied_commit: "1a2b3c4" };
      client.state.proposals = client.state.proposals.map((proposal) => (proposal.id === id ? applied : proposal));
      return Promise.resolve(structuredClone(applied));
    });
    renderApp(client, "#/alpha/inbox/PR-0001");
    const control = await screen.findByRole("button", { name: "Confirm PR-0001" });
    control.focus();
    fireEvent.click(control);
    const dialog = await screen.findByRole("dialog", { name: "Confirm PR-0001" });
    const confirm = within(dialog).getByRole("button", { name: /^Confirm(ing)? PR-/ });
    await waitFor(() => {
      expect(confirm.getAttribute("aria-disabled")).toBe("false");
    });
    fireEvent.click(confirm);
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect(window.location.hash).toBe("#/alpha/inbox");
    const list = await screen.findByRole("listbox");
    await waitFor(() => {
      expect(selectedOption(list).dataset.proposal).toBe("PR-0002");
    });
    await waitFor(() => {
      expect(document.activeElement).toBe(selectedOption(list));
    });
    // The result line as before, now a toast outside the view (docs/features/ui-notifications.md "Acceptance criteria", NT1).
    expect(toastOf("Confirmed PR-0001: applied as commit 1a2b3c4, in this hub's checkout; this click pushes nothing.")).toBeTruthy();
    expect(document.querySelector(".decision-result")).toBeNull();
    expect(screen.queryByText("This proposal is no longer in the inbox. It is shown to read; nothing here decides it.")).toBeNull();
  });

  it("NT1: a stage, an unstage and a confirm draw no line in the view: its children stay the same elements, the confirm's words in a toast outside the app's root", async () => {
    const client = closedClient([FIRST, SECOND]);
    client.getIdentity.mockResolvedValue({ login: "mira" });
    client.getTeam.mockResolvedValue({ login: "mira", name: "Mira K", allowed: ["stage", "accept", "clear", "group_clear", "confirm"] });
    client.getConfirm.mockImplementation((_project, id) => Promise.resolve({ id, question: `apply ${id}? [y/N]`, updated_at: STAGED_AT }));
    client.confirmProposal.mockImplementation((_project, id) => {
      client.state.proposals = client.state.proposals.filter((proposal) => proposal.id !== id);
      return Promise.resolve(aProposal({ id, status: "applied", applied_commit: "1a2b3c4" }));
    });
    renderApp(client, "#/alpha/inbox/PR-0001");
    const view = document.querySelector<HTMLElement>(".view.inbox");
    const children = () => Array.from(view?.children ?? []);
    const before = children();
    const card = await screen.findByRole("article");
    await within(card).findByRole("heading", { level: 3, name: "Provenance" });
    const settled = children();
    // Stage, through its dialog.
    fireEvent.click(within(card).getByRole("button", { name: "Accept" }));
    const dialog = await screen.findByRole("dialog", { name: "Accept PR-0001" });
    fireEvent.click(within(dialog).getByRole("button", { name: /^Stage/ }));
    await stagedRegion();
    expect(children()).toEqual(settled);
    // Unstage.
    fireEvent.click(within(await stagedRegion()).getByRole("button", { name: "Unstage PR-0001" }));
    await waitFor(() => {
      expect(within(screen.getByRole("article")).queryByRole("region", { name: "Staged decision" })).toBeNull();
    });
    expect(children()).toEqual(settled);
    // Stage again, then Confirm.
    await within(screen.getByRole("article")).findByRole("heading", { level: 3, name: "Provenance" });
    fireEvent.click(within(screen.getByRole("article")).getByRole("button", { name: "Accept" }));
    fireEvent.click(within(await screen.findByRole("dialog", { name: "Accept PR-0001" })).getByRole("button", { name: /^Stage/ }));
    fireEvent.click(await screen.findByRole("button", { name: "Confirm PR-0001" }));
    const confirming = await screen.findByRole("dialog", { name: "Confirm PR-0001" });
    const confirm = within(confirming).getByRole("button", { name: /^Confirm(ing)? PR-/ });
    await waitFor(() => {
      expect(confirm.getAttribute("aria-disabled")).toBe("false");
    });
    fireEvent.click(confirm);
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect(children()).toEqual(settled);
    expect(before.length).toBeGreaterThan(0);
    // M: render .decision-result again; mount the region in main.
    expect(document.querySelector(".decision-result")).toBeNull();
    const toast = toastOf("Confirmed PR-0001: applied as commit 1a2b3c4, in this hub's checkout; this click pushes nothing.");
    expect(toast.closest("main, .view")).toBeNull();
    expect(document.querySelector("[data-toast-region]")?.parentElement).toBe(document.body);
    // The stage and the unstage are listed, no toast of theirs.
    expect(document.querySelectorAll("[data-toast-region] .toast")).toHaveLength(1);
  });

  it("decided elsewhere: the routed, selected item leaves the inbox on a live re-read and turns into its closed view, the route kept (IC8)", async () => {
    const client = closedClient();
    let emit: (event: QueueEvent) => void = () => undefined;
    client.subscribe = (_project, onEvent) => {
      emit = onEvent;
      return () => undefined;
    };
    renderApp(client, "#/alpha/inbox/PR-0002");
    const list = await screen.findByRole("listbox");
    await waitFor(() => {
      expect(selectedOption(list).dataset.proposal).toBe("PR-0002");
    });
    await screen.findByRole("heading", { level: 2, name: "Berth plan names the basin" });
    client.state.proposals = client.state.proposals.map((proposal) => (proposal.id === "PR-0002" ? { ...proposal, status: "applied", decided_by: "molof", applied_commit: SHA } : proposal));
    act(() => {
      emit({ seq: 1, type: "proposal.applied", payload: { id: "PR-0002", commit: SHA } });
    });
    await waitFor(() => {
      expect(within(screen.getByRole("listbox")).getAllByRole("option").map((option) => option.dataset.proposal)).toEqual(["PR-0001"]);
    });
    const heading = await screen.findByRole("heading", { level: 2, name: "Berth plan names the basin" });
    const pane = heading.closest("article") as HTMLElement;
    await waitFor(() => {
      expect(pane.querySelector(".issue-view-meta .lozenge-label")?.textContent).toBe("Applied");
    });
    expect(within(pane).getByText("This proposal is no longer in the inbox. It is shown to read; nothing here decides it.")).toBeTruthy();
    noneSelected(screen.getByRole("listbox"));
    expect(window.location.hash).toBe("#/alpha/inbox/PR-0002");
  });
});

// QA9 of docs/features/question-accept-note.md "Acceptance criteria": an own answer staged from the
// Inbox's Accept reaches `stageDecision` as the Questions screen sends one, and the card's staged
// choice shows it as it shows one staged there.
describe("an own answer from the Inbox's Accept (QA9 of question-accept-note)", () => {
  it("reaches stageDecision as `answer`, and the card's staged choice shows it", async () => {
    const question = aProposal({ id: "PR-0009", kind: "question", summary: "How many slots?", working_answer: "Use 2 slots", price_of_other: "a rebalance" });
    const { client } = await openInbox([question], "#/alpha/inbox/PR-0009");
    const card = await screen.findByRole("article");
    await within(card).findByRole("heading", { level: 3, name: "Provenance" });
    fireEvent.click(within(card).getByRole("button", { name: "Accept" }));
    const dialog = await screen.findByRole("dialog", { name: "Accept PR-0009" });
    fireEvent.click(within(dialog).getByRole("radio", { name: "Own answer" }));
    fireEvent.change(within(dialog).getByLabelText("Your answer"), { target: { value: "  Use 3 slots  " } });
    fireEvent.click(within(dialog).getByRole("button", { name: "Stage accept" }));
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect(client.stageDecision.mock.calls).toEqual([
      ["alpha", "PR-0009", { decision: "approve", option: null, answer: "Use 3 slots", canon: null, editorial: null, note: null }, "2026-10-01T10:00:00Z"],
    ]);
    const staged = await stagedRegion();
    expect(Array.from(staged.querySelectorAll("dt"), (dt) => [dt.textContent, dt.nextElementSibling?.textContent])).toEqual([
      ["Decision", "Accept"],
      ["Answer", "Use 3 slots"],
    ]);
  });
});

// UE6 and UE7 of docs/features/ui-ergonomics.md "Acceptance criteria": the Inbox filter cleans a pasted
// ID and matches by its search text; Up and Down step an ID's number, nothing else.
describe("the filter's IDs (UE6, UE7 of ui-ergonomics)", () => {
  const IDS: Proposal[] = [
    aProposal({ id: "PR-10001", summary: "Charts of the quay" }),
    aProposal({ id: "PR-10002", summary: "Signs of the pier" }),
    aProposal({ id: "PR-100095", summary: "Lamps" }),
    aProposal({ id: "PR-100096", summary: "Ropes" }),
    aProposal({ id: "PR-0001", summary: "Bells" }),
  ];

  function filter(): HTMLInputElement {
    return screen.getByLabelText<HTMLInputElement>("Filter");
  }

  function pasted(text: string): boolean {
    const event = createEvent.paste(filter(), { clipboardData: { getData: () => text } });
    fireEvent(filter(), event);
    return event.defaultPrevented;
  }

  function key(init: { key: string; shiftKey?: boolean; altKey?: boolean; ctrlKey?: boolean; metaKey?: boolean; isComposing?: boolean }): boolean {
    return !fireEvent.keyDown(filter(), init);
  }

  it("a pasted `PR-10001.` leaves PR-10001 and lists it; `PR-` and `cap.` stay as pasted (M: trimmed only)", async () => {
    const { list } = await openInbox(IDS);
    expect(pasted("PR-10001.")).toBe(true);
    expect(filter().value).toBe("PR-10001");
    expect(optionIds(list)).toEqual(["PR-10001"]);
    for (const text of ["PR-", "cap."]) {
      fireEvent.change(filter(), { target: { value: "" } });
      expect([text, pasted(text)]).toEqual([text, false]);
      // The browser's own paste puts the text in as it was.
      fireEvent.change(filter(), { target: { value: text } });
      expect(filter().value).toBe(text);
    }
  });

  it("a typed `PR-10001.` lists PR-10001 too", async () => {
    const { list } = await openInbox(IDS);
    fireEvent.change(filter(), { target: { value: "PR-10001." } });
    expect(optionIds(list)).toEqual(["PR-10001"]);
  });

  it("ArrowUp on PR-100095 gives PR-100096, the default prevented; ArrowDown on PR-0001 changes nothing, the default not prevented; the selection never moves (M: the default prevented with no step)", async () => {
    const { list } = await openInbox(IDS, "#/alpha/inbox/PR-0001");
    fireEvent.change(filter(), { target: { value: "PR-100095" } });
    expect(key({ key: "ArrowUp" })).toBe(true);
    expect(filter().value).toBe("PR-100096");
    expect(optionIds(list)).toEqual(["PR-100096"]);
    expect(key({ key: "ArrowDown" })).toBe(true);
    expect(filter().value).toBe("PR-100095");
    fireEvent.change(filter(), { target: { value: "PR-0001" } });
    expect(key({ key: "ArrowDown" })).toBe(false);
    expect(filter().value).toBe("PR-0001");
    expect(window.location.hash).toBe("#/alpha/inbox/PR-0001");
  });

  it("Shift, Alt, Ctrl or Meta with an arrow, a composition and text that is no ID keep the value and the default", async () => {
    await openInbox(IDS);
    fireEvent.change(filter(), { target: { value: "PR-10001" } });
    for (const init of [
      { key: "ArrowUp", shiftKey: true },
      { key: "ArrowUp", altKey: true },
      { key: "ArrowDown", ctrlKey: true },
      { key: "ArrowDown", metaKey: true },
      { key: "ArrowUp", isComposing: true },
    ]) {
      expect([init, key(init)]).toEqual([init, false]);
      expect(filter().value).toBe("PR-10001");
    }
    fireEvent.change(filter(), { target: { value: "charts" } });
    expect(key({ key: "ArrowUp" })).toBe(false);
    expect(filter().value).toBe("charts");
  });
});
