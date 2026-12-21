import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { ClientError } from "../api/client";
import { KNOWN_CHECK_VERDICTS, type AssumesRow, type CheckReport, type DriftRow, type HealthReport, type Proposal, type TestedRow, type UnboundRow } from "../api/types";
import { App } from "../app/App";
import { docPageHash, sectionHash } from "../app/routes";
import { switchLanguage } from "../i18n";
import { ru } from "../i18n/ru";
import { queueOrder } from "../inbox/order";
import {
  aCheckFinding,
  aCheckReport,
  aCodeRow,
  aDirection,
  aDriftIn,
  aDriftRow,
  aHealthReport,
  aLink,
  anAmendment,
  anAssumedNode,
  anAssumedProposal,
  anAssumesRow,
  anOrphan,
  anOrphans,
  anUnboundMarker,
  anUnboundRow,
  aProposal,
  aTestedRow,
  aWorkspace,
  aWorkspaces,
  entryOf,
  measuredAssumes,
  measuredDrift,
  measuredUnbound,
} from "../test/builders";
import { callsOf } from "../test/homeStub";
import { renderApp } from "../test/render";
import { argsOf, stubClient } from "../test/stubClient";
import { ruT } from "../test/text";

// docs/features/ui-health.md on a stub client: AC-01 (what the route reads), AC-02 (absent keys
// show nothing), AC-03 (verdicts), AC-04 (nothing measured is never 0), AC-05 (the queue's first
// five), AC-06 (groups, text verbatim, hostile text), AC-07 (links), AC-08 (debt, stale,
// budgets), AC-09 (reads and states per region), AC-10 (keyboard). docs/features/health-left.md:
// AC-U3 and AC-U4 (row 3, the unapplied amendments, its three states), AC-U5 (what entering and
// Check again read), AC-U7 (rows 4 to 6; kind-amendment's AC-U2 tests replaced).
// docs/features/health-code-ui.md: UI-1 (rows 4 and 5, four states apart each), UI-6 (Show all
// hands the focus on; an item's ID to its inbox card, a node's to the tree). health-ui-follow-up:
// UI-7 (a measured row without counts or rows in fixed neutral words). docs/features/health-drift-ui.md:
// UI-2 (row 6, drift, its states as rows 4 and 5's, its rows and test evidence; M7: never a 0 for a
// row not measured), UI-3 (the daemon's order, every word through labels.ts).
// docs/features/ui-drift-evidence.md: UI-5 (row 6's lines drawn by the drift card's row component,
// with the six fields health-drift-ui left out; M5: Health keeping the short line).

const LF = String.fromCharCode(10);

/** Markup an author pasted; shown as text (assembled so no source line spells a dialog call). */
const HOSTILE = "<img src=x onerror=" + ["al", "ert(1)>"].join("");

/** The third known verdict: a check outcome, labelled "Fails the check". */
const FAILS = KNOWN_CHECK_VERDICTS[2];

const QUEUE: Proposal[] = [
  aProposal({ id: "PR-1", severity: "low", summary: "Low and old", created_at: "2026-10-01T08:00:00Z" }),
  aProposal({ id: "PR-2", severity: "high", summary: "High", created_at: "2026-10-03T09:30:00Z" }),
  aProposal({ id: "PR-3", severity: "normal", summary: "Normal", created_at: "2026-10-02T10:00:00Z" }),
  aProposal({ id: "PR-4", severity: null, summary: "No severity", created_at: "2026-09-30T10:00:00Z" }),
  aProposal({ id: "PR-5", severity: "urgent", summary: "Unknown severity", created_at: "2026-09-29T10:00:00Z" }),
  aProposal({ id: "PR-6", severity: "high", summary: "High and older", created_at: "2026-10-02T09:30:00Z" }),
  aProposal({ id: "PR-7", severity: "normal", summary: "Normal and newer", created_at: "2026-10-04T10:00:00Z" }),
];

/** A report holding one of each case: a budget, an error with debt, a warning, a fix, an unlinked path. */
const REPORT: CheckReport = aCheckReport({
  mode: "observe",
  verdict: "observed",
  counts: { documents: 41, errors: 2, warnings: 1, debt: 1, expired: 0, stale: 1, worst_w_bytes: 61234 },
  findings: [
    aCheckFinding({ code: "budget", path: "docs/canon/tides.md", line: 1, subject: "canon", message: "12950 bytes, over the canon cap of 12288: move detail down a tier; caps are never raised" }),
    aCheckFinding({ code: "ref-dangling", path: "docs/spec/berths/mooring.md", line: 12, subject: "RULE-TIDE-GATE", message: "dangling" }),
    aCheckFinding({
      code: "id-width",
      severity: "warning",
      path: "docs/spec/cranes.md",
      line: 3,
      subject: "CR-7",
      message: "too narrow",
      debt: { reason: "legacy import", expires: "2026-12-31", expired: false },
    }),
    aCheckFinding({ code: "generator-path", severity: "warning", path: "specengine.toml", line: 22, subject: "docs/index.md", message: "outside the roots" }),
    aCheckFinding({ code: "homoglyph", path: "docs/spec/api.md", line: 7, subject: "POL-X", message: "mixed", fix: { span: { start: 1, end: 6 }, text: "POL-X" } }),
  ],
  stale: [{ code: "file-name", path: "docs/spec/harbor.md", subject: "", reason: "legacy import", expires: "2026-12-31", line: 7 }],
});

function healthClient(report: CheckReport = REPORT, proposals: Proposal[] = QUEUE) {
  const client = stubClient(proposals);
  client.getCheck.mockImplementation(() => Promise.resolve(structuredClone(report)));
  return client;
}

function region(name: string): HTMLElement {
  return screen.getByRole("region", { name });
}

/** The four regions render together once their chunk has loaded (HealthView loads it lazily). */
async function regionsShown() {
  await screen.findByRole("heading", { level: 1, name: "Health" });
  await screen.findByRole("region", { name: "Debt and budgets" });
}

function view(): HTMLElement {
  const found = document.querySelector<HTMLElement>(".health-view");
  if (found === null) {
    throw new Error("no Health view");
  }
  return found;
}

async function openHealth(client = healthClient(), hash = "#/alpha/health") {
  renderApp(client, hash);
  await screen.findByRole("heading", { level: 1, name: "Health" });
  await waitFor(() => {
    expect(document.querySelectorAll('.health-region[aria-busy="false"]')).toHaveLength(4);
  });
  return client;
}

function rows(): HTMLElement[] {
  return Array.from(region("Findings").querySelectorAll<HTMLElement>("[data-finding]"));
}

function row(path: string): HTMLElement {
  const found = rows().find((item) => item.querySelector(".finding-place")?.textContent.startsWith(`${path}:`) === true);
  if (found === undefined) {
    throw new Error(`no row for ${path}`);
  }
  return found;
}

async function focused(element: HTMLElement) {
  await waitFor(() => {
    expect(document.activeElement).toBe(element);
  });
}

/** Runs the tasks jsdom queued: a hashchange, a late answer. */
async function settle() {
  await act(async () => {
    await new Promise((resolve) => setTimeout(resolve, 0));
  });
}

describe("what the route reads (AC-01; its counting stub adds getHealth, AC-U5 and AC-U7 of health-left)", () => {
  it("#/alpha/health: one getCheck, one getInbox and one getHealth, nothing else but the shell's projects, identity and workspaces", async () => {
    const client = await openHealth();
    await settle();
    // The shell's one identity read: a local page's `{login: null}`, so no sync read follows (docs/features/hub-git.md "Status and the screen").
    // The nav's Mentions badge reads the mentions once, in its own chunk (docs/features/comments.md "UI").
    await waitFor(() => {
      expect(callsOf(client)).toEqual({ getProjects: 1, getIdentity: 1, getWorkspaces: 1, getCheck: 1, getInbox: 1, getHealth: 1, getMentions: 1 });
    });
    expect(client.getCheck).toHaveBeenCalledWith("alpha");
    expect(argsOf(client.getInbox)).toContainEqual(["alpha"]);
    // A walk, as the check: no AbortSignal is handed over.
    expect(client.getHealth.mock.calls).toEqual([["alpha"]]);
  });

  it("#/alpha, the home: no getCheck, no getHealth", async () => {
    const client = healthClient();
    renderApp(client, "#/alpha");
    await screen.findByRole("heading", { level: 1, name: "Overview" });
    await waitFor(() => {
      expect(document.querySelectorAll('.department-overview[aria-busy="false"]')).toHaveLength(1);
    });
    await settle();
    expect(client.getCheck).not.toHaveBeenCalled();
    expect(client.getHealth).not.toHaveBeenCalled();
  });

  it("an HttpClient-like refusal (not served) says Not built yet, no Retry, no alert", async () => {
    const client = healthClient();
    client.getCheck.mockRejectedValue(new ClientError({ status: 501, message: "Not served by the daemon yet: GET /api/projects/alpha/check" }, { notServed: true }));
    renderApp(client, "#/alpha/health");
    await screen.findAllByText("Not built yet: the daemon has no endpoint for this read");
    expect(within(region("Check")).queryByRole("button", { name: /^Retry/ })).toBeNull();
    expect(screen.queryAllByRole("alert").filter((alert) => alert.textContent.includes("Not served"))).toEqual([]);
  });
});

describe("absent keys and the verdict (AC-02, AC-03)", () => {
  it("shows no debt and no fix for a finding without them", async () => {
    await openHealth(healthClient(aCheckReport({ verdict: "observed", findings: [aCheckFinding({ code: "ref-dangling", path: "docs/a.md" })] })));
    const only = rows()[0];
    expect(only?.querySelector(".finding-debt")).toBeNull();
    expect(only?.querySelector(".finding-fix")).toBeNull();
    expect(only?.textContent).not.toMatch(/undefined|null|debt|Fix/i);
  });

  it("shows a debt and a fix where they are", async () => {
    await openHealth();
    expect(row("docs/spec/cranes.md").querySelector(".finding-debt")?.textContent).toBe("In debt until 2026-12-31: legacy import");
    expect(row("docs/spec/api.md").querySelector(".finding-fix-text")?.textContent).toBe("POL-X");
  });

  it.each([
    ["clean", "Clean"],
    ["observed", "Passes with findings"],
    [FAILS, "Fails the check"],
    ["cannot-check", "Could not check"],
  ])("labels the verdict %s as %s in a lozenge, with an icon, never its raw text (DB1 of design-sweep-b)", async (verdict, label) => {
    await openHealth(healthClient(aCheckReport({ verdict })));
    const lozenge = region("Check").querySelector(".check-verdict .lozenge");
    expect(lozenge?.querySelector(".lozenge-label")?.textContent).toBe(label);
    expect(lozenge?.querySelector("svg")).not.toBeNull();
    expect(region("Check").querySelector(".check-verdict .badge")).toBeNull();
    expect(region("Check").querySelector(".check-verdict")?.textContent).toBe(`Verdict: ${label}`);
    expect(view().textContent).not.toMatch(/block/i);
  });

  it("draws cannot-check as discovery, clean as success, never the one as the other (DB1 of design-sweep-b)", async () => {
    await openHealth(healthClient(aCheckReport({ verdict: "cannot-check", cannot_check: [{ path: "docs", message: "x" }] })));
    const appearance = region("Check").querySelector(".check-verdict .lozenge")?.getAttribute("data-appearance");
    expect(appearance).toBe("discovery");
    cleanup();
    await openHealth(healthClient(aCheckReport({ verdict: "clean" })));
    expect(region("Check").querySelector(".check-verdict .lozenge")?.getAttribute("data-appearance")).toBe("success");
  });

  it("shows another verdict raw in a neutral lozenge under lang=en, and another mode in a neutral badge", async () => {
    await openHealth(healthClient(aCheckReport({ verdict: "weird", mode: "strict" })));
    const lozenge = region("Check").querySelector(".check-verdict .lozenge");
    expect([lozenge?.getAttribute("data-appearance"), lozenge?.querySelector(".lozenge-label")?.textContent, lozenge?.querySelector(".lozenge-label")?.getAttribute("lang")]).toEqual(["neutral", "weird", "en"]);
    const badges = Array.from(region("Check").querySelectorAll(".badge"), (badge) => [badge.querySelector(".badge-label")?.textContent, badge.getAttribute("data-tone")]);
    expect(badges).toEqual([["strict", "check-unknown"]]);
  });

  it("makes Check again a Button that keeps aria-disabled (DB1 of design-sweep-b)", async () => {
    await openHealth();
    const again = within(region("Check")).getByRole("button", { name: "Check again" });
    expect([again.className, again.getAttribute("type"), again.getAttribute("aria-disabled")]).toEqual(["button", "button", "false"]);
    expect(again.querySelector("svg")).not.toBeNull();
  });
});

/** The check's counts, from their PropertyList: each row's label and value. */
function countRows(): [string | null, string | null][] {
  const list = within(region("Check")).getByRole("region", { name: "Counts" });
  return Array.from(list.querySelectorAll(".property-row"), (row) => [row.querySelector(".property-label")?.textContent ?? null, row.querySelector(".property-value")?.textContent ?? null]);
}

describe("nothing measured is never 0 (AC-04)", () => {
  it("cannot-check: W not measured, no 0 B, the causes verbatim", async () => {
    const report = aCheckReport({
      verdict: "cannot-check",
      counts: { worst_w_bytes: 0, documents: 0 },
      cannot_check: [
        { path: "", message: "today `x` is not a YYYY-MM-DD date" },
        { path: "docs/spec/locks", message: "directory cannot be listed; its files are unchecked" },
      ],
    });
    await openHealth(healthClient(report));
    const check = region("Check");
    expect(check.textContent).not.toContain("0 B");
    expect(check.querySelector(".check-worst-w")?.textContent).toBe("Not measured");
    // As the CLI prints a cause: `.` for no path (core check/report.rs `shown`).
    expect(Array.from(check.querySelectorAll(".check-causes li"), (item) => item.textContent)).toEqual([
      ".: today `x` is not a YYYY-MM-DD date",
      "docs/spec/locks: directory cannot be listed; its files are unchecked",
    ]);
  });

  it("shows W in bytes as the report gives it, and only the counts the report holds", async () => {
    await openHealth();
    const check = region("Check");
    expect(check.querySelector(".check-worst-w")?.textContent).toBe("61234 B");
    // A PropertyList labelled Counts, one row a count, in the report's order (DB1 of design-sweep-b).
    expect(check.querySelector("dl.check-counts")).toBeNull();
    expect(countRows().map(([label]) => label)).toEqual(["Documents", "Errors", "Warnings", "In debt", "Expired debt", "Stale debt entries"]);
    expect(check.textContent).not.toMatch(/Introduced|New debt/);
  });

  it("shows introduced and new debt only when present", async () => {
    await openHealth(healthClient(aCheckReport({ counts: { introduced: 2, new_debt: 0 } })));
    expect(countRows()).toContainEqual(["Introduced", "2"]);
    expect(countRows()).toContainEqual(["New debt", "0"]);
  });

  it("holds no digit in the value of task W, nor in row 6's while the code layer is off (narrowed from rows 4 to 6 by UI-1 of health-code-ui; row 6 drawn by UI-2 of health-drift-ui)", async () => {
    await openHealth();
    const drift = region("What is left").querySelector<HTMLElement>('[data-row="drift"]');
    const values = Array.from(drift?.querySelectorAll(".health-value") ?? [], (cell) => cell.textContent);
    expect(values).toEqual(["Not measured"]);
    expect(drift?.querySelector(".health-code-off")?.textContent).toBe("Not measured: Code layer off");
    expect(region("What is left").textContent).not.toMatch(/Not measured yet|Phase 3/);
    expect(region("Check").querySelector(".check-task-w")?.textContent).toBe("Not measured yet (the bundles log)");
    for (const text of [...values, region("Check").querySelector(".check-task-w")?.textContent ?? "0"]) {
      expect(text).not.toMatch(/\d/);
    }
  });
});

