import { describe, expect, it } from "vitest";
import { cleanId, pastedValue, searchText, stepId } from "./idText";

// UE6 and UE7 of docs/features/ui-ergonomics.md "Acceptance criteria" ("Data", ID text): an ID
// cleaned of what clings to its edges, and its number stepped, the digit count kept. No prefix is
// named by the code: `PR` and `C` stand here alone.

describe("cleanId (UE6 of ui-ergonomics)", () => {
  it.each([
    ["PR-10001.", "PR-10001"],
    ["`C-0003`, ", "C-0003"],
    [" \u00abPR-0007\u00bb ", "PR-0007"],
    ["PR-100095", "PR-100095"],
    ["PR-0009", "PR-0009"],
    ["PR-0100", "PR-0100"],
    ["PR-9999", "PR-9999"],
    ["PR-0001", "PR-0001"],
    ["\u201cMEC-12\u201d;", "MEC-12"],
    ["\tc-0003\n", "c-0003"],
  ])("%j is %j (M: trimmed only)", (text, id) => {
    expect(cleanId(text)).toBe(id);
  });

  it.each(["PR-", "cap.", "MEC-MOORING", "PR-1 PR-2", "", "  ", "PR 1", "\u0420\u0420-12", "PR-1a", "-12"])("%j holds no one ID", (text) => {
    expect(cleanId(text)).toBeNull();
  });

  it("gives a search the clean ID, else the text trimmed", () => {
    expect(searchText(" PR-10001. ")).toBe("PR-10001");
    expect(searchText("  harbour charts. ")).toBe("harbour charts.");
    expect(searchText("")).toBe("");
  });
});

describe("stepId (UE7 of ui-ergonomics)", () => {
  it.each([
    ["PR-10001", "PR-10002", "PR-10000"],
    ["PR-100095", "PR-100096", "PR-100094"],
    ["PR-0009", "PR-0010", "PR-0008"],
    ["PR-0100", "PR-0101", "PR-0099"],
    ["PR-9999", "PR-10000", "PR-9998"],
    ["PR-0001", "PR-0002", null],
    ["C-0", "C-1", null],
    // Past a float's integers: string arithmetic, every digit kept.
    ["PR-90071992547409939", "PR-90071992547409940", "PR-90071992547409938"],
  ])("%s steps up to %s and down to %s (M: no zero padding)", (id, up, down) => {
    expect([stepId(id, 1), stepId(id, -1)]).toEqual([up, down]);
  });

  it("steps past all nines on a number no float holds: one digit longer, every digit kept, never an exponent", () => {
    expect(stepId(`PR-${"9".repeat(24)}`, 1)).toBe(`PR-1${"0".repeat(24)}`);
    expect(stepId(`X-${"0".repeat(23)}1`, -1)).toBeNull();
    expect(stepId(`X-${"0".repeat(22)}10`, -1)).toBe(`X-${"0".repeat(23)}9`);
  });

  it.each(["PR-", "cap.", "MEC-MOORING", "PR-1 PR-2", "PR-10001."])("%j has no step", (text) => {
    expect([stepId(text, 1), stepId(text, -1)]).toEqual([null, null]);
  });
});

describe("a paste (UE6 of ui-ergonomics)", () => {
  function field(value: string, start: number, end = start): HTMLInputElement {
    const input = document.createElement("input");
    input.value = value;
    input.setSelectionRange(start, end);
    return input;
  }

  it("puts the clean ID in place of the selection; text that is no ID is the field's own", () => {
    expect(pastedValue(field("", 0), "PR-10001.")).toBe("PR-10001");
    expect(pastedValue(field("old", 0, 3), " `C-0003`, ")).toBe("C-0003");
    expect(pastedValue(field("ab", 1), "PR-7")).toBe("aPR-7b");
    expect(pastedValue(field("", 0), "PR-")).toBeNull();
    expect(pastedValue(field("", 0), "cap.")).toBeNull();
  });
});
