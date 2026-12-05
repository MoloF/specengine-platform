import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { ClientError } from "../api/client";
import type { Team } from "../api/types";
import { aboutOf } from "../app/sections";
import { switchLanguage } from "../i18n";
import { en } from "../i18n/en";
import { ru } from "../i18n/ru";
import { aProposal, aRoundItem, aRoundSheet } from "../test/builders";
import { renderApp } from "../test/render";
import { STAGED_AT, stubClient } from "../test/stubClient";
import { toastLink, toastOf, toastWords } from "../test/toasts";
import { enT, ruT } from "../test/text";

// UE9 of docs/features/ui-ergonomics.md "Acceptance criteria": where a hub's `allowed` lists
// `confirm`, Questions' about line says each staged item is confirmed here or on a terminal
// (`round.aboutHub`); elsewhere, a local daemon's page or a login without `confirm`, it says each is
// asked again on a terminal (`round.about`).

/** A hub's lead, as the hub mock's mira: `confirm` among the acts. */
const LEAD: Team = { login: "mira", name: "Mira Holt", allowed: ["stage", "accept", "clear", "group_clear", "confirm"] };

/** The same login less `confirm`: a hub's member. */
const MEMBER: Team = { login: "mira", name: "Mira Holt", allowed: ["stage", "accept", "clear"] };

function serving(team: Team | null) {
  const client = stubClient();
  client.state.round = aRoundSheet([aRoundItem({ id: "PR-0007" })]);
  if (team !== null) {
    client.getIdentity.mockResolvedValue({ login: team.login });
    client.getTeam.mockResolvedValue(team);
  }
  renderApp(client, "#/alpha/questions");
  return client;
}

function about(): string {
  return document.querySelector(".questions-view .view-about")?.textContent ?? "";
}

describe("Questions' about line (UE9 of ui-ergonomics)", () => {
  it("holds both keys in both catalogs, the hub's naming Confirm", () => {
    expect([typeof en.round.about, typeof en.round.aboutHub, typeof ru.round.about, typeof ru.round.aboutHub]).toEqual(["string", "string", "string", "string"]);
    expect(en.round.aboutHub).toContain("Confirm");
    expect(en.round.aboutHub).not.toContain("asked again");
  });

  it("on a hub whose `allowed` lists confirm: round.aboutHub, in English and in Russian", async () => {
    serving(LEAD);
    await screen.findByRole("article", { name: "PR-0007" });
    await waitFor(() => {
      expect(about()).toBe(enT("round.aboutHub", { about: aboutOf("questions", enT) }));
    });
    act(() => {
      switchLanguage("ru");
    });
    expect(about()).toBe(ruT("round.aboutHub", { about: aboutOf("questions", ruT) }));
  });

  it.each([
    ["a local daemon", null],
    ["a hub's member", MEMBER],
  ] as const)("on %s: round.about (M: the hub's line shown locally)", async (_case, team) => {
    const client = serving(team);
    await screen.findByRole("article", { name: "PR-0007" });
    await waitFor(() => {
      expect((team === null ? client.getIdentity : client.getTeam).mock.calls.length).toBeGreaterThan(0);
    });
    // The team's answer is in: the line stays the terminal's.
    await act(async () => {
      await new Promise((settle) => setTimeout(settle, 0));
    });
    expect(about()).toBe(enT("round.about", { about: aboutOf("questions", enT) }));
  });
});

// docs/features/ui-notifications.md "Acceptance criteria", NT1 and NT8 on the Questions screen: a
// Stage and a Confirm draw no line in the sheet, their outcome a toast outside the app's root; a
// refused Unstage an error toast, the stage left on its item.
describe("the sheet's outcomes as notifications (NT1, NT8)", () => {
  const APPROVE = { decision: "approve" as const, option: null, answer: null, canon: null, editorial: null, note: null, span_hash: null };

  it("a Stage and a Confirm leave no .decision-result and no success .round-stage-outcome; their words stand in toasts", async () => {
    const client = stubClient([aProposal({ id: "PR-0007", staged: APPROVE, staged_at: STAGED_AT, updated_at: STAGED_AT })]);
    client.state.round = aRoundSheet([aRoundItem({ id: "PR-0003", working_answer: "yes" }), aRoundItem({ id: "PR-0007", staged: APPROVE, staged_at: STAGED_AT, updated_at: STAGED_AT })]);
    client.getIdentity.mockResolvedValue({ login: LEAD.login });
    client.getTeam.mockResolvedValue(LEAD);
    client.getConfirm.mockImplementation((_project, id) => Promise.resolve({ id, question: `apply ${id}? [y/N]`, updated_at: STAGED_AT }));
    client.confirmProposal.mockImplementation((_project, id) => {
      client.state.round = { ...client.state.round, items: client.state.round.items.filter((item) => item.id !== id) };
      return Promise.resolve(aProposal({ id, status: "applied", applied_commit: "1a2b3c4" }));
    });
    renderApp(client, "#/alpha/questions");
    fireEvent.click(within(await screen.findByRole("article", { name: "PR-0003" })).getByRole("radio", { name: "Take the working answer" }));
    fireEvent.click(screen.getByRole("button", { name: "Stage 1 answer" }));
    await waitFor(() => {
      expect(toastWords()).toEqual([expect.stringMatching(/^Staged 1 answer\. Nothing is applied yet\./)]);
    });
    expect(document.querySelector(".decision-result, .round-stage-outcome")).toBeNull();
    fireEvent.click(await screen.findByRole("button", { name: "Confirm PR-0007" }));
    const dialog = await screen.findByRole("dialog", { name: "Confirm PR-0007" });
    const confirm = within(dialog).getByRole("button", { name: /^Confirm(ing)? PR-/ });
    await waitFor(() => {
      expect(confirm.getAttribute("aria-disabled")).toBe("false");
    });
    fireEvent.click(confirm);
    const toast = await waitFor(() => toastOf("Confirmed PR-0007: applied as commit 1a2b3c4, in this hub's checkout; this click pushes nothing."));
    expect(toast.closest("main, .round")).toBeNull();
    expect(toastLink(toast)).toBe("#/alpha/inbox/PR-0007");
    expect(document.querySelector(".decision-result, .round-stage-outcome")).toBeNull();
  });

  it("a refused Unstage is an error toast in the daemon's words, the stage left on its item (M: keep it inline)", async () => {
    const client = stubClient([aProposal({ id: "PR-0007", staged: APPROVE, staged_at: STAGED_AT, updated_at: STAGED_AT })]);
    client.state.round = aRoundSheet([aRoundItem({ id: "PR-0007", staged: APPROVE, staged_at: STAGED_AT, updated_at: STAGED_AT })]);
    const message = "`PR-0007` is approved, not open: nothing changed";
    client.unstageDecision.mockRejectedValueOnce(new ClientError({ status: 409, message }));
    renderApp(client, "#/alpha/questions");
    const item = await screen.findByRole("article", { name: "PR-0007" });
    fireEvent.click(within(await within(item).findByRole("region", { name: "Staged decision" })).getByRole("button", { name: "Unstage PR-0007" }));
    const toast = await waitFor(() => toastOf(`The daemon refused to unstage PR-0007; nothing changed. ${message}`));
    expect(toast.classList.contains("toast-error")).toBe(true);
    expect(within(item).queryByRole("alert")).toBeNull();
    expect(within(item).getByRole("region", { name: "Staged decision" })).toBeTruthy();
  });
});
