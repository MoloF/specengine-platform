import { act, cleanup, fireEvent, screen, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import type { BundleView, TailEntry } from "../api/types";
import { en } from "../i18n/en";
import { ru } from "../i18n/ru";
import { aBundle, aBundleItem, aClaimItem, aClaimsSummary, someLayers } from "../test/builders";
import { renderApp } from "../test/render";
import type { StubClient } from "../test/stubClient";
import { treeClient } from "../test/treeStub";

// BC8 of docs/features/bundle-claims.md on a stub client: the Bundle tab draws layer 11 under its
// heading (English and Russian catalogs), each claimed node with where its claim sits, the also line
// when the daemon says it was placed (`claims_summary.also_placed`), and the claims line first under
// "Not included"; the also line left out is named there (its tail entry, else a plain line when it was
// only counted in "<k> more"); a bundle without claims draws neither, as before.

async function openBundle(client: StubClient): Promise<HTMLElement> {
  renderApp(client, "#/alpha/tree/DOC-A");
  fireEvent.click(await screen.findByRole("tab", { name: "Bundle" }));
  const panel = await screen.findByRole("tabpanel", { name: "Bundle" });
  await within(panel).findByText(/tokens 12 of/);
  return panel;
}

/** A layer's section by its heading. */
function layerSection(panel: HTMLElement, heading: string): HTMLElement {
  const section = within(panel).getByRole("heading", { name: heading }).closest("section");
  if (section === null) {
    throw new Error(`no section for ${heading}`);
  }
  return section;
}

function headings(panel: HTMLElement): string[] {
  return Array.from(panel.querySelectorAll(".bundle-layer h2"), (heading) => heading.textContent);
}

/** Each entry of a list as its paragraphs' text. */
function entries(section: HTMLElement): string[][] {
  return Array.from(section.querySelectorAll(".bundle-items > li"), (entry) => Array.from(entry.querySelectorAll("p"), (part) => part.textContent));
}

/** The also line left out: the tail's one layer 11 entry (`docs/features/bundle-claims.md` "Data"). */
const ALSO_LEFT: TailEntry = { name: "also", title: "claim counts", path: "src/counter.rs", line: 1, tokens_est: 9, layer: "claims" };

/** A non-Latin file, escaped (ADR-0024): a claim's place shown as written. */
const NON_LATIN_FILE = "src/\u0441\u0447\u0451\u0442.rs";

/** The fixture's target with its three claims, a fourth archived with two more sites, the counts placed, and two IDs and eight more in the claims line. */
function claimed(fields: Partial<BundleView> = {}): BundleView {
  return aBundle(["DOC-A"], {
    layers: someLayers({
      targets: [aBundleItem({ name: "DOC-A" })],
      claims: [
        aClaimItem({ name: "LAW-Y", title: "Yield", path: "docs/laws.md", line: 9 }),
        aClaimItem({ name: "LAW-Z", title: "Zone", path: "docs/laws.md", line: 13, form: "header", claim: { relation: "configures" } }),
        aClaimItem({ name: "LAW-W", title: "Ward", path: "docs/laws.md", line: 17, claim: { scope: "same_file", symbol: "crate::counter::g", line: 14 } }),
        aClaimItem({
          name: "LAW-OLD",
          title: "Withdrawn",
          path: "docs/archive/old.md",
          line: 3,
          archived: true,
          claim: { relation: "assumes", file: NON_LATIN_FILE, symbol: null, item_kind: null, line: null, sites: 3 },
        }),
      ],
    }),
    claims_summary: aClaimsSummary({
      unplaced: ["LAW-P", "LAW-Q"],
      more: 8,
      pointer: "spec symbols --file src/many.rs",
      mentions: ["LAW-M"],
      file_mentions: 1,
      unresolved: 2,
      verifies: 1,
      also_placed: true,
    }),
    ...fields,
  });
}

/** The tail's list entries as their text. */
function tailTexts(panel: HTMLElement): string[] {
  return Array.from(layerSection(panel, "Not included").querySelectorAll("li"), (entry) => entry.textContent);
}

describe("the bundle's claims (BC8 of bundle-claims)", () => {
  it("draws layer 11 last under Claims: each node a tree link with its form and where its claim sits, then the also line", async () => {
    const client = treeClient();
    client.getBundle.mockResolvedValue(claimed());
    const panel = await openBundle(client);
    expect(headings(panel)).toEqual(["Targets", "Claims", "Not included"]);
    const claims = layerSection(panel, "Claims");
    expect(entries(claims)).toEqual([
      ["LAW-YwidgetYield", "docs/laws.md:9Header and summary10 tokens", "Claimed in the code:implementssame itemcrate::counter::f function_itemsrc/counter.rs:10"],
      ["LAW-ZwidgetZone", "docs/laws.md:13Header only10 tokens", "Claimed in the code:configuressame itemcrate::counter::f function_itemsrc/counter.rs:10"],
      ["LAW-WwidgetWard", "docs/laws.md:17Header and summary10 tokens", "Claimed in the code:implementssame filecrate::counter::g function_itemsrc/counter.rs:14"],
      ["LAW-OLDwidgetWithdrawn", "docs/archive/old.md:3Header and summary10 tokensarchived", `Claimed in the code:assumessame item${NON_LATIN_FILE}2 more sites`],
      ["Also in the bound code", "Mentioned on the same items:LAW-M", "1 mention elsewhere in the same files2 unresolved IDs1 verifies marker"],
    ]);
    expect(Array.from(claims.querySelectorAll("a"), (link) => [link.textContent, link.getAttribute("href")])).toEqual([
      ["LAW-Y", "#/alpha/tree/LAW-Y"],
      ["LAW-Z", "#/alpha/tree/LAW-Z"],
      ["LAW-W", "#/alpha/tree/LAW-W"],
      ["LAW-OLD", "#/alpha/tree/LAW-OLD"],
      ["LAW-M", "#/alpha/tree/LAW-M"],
    ]);
    // The relation is the marker's word, shown raw in English; a known scope is in words, so in the catalog's language; nothing in the claim's row is a link.
    expect(within(claims).getAllByText("implements")[0]?.className).toBe("kind-tag");
    expect(within(claims).getAllByText("implements")[0]?.getAttribute("lang")).toBe("en");
    expect(within(claims).getAllByText("same item")[0]?.hasAttribute("lang")).toBe(false);
    expect(panel.querySelector(".claim-counts-left")).toBeNull();
    expect(panel.textContent).not.toMatch(/undefined|NaN|\[object/);
  });

  it("names the claims line first under Not included: its IDs as tree links, the count past them and the daemon's command as written, never copied", async () => {
    const client = treeClient();
    client.getBundle.mockResolvedValue(
      claimed({ tail: [{ name: "T-1", title: "Left behind", path: "docs/spec/t.md", line: 1, tokens_est: 900, layer: "terms" }], more: 2 }),
    );
    const panel = await openBundle(client);
    const tail = layerSection(panel, "Not included");
    expect(Array.from(tail.querySelectorAll("li"), (entry) => entry.textContent)).toEqual([
      "Claimed in the code, not placed: LAW-P, LAW-Q, 8 more List them all: spec symbols --file src/many.rs",
      "T-1 Left behind | 900 tokens | Terms",
      "2 more",
    ]);
    const line = tail.querySelector("li.claims-line");
    expect(Array.from(line?.querySelectorAll("a") ?? [], (link) => link.getAttribute("href"))).toEqual(["#/alpha/tree/LAW-P", "#/alpha/tree/LAW-Q"]);
    expect(line?.querySelector("code")?.textContent).toBe("spec symbols --file src/many.rs");
    expect(within(tail).queryByRole("button")).toBeNull();
    // The summary's count adds the line's IDs and the count past them, as the CLI's does: 1 + 2 + 2 + 8.
    expect(panel.textContent).toContain("not included 13");
  });

  it("leaves the also line out of Claims when it was not placed and the tail names it, drawing it there as the claim counts, unlinked", async () => {
    const client = treeClient();
    client.getBundle.mockResolvedValue(claimed({ tail: [ALSO_LEFT], claims_summary: aClaimsSummary({ unresolved: 2, verifies: 1, also_placed: false }) }));
    const panel = await openBundle(client);
    expect(headings(panel)).toEqual(["Targets", "Claims", "Not included"]);
    expect(entries(layerSection(panel, "Claims")).map((entry) => entry[0])).toEqual(["LAW-YwidgetYield", "LAW-ZwidgetZone", "LAW-WwidgetWard", "LAW-OLDwidgetWithdrawn"]);
    const tail = layerSection(panel, "Not included");
    expect(Array.from(tail.querySelectorAll("li"), (entry) => [entry.textContent, entry.querySelectorAll("a").length])).toEqual([["Claim counts | 9 tokens | Claims", 0]]);
    expect(within(panel).queryByRole("link", { name: "also" })).toBeNull();
    expect(panel.querySelector(".claim-counts, .claim-counts-left")).toBeNull();
    expect(panel.textContent).toContain("not included 1");
  });

  it("says in words that the claim counts were left out when they were not placed and only counted in more: never drawn as sent", async () => {
    const client = treeClient();
    // The old inference (counts and no tail entry) would have drawn these as placed.
    client.getBundle.mockResolvedValue(claimed({ more: 1, claims_summary: aClaimsSummary({ mentions: ["LAW-M"], unresolved: 2, verifies: 1, also_placed: false }) }));
    const panel = await openBundle(client);
    expect(headings(panel)).toEqual(["Targets", "Claims", "Not included"]);
    expect(entries(layerSection(panel, "Claims")).map((entry) => entry[0])).toEqual(["LAW-YwidgetYield", "LAW-ZwidgetZone", "LAW-WwidgetWard", "LAW-OLDwidgetWithdrawn"]);
    expect(panel.querySelector(".claim-counts")).toBeNull();
    expect(within(panel).queryByText("Also in the bound code")).toBeNull();
    expect(within(panel).queryByRole("link", { name: "LAW-M" })).toBeNull();
    expect(tailTexts(panel)).toEqual(["Claim counts were left out of the agent's text.", "1 more"]);
    expect(panel.querySelector(".claim-counts-left")?.className).toBe("muted claim-counts-left");
    // The count is the daemon's `more`, which already holds the left-out line: nothing added.
    expect(panel.textContent).toContain("not included 1");
  });

  it("says nothing of claim counts when there is no also line: not placed and every count zero", async () => {
    const client = treeClient();
    client.getBundle.mockResolvedValue(claimed({ claims_summary: aClaimsSummary({ unplaced: ["LAW-P"], also_placed: false }) }));
    const panel = await openBundle(client);
    expect(headings(panel)).toEqual(["Targets", "Claims", "Not included"]);
    expect(entries(layerSection(panel, "Claims"))).toHaveLength(4);
    expect(tailTexts(panel)).toEqual(["Claimed in the code, not placed: LAW-P"]);
    expect(panel.querySelector(".claim-counts, .claim-counts-left")).toBeNull();
  });

  it("shows an unknown relation and scope raw, in English, on one line", async () => {
    const client = treeClient();
    client.getBundle.mockResolvedValue(
      aBundle(["DOC-A"], {
        layers: someLayers({ targets: [aBundleItem({ name: "DOC-A" })], claims: [aClaimItem({ name: "LAW-X", claim: { relation: "co\nclaims", scope: "same_crate" } })] }),
        claims_summary: aClaimsSummary(),
      }),
    );
    const panel = await openBundle(client);
    const claims = layerSection(panel, "Claims");
    expect(within(claims).getByText("co claims").getAttribute("lang")).toBe("en");
    expect(within(claims).getByText("same_crate").getAttribute("lang")).toBe("en");
  });

  it("draws Claims with the also line alone when nothing is claimed but something is counted; a pointer only with a count past the IDs", async () => {
    const client = treeClient();
    client.getBundle.mockResolvedValue(
      aBundle(["DOC-A"], { claims_summary: aClaimsSummary({ unplaced: ["LAW-P"], mentions: ["LAW-M", "LAW-M2"], mentions_more: 3, verifies: 2, also_placed: true }) }),
    );
    const panel = await openBundle(client);
    expect(headings(panel)).toEqual(["Targets", "Claims", "Not included"]);
    expect(entries(layerSection(panel, "Claims"))).toEqual([["Also in the bound code", "Mentioned on the same items:LAW-M, LAW-M2, 3 more", "2 verifies markers"]]);
    const tail = layerSection(panel, "Not included");
    expect(Array.from(tail.querySelectorAll("li"), (entry) => entry.textContent)).toEqual(["Claimed in the code, not placed: LAW-P"]);
    expect(tail.querySelector("code")).toBeNull();
  });

  it("draws neither Claims nor a claims line without code rows (null) or with nothing claimed or counted, as before", async () => {
    for (const claims_summary of [null, aClaimsSummary()]) {
      const client = treeClient();
      client.getBundle.mockResolvedValue(aBundle(["DOC-A"], { claims_summary }));
      const panel = await openBundle(client);
      expect(headings(panel)).toEqual(["Targets"]);
      expect(panel.textContent).toContain("not included 0");
      expect(panel.querySelector(".claims-line, .claim-counts")).toBeNull();
      cleanup();
    }
  });

  it("reads in Russian from ru.ts: the Claims heading, the claim's words and scope, the also line and the claims line; the IDs and places as written", async () => {
    const client = treeClient();
    client.getBundle.mockResolvedValue(claimed());
    await openBundle(client);
    fireEvent.change(screen.getByRole("combobox", { name: en.language.label }), { target: { value: "ru" } });
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 30));
    });
    const panel = screen.getByRole("tabpanel");
    const claims = layerSection(panel, ru.tree.layer.claims);
    expect(claims.querySelector("h2")?.textContent).toBe(ru.tree.layer.claims);
    const first = entries(claims)[0] ?? [];
    expect(first[2]).toBe(`${ru.tree.bundle.claimed}implements${ru.tree.claimScope.sameItem}crate::counter::f function_itemsrc/counter.rs:10`);
    expect(entries(claims).at(-1)?.[0]).toBe(ru.tree.bundle.also);
    expect(entries(claims).at(-1)?.[1]).toBe(`${ru.tree.bundle.mentions}LAW-M`);
    const line = layerSection(panel, ru.tree.bundle.notIncluded).querySelector("li.claims-line");
    expect(line?.textContent.startsWith(`${ru.tree.bundle.claimsLine} LAW-P, LAW-Q, `)).toBe(true);
    expect(line?.textContent).toContain(`${ru.tree.bundle.claimsPointer} spec symbols --file src/many.rs`);
    expect(panel.textContent).toContain(NON_LATIN_FILE);
  });

  it("reads the left-out claim counts in Russian from ru.ts", async () => {
    const client = treeClient();
    client.getBundle.mockResolvedValue(claimed({ more: 1, claims_summary: aClaimsSummary({ verifies: 1, also_placed: false }) }));
    await openBundle(client);
    fireEvent.change(screen.getByRole("combobox", { name: en.language.label }), { target: { value: "ru" } });
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 30));
    });
    const panel = screen.getByRole("tabpanel");
    expect(layerSection(panel, ru.tree.bundle.notIncluded).querySelector(".claim-counts-left")?.textContent).toBe(ru.tree.bundle.claimCountsLeft);
    expect(within(panel).queryByText(ru.tree.bundle.also)).toBeNull();
  });
});
