import { describe, expect, it } from "vitest";
import appCss from "./app.css?raw";
import tokensCss from "./tokens.css?raw";

// UE1 of docs/features/ui-ergonomics.md "Acceptance criteria": one dialog frame. From 36rem up every
// dialog but the palette is one panel of one size, whatever it holds, clipping; its body the one
// scroller; no dialog's own class sizes the panel or gives it an overflow. jsdom lays nothing out,
// so these pin the rules; the box itself is the owner's look (UE2). Under 36rem every dialog stays as
// it was, so the under-36rem queries are left out here.

const NARROW = "@media (max-width: 36rem)";

/** `css` with each block opened by `head` cut out, braces matched. */
function without(css: string, head: string): string {
  let out = "";
  let at = 0;
  for (let found = css.indexOf(head, at); found >= 0; found = css.indexOf(head, at)) {
    out += css.slice(at, found);
    let depth = 0;
    let end = css.indexOf("{", found);
    for (; end < css.length; end += 1) {
      depth += css[end] === "{" ? 1 : css[end] === "}" ? -1 : 0;
      if (depth === 0) {
        break;
      }
    }
    at = end + 1;
  }
  return out + css.slice(at);
}

/** Every rule of `css`, one entry per selector of its list, with its declarations. */
function rulesOf(css: string): { selector: string; body: string }[] {
  return Array.from(css.matchAll(/([^{}]+)\{([^{}]*)\}/g)).flatMap((match) =>
    (match[1] ?? "")
      .split(",")
      .map((part) => part.trim().replace(/\s+/g, " "))
      .map((selector) => ({ selector, body: match[2] ?? "" })),
  );
}

const WIDE = rulesOf(without(appCss.replace(/\/\*[\s\S]*?\*\//g, ""), NARROW));

/** The declarations of every wide rule whose selector is `selector` alone. */
function declarations(selector: string): string {
  return WIDE.filter((rule) => rule.selector === selector)
    .map((rule) => rule.body)
    .join("\n");
}

/** The dialogs' own classes, the panel's or its body's, which no rule may size (UE1). */
const OWN = [".decision-dialog", ".confirm-dialog", ".confirm-body", ".card-modal", ".doc-modal", ".split-dialog", ".reference-dialog", ".proposal-modal"];

/** A size or an overflow, never `overflow-wrap`. */
const SIZED = /(^|[\s;])(width|max-width|height|max-height|overflow|overflow-x|overflow-y):/;

/** A selector naming one of the dialogs' own classes, or `.dialog` with another class (or pseudo-class) on the same element. */
function namesADialog(selector: string): boolean {
  return OWN.some((own) => new RegExp(`${own.replace(".", "\\.")}(?![\\w-])`).test(selector)) || /\.dialog(?![\w-])[.:[]/.test(selector);
}

describe("one dialog frame (UE1 of ui-ergonomics)", () => {
  it("gives the panel one width and one height, the viewport less 2rem at most, and clips it (M: `.dialog` back to `max-height`)", () => {
    const panel = declarations(".dialog");
    expect(panel).toMatch(/(^|[\s;])width:\s*min\(var\(--modal-width-xl\), 100vw - 2rem\);/);
    expect(panel).toMatch(/(^|[\s;])height:\s*min\(var\(--modal-height\), 100dvh - 2rem\);/);
    expect(panel).toMatch(/(^|[\s;])overflow:\s*hidden;/);
    expect(panel).not.toMatch(/max-height:/);
    expect(tokensCss).toMatch(/--modal-height:\s*60rem;/);
    expect(tokensCss).toMatch(/--modal-width-xl:\s*75rem;/);
  });

  it("makes the body the one scroller, contained; the head and the acts never shrink", () => {
    const body = declarations(".dialog-body");
    expect(body).toMatch(/overflow-y:\s*auto;/);
    expect(body).toMatch(/overscroll-behavior:\s*contain;/);
    expect(body).toMatch(/min-height:\s*0;/);
    expect(declarations(".dialog-head")).toMatch(/flex:\s*none;/);
    expect(declarations(".dialog-actions")).toMatch(/flex:\s*none;/);
  });

  it("lets no dialog's own class, nor `.dialog` with another, size the panel or give it an overflow", () => {
    expect(WIDE.filter((rule) => namesADialog(rule.selector) && SIZED.test(rule.body)).map((rule) => rule.selector)).toEqual([]);
    // The detector itself: a size or an overflow on each is caught, a content style and a descendant are not.
    const caught = (css: string) => rulesOf(css).filter((rule) => namesADialog(rule.selector) && SIZED.test(rule.body)).length;
    expect(caught(".confirm-dialog { width: min(48rem, 100%); }")).toBe(1);
    expect(caught(".dialog.reference-dialog { width: 50rem; }")).toBe(1);
    expect(caught(".dialog:has(> .issue-view) { overflow: hidden; }")).toBe(1);
    expect(caught(".card-modal { max-height: calc(100dvh - 2rem); }")).toBe(1);
    expect(caught(".confirm-body { overflow-y: auto; }")).toBe(1);
    expect(caught(".confirm-dialog .verbatim { overflow-wrap: anywhere; }")).toBe(0);
    expect(caught(".dialog-host:has(.palette) { padding: 0; }")).toBe(0);
  });

  it("leaves the palette its own box: as tall as it holds, scrolling whole (M: the palette in the frame's 60rem)", () => {
    const palette = declarations(".palette");
    expect(palette).toMatch(/(^|[\s;])height:\s*auto;/);
    expect(palette).toMatch(/max-height:\s*calc\(100vh - 2 \* var\(--space-200\)\);/);
    expect(palette).toMatch(/overflow-y:\s*auto;/);
    expect(appCss.indexOf("\n.palette {")).toBeGreaterThan(appCss.indexOf("\n.dialog {"));
  });
});