describe("what is left (AC-05)", () => {
  it("heads the queue as the queue, whatever its proposals' states", async () => {
    await openHealth();
    expect(Array.from(region("What is left").querySelectorAll("h3"), (heading) => heading.textContent)).toEqual([
      "Proposals in the queue",
      "Unapplied amendments",
      "Code assuming a decision",
      "Unbound nodes",
      "Drift",
      // Row 8 after Drift, before the Budgets pointer (docs/features/usage-orphans.md "Acceptance criteria", UO11).
      "Orphan documents",
    ]);
    expect(region("What is left").querySelector('[data-row="orphans"] + .health-pointer')).not.toBeNull();
  });

  it("lists the queue's first five in the Inbox's order, linked, times as stored; severity counts sum to the queue", async () => {
    await openHealth();
    const left = region("What is left");
    const expected = queueOrder(QUEUE.map((proposal) => entryOf(proposal))).slice(0, 5);
    const links = Array.from(left.querySelectorAll<HTMLAnchorElement>(".health-left-link"));
    expect(links.map((link) => link.getAttribute("href"))).toEqual(expected.map((entry) => sectionHash("alpha", "inbox", entry.id)));
    expect(Array.from(left.querySelectorAll(".health-left-row time"), (time) => time.textContent)).toEqual(expected.map((entry) => entry.created_at));
    const counts = Array.from(left.querySelectorAll(".health-tally-count"), (count) => Number(count.textContent));
    expect(counts.reduce((total, count) => total + count, 0)).toBe(QUEUE.length);
    expect(left.querySelector(".health-left-total")?.textContent).toBe("7 proposals in the queue");
  });

  it("says when the queue is clear", async () => {
    await openHealth(healthClient(REPORT, []));
    expect(within(region("What is left")).getByText("No proposal waits for your decision.")).toBeTruthy();
  });
});

describe("unapplied amendments, row 3 (AC-U3, AC-U4 of health-left; replacing AC-U2 of kind-amendment)", () => {
  /** Two open amendments in the queue, as the daemon lists them: proposals, row 1's, never row 3's. */
  const QUEUED = ["docs/features/surge.md", "docs/features/swell.md"].map((path, at) =>
    aProposal({
      id: `PR-${String(8 + at)}`,
      kind: "amendment",
      severity: null,
      summary: null,
      rationale: `Amends the high-water rule: ${path}`,
      target_id: path,
      target_path: path,
      target_ids: [path],
      new_text: ["---", "class: spec", "links:", "  amends: [RULE-HIGH-WATER]", "---", ""].join(LF),
      created_at: `2026-10-0${String(5 + at)}T10:00:00Z`,
    }),
  );

  /** Two live amendments as the daemon sends them; listed out of byte order, so a sort here would show. */
  const LISTED = [
    anAmendment({
      path: "docs/spec/zz-last.md",
      id: "DEC-0014",
      title: "Quay lights stay amber",
      class: "decision",
      status: "accepted",
      links: [
        aLink({
          type: "amends",
          written: "RULE-QUAY-LIGHTS",
          name: null,
          state: "dangling",
          path: "docs/spec/zz-last.md",
          line: 8,
          reason: "`RULE-QUAY-LIGHTS` resolves to no ID and no alias",
        }),
      ],
    }),
    anAmendment({
      path: "docs/features/aa-first.md",
      id: null,
      title: null,
      class: null,
      status: "in-flight",
      links: [
        aLink({ type: "amends", written: "rule-alias", name: "R-1", path: "docs/features/aa-first.md", line: 5 }),
        aLink({ type: "amends", written: "other:R-9", name: null, state: "parked", path: "docs/features/aa-first.md", line: 6, reason: `  kept${LF}  verbatim  ` }),
      ],
    }),
  ];

  function healthOf(report: HealthReport, proposals: Proposal[] = QUEUE) {
    const client = healthClient(REPORT, proposals);
    client.getHealth.mockImplementation(() => Promise.resolve(structuredClone(report)));
    return client;
  }

  /** Row 3's part of What is left. */
  function part(): HTMLElement {
    const found = region("What is left").querySelector<HTMLElement>('[data-row="amendments"]');
    if (found === null) {
      throw new Error("no Unapplied amendments part");
    }
    return found;
  }

  function amendmentRows(): HTMLElement[] {
    return Array.from(part().querySelectorAll<HTMLElement>("[data-amendment]"));
  }

  function only<T>(items: readonly T[], at: number): T {
    const item = items[at];
    if (item === undefined) {
      throw new Error(`no item ${String(at)}`);
    }
    return item;
  }

  it("measured: the row count in .health-value, over the documents; rows in the daemon's order, never sorted here", async () => {
    await openHealth(healthOf(aHealthReport(LISTED, { documents: 41 })));
    expect(part().querySelector(".health-value")?.textContent).toBe("2");
    expect(part().querySelector(".health-value")?.classList.contains("health-measured")).toBe(true);
    expect(part().querySelector(".health-left-total")?.textContent).toBe("2 unapplied amendments over 41 documents");
    expect(amendmentRows().map((row) => row.dataset.amendment)).toEqual(["docs/spec/zz-last.md", "docs/features/aa-first.md"]);
  });

  it("links each path to its node in the tree; title, ID, class and status raw, an absent one not shown", async () => {
    await openHealth(healthOf(aHealthReport(LISTED)));
    const [decision, draft] = [only(amendmentRows(), 0), only(amendmentRows(), 1)];
    const path = decision.querySelector(".health-amendment-path");
    expect([path?.textContent, path?.getAttribute("href")]).toEqual(["docs/spec/zz-last.md", docPageHash("alpha", "docs/spec/zz-last.md")]);
    expect(decision.querySelector(".health-amendment-title")?.textContent).toBe("Quay lights stay amber");
    const facts = (row: HTMLElement) => Array.from(row.querySelectorAll(".health-amendment-facts .fact"), (fact) => [fact.querySelector("dt")?.textContent, fact.querySelector("dd")?.textContent]);
    expect(facts(decision)).toEqual([
      ["ID", "DEC-0014"],
      ["Class", "decision"],
      ["Status", "accepted"],
    ]);
    expect(draft.querySelector(".health-amendment-path")?.getAttribute("href")).toBe(docPageHash("alpha", "docs/features/aa-first.md"));
    expect(draft.querySelector(".health-amendment-title")).toBeNull();
    expect(facts(draft)).toEqual([["Status", "in-flight"]]);
    expect(part().textContent).not.toMatch(/null|undefined/);
  });

  it("per link: a resolved name linked in the tree, else the written form as text; the state's label and icon; the reason verbatim", async () => {
    await openHealth(healthOf(aHealthReport(LISTED)));
    const links = (row: HTMLElement) => Array.from(row.querySelectorAll<HTMLElement>(".health-amendment-link"));
    const [dangling] = links(only(amendmentRows(), 0));
    expect(dangling?.querySelector("a")).toBeNull();
    expect(dangling?.querySelector(".kind-tag")?.textContent).toBe("amends");
    expect(dangling?.querySelector(".link-name")?.textContent).toBe("RULE-QUAY-LIGHTS");
    expect(dangling?.querySelector(".badge")?.getAttribute("data-tone")).toBe("link-dangling");
    expect(dangling?.querySelector(".badge-label")?.textContent).toBe("Dangling");
    expect(dangling?.querySelector(".badge svg")).not.toBeNull();
    expect(dangling?.querySelector(".link-row-meta")?.textContent).toBe("docs/spec/zz-last.md:8");
    expect(dangling?.querySelector(".link-reason")?.textContent).toBe("`RULE-QUAY-LIGHTS` resolves to no ID and no alias");
    const [resolved, unknown] = links(only(amendmentRows(), 1));
    const name = resolved?.querySelector("a.link-name");
    expect([name?.textContent, name?.getAttribute("href")]).toEqual(["R-1", docPageHash("alpha", "R-1")]);
    expect(resolved?.querySelector(".badge-label")?.textContent).toBe("Resolved");
    expect(resolved?.querySelector(".link-row-meta")?.textContent).toBe("docs/features/aa-first.md:5as rule-alias");
    expect(resolved?.querySelector(".link-reason")).toBeNull();
    expect(unknown?.querySelector("a")).toBeNull();
    expect(unknown?.querySelector(".link-name")?.textContent).toBe("other:R-9");
    expect([unknown?.querySelector(".badge")?.getAttribute("data-tone"), unknown?.querySelector(".badge-label")?.textContent]).toEqual(["link-unknown", "parked"]);
    expect(unknown?.querySelector(".link-reason")?.textContent).toBe(`  kept${LF}  verbatim  `);
  });

  it("lists the daemon's notes on the read verbatim", async () => {
    const note = "docs/spec/locks/lock-c.md:4: frontmatter-yaml: mapping values are not allowed here; not judged";
    await openHealth(healthOf(aHealthReport([], { notes: [note] })));
    expect(within(part()).getByRole("list", { name: "Notes from the daemon on the unapplied amendments" }).textContent).toBe(note);
  });

  it("zero: its own text, naming the rule, over the documents; never nothing left, never a 0", async () => {
    await openHealth(healthOf(aHealthReport([], { documents: 41 })));
    expect(part().querySelector(".health-amendments-none")?.textContent).toBe("None: no live document of this tree declares an amends link.");
    expect(part().querySelector(".health-amendments-scope")?.textContent).toBe("Measured over 41 documents.");
    expect(part().querySelector(".health-value")?.textContent).toBe("None");
    // Measured, so drawn as a measured value, never as row 6's "Not measured" (its code layer off).
    expect(part().querySelector(".health-value")?.classList.contains("health-measured")).toBe(true);
    expect(Array.from(region("What is left").querySelectorAll('[data-row="drift"] .health-value'), (cell) => cell.classList.contains("health-measured"))).toEqual([false]);
    expect(part().textContent).not.toMatch(/nothing left|\b0\b/i);
    expect(amendmentRows()).toHaveLength(0);
    // A measured zero is a measurement, never an empty state (ADR-0047; DB1 of design-sweep-b).
    expect(region("What is left").querySelector(".empty-state-box")).toBeNull();
  });

  it("counts from the health read alone: amendments waiting in the queue are proposals, row 1's, never row 3's", async () => {
    await openHealth(healthOf(aHealthReport([], { documents: 1 }), [...QUEUE, ...QUEUED]));
    expect(region("What is left").querySelector(".health-left-total")?.textContent).toBe("9 proposals in the queue");
    expect(part().querySelector(".health-amendments-none")).not.toBeNull();
    expect(part().querySelector(".health-amendments-scope")?.textContent).toBe("Measured over 1 document.");
    cleanup();
    await openHealth(healthOf(aHealthReport(LISTED.slice(0, 1), { documents: 1 }), [...QUEUE, ...QUEUED]));
    expect(part().querySelector(".health-left-total")?.textContent).toBe("1 unapplied amendment over 1 document");
  });

  it("over ten: the first ten rendered, the rest not until Show all <n>, which hands the focus to the eleventh; nothing read", async () => {
    const many = Array.from({ length: 12 }, (_, index) => anAmendment({ path: `docs/features/a${String(index).padStart(2, "0")}.md` }));
    const client = await openHealth(healthOf(aHealthReport(many)));
    expect(amendmentRows()).toHaveLength(10);
    expect(amendmentRows().map((row) => row.dataset.amendment)).toEqual(many.slice(0, 10).map((amendment) => amendment.path));
    expect(part().querySelector(".health-amendments-scope")?.textContent).toBe("The first 10 of 12, by path.");
    fireEvent.click(within(part()).getByRole("button", { name: "Show all 12" }));
    expect(amendmentRows().map((row) => row.dataset.amendment)).toEqual(many.map((amendment) => amendment.path));
    await focused(only(amendmentRows(), 10).querySelector<HTMLElement>(".health-amendment-path") as HTMLElement);
    expect(within(part()).queryByRole("button", { name: /^Show all/ })).toBeNull();
    await settle();
    expect(client.getHealth).toHaveBeenCalledTimes(1);
  });

  it("ten exactly: all ten, no Show all", async () => {
    const ten = Array.from({ length: 10 }, (_, index) => anAmendment({ path: `docs/features/b${String(index)}.md` }));
    await openHealth(healthOf(aHealthReport(ten)));
    expect(amendmentRows()).toHaveLength(10);
    expect(within(part()).queryByRole("button", { name: /^Show all/ })).toBeNull();
  });

  it("loading: a busy skeleton and no digit, the queue part answered beside it", async () => {
    const client = healthClient();
    client.getHealth.mockImplementation(() => new Promise(() => undefined));
    renderApp(client, "#/alpha/health");
    await regionsShown();
    await waitFor(() => {
      expect(region("What is left").querySelector(".health-left-total")?.textContent).toBe("7 proposals in the queue");
    });
    expect(part().getAttribute("aria-busy")).toBe("true");
    expect(region("What is left").getAttribute("aria-busy")).toBe("true");
    expect(within(part()).getByRole("status").getAttribute("aria-busy")).toBe("true");
    expect(part().querySelector(".health-value")).toBeNull();
    expect(part().textContent).not.toMatch(/\d/);
  });

  it.each([
    ["a 503 (the walk incomplete)", 503, "spec: the walk is incomplete: the directory `docs/spec/locks` cannot be listed: unapplied amendments not measured"],
    ["an older daemon's 404", 404, "no route GET /api/projects/alpha/health: this daemon serves projects, inbox, proposals, tree, nodes, search, bundle, graph, check"],
    ["no response (status 0)", 0, "GET /api/projects/alpha/health: no response from the daemon (Failed to fetch)"],
  ])("%s: the message verbatim, no digit in a value; Retry reads getHealth alone, once; the queue and the other regions stand", async (_name, status, message) => {
    const client = healthClient();
    client.getHealth.mockRejectedValueOnce(new ClientError({ status, message }));
    renderApp(client, "#/alpha/health");
    await regionsShown();
    const alert = await within(part()).findByRole("alert");
    expect(alert.textContent).toBe(`The unapplied amendments could not be read${message}`);
    expect(part().getAttribute("aria-busy")).toBe("false");
    expect(part().querySelector(".health-value")).toBeNull();
    for (const value of Array.from(region("What is left").querySelectorAll(".health-value"), (cell) => cell.textContent)) {
      expect(value).not.toMatch(/\d/);
    }
    await waitFor(() => {
      expect(region("What is left").querySelector(".health-left-total")?.textContent).toBe("7 proposals in the queue");
    });
    expect(region("Check").querySelector(".check-verdict")).not.toBeNull();
    expect(rows().length).toBeGreaterThan(0);
    const retry = within(part()).getByRole("button", { name: "Retry" });
    retry.focus();
    fireEvent.click(retry);
    await waitFor(() => {
      expect(part().querySelector(".health-amendments-none")).not.toBeNull();
    });
    await focused(within(part()).getByRole("heading", { level: 3, name: "Unapplied amendments" }));
    await settle();
    expect(client.getHealth).toHaveBeenCalledTimes(2);
    expect(client.getInbox).toHaveBeenCalledTimes(1);
    expect(client.getCheck).toHaveBeenCalledTimes(1);
  });

  it("a failing queue leaves the amendments standing, its Retry reading the inbox alone", async () => {
    const client = healthOf(aHealthReport(LISTED));
    client.getInbox.mockRejectedValueOnce(new ClientError({ status: 503, message: "inbox locked" }));
    renderApp(client, "#/alpha/health");
    await regionsShown();
    await within(region("What is left")).findByText("inbox locked");
    await waitFor(() => {
      expect(amendmentRows()).toHaveLength(2);
    });
    fireEvent.click(within(region("What is left")).getByRole("button", { name: "Retry" }));
    await waitFor(() => {
      expect(region("What is left").querySelector(".health-left-total")?.textContent).toBe("7 proposals in the queue");
    });
    expect(client.getHealth).toHaveBeenCalledTimes(1);
  });

  it("a part that fails to render leaves the queue standing: each read its own boundary", async () => {
    const client = healthOf({ documents: 3, amendments: null, notes: [] } as unknown as HealthReport);
    const caught = vi.fn();
    window.history.replaceState(null, "", "/#/alpha/health");
    render(<App client={client} scenario={null} />, { onCaughtError: caught });
    await regionsShown();
    expect(await within(part()).findByText(/The unapplied amendments could not be shown/)).toBeTruthy();
    await waitFor(() => {
      expect(region("What is left").querySelector(".health-left-total")?.textContent).toBe("7 proposals in the queue");
    });
    expect(within(region("What is left")).getByRole("heading", { level: 3, name: "Drift" })).toBeTruthy();
    expect(caught).toHaveBeenCalled();
  });
});

