import { act, createEvent, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { ClientError } from "../api/client";
import type { Proposal } from "../api/types";
import { aProposal, aRoundItem, aRoundSheet } from "../test/builders";
import { renderApp } from "../test/render";
import { STAGED_AT, stubClient, type StubClient } from "../test/stubClient";

// UE5 of docs/features/ui-ergonomics.md "Acceptance criteria": Questions' item modal. A plain click on
// an item's "Open in Inbox" opens its proposal read-only over the sheet, routed by the `proposal` pair
// as the document modal is by `doc`; a modified click is the browser's. It decides nothing.

const ASKED: Proposal = aProposal({
  id: "PR-0007",
  kind: "question",
  summary: "How many berths does the quay hold?",
  working_answer: "Two berths",
  target_ids: ["R-1"],
  staged: { decision: "approve", option: null, answer: null, canon: null, editorial: null, note: null, span_hash: null },
  staged_at: STAGED_AT,
});

const OTHER: Proposal = aProposal({ id: "PR-0008", kind: "question", summary: "Which bell rings at noon?" });

function serving(): StubClient {
  const client = stubClient([ASKED, OTHER]);
  client.state.round = aRoundSheet([aRoundItem({ id: "PR-0007", summary: ASKED.summary ?? "", working_answer: "Two berths" }), aRoundItem({ id: "PR-0008", summary: OTHER.summary ?? "" })]);
  return client;
}

async function sheet(client: StubClient = serving(), hash = "#/alpha/questions"): Promise<StubClient> {
  renderApp(client, hash);
  await screen.findByRole("article", { name: "PR-0007" });
  return client;
}

function openLink(id: string): HTMLAnchorElement {
  return within(screen.getByRole("article", { name: id })).getByRole<HTMLAnchorElement>("link", { name: `Open in Inbox: ${id}` });
}

async function modal(): Promise<HTMLElement> {
  return screen.findByRole("dialog", { name: "How many berths does the quay hold?" });
}

function typeDraft() {
  const item = screen.getByRole("article", { name: "PR-0007" });
  fireEvent.click(within(item).getByRole("radio", { name: "Your answer" }));
  fireEvent.change(within(item).getByLabelText("Your answer to PR-0007"), { target: { value: "Three berths" } });
}

function draft(): string {
  return within(screen.getByRole("article", { name: "PR-0007", hidden: true })).getByLabelText<HTMLTextAreaElement>("Your answer to PR-0007").value;
}

describe("the Questions item modal (UE5 of ui-ergonomics)", () => {
  it("a plain click pushes the pair and shows one dialog: title, lozenge, no act, no References or Comments; the draft stays (M: the click navigates; the decision bar drawn)", async () => {
    await sheet();
    typeDraft();
    const link = openLink("PR-0007");
    expect(link.getAttribute("href")).toBe("#/alpha/inbox/PR-0007");
    const length = window.history.length;
    const click = createEvent.click(link, { button: 0 });
    fireEvent(link, click);
    expect(click.defaultPrevented).toBe(true);
    expect(window.location.hash).toBe("#/alpha/questions?proposal=PR-0007");
    expect(window.history.length).toBe(length + 1);
    const dialog = await modal();
    expect(screen.getAllByRole("dialog")).toEqual([dialog]);
    expect(dialog.getAttribute("aria-modal")).toBe("true");
    await waitFor(() => {
      expect(document.activeElement).toBe(within(dialog).getByRole("heading", { level: 2, name: "How many berths does the quay hold?" }));
    });
    expect(dialog.querySelector(".issue-view-meta .lozenge")?.textContent).toBe("Open");
    // Its body once read: the targets and the review's sections, as the Inbox pane draws them.
    await within(dialog).findByRole("heading", { name: "Provenance" });
    for (const act of [/^Accept/, /^Reject/, /^Stage/, /^Unstage/, /^Confirm/, /^Needs clarification/, /^Defer/]) {
      expect([act.source, within(dialog).queryAllByRole("button", { name: act })]).toEqual([act.source, []]);
    }
    expect(dialog.querySelector(".decision-bar")).toBeNull();
    expect(within(dialog).queryByRole("heading", { name: /^References/ })).toBeNull();
    expect(within(dialog).queryByRole("heading", { name: /^Comments/ })).toBeNull();
    expect(within(dialog).getByRole("link", { name: "Open in Inbox: PR-0007" }).getAttribute("href")).toBe("#/alpha/inbox/PR-0007");
    // The sheet stays mounted beneath, its draft kept.
    expect(draft()).toBe("Three berths");
  });

  it.each(["Escape", "Close", "Back"] as const)("%s closes it, the hash back, focus on the link, the draft kept", async (how) => {
    await sheet();
    typeDraft();
    fireEvent.click(openLink("PR-0007"));
    const dialog = await modal();
    if (how === "Escape") {
      fireEvent.keyDown(dialog, { key: "Escape" });
    } else if (how === "Close") {
      fireEvent.click(within(dialog).getByRole("button", { name: "Close" }));
    } else {
      act(() => {
        window.history.back();
      });
    }
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect(window.location.hash).toBe("#/alpha/questions");
    await waitFor(() => {
      expect(document.activeElement).toBe(openLink("PR-0007"));
    });
    expect(draft()).toBe("Three berths");
  });

  it("opens from the hash on load; its close replaces the hash, no entry added", async () => {
    await sheet(serving(), "#/alpha/questions?proposal=PR-0007");
    const dialog = await modal();
    const length = window.history.length;
    fireEvent.keyDown(dialog, { key: "Escape" });
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect([window.location.hash, window.history.length]).toEqual(["#/alpha/questions", length]);
    await waitFor(() => {
      expect(document.activeElement).toBe(openLink("PR-0007"));
    });
  });

  it.each([["metaKey"], ["ctrlKey"], ["shiftKey"]] as const)("a click with %s is the browser's: not prevented, no modal", async (modifier) => {
    await sheet();
    const link = openLink("PR-0007");
    // Whether the page prevented it, read past React's handler; then the test keeps jsdom from following it.
    let prevented: boolean | null = null;
    const follow = (event: Event) => {
      prevented = event.defaultPrevented;
      event.preventDefault();
    };
    document.addEventListener("click", follow);
    fireEvent(link, createEvent.click(link, { button: 0, [modifier]: true }));
    document.removeEventListener("click", follow);
    expect(prevented).toBe(false);
    expect(window.location.hash).toBe("#/alpha/questions");
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("an unknown ID says so", async () => {
    await sheet(serving(), "#/alpha/questions?proposal=PR-0999");
    const dialog = await screen.findByRole("dialog", { name: "PR-0999" });
    expect(await within(dialog).findByText("PR-0999: no proposal has this ID in this project.")).toBeTruthy();
  });

  it("a failed read shows the daemon's words and Retry; Retry reads again", async () => {
    const client = serving();
    client.getProposal.mockRejectedValueOnce(new ClientError({ status: 503, message: "spec index unavailable" }));
    await sheet(client, "#/alpha/questions?proposal=PR-0007");
    const dialog = await screen.findByRole("dialog", { name: "PR-0007" });
    expect(await within(dialog).findByText("spec index unavailable")).toBeTruthy();
    fireEvent.click(within(dialog).getByRole("button", { name: /^Retry/ }));
    expect(await screen.findByRole("dialog", { name: "How many berths does the quay hold?" })).toBeTruthy();
  });
});
