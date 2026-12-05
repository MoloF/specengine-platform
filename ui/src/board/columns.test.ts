import { afterEach, describe, expect, it, vi } from "vitest";
import { aCardFlow } from "../test/builders";
import { columnKeyOf, columnsKey, recallColumns, rememberColumns, servedColumns } from "./columns";

// UE8 of docs/features/ui-ergonomics.md "Acceptance criteria" ("Data", Stored choice): the Board's
// collapsed columns, per viewer and project, a JSON array of `<flow>/<column>` keys.

const FLOWS = [
  aCardFlow({ name: "copy", columns: ["draft", "edit", "proof", "filed"].map((id) => ({ id, title: id })) }),
  aCardFlow({ name: "plates", columns: ["queued", "struck"].map((id) => ({ id, title: id })) }),
];

afterEach(() => {
  vi.restoreAllMocks();
  window.localStorage.clear();
});

describe("the stored choice (UE8 of ui-ergonomics)", () => {
  it("keys a project by its slug and a column by its flow's name and its id (M: one key for every project)", () => {
    expect(columnsKey("harbor-sim")).toBe("specengine.board.columns.harbor-sim");
    expect(columnsKey("alpha")).not.toBe(columnsKey("harbor-sim"));
    expect(columnKeyOf("copy", "edit")).toBe("copy/edit");
    expect(Array.from(servedColumns(FLOWS))).toEqual(["copy/draft", "copy/edit", "copy/proof", "copy/filed", "plates/queued", "plates/struck"]);
  });

  it("writes each served key once, a stale one dropped, and reads them back for its project alone", () => {
    rememberColumns("harbor-sim", ["copy/edit", "copy/gone", "copy/edit", "plates/struck"], servedColumns(FLOWS));
    expect(window.localStorage.getItem("specengine.board.columns.harbor-sim")).toBe('["copy/edit","plates/struck"]');
    expect(recallColumns("harbor-sim")).toEqual(["copy/edit", "plates/struck"]);
    expect(recallColumns("alpha")).toEqual([]);
  });

  it("reads nothing collapsed from a value that is no array of strings, or is no JSON", () => {
    for (const stored of ['{"copy/edit": true}', '"copy/edit"', '["copy/edit", 3]', "[null]", "not json", "null"]) {
      window.localStorage.setItem("specengine.board.columns.harbor-sim", stored);
      expect([stored, recallColumns("harbor-sim")]).toEqual([stored, []]);
    }
    // A stale key is read and stands for no column: the Board ignores it.
    window.localStorage.setItem("specengine.board.columns.harbor-sim", '["copy/gone", "copy/edit"]');
    expect(recallColumns("harbor-sim")).toEqual(["copy/gone", "copy/edit"]);
  });

  it("keeps quiet when storage throws: nothing read, nothing thrown", () => {
    vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => {
      throw new Error("refused");
    });
    vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
      throw new Error("refused");
    });
    expect(recallColumns("harbor-sim")).toEqual([]);
    expect(() => {
      rememberColumns("harbor-sim", ["copy/edit"], servedColumns(FLOWS));
    }).not.toThrow();
  });
});