describe("rows 4 and 5: code assuming a decision, unbound nodes (UI-1, UI-6 of health-code-ui)", () => {
  const ESC = String.fromCharCode(0x1b);
  const RLO = String.fromCodePoint(0x202e);

  /** Row 4's lines, one per state, in no order the UI could sort them into: by ID, place or state. */
  const ASSUMES: AssumesRow[] = [
    // A reopened item keeps its choice in JSON; the tail prints a choice for a decided state alone.
    anAssumesRow({ id: "PR-0041", state: "pending", path: "src/zz.rs", line: 17, column: 4, proposal: anAssumedProposal({ choice: { option: 0 } }) }),
    anAssumesRow({
      id: "PR-0019",
      state: "as_assumed",
      path: "src/aa.rs",
      line: 8,
      relation: "implements",
      proposal: anAssumedProposal({ kind: "question", status: "applied", choice: { working_answer: true }, record_id: "DEC-0012", record_path: "docs/decisions/DEC-0012.md" }),
    }),
    anAssumesRow({ id: "PR-0023", state: "otherwise", path: "data/berths.ron", line: 6, column: 17, relation: "configures", proposal: anAssumedProposal({ status: "approved", choice: { answer: "No" } }) }),
    anAssumesRow({ id: "PR-0012", state: "applied", path: "src/mm.rs", proposal: anAssumedProposal({ kind: "update", status: "applied" }) }),
    anAssumesRow({ id: "PR-0027", state: "rejected", path: `src/pi${ESC}lot.rs`, proposal: anAssumedProposal({ status: "rejected", reason: `Not a discrepancy:${LF}keep${RLO} it` }) }),
    anAssumesRow({ id: "PR-7", state: "unknown", path: "src/crew.rs", relation: "implements", proposal: null }),
    anAssumesRow({
      id: "MEC-OLD",
      state: "archived",
      path: "src/berths.rs",
      proposal: null,
      node: anAssumedNode({ id: "MEC-OLD-QUAYS", path: "docs/spec/archive/old.md", line: 1, status: "superseded-by MEC-NEW", successor: "MEC-NEW" }),
    }),
    anAssumesRow({
      id: "RULE-BERTH",
      state: "in_question",
      path: "data/berths.ron",
      proposal: null,
      node: anAssumedNode({ id: "RULE-BERTH-DRAFT", path: "docs/spec/berths.md", line: 12, status: "draft", proposals: ["PR-0042", "PR-0044"] }),
    }),
  ];

  /** Row 5's nodes in no sorted order: a marker of each reason, a hostile and a non-Latin title, a node no marker names. */
  const UNBOUND: UnboundRow[] = [
    anUnboundRow({
      id: "RULE-ZED",
      kind: "rule",
      title: HOSTILE,
      path: "docs/spec/zz.md",
      line: 40,
      rules: [1, 2],
      mentions: 2,
      markers: [
        anUnboundMarker({ path: "src/zz.rs", line: 4, column: 8, relation: "implements", id_state: "homoglyph", binding: "item", reason: "homoglyph" }),
        anUnboundMarker({ path: `src/z${ESC}z.rs`, line: 9, column: 4, relation: "implements", id_state: "resolved", binding: "unanchored", reason: "unanchored" }),
      ],
    }),
    anUnboundRow({
      id: "MEC-ALPHA",
      kind: "mechanic",
      title: "\u0417\u0430\u043b\u0438\u0432",
      path: "docs/spec/aa.md",
      line: 1,
      rules: [2],
      mentions: 1,
      markers: [
        anUnboundMarker({ path: "data/a.ron", line: 2, column: 5, relation: "configures", id_state: "alias", binding: "ron", reason: "relation" }),
        anUnboundMarker({ path: "src/a.rs", line: 7, column: 4, relation: "implements", id_state: "ambiguous", binding: "cannot_verify", reason: "cannot_verify" }),
      ],
    }),
    anUnboundRow({ id: "RULE-BARE", kind: null, title: null, path: "docs/spec/mm.md", line: 3 }),
  ];

  function healthOf(report: HealthReport) {
    const client = healthClient();
    client.getHealth.mockImplementation(() => Promise.resolve(structuredClone(report)));
    return client;
  }

  function codePart(row: "assumes" | "unbound"): HTMLElement {
    const found = region("What is left").querySelector<HTMLElement>(`[data-row="${row}"]`);
    if (found === null) {
      throw new Error(`no ${row} part`);
    }
    return found;
  }

  function lines(row: "assumes" | "unbound"): HTMLElement[] {
    return Array.from(codePart(row).querySelectorAll<HTMLElement>(`[data-${row}]`));
  }

  function line(row: "assumes" | "unbound", at: number): HTMLElement {
    const found = lines(row)[at];
    if (found === undefined) {
      throw new Error(`no line ${String(at)} in ${row}`);
    }
    return found;
  }

  const textOf = (element: Element | null | undefined) => element?.textContent ?? null;

  it("measured: row 4's count of rows over its markers, its lines in the daemon's order, never sorted here", async () => {
    await openHealth(healthOf(aHealthReport([], { code: { files: 9, rs: 7, ron: 2, skipped: 0 }, assumes: measuredAssumes(ASSUMES, 11) })));
    expect(textOf(codePart("assumes").querySelector(".health-left-total"))).toBe("8 rows of 11 markers");
    expect(textOf(codePart("assumes").querySelector(".health-value.health-measured"))).toBe("8");
    expect(lines("assumes").map((row) => row.dataset.assumes)).toEqual(ASSUMES.map((row) => row.id));
  });

  it("measured: each row 4 line gives its state's label and icon, the ID linked (an item to its inbox card, a node to the tree, no item as text), the place, the relation raw", async () => {
    await openHealth(healthOf(aHealthReport([], { assumes: measuredAssumes(ASSUMES) })));
    const badges = lines("assumes").map((row) => [textOf(row.querySelector(".badge-label")), row.querySelector(".badge")?.getAttribute("data-tone"), row.querySelector(".badge svg") !== null]);
    expect(badges).toEqual([
      ["Pending", "assumed-pending", true],
      ["Decided as assumed", "assumed-as-assumed", true],
      ["Decided otherwise", "assumed-otherwise", true],
      ["Applied", "assumed-applied", true],
      ["Rejected", "assumed-rejected", true],
      ["No such item", "assumed-missing", true],
      ["Archived", "assumed-archived", true],
      ["In question", "assumed-in-question", true],
    ]);
    const ids = lines("assumes").map((row) => {
      const id = row.querySelector(".health-code-id");
      return [textOf(id), id?.getAttribute("href") ?? null];
    });
    expect(ids).toEqual([
      ["PR-0041", sectionHash("alpha", "inbox", "PR-0041")],
      ["PR-0019", sectionHash("alpha", "inbox", "PR-0019")],
      ["PR-0023", sectionHash("alpha", "inbox", "PR-0023")],
      ["PR-0012", sectionHash("alpha", "inbox", "PR-0012")],
      ["PR-0027", sectionHash("alpha", "inbox", "PR-0027")],
      ["PR-7", null],
      // The ID as written, linked to the node it names (its canonical ID).
      ["MEC-OLD", docPageHash("alpha", "MEC-OLD-QUAYS")],
      ["RULE-BERTH", docPageHash("alpha", "RULE-BERTH-DRAFT")],
    ]);
    expect(lines("assumes").map((row) => textOf(row.querySelector(".health-code-meta")))).toEqual([
      "src/zz.rs:17:4assumes",
      "src/aa.rs:8:4implements",
      "data/berths.ron:6:17configures",
      "src/mm.rs:3:4assumes",
      "src/pi\\u{1b}lot.rs:3:4assumes",
      "src/crew.rs:3:4implements",
      "src/berths.rs:3:4assumes",
      "data/berths.ron:3:4assumes",
    ]);
    // Paths are plain: only the ID is a link.
    expect(lines("assumes").map((row) => row.querySelectorAll("a").length)).toEqual([1, 1, 1, 1, 1, 0, 1, 1]);
  });

  it("measured: each row 4 line ends with the CLI's tail, one-lined, controls written \\u{..}; choice and record for a decided state alone", async () => {
    await openHealth(healthOf(aHealthReport([], { assumes: measuredAssumes(ASSUMES) })));
    expect(lines("assumes").map((row) => textOf(row.querySelector(".health-code-tail")))).toEqual([
      "discrepancy open",
      'question applied {"working_answer":true} | record DEC-0012 docs/decisions/DEC-0012.md',
      'discrepancy approved {"answer":"No"}',
      "update applied",
      "discrepancy rejected: Not a discrepancy: keep\\u{202e} it",
      null,
      "MEC-OLD-QUAYS | docs/spec/archive/old.md:1 | status superseded-by MEC-NEW | successor MEC-NEW",
      "RULE-BERTH-DRAFT | docs/spec/berths.md:12 | under PR-0042, PR-0044",
    ]);
    expect(codePart("assumes").textContent).not.toMatch(/null|undefined/);
  });

  it("measured: row 5's unbound of selected nodes, its nodes in the daemon's order, never sorted here", async () => {
    await openHealth(healthOf(aHealthReport([], { unbound: measuredUnbound(UNBOUND, 41, 2) })));
    expect(textOf(codePart("unbound").querySelector(".health-left-total"))).toBe("3 of 41 selected nodes");
    expect(textOf(codePart("unbound").querySelector(".health-value.health-measured"))).toBe("3");
    expect(lines("unbound").map((row) => row.dataset.unbound)).toEqual(["RULE-ZED", "MEC-ALPHA", "RULE-BARE"]);
  });

  it("measured: each node's ID linked to the tree, kind and title raw (markup as text, any script), path:line plain, the rules it fails, its mentions", async () => {
    await openHealth(healthOf(aHealthReport([], { unbound: measuredUnbound(UNBOUND, 41, 2) })));
    const [zed, alpha, bare] = [line("unbound", 0), line("unbound", 1), line("unbound", 2)];
    expect([textOf(zed.querySelector("a.health-code-id")), zed.querySelector("a.health-code-id")?.getAttribute("href")]).toEqual(["RULE-ZED", docPageHash("alpha", "RULE-ZED")]);
    expect([textOf(zed.querySelector(".kind-tag")), textOf(zed.querySelector(".health-code-title"))]).toEqual(["rule", HOSTILE]);
    expect(zed.querySelector("img")).toBeNull();
    expect(textOf(alpha.querySelector(".health-code-title"))).toBe("\u0417\u0430\u043b\u0438\u0432");
    expect(textOf(zed.querySelector(".health-code-meta"))).toBe("docs/spec/zz.md:40Rules failed: 1, 22 mentions");
    expect(textOf(alpha.querySelector(".health-code-meta"))).toBe("docs/spec/aa.md:1Rules failed: 21 mention");
    expect([bare.querySelector(".kind-tag .health-code-title"), bare.querySelector(".health-code-title"), bare.querySelector(".health-code-markers")]).toEqual([null, null, null]);
    expect(textOf(bare.querySelector(".health-code-meta"))).toBe("docs/spec/mm.md:3Rules failed: 10 mentions");
    expect(lines("unbound").map((row) => row.querySelectorAll("a").length)).toEqual([1, 1, 1]);
  });

  it("measured: beneath a node, each marker that binds it not: place, relation, ID state and binding in words, the reason's label; cannot verify in its own role, never ok's", async () => {
    await openHealth(healthOf(aHealthReport([], { unbound: measuredUnbound(UNBOUND, 41, 2) })));
    const markers = lines("unbound").flatMap((row) => Array.from(row.querySelectorAll(".health-code-marker")));
    expect(
      markers.map((marker) => [
        textOf(marker.querySelector(".health-code-place")),
        textOf(marker.querySelector(".kind-tag")),
        Array.from(marker.querySelectorAll(".health-code-word"), (word) => word.textContent),
        textOf(marker.querySelector(".badge-label")),
        marker.querySelector(".badge")?.getAttribute("data-tone"),
      ]),
    ).toEqual([
      ["src/zz.rs:4:8", "implements", ["Look-alike", "Item"], "Look-alike ID", "unbound-homoglyph"],
      ["src/z\\u{1b}z.rs:9:4", "implements", ["Resolved", "Unanchored"], "Unanchored", "unbound-unanchored"],
      ["data/a.ron:2:5", "configures", ["Alias", "RON field"], "Another relation", "unbound-relation"],
      ["src/a.rs:7:4", "implements", ["Ambiguous", "Cannot verify"], "Cannot verify", "unbound-cannot-verify"],
    ]);
    expect(within(line("unbound", 0)).getByRole("list", { name: "Markers naming RULE-ZED without binding it" })).toBeTruthy();
  });

  it("zero: each row says None and what it measured over, never a bare 0, as a measured value", async () => {
    await openHealth(
      healthOf(aHealthReport([], { code: { files: 9, rs: 7, ron: 2, skipped: 0 }, assumes: measuredAssumes([], 12), unbound: measuredUnbound([], 41, 2) })),
    );
    expect(textOf(codePart("assumes").querySelector(".health-code-none"))).toBe("None: no code rests on a queue item, an archived node or a node in question.");
    expect(textOf(codePart("assumes").querySelector(".health-amendments-scope"))).toBe("Measured over 12 markers in 9 code files.");
    expect(textOf(codePart("unbound").querySelector(".health-code-none"))).toBe("None: every node the rules select is bound.");
    expect(textOf(codePart("unbound").querySelector(".health-amendments-scope"))).toBe("Measured over 41 selected nodes.");
    for (const row of ["assumes", "unbound"] as const) {
      const value = codePart(row).querySelector(".health-value");
      expect([row, textOf(value), value?.classList.contains("health-measured")]).toEqual([row, "None", true]);
      expect(lines(row)).toHaveLength(0);
      expect(codePart(row).textContent).not.toMatch(/\b0\b/);
    }
  });

  it.each([
    ["off", "Code layer off", "specengine.toml has no [code] table: the code layer is off (add [code] with roots)"],
    ["not_configured", "Not configured", "no [[health.bound]] rule: which nodes must be bound is the project's to declare"],
  ])("not measured (%s): Not measured, the state's words, each cause verbatim; no digit in the value, no Retry", async (state, label, cause) => {
    const client = await openHealth(healthOf(aHealthReport([], { assumes: aCodeRow(state, [cause]), unbound: aCodeRow(state, [cause, `second${LF}cause`]) })));
    for (const row of ["assumes", "unbound"] as const) {
      expect([row, textOf(codePart(row).querySelector(".health-code-off"))]).toEqual([row, `Not measured: ${label}`]);
      expect([row, Array.from(codePart(row).querySelectorAll(".health-value"), (value) => value.textContent)]).toEqual([row, ["Not measured"]]);
      expect(within(codePart(row)).queryByRole("button", { name: "Retry" })).toBeNull();
    }
    expect(Array.from(within(codePart("unbound")).getByRole("list", { name: "Causes, as the daemon gives them" }).children, (item) => item.textContent)).toEqual([cause, "second cause"]);
    await settle();
    expect(client.getHealth).toHaveBeenCalledTimes(1);
  });

  it.each([
    ["counts", { counts: null }],
    ["rows", { rows: null }],
  ] as const)(
    "measured with no %s (outside the contract): Not measured in fixed neutral words, never Measured; no digit, no Retry, the causes as given; row 3 drawn (UI-7 of health-ui-follow-up)",
    async (_missing, hole) => {
      const cause = `the answer was cut short${LF}at the rows`;
      const report = aHealthReport([anAmendment({ path: "docs/features/a.md" })], {
        assumes: { ...measuredAssumes(ASSUMES, 11), causes: [cause], ...hole },
        unbound: { ...measuredUnbound(UNBOUND, 41, 2), causes: [cause], ...hole },
      });
      const client = await openHealth(healthOf(report));
      for (const row of ["assumes", "unbound"] as const) {
        expect([row, textOf(codePart(row).querySelector(".health-code-off"))]).toEqual([row, "Not measured: the answer holds no counts"]);
        expect([row, Array.from(codePart(row).querySelectorAll(".health-value"), (value) => value.textContent)]).toEqual([row, ["Not measured"]]);
        expect([row, codePart(row).querySelector(".health-measured")]).toEqual([row, null]);
        expect(codePart(row).textContent).not.toMatch(/\d|Measured/);
        expect(within(codePart(row)).queryByRole("button", { name: "Retry" })).toBeNull();
        expect(lines(row)).toHaveLength(0);
        expect(Array.from(within(codePart(row)).getByRole("list", { name: "Causes, as the daemon gives them" }).children, (item) => item.textContent)).toEqual([
          "the answer was cut short at the rows",
        ]);
      }
      // Row 3, from the same read, drawn as it is.
      expect(textOf(region("What is left").querySelector('[data-row="amendments"] .health-left-total'))).toBe("1 unapplied amendment over 7 documents");
      await settle();
      expect(client.getHealth).toHaveBeenCalledTimes(1);
    },
  );

  it("could not be measured: the causes as the CLI prints them, no value, never 0; Retry reads getHealth alone, then focus on the part's heading; the other parts stand", async () => {
    const cannot = aCodeRow("cannot", [`the code walk is incomplete: \`src/a${ESC}.rs\` cannot be read (os error 13)`, "the queue stands at schema 6; a queue command upgrades it"]);
    const client = healthOf(aHealthReport([anAmendment({ path: "docs/features/a.md" })], { assumes: cannot, unbound: measuredUnbound(UNBOUND, 41, 2) }));
    await openHealth(client);
    const part = codePart("assumes");
    expect(textOf(part.querySelector(".health-code-cannot-title"))).toBe("Could not be measured");
    expect(Array.from(within(part).getByRole("list", { name: "Causes, as the daemon gives them" }).children, (item) => item.textContent)).toEqual([
      "the code walk is incomplete: `src/a\\u{1b}.rs` cannot be read (os error 13)",
      "the queue stands at schema 6; a queue command upgrades it",
    ]);
    expect(part.querySelector(".health-value")).toBeNull();
    expect(part.querySelector(".health-left-total")).toBeNull();
    expect(within(part).queryByRole("alert")).toBeNull();
    // Rows 3 and 5 drawn as they are.
    expect(textOf(region("What is left").querySelector('[data-row="amendments"] .health-left-total'))).toBe("1 unapplied amendment over 7 documents");
    expect(lines("unbound")).toHaveLength(3);
    client.getHealth.mockImplementation(() => Promise.resolve(aHealthReport([], { assumes: measuredAssumes([], 4), code: { files: 2, rs: 2, ron: 0, skipped: 0 } })));
    const retry = within(part).getByRole("button", { name: "Retry" });
    retry.focus();
    fireEvent.click(retry);
    await waitFor(() => {
      expect(codePart("assumes").querySelector(".health-code-none")).not.toBeNull();
    });
    await focused(within(codePart("assumes")).getByRole("heading", { level: 3, name: "Code assuming a decision" }));
    await settle();
    expect(client.getHealth).toHaveBeenCalledTimes(2);
    expect(client.getCheck).toHaveBeenCalledTimes(1);
    expect(client.getInbox).toHaveBeenCalledTimes(1);
  });

  it("the read failing: each row the daemon's words verbatim, shown, not spoken (row 3 speaks them); no value; its Retry reads getHealth alone", async () => {
    const message = "spec: the walk is incomplete: the directory `docs/spec/locks` cannot be listed: unapplied amendments not measured";
    const client = healthClient();
    client.getHealth.mockRejectedValueOnce(new ClientError({ status: 503, message }));
    renderApp(client, "#/alpha/health");
    await regionsShown();
    await within(codePart("unbound")).findByText(message);
    for (const row of ["assumes", "unbound"] as const) {
      expect([row, textOf(codePart(row).querySelector(".error-title"))]).toEqual([row, row === "assumes" ? "The code assuming a decision could not be read" : "The unbound nodes could not be read"]);
      expect(within(codePart(row)).queryByRole("alert")).toBeNull();
      expect(codePart(row).querySelector(".health-value")).toBeNull();
      expect(codePart(row).getAttribute("aria-busy")).toBe("false");
    }
    expect(within(region("What is left")).getAllByRole("alert").map((alert) => alert.textContent)).toEqual([`The unapplied amendments could not be read${message}`]);
    fireEvent.click(within(codePart("unbound")).getByRole("button", { name: "Retry" }));
    await waitFor(() => {
      expect(textOf(codePart("unbound").querySelector(".health-code-off"))).toBe("Not measured: Code layer off");
    });
    await settle();
    expect(client.getHealth).toHaveBeenCalledTimes(2);
    expect(client.getCheck).toHaveBeenCalledTimes(1);
  });

  it("being measured: a busy skeleton in each, no digit", async () => {
    const client = healthClient();
    client.getHealth.mockImplementation(() => new Promise(() => undefined));
    renderApp(client, "#/alpha/health");
    await regionsShown();
    for (const row of ["assumes", "unbound"] as const) {
      expect([row, codePart(row).getAttribute("aria-busy")]).toEqual([row, "true"]);
      expect(within(codePart(row)).getByRole("status").getAttribute("aria-busy")).toBe("true");
      expect(codePart(row).querySelector(".health-value")).toBeNull();
      expect(codePart(row).textContent).not.toMatch(/\d/);
    }
  });

  it("a word this UI does not know is shown raw, never fails the part: a row's state, a line's state, a reason, an ID state, a binding", async () => {
    const report = aHealthReport([], {
      assumes: measuredAssumes([anAssumesRow({ id: "PR-0001", state: "superseded_x" })]),
      unbound: aCodeRow("stale", ["the index is older than the code"]),
    });
    await openHealth(healthOf(report));
    expect([textOf(line("assumes", 0).querySelector(".badge-label")), line("assumes", 0).querySelector(".badge")?.getAttribute("data-tone")]).toEqual(["superseded_x", "assumed-unknown"]);
    expect(textOf(codePart("unbound").querySelector(".health-code-off"))).toBe("Not measured: stale");
    expect(within(codePart("unbound")).queryByRole("button", { name: "Retry" })).toBeNull();
    cleanup();
    await openHealth(healthOf(aHealthReport([], { unbound: measuredUnbound([anUnboundRow({ id: "R-1", markers: [anUnboundMarker({ id_state: "foreign", binding: "macro", reason: "shadowed" })] })]) })));
    const marker = line("unbound", 0).querySelector(".health-code-marker");
    expect([Array.from(marker?.querySelectorAll(".health-code-word") ?? [], (word) => word.textContent), textOf(marker?.querySelector(".badge-label"))]).toEqual([["foreign", "macro"], "shadowed"]);
    expect(marker?.querySelector(".badge")?.getAttribute("data-tone")).toBe("unbound-unknown");
  });

  it.each(["assumes", "unbound"] as const)("%s over ten: the first ten rendered, Show all <n> renders the rest and hands the focus to the eleventh line, never left on the button; nothing read", async (row) => {
    const assumes = Array.from({ length: 12 }, (_, index) => anAssumesRow({ id: `PR-${String(100 + index)}` }));
    const unbound = Array.from({ length: 12 }, (_, index) => anUnboundRow({ id: `R-${String(100 + index)}`, line: index + 1 }));
    const client = await openHealth(healthOf(aHealthReport([], { assumes: measuredAssumes(assumes), unbound: measuredUnbound(unbound) })));
    expect(lines(row)).toHaveLength(10);
    expect(textOf(codePart(row).querySelector(".health-amendments-scope"))).toBe(`The first 10 of 12, ${row === "assumes" ? "by ID" : "by path"}.`);
    const button = within(codePart(row)).getByRole("button", { name: "Show all 12" });
    button.focus();
    fireEvent.click(button);
    expect(lines(row)).toHaveLength(12);
    await focused(line(row, 10));
    expect(within(codePart(row)).queryByRole("button", { name: /^Show all/ })).toBeNull();
    await settle();
    expect(client.getHealth).toHaveBeenCalledTimes(1);
  });

  it("a row that fails to render fails its part alone: rows 3 and 5 stand beside it", async () => {
    const broken = { ...aHealthReport([anAmendment({ path: "docs/features/a.md" })], { unbound: measuredUnbound(UNBOUND) }), assumes: null } as unknown as HealthReport;
    const caught = vi.fn();
    window.history.replaceState(null, "", "/#/alpha/health");
    render(<App client={healthOf(broken)} scenario={null} />, { onCaughtError: caught });
    await regionsShown();
    expect(await within(codePart("assumes")).findByText(/The code assuming a decision could not be shown/)).toBeTruthy();
    expect(within(codePart("assumes")).getByRole("heading", { level: 3, name: "Code assuming a decision" })).toBeTruthy();
    expect(lines("unbound")).toHaveLength(3);
    expect(region("What is left").querySelectorAll("[data-amendment]")).toHaveLength(1);
    expect(caught).toHaveBeenCalled();
  });

  it("ten exactly: all ten, no Show all", async () => {
    const ten = Array.from({ length: 10 }, (_, index) => anUnboundRow({ id: `R-${String(index)}` }));
    await openHealth(healthOf(aHealthReport([], { unbound: measuredUnbound(ten) })));
    expect(lines("unbound")).toHaveLength(10);
    expect(within(codePart("unbound")).queryByRole("button", { name: /^Show all/ })).toBeNull();
  });

  describe("row 5's coverage per relation group (CV3 of docs/features/claims-coverage.md)", () => {
    /** The coverage list of row 5, null when drawn none. */
    const coverage = () => within(codePart("unbound")).queryByRole("list", { name: "Coverage by relation group" });
    /** Each coverage line's group and text, in the order drawn. */
    const coverageLines = () => Array.from(coverage()?.querySelectorAll<HTMLElement>(":scope > li") ?? [], (item) => [item.dataset.coverage, item.textContent]);

    /** `count` unbound nodes, each its own ID and line. */
    const unboundNodes = (count: number) => Array.from({ length: count }, (_, index) => anUnboundRow({ id: `R-${String(1000 + index)}`, line: index + 1 }));

    it("both groups: a line each, code then tests, bound of selected and the daemon's percent in words; after the total, before the nodes; no colour, no badge, no meter", async () => {
      // The spec's example ("Data"): one rule listing both groups, 2 of 5 unbound, code 3 of 5, tests 1 of 5.
      await openHealth(
        healthOf(
          aHealthReport([], { unbound: measuredUnbound(UNBOUND.slice(0, 2), 5, 1, { code: { selected: 5, bound: 3, percent: 60 }, tests: { selected: 5, bound: 1, percent: 20 } }) }),
        ),
      );
      expect(coverageLines()).toEqual([
        ["code", "Code: 3 of 5 nodes bound (60%)"],
        ["tests", "Tests: 1 of 5 nodes bound (20%)"],
      ]);
      const part = codePart("unbound");
      const [total, list, nodes] = [part.querySelector(".health-left-total"), coverage(), within(part).getByRole("list", { name: "Unbound nodes, by path" })];
      expect(total?.compareDocumentPosition(list as Node)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
      expect(list?.compareDocumentPosition(nodes)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
      expect([list?.querySelector(".badge, [data-tone], meter, progress, svg"), list?.querySelector("[style]")]).toEqual([null, null]);
      // Row 5's own lines unchanged beside it.
      expect(textOf(part.querySelector(".health-left-total"))).toBe("2 of 5 selected nodes");
      expect(lines("unbound")).toHaveLength(2);
    });

    it("the percent as the daemon gives it, never computed here: one its counts do not give shown as sent; 2 of 3 its floor 66, not a rounded 67; 1 of 1 a node; a large count ungrouped, a floor of 0 though bound", async () => {
      // A percent its counts do not give (2 of 3 would be 66): shown as sent, so the UI computes nothing.
      // One rule listing the code group alone: row 5's bound, 2 of 3, is the code group's.
      await openHealth(healthOf(aHealthReport([], { unbound: measuredUnbound(UNBOUND.slice(0, 1), 3, 1, { code: { selected: 3, bound: 2, percent: 50 }, tests: null }) })));
      expect(coverageLines()).toEqual([["code", "Code: 2 of 3 nodes bound (50%)"]]);
      cleanup();
      // Two rules: one listing the code group over all three, one listing `verifies` over one node, bound.
      await openHealth(
        healthOf(aHealthReport([], { unbound: measuredUnbound(UNBOUND.slice(0, 1), 3, 2, { code: { selected: 3, bound: 2, percent: 66 }, tests: { selected: 1, bound: 1, percent: 100 } }) })),
      );
      expect(coverageLines()).toEqual([
        ["code", "Code: 2 of 3 nodes bound (66%)"],
        ["tests", "Tests: 1 of 1 node bound (100%)"],
      ]);
      cleanup();
      // The mock's large scenario: 3000 of 3122 unbound, 121 bound by code, 3 by tests (one by a test alone).
      await openHealth(
        healthOf(aHealthReport([], { unbound: measuredUnbound(unboundNodes(3000), 3122, 3, { code: { selected: 3122, bound: 121, percent: 3 }, tests: { selected: 3118, bound: 3, percent: 0 } }) })),
      );
      expect(coverageLines()).toEqual([
        ["code", "Code: 121 of 3122 nodes bound (3%)"],
        ["tests", "Tests: 3 of 3118 nodes bound (0%)"],
      ]);
    });

    it.each([
      ["tests", { code: { selected: 4, bound: 2, percent: 50 }, tests: null }, [["code", "Code: 2 of 4 nodes bound (50%)"]], "Tests"],
      ["code", { code: null, tests: { selected: 4, bound: 2, percent: 50 } }, [["tests", "Tests: 2 of 4 nodes bound (50%)"]], "Code"],
    ] as const)("one group null (%s): its line left out, never 0 and never its name; the other drawn", async (_absent, groups, drawn, name) => {
      // One rule listing the other group alone: row 5's bound, 2 of 4, is that group's.
      await openHealth(healthOf(aHealthReport([], { unbound: measuredUnbound(UNBOUND.slice(0, 2), 4, 1, groups) })));
      expect(coverageLines()).toEqual(drawn);
      expect(coverage()?.textContent).not.toContain(name);
      expect(coverage()?.textContent).not.toMatch(/\b0%/);
    });

    it("both groups null: no coverage list, no percent; row 5 as before", async () => {
      // Two rules listing `assumes` alone, a relation of neither group.
      await openHealth(healthOf(aHealthReport([], { unbound: measuredUnbound(UNBOUND, 41, 2, { code: null, tests: null }) })));
      expect(coverage()).toBeNull();
      expect(codePart("unbound").textContent).not.toContain("%");
      expect(textOf(codePart("unbound").querySelector(".health-left-total"))).toBe("3 of 41 selected nodes");
      expect(lines("unbound")).toHaveLength(3);
    });

    it("measured, none unbound: the coverage after what was measured over, every group at its percent", async () => {
      await openHealth(healthOf(aHealthReport([], { unbound: measuredUnbound([], 4, 1, { code: { selected: 4, bound: 4, percent: 100 }, tests: { selected: 4, bound: 2, percent: 50 } }) })));
      expect(textOf(codePart("unbound").querySelector(".health-code-none"))).toBe("None: every node the rules select is bound.");
      expect(coverageLines()).toEqual([
        ["code", "Code: 4 of 4 nodes bound (100%)"],
        ["tests", "Tests: 2 of 4 nodes bound (50%)"],
      ]);
      expect(codePart("unbound").querySelector(".health-amendments-scope")?.compareDocumentPosition(coverage() as Node)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    });

    it.each([
      ["not_configured", "Not configured", "no [[health.bound]] rule: which nodes must be bound is the project's to declare"],
      ["off", "Code layer off", "specengine.toml has no [code] table: the code layer is off (add [code] with roots)"],
      // A hub holds no code (docs/features/claims-coverage.md "Description and interactions"): off there.
      ["off", "Code layer off", "a hub holds no code: the code layer is off"],
      ["cannot", "Could not be measured", "the code walk is incomplete"],
    ])("%s: no counts, so no coverage and never a percentage (%s; %s)", async (state, label, cause) => {
      await openHealth(healthOf(aHealthReport([], { unbound: aCodeRow(state, [cause]) })));
      expect(coverage()).toBeNull();
      expect(codePart("unbound").textContent).toContain(label);
      expect(codePart("unbound").textContent).not.toContain("%");
    });

    it("in Russian: each line through the catalog's plural forms, a no-break space before the percent sign; the numbers as sent", async () => {
      // Two rules: the code group's over all 21, `verifies` over 5 of them; 3 bound, the tested one among them.
      await openHealth(
        healthOf(aHealthReport([], { unbound: measuredUnbound(unboundNodes(18), 21, 2, { code: { selected: 21, bound: 3, percent: 14 }, tests: { selected: 5, bound: 1, percent: 20 } }) })),
      );
      act(() => {
        switchLanguage("ru");
      });
      // The region's name is Russian now: the part found by its row.
      const part = () => document.querySelector<HTMLElement>('[data-row="unbound"]') ?? document.body;
      const list = await within(part()).findByRole("list", { name: ruT("health.unboundRow.coverageLabel") });
      const drawn = Array.from(list.querySelectorAll(":scope > li"), (item) => item.textContent);
      expect(drawn).toEqual([
        ruT("health.unboundRow.coverageCode", { bound: 3, count: 21, percent: 14 }),
        ruT("health.unboundRow.coverageTests", { bound: 1, count: 5, percent: 20 }),
      ]);
      // 21 takes _one, 5 _many: ru.ts's own forms, filled with the numbers as sent.
      const filled = (form: string, bound: number, count: number, percent: number) =>
        form.replace("{{bound}}", String(bound)).replace("{{count}}", String(count)).replace("{{percent}}", String(percent));
      expect(drawn).toEqual([filled(ru.health.unboundRow.coverageCode_one, 3, 21, 14), filled(ru.health.unboundRow.coverageTests_many, 1, 5, 20)]);
      expect(ru.health.unboundRow.coverageCode_one).not.toBe(ru.health.unboundRow.coverageCode_many);
      expect(drawn.every((text) => text.endsWith("\u00a0%)"))).toBe(true);
    });
  });
});

describe("row 6: drift (UI-2, UI-3 of health-drift-ui)", () => {
  const ESC = String.fromCharCode(0x1b);
  const RLO = String.fromCodePoint(0x202e);
  /** A look-alike ID as a marker wrote it: RULE-7 with a Cyrillic capital E. */
  const LOOKALIKE = "RUL\u0415-7";
  const OFF = "specengine.toml has no [code] table: the code layer is off (add [code] with roots)";

  /** Row 6's lines in no order the UI could sort them into: by node, class, state, relation or file. */
  const DRIFT: DriftRow[] = [
    aDriftRow({
      node: "R-12",
      file: "src/zz.rs",
      symbol: "alpha::zz::regen",
      state: "conflict",
      class: "fix",
      lock: { rev: 2, commit: "a0cea48a0cea48a0cea48a0cea48a0cea48a0cea", verified_at: "2026-10-10" },
      compared: "ast",
      levels: { lock: ["sig", "body"], markers: ["sig", "body"], changed: ["body"] },
      anchor: { state: "exact", from: null, candidates: null },
    }),
    aDriftRow({ node: "MEC-ALPHA", relation: "configures", file: "assets/movement.ron", kind: "ron", symbol: "root.stamina.regen", item_kind: null }),
    aDriftRow({ node: "", file: `src/b${ESC}.rs`, kind: null, symbol: null, item_kind: null, state: "bad_marker", category: "unanchored", class: "fix" }),
    aDriftRow({
      node: "Z-9",
      file: "src/mm.rs",
      symbol: "alpha::mm::moor",
      state: "code_ahead",
      category: "code_changed",
      detail: "body,deps",
      anchor: { state: "moved", from: { file: "src/old.rs", kind: "item", symbol: "alpha::old::moor", item_kind: "function_item" }, candidates: null },
    }),
    aDriftRow({
      node: "A-1",
      file: "src/aa.rs",
      symbol: "alpha::aa::tick",
      state: "cannot_verify",
      category: "ambiguous_symbol",
      detail: "duplicate",
      class: "cannot",
      anchor: {
        state: "ambiguous",
        from: null,
        candidates: [
          { file: "src/aa.rs", kind: "item", symbol: "alpha::aa::tick", item_kind: "function_item" },
          { file: "src/ab.rs", kind: "module", symbol: "alpha::ab", item_kind: null },
        ],
      },
    }),
    aDriftRow({ node: LOOKALIKE, relation: "verifies", file: "src/tests.rs", symbol: `alpha::tests::holds${RLO}`, state: "bad_marker", category: "homoglyph", class: "fix" }),
  ];

  /** The test evidence not verified, in no order the UI could sort it into. */
  const TESTED: TestedRow[] = [
    aTestedRow({ node: "R-12", state: "stale", category: "code_changed", rev: 2, node_rev: 2, commit: "c0ffee00c0ffee00c0ffee00c0ffee00c0ffee00", verified_at: "2026-10-09" }),
    aTestedRow({ node: "A-1", state: "unverifiable", category: "predated", rev: 3, node_rev: 3 }),
    aTestedRow({ node: "GONE-1", state: "node_gone", category: null, rev: 1, node_rev: null }),
  ];

  function healthOf(report: HealthReport) {
    const client = healthClient();
    client.getHealth.mockImplementation(() => Promise.resolve(structuredClone(report)));
    return client;
  }

  function driftPart(): HTMLElement {
    const found = region("What is left").querySelector<HTMLElement>('[data-row="drift"]');
    if (found === null) {
      throw new Error("no drift part");
    }
    return found;
  }

  function lines(): HTMLElement[] {
    return Array.from(driftPart().querySelectorAll<HTMLElement>("[data-drift]"));
  }

  function entries(): HTMLElement[] {
    return Array.from(driftPart().querySelectorAll<HTMLElement>("[data-tested]"));
  }

  const textOf = (element: Element | null | undefined) => element?.textContent ?? null;

  /** A badge's words and colour role. */
  function badge(element: Element | null | undefined): [string | null, string | null] {
    return [textOf(element?.querySelector(".badge-label")), element?.querySelector(".badge")?.getAttribute("data-tone") ?? null];
  }

  /** The part's text but its causes: what a cause says may hold a digit, the row never does. */
  function withoutCauses(part: HTMLElement): string {
    return part.textContent.replace(textOf(part.querySelector(".health-code-causes")) ?? "", "");
  }

  it("measured: the rows listed of the bindings judged and those skipped, verify's counts by class and ok in sync; the lines in the daemon's order, never sorted here", async () => {
    await openHealth(healthOf(aHealthReport([], { drift: measuredDrift(DRIFT, { ok: 8, skipped: 2, tested: TESTED }) })));
    expect(textOf(driftPart().querySelector(".health-left-total"))).toBe("6 of 14 bindings, 2 skipped");
    expect(textOf(driftPart().querySelector(".health-value.health-measured"))).toBe("6");
    const tally = within(driftPart()).getByRole("list", { name: "Bindings by class, as spec verify counts them" });
    expect(Array.from(tally.children, (item) => [...badge(item), textOf(item.querySelector(".health-tally-count"))])).toEqual([
      ["Fix", "finding-error", "3"],
      ["Check", "finding-warning", "2"],
      ["Cannot verify", "sync-cannot-verify", "1"],
      ["In sync", "sync-ok", "8"],
    ]);
    expect(lines().map((line) => line.dataset.drift)).toEqual(DRIFT.map((row) => row.node));
    expect(driftPart().textContent).not.toMatch(/block|verdict/i);
  });

  it("measured: each line's class (cannot verify in its own role, never ok's), the node linked to the tree (a bare marker's as text), the relation; verify's state labelled, category and detail raw; file and binding plain, a keyless row's none; controls written \\u{..}", async () => {
    await openHealth(healthOf(aHealthReport([], { drift: measuredDrift(DRIFT) })));
    expect(lines().map((line) => badge(line.querySelector(".health-code-head")))).toEqual([
      ["Fix", "finding-error"],
      ["Check", "finding-warning"],
      ["Fix", "finding-error"],
      ["Check", "finding-warning"],
      ["Cannot verify", "sync-cannot-verify"],
      ["Fix", "finding-error"],
    ]);
    expect(lines().every((line) => line.querySelector(".health-code-head .badge svg") !== null)).toBe(true);
    expect(
      lines().map((line) => {
        const id = line.querySelector(".health-code-id");
        return [textOf(id), id?.getAttribute("href") ?? null, textOf(line.querySelector(".health-code-head .kind-tag"))];
      }),
    ).toEqual([
      ["R-12", docPageHash("alpha", "R-12"), "implements"],
      ["MEC-ALPHA", docPageHash("alpha", "MEC-ALPHA"), "configures"],
      ["No ID", null, "implements"],
      ["Z-9", docPageHash("alpha", "Z-9"), "implements"],
      ["A-1", docPageHash("alpha", "A-1"), "implements"],
      [LOOKALIKE, docPageHash("alpha", LOOKALIKE), "verifies"],
    ]);
    const metas = lines().map((line) => Array.from(line.querySelectorAll(".health-code-meta")));
    expect(metas.map(([state]) => [...badge(state), textOf(state?.querySelector(".health-code-word"))])).toEqual([
      ["Conflict", "sync-conflict", null],
      ["Unlocked", "sync-unlocked", null],
      ["Bad marker", "sync-bad-marker", "unanchored"],
      ["Code ahead", "sync-code-ahead", "code_changed body,deps"],
      ["Cannot verify", "sync-cannot-verify", "ambiguous_symbol duplicate"],
      ["Bad marker", "sync-bad-marker", "homoglyph"],
    ]);
    expect(metas.map(([, place]) => Array.from(place?.children ?? [], (part) => part.textContent))).toEqual([
      ["src/zz.rs", "item alpha::zz::regen function_item"],
      ["assets/movement.ron", "ron root.stamina.regen"],
      ["src/b\\u{1b}.rs", "No symbol"],
      ["src/mm.rs", "item alpha::mm::moor function_item"],
      ["src/aa.rs", "item alpha::aa::tick function_item"],
      ["src/tests.rs", "item alpha::tests::holds\\u{202e} function_item"],
    ]);
    // Only the node is a link: paths and bindings are plain.
    expect(lines().map((line) => line.querySelectorAll("a").length)).toEqual([1, 1, 0, 1, 1, 1]);
    expect(driftPart().textContent).not.toMatch(/null|undefined/);
  });

  it("measured: a moved row's old place and an ambiguous row's candidates beneath it, as verify prints them; no other line has any", async () => {
    await openHealth(healthOf(aHealthReport([], { drift: measuredDrift(DRIFT) })));
    expect(lines().map((line) => Array.from(line.querySelectorAll(".health-code-tail"), (tail) => tail.textContent))).toEqual([
      [],
      [],
      [],
      ["Moved from src/old.rs | item alpha::old::moor function_item"],
      ["Candidate src/aa.rs | item alpha::aa::tick function_item", "Candidate src/ab.rs | module alpha::ab"],
      [],
    ]);
  });

  it("row 6: details: each line's markers (@N, unversioned, none), the node's revision, the lock's revision, whole commit and date, compared raw, the levels when sent; never Pre-existing nor Editorial (UI-5 of ui-drift-evidence)", async () => {
    // harbor-sim's MEC-MOORING and MEC-CARGO-CRANES as its mock serves them (mocks/health.ts; the
    // mock itself is read in mocks/health.smoke.test.tsx), then the other forms of each field.
    const LOCKED_AT = "4f1c9a2e7b3d5c8e0a6f1b2d3c4e5f60718293a4";
    const details: DriftRow[] = [
      aDriftRow({
        node: "MEC-MOORING",
        file: "src/sim/crew.rs",
        symbol: "harbor_sim::crew::moor",
        state: "code_ahead",
        category: "code_changed",
        detail: "body",
        markers: [{ line: 30, rev: 2 }],
        node_rev: 2,
        lock: { rev: 2, commit: LOCKED_AT, verified_at: "2026-10-02" },
        compared: "ast",
        levels: { lock: ["sig", "body"], markers: ["sig", "body"], changed: ["body"] },
        anchor: { state: "moved", from: { file: "src/sim/berths.rs", kind: "item", symbol: "harbor_sim::berths::moor", item_kind: "function_item" }, candidates: null },
      }),
      aDriftRow({ node: "MEC-CARGO-CRANES", file: "src/sim/berths.rs", kind: "module", symbol: "harbor_sim::berths", item_kind: null, markers: [{ line: 1, rev: 1 }], node_rev: 1 }),
      aDriftRow({
        node: "Q-3",
        file: "src/qq.rs",
        symbol: "alpha::qq::lap",
        state: "spec_ahead",
        category: "same_revision",
        markers: [
          { line: 41, rev: 5 },
          { line: 88, rev: null },
        ],
        node_rev: null,
        lock: { rev: 2, commit: `c0ffee${LF}00c0ffee`, verified_at: "2026-10-11" },
        compared: "blob",
        levels: { lock: ["sig"], markers: [], changed: null },
      }),
      aDriftRow({ node: "Q-4", file: "src/qr.rs", markers: [] }),
    ];
    await openHealth(healthOf(aHealthReport([], { drift: measuredDrift(details) })));
    expect(lines().map((line) => Array.from(line.querySelectorAll(".health-drift-facts .health-code-fact"), (fact) => fact.textContent))).toEqual([
      ["Marker line 30 @2", "Node rev 2", `Locked rev 2, ${LOCKED_AT}, 2026-10-02`, "Compared ast"],
      ["Marker line 1 @1", "Node rev 1", "Not locked", "Not compared"],
      ["Markers line 41 @5, line 88 unversioned", "No node revision", "Locked rev 2, c0ffee 00c0ffee, 2026-10-11", "Compared blob"],
      ["No marker", "Node rev 1", "Not locked", "Not compared"],
    ]);
    expect(
      lines().map((line) => {
        const levels = line.querySelector(".health-drift-levels");
        return levels === null ? null : [textOf(levels.firstElementChild), ...Array.from(levels.querySelectorAll(".health-code-fact"), (fact) => fact.textContent)];
      }),
    ).toEqual([["Levels", "lock sig, body", "markers sig, body", "changed body"], null, ["Levels", "lock sig", "markers none"], null]);
    // Health's rows come from plain verify, no base: never pre-existing; the Editorial mark is the drift card's alone.
    expect(lines().map((line) => line.querySelectorAll(".health-code-head .plain-tag").length)).toEqual([0, 0, 0, 0]);
    expect(driftPart().textContent).not.toMatch(/Pre-existing|Editorial|null|undefined|now/);
  });

  it("measured: beneath the rows, the test evidence not verified in the daemon's order: its state labelled (unverifiable in cannot-verify's role, never verified's), the node linked, the category raw, the revisions, commit and date as stored", async () => {
    await openHealth(healthOf(aHealthReport([], { drift: measuredDrift(DRIFT, { tested: TESTED }) })));
    expect(within(driftPart()).getByRole("heading", { level: 4, name: "Test evidence" })).toBeTruthy();
    expect(within(driftPart()).getByRole("list", { name: "Test evidence not verified, by node" })).toBeTruthy();
    expect(
      entries().map((entry) => [entry.dataset.tested, ...badge(entry.querySelector(".health-code-head")), entry.querySelector("a")?.getAttribute("href") ?? null, textOf(entry.querySelector(".health-code-word"))]),
    ).toEqual([
      ["R-12", "Stale", "stale-changed", docPageHash("alpha", "R-12"), "code_changed"],
      ["A-1", "Unverifiable", "sync-cannot-verify", docPageHash("alpha", "A-1"), "predated"],
      ["GONE-1", "Node gone", "sync-broken-binding", docPageHash("alpha", "GONE-1"), null],
    ]);
    expect(entries().map((entry) => textOf(entry.querySelector(".health-code-meta")))).toEqual([
      "Vouched for rev 2Now rev 2Commit c0ffee00c0ffee00c0ffee00c0ffee00c0ffee00Tests passed 2026-10-09",
      "Vouched for rev 3Now rev 3Commit 0123456789abcdef0123456789abcdef01234567Tests passed 2026-10-08",
      "Vouched for rev 1No revision nowCommit 0123456789abcdef0123456789abcdef01234567Tests passed 2026-10-08",
    ]);
    // The rows' lines and the evidence's are apart: evidence is no row.
    expect(lines()).toHaveLength(6);
  });

  it("test evidence: none said as such; not judged said so, the row's note verbatim beside it, the rows still drawn", async () => {
    await openHealth(healthOf(aHealthReport([], { drift: measuredDrift(DRIFT.slice(0, 1)) })));
    expect(textOf(driftPart().querySelector(".health-drift-evidence"))).toBe("None: no [[tested]] entry is stale, unverifiable or without its node.");
    expect(entries()).toHaveLength(0);
    cleanup();
    const note = "tested: `git hash-object` could not be run: no `git` program was found on PATH";
    await openHealth(healthOf(aHealthReport([], { drift: measuredDrift(DRIFT.slice(0, 1), { tested: null, notes: [note] }) })));
    expect(textOf(driftPart().querySelector(".health-drift-evidence"))).toBe("Not judged: the test evidence could not be judged on this read.");
    expect(textOf(within(driftPart()).getByRole("list", { name: "Notes from the daemon on the drift" }))).toBe(note);
    expect(lines()).toHaveLength(1);
    expect(entries()).toHaveLength(0);
  });

  it("zero: None, said as the rule, and what it measured over, as a measured value; no tally, no line; the evidence beside it", async () => {
    await openHealth(healthOf(aHealthReport([], { drift: measuredDrift([], { ok: 12, skipped: 3, tested: TESTED.slice(0, 1) }) })));
    expect(textOf(driftPart().querySelector(".health-code-none"))).toBe("None: every binding spec verify judges is in sync.");
    expect(textOf(driftPart().querySelector(".health-amendments-scope"))).toBe("Measured over 12 bindings, 3 skipped.");
    const value = driftPart().querySelector(".health-value");
    expect([textOf(value), value?.classList.contains("health-measured")]).toEqual(["None", true]);
    expect(driftPart().querySelector(".health-tally")).toBeNull();
    expect(lines()).toHaveLength(0);
    expect(entries().map((entry) => entry.dataset.tested)).toEqual(["R-12"]);
  });

  it("not measured (off): Not measured, Code layer off, the cause verbatim; no digit, no tally, no line, no Retry, never 0 (M7)", async () => {
    const client = await openHealth(healthOf(aHealthReport([], { drift: aDriftIn("off", [OFF]) })));
    expect(textOf(driftPart().querySelector(".health-code-off"))).toBe("Not measured: Code layer off");
    expect(Array.from(driftPart().querySelectorAll(".health-value"), (cell) => cell.textContent)).toEqual(["Not measured"]);
    expect(driftPart().querySelector(".health-measured")).toBeNull();
    expect(Array.from(within(driftPart()).getByRole("list", { name: "Causes, as the daemon gives them" }).children, (item) => item.textContent)).toEqual([OFF]);
    expect([driftPart().querySelector(".health-tally"), lines().length, entries().length]).toEqual([null, 0, 0]);
    expect(driftPart().textContent).not.toMatch(/\d/);
    expect(within(driftPart()).queryByRole("button", { name: "Retry" })).toBeNull();
    await settle();
    expect(client.getHealth).toHaveBeenCalledTimes(1);
  });

  it("could not be measured: the causes as plain verify words them, one-lined; no value, no count, never 0 (M7); Retry reads getHealth alone, then focus on the part's heading; rows 3 to 5 stand", async () => {
    const causes = ["spec.lock:1: unclosed array, expected `]`", `\`git\` could not be run: no \`git\` program${ESC} was found${LF}on PATH`];
    const client = healthOf(
      aHealthReport([anAmendment({ path: "docs/features/a.md" })], { drift: aDriftIn("cannot", causes), assumes: measuredAssumes([anAssumesRow({ id: "PR-1" })]) }),
    );
    await openHealth(client);
    const part = driftPart();
    expect(textOf(part.querySelector(".health-code-cannot-title"))).toBe("Could not be measured");
    expect(Array.from(within(part).getByRole("list", { name: "Causes, as the daemon gives them" }).children, (item) => item.textContent)).toEqual([
      "spec.lock:1: unclosed array, expected `]`",
      "`git` could not be run: no `git` program\\u{1b} was found on PATH",
    ]);
    expect([part.querySelector(".health-value"), part.querySelector(".health-left-total"), part.querySelector(".health-tally"), lines().length, entries().length]).toEqual([null, null, null, 0, 0]);
    expect(withoutCauses(part)).not.toMatch(/\d/);
    expect(within(part).queryByRole("alert")).toBeNull();
    // Rows 3 and 4 drawn as they are.
    expect(textOf(region("What is left").querySelector('[data-row="amendments"] .health-left-total'))).toBe("1 unapplied amendment over 7 documents");
    expect(textOf(region("What is left").querySelector('[data-row="assumes"] .health-left-total'))).toBe("1 row of 1 marker");
    client.getHealth.mockImplementation(() => Promise.resolve(aHealthReport([], { drift: measuredDrift([], { ok: 3 }) })));
    const retry = within(part).getByRole("button", { name: "Retry" });
    retry.focus();
    fireEvent.click(retry);
    await waitFor(() => {
      expect(driftPart().querySelector(".health-code-none")).not.toBeNull();
    });
    await focused(within(driftPart()).getByRole("heading", { level: 3, name: "Drift" }));
    await settle();
    expect(client.getHealth).toHaveBeenCalledTimes(2);
    expect(client.getCheck).toHaveBeenCalledTimes(1);
    expect(client.getInbox).toHaveBeenCalledTimes(1);
  });

  it.each([
    ["counts", { counts: null }],
    ["rows", { rows: null }],
  ] as const)("measured with no %s (outside the contract): Not measured in fixed neutral words, never Measured; no digit, no line, no Retry", async (_missing, hole) => {
    await openHealth(healthOf(aHealthReport([], { drift: { ...measuredDrift(DRIFT, { tested: TESTED }), causes: ["cut short"], ...hole } })));
    expect(textOf(driftPart().querySelector(".health-code-off"))).toBe("Not measured: the answer holds no counts");
    expect(Array.from(driftPart().querySelectorAll(".health-value"), (value) => value.textContent)).toEqual(["Not measured"]);
    expect([driftPart().querySelector(".health-measured"), driftPart().querySelector(".health-tally"), lines().length, entries().length]).toEqual([null, null, 0, 0]);
    expect(driftPart().textContent).not.toMatch(/\d|Measured/);
    expect(within(driftPart()).queryByRole("button", { name: "Retry" })).toBeNull();
  });

  it("the read failing: the daemon's words verbatim, shown, not spoken (row 3 speaks them); no value; its Retry reads getHealth alone", async () => {
    const message = "spec: the walk is incomplete: the directory `docs/spec/locks` cannot be listed: unapplied amendments not measured";
    const client = healthClient();
    client.getHealth.mockRejectedValueOnce(new ClientError({ status: 503, message }));
    renderApp(client, "#/alpha/health");
    await regionsShown();
    await within(driftPart()).findByText(message);
    expect(textOf(driftPart().querySelector(".error-title"))).toBe("The drift could not be read");
    expect(within(driftPart()).queryByRole("alert")).toBeNull();
    expect(driftPart().querySelector(".health-value")).toBeNull();
    expect(driftPart().getAttribute("aria-busy")).toBe("false");
    fireEvent.click(within(driftPart()).getByRole("button", { name: "Retry" }));
    await waitFor(() => {
      expect(textOf(driftPart().querySelector(".health-code-off"))).toBe("Not measured: Code layer off");
    });
    await settle();
    expect(client.getHealth).toHaveBeenCalledTimes(2);
    expect(client.getCheck).toHaveBeenCalledTimes(1);
  });

  it("answered, then a read refused: the rows drawn stay, and a note inside the part gives the daemon's words; never an alert, never a 0", async () => {
    const message = "spec: the walk is incomplete: the directory `docs/spec/locks` cannot be listed: unapplied amendments not measured";
    const client = await openHealth(healthOf(aHealthReport([], { drift: measuredDrift(DRIFT, { ok: 8, skipped: 2 }) })));
    client.getHealth.mockRejectedValueOnce(new ClientError({ status: 503, message }));
    fireEvent.click(within(region("Check")).getByRole("button", { name: "Check again" }));
    await waitFor(() => {
      expect(textOf(driftPart().querySelector(".note"))).toBe(`The drift could not be read again: ${message}`);
    });
    expect(within(driftPart()).queryByRole("alert")).toBeNull();
    expect(textOf(driftPart().querySelector(".health-left-total"))).toBe("6 of 14 bindings, 2 skipped");
    expect(lines().map((line) => line.dataset.drift)).toEqual(DRIFT.map((row) => row.node));
    expect(client.getHealth).toHaveBeenCalledTimes(2);
  });

  it("being measured: a busy skeleton, no digit", async () => {
    const client = healthClient();
    client.getHealth.mockImplementation(() => new Promise(() => undefined));
    renderApp(client, "#/alpha/health");
    await regionsShown();
    expect(driftPart().getAttribute("aria-busy")).toBe("true");
    expect(within(driftPart()).getByRole("status", { name: "Measuring the drift" }).getAttribute("aria-busy")).toBe("true");
    expect(driftPart().querySelector(".health-value")).toBeNull();
    expect(driftPart().textContent).not.toMatch(/\d/);
  });

  it("a word this UI does not know is shown raw and neutral, never fails the part: a class, a state, an entry's state; a row's state not listed: not measured, no Retry", async () => {
    await openHealth(
      healthOf(aHealthReport([], { drift: measuredDrift([aDriftRow({ node: "R-1", class: "advisory", state: "drifting" })], { tested: [aTestedRow({ node: "R-1", state: "expired" })] }) })),
    );
    const [line] = lines();
    expect([badge(line?.querySelector(".health-code-head")), badge(line?.querySelector(".health-code-meta"))]).toEqual([
      ["advisory", "sync-unknown"],
      ["drifting", "sync-unknown"],
    ]);
    expect(badge(entries()[0]?.querySelector(".health-code-head"))).toEqual(["expired", "sync-unknown"]);
    cleanup();
    await openHealth(healthOf(aHealthReport([], { drift: aDriftIn("stale", ["the index is older than the code"]) })));
    expect(textOf(driftPart().querySelector(".health-code-off"))).toBe("Not measured: stale");
    expect(within(driftPart()).queryByRole("button", { name: "Retry" })).toBeNull();
  });

  it("over ten: the first ten rendered, Show all <n> renders the rest and hands the focus to the eleventh line; nothing read", async () => {
    const many = Array.from({ length: 12 }, (_, index) => aDriftRow({ node: `R-${String(200 - index)}` }));
    const client = await openHealth(healthOf(aHealthReport([], { drift: measuredDrift(many) })));
    expect(lines().map((line) => line.dataset.drift)).toEqual(many.slice(0, 10).map((row) => row.node));
    expect(textOf(driftPart().querySelector(".health-amendments-more .health-amendments-scope"))).toBe("The first 10 of 12, in spec verify's order.");
    const button = within(driftPart()).getByRole("button", { name: "Show all 12" });
    button.focus();
    fireEvent.click(button);
    expect(lines().map((line) => line.dataset.drift)).toEqual(many.map((row) => row.node));
    await focused(lines()[10] as HTMLElement);
    expect(within(driftPart()).queryByRole("button", { name: /^Show all/ })).toBeNull();
    await settle();
    expect(client.getHealth).toHaveBeenCalledTimes(1);
  });

  it("test evidence over ten: the first ten, then Show all <n>, by node; the rows' list apart", async () => {
    const many = Array.from({ length: 12 }, (_, index) => aTestedRow({ node: `R-${String(100 + index)}` }));
    await openHealth(healthOf(aHealthReport([], { drift: measuredDrift(DRIFT, { tested: many }) })));
    expect(entries()).toHaveLength(10);
    expect(textOf(driftPart().querySelector(".health-amendments-more .health-amendments-scope"))).toBe("The first 10 of 12, by node.");
    fireEvent.click(within(driftPart()).getByRole("button", { name: "Show all 12" }));
    expect(entries().map((entry) => entry.dataset.tested)).toEqual(many.map((entry) => entry.node));
    await focused(entries()[10] as HTMLElement);
    expect(lines()).toHaveLength(6);
  });

  it("a row 6 that fails to render fails its part alone: rows 3 and 5 stand beside it", async () => {
    const broken = { ...aHealthReport([anAmendment({ path: "docs/features/a.md" })], { unbound: measuredUnbound([anUnboundRow({ id: "R-1" })]) }), drift: null } as unknown as HealthReport;
    const caught = vi.fn();
    window.history.replaceState(null, "", "/#/alpha/health");
    render(<App client={healthOf(broken)} scenario={null} />, { onCaughtError: caught });
    await regionsShown();
    expect(await within(driftPart()).findByText(/The drift could not be shown/)).toBeTruthy();
    expect(within(driftPart()).getByRole("heading", { level: 3, name: "Drift" })).toBeTruthy();
    expect(region("What is left").querySelectorAll("[data-unbound]")).toHaveLength(1);
    expect(region("What is left").querySelectorAll("[data-amendment]")).toHaveLength(1);
    expect(caught).toHaveBeenCalled();
  });
});

describe("findings (AC-06)", () => {
  it("groups by code, errors first, the counts summing to the findings", async () => {
    await openHealth();
    const groups = Array.from(region("Findings").querySelectorAll<HTMLElement>(".finding-group"));
    expect(groups.map((group) => group.dataset.code)).toEqual(["budget", "homoglyph", "ref-dangling", "generator-path", "id-width"]);
    const counts = groups.map((group) => Number(group.querySelector(".health-count")?.textContent.replace(/\D+/g, "")));
    expect(counts.reduce((total, count) => total + count, 0)).toBe(REPORT.findings.length);
  });

  it("shows message, subject and fix exactly as sent, blank lines and trailing spaces kept; markup as text", async () => {
    const message = `${LF}${LF}  indented message with trailing spaces   `;
    const subject = `  ${HOSTILE}  `;
    const fix = `POL-X  ${LF}`;
    await openHealth(
      healthClient(
        aCheckReport({
          verdict: "observed",
          findings: [aCheckFinding({ code: "homoglyph", path: "docs/a.md", subject, message: HOSTILE + message, fix: { span: { start: 0, end: 1 }, text: fix } })],
        }),
      ),
    );
    const only = rows()[0];
    expect(only?.querySelector(".finding-message")?.textContent).toBe(HOSTILE + message);
    expect(only?.querySelector(".finding-subject-text")?.textContent).toBe(subject);
    expect(only?.querySelector(".finding-fix-text")?.textContent).toBe(fix);
    expect(view().querySelector("img")).toBeNull();
  });

  it("groups each code as a group, not a landmark", async () => {
    await openHealth();
    expect(region("Findings").querySelectorAll("section")).toHaveLength(0);
    const group = within(region("Findings")).getByRole("group", { name: "ref-dangling, 1 finding" });
    expect(group.dataset.code).toBe("ref-dangling");
  });

  it("gives the focus to the toggle when closing a group removes the focused row (a click focuses no button in Safari)", async () => {
    await openHealth();
    const target = row("docs/spec/berths/mooring.md");
    target.focus();
    const toggle = within(region("Findings")).getByRole("button", { name: "ref-dangling, 1 finding" });
    fireEvent.click(toggle);
    expect(toggle.getAttribute("aria-expanded")).toBe("false");
    await focused(toggle);
    fireEvent.click(toggle);
    expect(document.activeElement).toBe(toggle);
  });

  it("collapses a group over ten rows until opened; chips and the filter read nothing", async () => {
    const many = Array.from({ length: 11 }, (_, index) => aCheckFinding({ code: "ref-dangling", path: `docs/r${String(index).padStart(2, "0")}.md` }));
    const client = await openHealth(healthClient(aCheckReport({ verdict: "observed", findings: [...many, aCheckFinding({ code: "id-width", severity: "warning" })] })));
    const toggle = within(region("Findings")).getByRole("button", { name: /^ref-dangling,/ });
    expect(toggle.getAttribute("aria-expanded")).toBe("false");
    expect(toggle.textContent).toBe("ref-dangling, 11 findings");
    expect(rows()).toHaveLength(1);
    fireEvent.click(toggle);
    expect(toggle.getAttribute("aria-expanded")).toBe("true");
    expect(rows()).toHaveLength(12);
    fireEvent.click(within(region("Findings")).getByRole("button", { name: /^Warning/ }));
    expect(rows()).toHaveLength(11);
    fireEvent.change(within(region("Findings")).getByLabelText("Filter by path, subject, message or code"), { target: { value: "R03" } });
    expect(rows()).toHaveLength(1);
    expect(region("Findings").querySelector(".finding-total")?.textContent).toBe("1 of 12 findings shown, by code, errors first");
    await settle();
    expect(client.getCheck).toHaveBeenCalledTimes(1);
  });
});

describe("links (AC-07)", () => {
  it("links an .md path to its node in the tree; specengine.toml, no file and every subject are text", async () => {
    await openHealth(
      healthClient(
        aCheckReport({
          verdict: "observed",
          findings: [
            aCheckFinding({ code: "a", path: "", subject: "S-1" }),
            aCheckFinding({ code: "b", path: "docs/spec/x y.md", line: 4, subject: "docs/spec/other.md" }),
            aCheckFinding({ code: "c", path: "specengine.toml", line: 2, subject: "S-3" }),
          ],
        }),
      ),
    );
    const links = Array.from(region("Findings").querySelectorAll("a"));
    expect(links.map((link) => [link.textContent, link.getAttribute("href")])).toEqual([["docs/spec/x y.md:4", docPageHash("alpha", "docs/spec/x y.md")]]);
    expect(Array.from(region("Findings").querySelectorAll(".finding-subject-text"), (subject) => subject.closest("a"))).toEqual([null, null, null]);
    expect(rows().map((item) => item.querySelector(".finding-place")?.textContent)).toEqual(["No file", "docs/spec/x y.md:4", "specengine.toml:2"]);
  });

  it("shows a stale entry by its line in .spec-debt.toml, never as path:line", async () => {
    await openHealth();
    const stale = Array.from(region("Debt and budgets").querySelectorAll(".stale-row"), (item) => item.textContent);
    expect(stale).toEqual([".spec-debt.toml line 7: file-name on docs/spec/harbor.md matches nothing"]);
    expect(view().textContent).not.toContain("docs/spec/harbor.md:7");
  });
});

describe("debt and budgets (AC-08)", () => {
  it("on cannot-check, says only that nothing was reported, never that the baseline matches", async () => {
    await openHealth(healthClient(aCheckReport({ verdict: "cannot-check", cannot_check: [{ path: "docs", message: "x" }] })));
    expect(Array.from(region("Debt and budgets").querySelectorAll(".health-part > p"), (item) => item.textContent)).toEqual([
      "No finding in debt was reported, but the check could not read everything.",
      "No stale entry was reported, but the check could not read everything.",
      "No document was reported over its budget, but the check could not read everything.",
    ]);
  });

  it("lists exactly the budget findings, slot and message verbatim", async () => {
    await openHealth(
      healthClient(
        aCheckReport({
          verdict: "observed",
          findings: [
            aCheckFinding({ code: "budget", path: "docs/canon/a.md", subject: "canon", message: "12950 bytes, over the canon cap of 12288" }),
            aCheckFinding({ code: "id-width", message: "99 bytes, over the tier1 cap of 10" }),
            aCheckFinding({ code: "budget", path: "docs/README.md", subject: "tier1", message: "no number here" }),
          ],
        }),
      ),
    );
    const budgets = Array.from(region("Debt and budgets").querySelectorAll(".budget-row"), (item) => [
      item.querySelector(".finding-subject-text")?.textContent,
      item.querySelector(".finding-message")?.textContent,
    ]);
    expect(budgets).toEqual([
      ["canon", "12950 bytes, over the canon cap of 12288"],
      ["tier1", "no number here"],
    ]);
  });

  it("orders the debt expired first, then by the stored expiry; one line per stale entry", async () => {
    const debt = (expires: string, expired: boolean) => ({ reason: `until ${expires}`, expires, expired });
    await openHealth(
      healthClient(
        aCheckReport({
          verdict: "observed",
          findings: [
            aCheckFinding({ code: "a", debt: debt("2027-01-01", false) }),
            aCheckFinding({ code: "b", debt: debt("2026-01-01", true) }),
            aCheckFinding({ code: "c", debt: debt("2026-06-30", false) }),
          ],
          stale: [
            { code: "x", path: "docs/x.md", subject: "", reason: "r", expires: "2026-12-31", line: 3 },
            { code: "y", path: "docs/y.md", subject: "Y-1", reason: "r", expires: "2026-12-31", line: 9 },
          ],
        }),
      ),
    );
    const debtRows = Array.from(region("Debt and budgets").querySelectorAll(".debt-row"), (item) => [
      item.querySelector(".debt-code")?.textContent,
      item.querySelector(".finding-debt")?.textContent,
    ]);
    expect(debtRows).toEqual([
      ["b", "Debt expired 2026-01-01: until 2026-01-01"],
      ["c", "In debt until 2026-06-30: until 2026-06-30"],
      ["a", "In debt until 2027-01-01: until 2027-01-01"],
    ]);
    expect(region("Debt and budgets").querySelectorAll(".stale-row")).toHaveLength(2);
  });
});

describe("reads and states (AC-09)", () => {
  it("Check again reads the check exactly once more; window focus, a chip and the filter read nothing", async () => {
    const client = await openHealth();
    // TanStack Query's focus manager listens for visibilitychange on the window.
    act(() => {
      window.dispatchEvent(new Event("focus"));
      window.dispatchEvent(new Event("visibilitychange"));
      document.dispatchEvent(new Event("visibilitychange"));
    });
    fireEvent.click(within(region("Findings")).getByRole("button", { name: /^Error/ }));
    fireEvent.change(within(region("Findings")).getByLabelText("Filter by path, subject, message or code"), { target: { value: "x" } });
    await settle();
    expect(client.getCheck).toHaveBeenCalledTimes(1);
    const again = within(region("Check")).getByRole("button", { name: "Check again" });
    fireEvent.click(again);
    fireEvent.click(again);
    await waitFor(() => {
      expect(document.querySelector('[aria-live="polite"]')?.textContent).toBe("Checked again: Passes with findings.");
    });
    expect(within(region("Check")).getByRole("button", { name: "Check again" }).getAttribute("aria-disabled")).toBe("false");
    expect(client.getCheck).toHaveBeenCalledTimes(2);
    expect(client.getInbox).toHaveBeenCalledTimes(1);
    // AC-U5 of health-left: Check again reads the unapplied amendments once more too; focus read none.
    expect(client.getHealth).toHaveBeenCalledTimes(2);
  });

  it("slow: a busy skeleton in Check, Findings and Debt and budgets", async () => {
    const client = healthClient();
    client.getCheck.mockImplementation(() => new Promise(() => undefined));
    renderApp(client, "#/alpha/health");
    await regionsShown();
    for (const name of ["Check", "Findings", "Debt and budgets"]) {
      expect(region(name).getAttribute("aria-busy")).toBe("true");
      expect(within(region(name)).getByRole("status").getAttribute("aria-busy")).toBe("true");
    }
    await waitFor(() => {
      expect(region("What is left").getAttribute("aria-busy")).toBe("false");
    });
  });

  it("says one document in the singular", async () => {
    await openHealth(healthClient(aCheckReport({ counts: { documents: 1 } }), []));
    expect(region("Check").querySelector(".health-clean p")?.textContent).toBe("The check is clean: 1 document, no findings, no debt.");
  });

  it("empty: the clean text and a link to the Inbox", async () => {
    await openHealth(healthClient(aCheckReport({ counts: { documents: 4 } }), []));
    const clean = region("Check").querySelector(".health-clean");
    expect(clean?.querySelector("p")?.textContent).toBe("The check is clean: 4 documents, no findings, no debt.");
    expect(clean?.querySelector("a")?.getAttribute("href")).toBe(sectionHash("alpha", "inbox"));
  });

  it("error: the daemon's words in each region of the check, one alert; Retry reads once more, focus then on the heading", async () => {
    const client = healthClient();
    const message = "spec check could not run: the index is locked (code 5)";
    client.getCheck.mockRejectedValueOnce(new ClientError({ status: 503, message }));
    renderApp(client, "#/alpha/health");
    await regionsShown();
    const alert = await within(region("Check")).findByRole("alert");
    expect(alert.textContent).toBe(`The check could not be read${message}`);
    for (const name of ["Findings", "Debt and budgets"]) {
      expect(within(region(name)).getByText(message)).toBeTruthy();
      expect(within(region(name)).queryByRole("alert")).toBeNull();
    }
    const retry = within(region("Findings")).getByRole("button", { name: "Retry" });
    retry.focus();
    fireEvent.click(retry);
    await within(region("Findings")).findByRole("button", { name: /^ref-dangling,/ });
    expect(client.getCheck).toHaveBeenCalledTimes(2);
    await focused(within(region("Findings")).getByRole("heading", { level: 2 }));
  });

  it("a failing inbox leaves Check, Findings and Debt and budgets standing; its Retry reads the inbox alone", async () => {
    const client = healthClient();
    client.getInbox.mockRejectedValueOnce(new ClientError({ status: 503, message: "inbox locked" }));
    renderApp(client, "#/alpha/health");
    await regionsShown();
    expect((await within(region("What is left")).findByRole("alert")).textContent).toBe("The queue could not be loadedinbox locked");
    await waitFor(() => {
      expect(rows().length).toBeGreaterThan(0);
    });
    expect(region("Check").querySelector(".check-verdict")).not.toBeNull();
    expect(region("Debt and budgets").querySelectorAll(".budget-row")).toHaveLength(1);
    fireEvent.click(within(region("What is left")).getByRole("button", { name: "Retry" }));
    await waitFor(() => {
      expect(region("What is left").querySelector(".health-left-total")?.textContent).toBe("7 proposals in the queue");
    });
    expect(client.getInbox).toHaveBeenCalledTimes(2);
    expect(client.getCheck).toHaveBeenCalledTimes(1);
  });

  it("a region that fails to render leaves the others working", async () => {
    const broken = { ...REPORT, stale: null } as unknown as CheckReport;
    const client = healthClient(broken);
    const caught = vi.fn();
    window.history.replaceState(null, "", "/#/alpha/health");
    render(<App client={client} scenario={null} />, { onCaughtError: caught });
    await regionsShown();
    expect(await within(region("Debt and budgets")).findByText(/The debt and budgets could not be shown/)).toBeTruthy();
    expect(rows().length).toBe(REPORT.findings.length);
    expect(region("Check").querySelector(".check-verdict")).not.toBeNull();
  });
});

describe("keyboard (AC-10)", () => {
  it("moves down the findings with j under a Russian layout; ? still lists the keys (LG-7 of ui-languages)", async () => {
    await openHealth();
    const order = rows();
    const first = order[0];
    if (first === undefined) {
      throw new Error("no rows");
    }
    first.focus();
    fireEvent.keyDown(first, { key: "\u043e", code: "KeyJ" });
    await focused(order[1] as HTMLElement);
    fireEvent.keyDown(order[1] as HTMLElement, { key: "?", code: "Digit7", shiftKey: true });
    expect(await screen.findByRole("dialog", { name: "Keyboard shortcuts" })).toBeTruthy();
  });

  it("gives the findings one Tab stop and moves it with the arrows, j and k, Home and End; nothing opens", async () => {
    await openHealth();
    expect(rows().filter((item) => item.tabIndex === 0)).toHaveLength(1);
    const order = rows();
    const before = window.history.length;
    const first = order[0];
    if (first === undefined) {
      throw new Error("no rows");
    }
    first.focus();
    fireEvent.keyDown(first, { key: "ArrowDown" });
    await focused(order[1] as HTMLElement);
    fireEvent.keyDown(order[1] as HTMLElement, { key: "j" });
    await focused(order[2] as HTMLElement);
    fireEvent.keyDown(order[2] as HTMLElement, { key: "k" });
    await focused(order[1] as HTMLElement);
    fireEvent.keyDown(order[1] as HTMLElement, { key: "ArrowUp" });
    await focused(first);
    fireEvent.keyDown(first, { key: "End" });
    await focused(order[order.length - 1] as HTMLElement);
    fireEvent.keyDown(order[order.length - 1] as HTMLElement, { key: "Home" });
    await focused(first);
    expect(rows().filter((item) => item.tabIndex === 0)).toEqual([first]);
    expect(window.history.length).toBe(before);
  });

  it("opens a spec document's finding with Enter: one history entry, the document over Health (DM-8 of doc-modal)", async () => {
    await openHealth();
    const before = window.history.length;
    const target = row("docs/spec/berths/mooring.md");
    target.focus();
    fireEvent.keyDown(target, { key: "Enter" });
    await waitFor(() => {
      expect(window.location.hash).toBe(`${sectionHash("alpha", "health")}?doc=${encodeURIComponent("docs/spec/berths/mooring.md")}`);
    });
    expect(window.history.length).toBe(before + 1);
    expect(await screen.findByRole("dialog")).toBeTruthy();
    expect(screen.getByRole("heading", { level: 1 })).toBeTruthy();
  });

  it("does nothing with Enter on a finding outside the spec, nor with Ctrl, Alt or Cmd, nor in the filter", async () => {
    await openHealth();
    const toml = row("specengine.toml");
    toml.focus();
    fireEvent.keyDown(toml, { key: "Enter" });
    for (const modifier of [{ ctrlKey: true }, { metaKey: true }, { altKey: true }]) {
      fireEvent.keyDown(toml, { key: "ArrowDown", ...modifier });
    }
    const field = within(region("Findings")).getByLabelText("Filter by path, subject, message or code");
    field.focus();
    for (const key of ["j", "k", "Home", "End", "Enter", "?"]) {
      fireEvent.keyDown(field, { key });
    }
    await settle();
    expect(window.location.hash).toBe("#/alpha/health");
    expect(document.activeElement).toBe(field);
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("names a focused row by its text: severity, place, subject and message", async () => {
    await openHealth();
    const target = row("docs/spec/berths/mooring.md");
    expect(target.getAttribute("aria-labelledby")).toBe(target.id);
    expect(target.id).not.toBe("");
    expect(target.textContent).toBe("Severity: Errordocs/spec/berths/mooring.md:12Subject: RULE-TIDE-GATEdangling");
  });

  it("leaves the focus in the filter after Home on the first row or End on the last (no request left pending)", async () => {
    await openHealth();
    const field = within(region("Findings")).getByLabelText("Filter by path, subject, message or code");
    for (const [key, at] of [
      ["Home", 0],
      ["End", -1],
    ] as const) {
      const target = rows().at(at) as HTMLElement;
      target.focus();
      await focused(target);
      fireEvent.keyDown(target, { key });
      field.focus();
      fireEvent.change(field, { target: { value: "d" } });
      fireEvent.change(field, { target: { value: "" } });
      await settle();
      expect(document.activeElement).toBe(field);
    }
  });

  it("lists the keys with ?", async () => {
    await openHealth();
    const first = rows()[0] as HTMLElement;
    first.focus();
    fireEvent.keyDown(first, { key: "?" });
    const dialog = await screen.findByRole("dialog", { name: "Keyboard shortcuts" });
    expect(within(dialog).getByText("Findings: next finding")).toBeTruthy();
    expect(within(dialog).getByText("Findings: open the finding's document in the spec tree")).toBeTruthy();
  });

  it("adds no key listener to the document or the window but the shell's chord listener; one h1", async () => {
    const onDocument = vi.spyOn(document, "addEventListener");
    const onWindow = vi.spyOn(window, "addEventListener");
    await openHealth();
    const keyListeners = [
      ...onDocument.mock.calls.map(([type, , options]) => ["document", type, options]),
      ...onWindow.mock.calls.map(([type, , options]) => ["window", type, options]),
    ].filter(([, type]) => typeof type === "string" && /^key/.test(type));
    expect(keyListeners).toEqual([["document", "keydown", true]]);
    expect(screen.getAllByRole("heading", { level: 1 })).toHaveLength(1);
  });

  // docs/features/design-sweep-b.md "Acceptance criteria", DB1: no finding and a filter with no
  // match are EmptyStates one level below the region's heading, Clear filters the second's primary.
  it("draws no finding as an EmptyState at h3, the cannot-check line when the check could not vouch (DB1 of design-sweep-b)", async () => {
    await openHealth(healthClient(aCheckReport({ verdict: "clean", findings: [] })));
    const none = region("Findings").querySelector(".empty-state-box");
    expect([none?.querySelector("h3.empty-state-title")?.textContent, none?.querySelector(".empty-state-acts")]).toEqual(["No findings: every document read passes every rule.", null]);
    expect(region("Findings").querySelector(".empty-state, .empty-filter")).toBeNull();
    cleanup();
    await openHealth(healthClient(aCheckReport({ verdict: "cannot-check", findings: [], cannot_check: [{ path: "docs", message: "x" }] })));
    expect(region("Findings").querySelector(".empty-state-box h3")?.textContent).toBe("No finding was reported, but the check could not read everything: see why under Check.");
  });

  it("draws a filter with no match as an EmptyState whose primary is Clear filters (DB1 of design-sweep-b)", async () => {
    await openHealth();
    fireEvent.change(within(region("Findings")).getByLabelText("Filter by path, subject, message or code"), { target: { value: "nothing matches this" } });
    const box = region("Findings").querySelector(".empty-state-box");
    expect(box?.querySelector("h3.empty-state-title")?.textContent).toBe("No finding matches the filters.");
    const acts = Array.from(box?.querySelectorAll(".empty-state-acts button") ?? [], (button) => [button.textContent, button.className]);
    expect(acts).toEqual([["Clear filters", "button button-primary"]]);
    expect(region("Findings").querySelector(".empty-filter")).toBeNull();
  });

  it("Clear filters leaves focus on the findings, never on the page's body", async () => {
    await openHealth();
    const field = within(region("Findings")).getByLabelText("Filter by path, subject, message or code");
    fireEvent.change(field, { target: { value: "nothing matches this" } });
    const clear = within(region("Findings")).getByRole("button", { name: "Clear filters" });
    clear.focus();
    fireEvent.click(clear);
    await waitFor(() => {
      expect(document.activeElement).not.toBe(document.body);
    });
    expect(document.activeElement?.getAttribute("data-finding")).not.toBeNull();
  });
});

// UO11 of docs/features/usage-orphans.md "Acceptance criteria": row 8, the orphan documents, after
// Drift, from the health read: its three states kept apart as row 3's (being measured, could not be
// measured, measured); the rows grouped by direction, then raw kind, no kind last; a row's document
// link, place, raw status and tasks ("No task", "N · M open", none when the queue was not read, the
// note saying why); ten, then Show all; the zero lines. Named mutation: the part reading 0 while it
// is still being measured.
describe("row 8: orphan documents (UO11 of usage-orphans)", () => {
  const ORPHANS = [
    anOrphan({ name: "MEC-LANTERN", kind: "mechanic", title: "The lantern", path: "docs/spec/movement/lantern.md", status: "draft", tasks: 1, tasks_open: 1 }),
    anOrphan({ name: "MEC-LONE-CHILD", kind: "mechanic", title: "A lone child", path: "docs/spec/lone-child.md", tasks: 0, tasks_open: 0 }),
    anOrphan({ name: "A-102", kind: "requirement", title: "The lantern burns one unit of oil per minute", path: "docs/records/A/A-102.md", status: "accepted" }),
    anOrphan({ name: "docs/notes/loose.md", id: null, kind: null, title: null, path: "docs/notes/loose.md", status: null, tasks: 2, tasks_open: 0 }),
  ];

  function orphansOf(rows = ORPHANS, notes: string[] = []) {
    const client = healthClient();
    client.getHealth.mockImplementation(() => Promise.resolve(aHealthReport([], { orphans: anOrphans(rows, { live: 12, notes }) })));
    client.getWorkspaces.mockResolvedValue(aWorkspaces([aWorkspace({ name: "writing" })], [aDirection({ name: "systems", title: "Systems", kinds: ["mechanic"] })]));
    return client;
  }

  function part(): HTMLElement {
    const found = region("What is left").querySelector<HTMLElement>('[data-row="orphans"]');
    if (found === null) {
      throw new Error("no Orphan documents part");
    }
    return found;
  }

  /** Each group's label and its rows' documents, in order. */
  function groups(): [string | null | undefined, string[]][] {
    return Array.from(part().querySelectorAll<HTMLElement>(".health-orphans-group"), (group) => [
      document.getElementById(group.getAttribute("aria-labelledby") ?? "")?.textContent,
      Array.from(group.querySelectorAll(".health-orphan-link"), (link) => link.textContent),
    ]);
  }

  it("measured: n orphan documents over the live ones, what that means; by direction, then raw kind, no kind last", async () => {
    await openHealth(orphansOf());
    await waitFor(() => {
      expect(groups()).toHaveLength(3);
    });
    expect(part().querySelector(".health-left-total")?.textContent).toBe("4 orphan documents over 12 live documents");
    expect(part().querySelector(".health-left-total .health-value.health-measured")?.textContent).toBe("4");
    expect(within(part()).getByText(/^Linked to nothing: no link to or from another document and no child\./)).toBeTruthy();
    expect(groups()).toEqual([
      ["Systems", ["The lantern", "A lone child"]],
      ["requirement", ["The lantern burns one unit of oil per minute"]],
      ["No kind", ["docs/notes/loose.md"]],
    ]);
    expect(part().querySelectorAll(".health-orphans-label")[1]?.getAttribute("lang")).toBe("en");
  });

  it("a row: its document link, path:line, its raw status neutral under lang=en, its tasks: No task, N · M open", async () => {
    await openHealth(orphansOf());
    const lantern = await within(part()).findByRole("link", { name: "The lantern" });
    expect(lantern.getAttribute("href")).toBe("#/alpha/tree/MEC-LANTERN/page");
    const row = lantern.closest("li") as HTMLElement;
    expect(row.querySelector(".health-orphans-meta .mono")?.textContent).toBe("docs/spec/movement/lantern.md:1");
    const status = row.querySelector(".lozenge");
    expect([status?.textContent, status?.getAttribute("data-appearance"), status?.querySelector(".lozenge-label")?.getAttribute("lang")]).toEqual(["draft", "neutral", "en"]);
    expect(row.querySelector(".health-orphans-tasks")?.textContent).toBe("1 · 1 open");
    const child = within(part()).getByRole("link", { name: "A lone child" }).closest("li") as HTMLElement;
    expect(child.querySelector(".health-orphans-tasks")?.textContent).toBe("No task");
    const loose = within(part()).getByRole("link", { name: "docs/notes/loose.md" }).closest("li") as HTMLElement;
    expect([loose.querySelector(".lozenge"), loose.querySelector(".health-orphans-tasks")?.textContent]).toEqual([null, "2 · 0 open"]);
  });

  it("the queue not read: no task line on any row, never No task; the row's note verbatim under lang=en", async () => {
    const note = "orphans: tasks not read: the proposal queue's tables are of a newer SpecEngine (schema version 15, this build knows 14): upgrade SpecEngine (nothing changed)";
    await openHealth(orphansOf(ORPHANS.map((row) => ({ ...row, tasks: null, tasks_open: null })), [note]));
    const listed = await within(part()).findByRole("list", { name: "Notes from the daemon on the orphan documents" });
    expect(within(listed).getByText(note).getAttribute("lang")).toBe("en");
    expect(part().querySelectorAll(".health-orphan")).toHaveLength(4);
    expect(part().querySelectorAll(".health-orphans-tasks")).toHaveLength(0);
    expect(part().textContent).not.toContain("No task");
  });

  it("over ten: the first ten in group order, Show all <n> draws the rest and hands the focus to the eleventh; nothing read", async () => {
    const many = Array.from({ length: 12 }, (_, at) => anOrphan({ name: `REQ-${String(at + 1).padStart(2, "0")}`, title: `Orphan ${String(at + 1)}` }));
    const client = await openHealth(orphansOf(many));
    await waitFor(() => {
      expect(part().querySelectorAll(".health-orphan")).toHaveLength(10);
    });
    fireEvent.click(within(part()).getByRole("button", { name: "Show all 12" }));
    expect(part().querySelectorAll(".health-orphan")).toHaveLength(12);
    await focused(within(part()).getByRole("link", { name: "Orphan 11" }));
    expect(within(part()).queryByRole("button", { name: /^Show all/ })).toBeNull();
    await settle();
    expect(client.getHealth).toHaveBeenCalledTimes(1);
  });

  it("zero: None, said as the rule, then what it measured over, as a measured value; never nothing left", async () => {
    await openHealth(orphansOf([]));
    await waitFor(() => {
      expect(part().querySelector(".health-left-total")?.textContent).toBe("None: every live document links or is linked.");
    });
    expect(part().querySelector(".health-orphans-scope")?.textContent).toBe("Measured over 12 live documents.");
    expect(part().querySelector(".health-value.health-measured")?.textContent).toBe("None");
    expect(part().querySelectorAll(".health-orphans-group")).toHaveLength(0);
  });

  it("being measured: a busy skeleton, no digit, no value, never 0 (M: the part reading 0 while it is still being measured)", async () => {
    const client = orphansOf();
    client.getHealth.mockImplementation(() => new Promise(() => undefined));
    renderApp(client, "#/alpha/health");
    await regionsShown();
    await waitFor(() => {
      expect(region("What is left").querySelector(".health-left-total")?.textContent).toBe("7 proposals in the queue");
    });
    expect(part().getAttribute("aria-busy")).toBe("true");
    expect(within(part()).getByRole("status").getAttribute("aria-busy")).toBe("true");
    expect(part().querySelector(".health-value")).toBeNull();
    expect(part().textContent).not.toMatch(/\d/);
  });

  it("could not be measured: the daemon's words, shown, not spoken (row 3 speaks them), no value; Retry reads getHealth alone, then the part's heading takes the focus", async () => {
    const client = orphansOf();
    client.getHealth.mockRejectedValueOnce(new ClientError({ status: 503, message: "spec: the walk is incomplete: the directory `docs/spec/locks` cannot be listed" }));
    renderApp(client, "#/alpha/health");
    await regionsShown();
    await within(part()).findByText("spec: the walk is incomplete: the directory `docs/spec/locks` cannot be listed");
    expect(within(part()).queryByRole("alert")).toBeNull();
    expect(part().querySelector(".health-value")).toBeNull();
    expect(part().textContent).not.toMatch(/orphan documents over/);
    fireEvent.click(within(part()).getByRole("button", { name: "Retry" }));
    await waitFor(() => {
      expect(part().querySelector(".health-left-total")?.textContent).toBe("4 orphan documents over 12 live documents");
    });
    await focused(within(part()).getByRole("heading", { level: 3, name: "Orphan documents" }));
    await settle();
    expect(client.getHealth).toHaveBeenCalledTimes(2);
    expect(client.getInbox).toHaveBeenCalledTimes(1);
  });
});
