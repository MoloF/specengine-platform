import { describe, expect, it } from "vitest";
import cardItemsSource from "../board/CardItems.tsx?raw";
import documentsSource from "../documents/DocumentsView.tsx?raw";
import citedTextSource from "../markdown/CitedText.tsx?raw";
import graphHomeSource from "../graph/GraphHome.tsx?raw";
import graphViewSource from "../graph/GraphView.tsx?raw";
import pairSlotSource from "../inbox/PairSlot.tsx?raw";
import proposalCardSource from "../inbox/ProposalCard.tsx?raw";
import homeSource from "../overview/HomeView.tsx?raw";
import roundItemSource from "../round/RoundItemCard.tsx?raw";
import deliverySource from "../roadmap/RoadmapDelivery.tsx?raw";
import roadmapSource from "../roadmap/RoadmapView.tsx?raw";
import nodePaneSource from "../tree/NodePane.tsx?raw";
import treeSource from "../tree/TreeView.tsx?raw";
import shellSource from "./Shell.tsx?raw";

// docs/features/handoff-progress.md "Acceptance criteria", S-1: the Roadmap and the Graph leave
// first load. The Shell reaches each view by a dynamic import alone; its types stay `import type`.

/** The Shell's import declarations, one per entry, whitespace folded. */
function importLines(text: string): string[] {
  return Array.from(text.matchAll(/^import\s[^;]*;/gm), (match) => match[0].replace(/\s+/g, " "));
}

describe("the lazy views", () => {
  it.each([
    ["../roadmap/RoadmapView", "RoadmapView"],
    ["../graph/GraphView", "GraphView"],
    // DL19 of docs/features/doc-library.md: Documents, a chunk of its own; M: a static import of DocumentsView.
    ["../documents/DocumentsView", "DocumentsView"],
    // docs/features/comments.md "UI" (first load): Agent tasks, a chunk of its own, room for the comments' glue; M: a static import of TasksView.
    ["../tasks/TasksView", "TasksView"],
  ])("reaches %s by lazy(() => import(...)) only, never by a value import", (path, name) => {
    const fromIt = importLines(shellSource).filter((line) => line.endsWith(`"${path}";`));
    // Any static import of the module is a type import alone.
    for (const line of fromIt) {
      expect(line.startsWith("import type ")).toBe(true);
    }
    // The component itself comes through React's lazy and a dynamic import.
    expect(shellSource).toContain(`const ${name} = lazy(() => import("${path}").then((module) => ({ default: module.${name} })));`);
  });

  it("stands each lazy view in a Suspense whose fallback is its skeleton", () => {
    expect(shellSource).toMatch(/<Suspense key=\{route\.project\} fallback=\{<Skeleton label=\{t\("app\.lazy\.roadmap"\)\}/);
    expect(shellSource).toMatch(/<Suspense key=\{route\.project\} fallback=\{<Skeleton label=\{t\("app\.lazy\.graph"\)\}/);
    expect(shellSource).toMatch(/<Suspense key=\{route\.project\} fallback=\{<Skeleton label=\{t\("app\.lazy\.documents"\)\}/);
    // Nothing else reaches the view's modules: the library's facets ride in its chunk.
    expect(importLines(shellSource).filter((line) => line.includes("/documents/") && !line.startsWith("import type "))).toEqual([]);
  });
});

// docs/features/delivery-analytics.md "Acceptance criteria", DA-7: the Delivery tab's tables are a
// chunk of their own inside the Roadmap's, reached by a dynamic import alone, as the Chain's canvas is.
describe("the Roadmap's lazy tabs (DA-7 of delivery-analytics)", () => {
  it.each([
    ["./RoadmapChain", "RoadmapChain"],
    ["./RoadmapDelivery", "RoadmapDelivery"],
  ])("RoadmapView reaches %s by lazy(() => import(...)) only, never by a value import", (path, name) => {
    const fromIt = importLines(roadmapSource).filter((line) => line.endsWith(`"${path}";`));
    for (const line of fromIt) {
      expect(line.startsWith("import type ")).toBe(true);
    }
    expect(roadmapSource).toContain(`const ${name} = lazy(() => import("${path}").then((module) => ({ default: module.${name} })));`);
  });

  it("stands the Delivery tab in a Suspense whose fallback is its skeleton", () => {
    expect(roadmapSource).toMatch(/<Suspense fallback=\{<Skeleton label=\{t\("roadmap\.delivery\.loading", \{ project \}\)\} lines=\{4\} \/>\}>\s*<RoadmapDelivery project=\{project\} \/>/);
  });
});

// docs/features/delivery-timeline.md "Acceptance criteria", DT10: the Delivery tab's timeline is a
// chunk of its own inside the tab's, reached by a dynamic import alone, standing in a Suspense whose
// fallback is its skeleton, mounted only when Timeline is chosen.
describe("the Delivery tab's lazy timeline (DT10 of delivery-timeline)", () => {
  it("RoadmapDelivery reaches ./RoadmapTimeline by lazy(() => import(...)) only, never by a value import (M: a static import of RoadmapTimeline)", () => {
    const fromIt = importLines(deliverySource).filter((line) => line.endsWith('"./RoadmapTimeline";'));
    for (const line of fromIt) {
      expect(line.startsWith("import type ")).toBe(true);
    }
    expect(deliverySource).toContain('const RoadmapTimeline = lazy(() => import("./RoadmapTimeline").then((module) => ({ default: module.RoadmapTimeline })));');
    expect(deliverySource).not.toMatch(/^import \{[^}]*\bRoadmapTimeline\b[^}]*\} from "\.\/RoadmapTimeline";$/m);
    // Nor any static path to its day arithmetic: it rides in the timeline's chunk.
    expect(importLines(deliverySource).filter((line) => line.endsWith('"./timeline";'))).toEqual([]);
  });

  it("stands the timeline in a Suspense whose fallback is its skeleton, mounted when Timeline is chosen", () => {
    expect(deliverySource).toMatch(
      /view === "tables" \? \(\s*<DeliveryTables project=\{project\} asOf=\{asOf\} \/>\s*\) : \(\s*<Suspense fallback=\{<Skeleton label=\{t\("roadmap\.delivery\.loading", \{ project \}\)\} lines=\{6\} \/>\}>\s*<RoadmapTimeline project=\{project\} asOf=\{asOf\} \/>/,
    );
  });
});

// docs/features/direction-catalog.md "Acceptance criteria", DC-10: a direction's table is a chunk of
// its own, reached from the Spec tree by a dynamic import alone, standing in a Suspense whose fallback
// is its skeleton, inside the node column's pane so the view's heading never waits for it.
describe("the Spec tree's lazy table (DC-10 of direction-catalog)", () => {
  it("TreeView reaches ./DirectionCatalog by lazy(() => import(...)) only, never by a value import", () => {
    const fromIt = importLines(treeSource).filter((line) => line.endsWith('"./DirectionCatalog";'));
    for (const line of fromIt) {
      expect(line.startsWith("import type ")).toBe(true);
    }
    expect(treeSource).toContain('const DirectionCatalog = lazy(() => import("./DirectionCatalog").then((module) => ({ default: module.DirectionCatalog })));');
    // M: `import { DirectionCatalog } from "./DirectionCatalog";` beside the lazy one.
    expect(treeSource).not.toMatch(/^import \{[^}]*\bDirectionCatalog\b[^}]*\} from "\.\/DirectionCatalog";$/m);
  });

  it("stands the table in a Suspense whose fallback is its skeleton, inside NoNodePane", () => {
    expect(treeSource).toMatch(
      /<NoNodePane>\s*<Suspense fallback=\{<Skeleton label=\{t\("tree\.catalog\.loading", \{ direction \}\)\} lines=\{6\} \/>\}>\s*<DirectionCatalog key=\{JSON\.stringify\(listing\)\} project=\{project\} kinds=\{listing\}/,
    );
  });
});

// docs/features/department-overview.md "Acceptance criteria", DO7: the Overview's blocks are a chunk
// of their own, reached from HomeView by a dynamic import alone, standing in a Suspense whose fallback
// is their skeleton under the view's heading, so first load never holds them.
describe("the Overview's lazy blocks (DO7 of department-overview)", () => {
  it("HomeView reaches ./DepartmentOverview by lazy(() => import(...)) only, never by a value import", () => {
    const fromIt = importLines(homeSource).filter((line) => line.endsWith('"./DepartmentOverview";'));
    for (const line of fromIt) {
      expect(line.startsWith("import type ")).toBe(true);
    }
    expect(homeSource).toContain('const DepartmentOverview = lazy(() => import("./DepartmentOverview").then((module) => ({ default: module.DepartmentOverview })));');
    // M: `import { DepartmentOverview } from "./DepartmentOverview";` beside the lazy one.
    expect(homeSource).not.toMatch(/^import \{[^}]*\bDepartmentOverview\b[^}]*\} from "\.\/DepartmentOverview";$/m);
    // The Shell reaches the blocks only through HomeView.
    expect(importLines(shellSource).filter((line) => line.includes("DepartmentOverview"))).toEqual([]);
  });

  it("stands the blocks in a Suspense whose fallback is their skeleton, after the view's heading", () => {
    expect(homeSource).toMatch(
      /<Suspense fallback=\{<Skeleton label=\{t\("home\.department\.loading", \{ project \}\)\} lines=\{6\} \/>\}>\s*<DepartmentOverview project=\{project\} workspace=\{workspace\} module=\{module\} workspaces=\{workspaces\} \/>/,
    );
    expect(homeSource.indexOf("<Suspense")).toBeGreaterThan(homeSource.indexOf('t("home.title")'));
  });
});

// docs/features/collision-pairs.md "Acceptance criteria", PP10: a collision pair's view is a chunk of
// its own, reached by a dynamic import alone in src/inbox/PairSlot.tsx, which stands it in a Suspense
// whose fallback is its skeleton; the Inbox's card, a Questions item and a task's Answer… reach it
// only through that slot, never by a value import of the view.
describe("the collision pair's lazy view (PP10 of collision-pairs)", () => {
  it("PairSlot reaches ./PairView by lazy(() => import(...)) only, never by a value import", () => {
    const fromIt = importLines(pairSlotSource).filter((line) => line.endsWith('"./PairView";'));
    for (const line of fromIt) {
      expect(line.startsWith("import type ")).toBe(true);
    }
    expect(pairSlotSource).toContain('const PairView = lazy(() => import("./PairView"));');
    expect(pairSlotSource).toMatch(/<Suspense fallback=\{<Skeleton label=\{t\("inbox\.pair\.label"\)\} lines=\{4\} \/>\}>\s*<PairView pair=\{pair\} evidence=\{evidence\} onOpen=\{openDocFrom\} \/>/);
  });

  it.each([
    ["ProposalCard.tsx", proposalCardSource, '"./PairSlot";'],
    ["RoundItemCard.tsx", roundItemSource, '"../inbox/PairSlot";'],
    ["CardItems.tsx", cardItemsSource, '"../inbox/PairSlot";'],
  ])("%s imports no PairView and stands the pair through PairSlot alone", (_name, text, slot) => {
    // M: `import PairView from "./PairView";` in ProposalCard.tsx.
    expect(importLines(text).filter((line) => line.includes("PairView"))).toEqual([]);
    expect(text).not.toContain('import("./PairView")');
    expect(text).not.toContain('import("../inbox/PairView")');
    expect(importLines(text).filter((line) => line.endsWith(slot))).toEqual([`import { PairSlot } from ${slot}`]);
    expect(text).toMatch(/<PairSlot pair=\{\w+\.pair\} evidence=\{\w+\.evidence\} \/>/);
  });
});

// docs/features/scope-rings.md "Acceptance criteria", SR8: the Rings view is a chunk of its own,
// reached from the Graph's home by a dynamic import alone, standing in a Suspense whose fallback is
// its skeleton; the home is the Graph view's, itself out of first load, and nothing else reaches it.
describe("the Graph home's lazy Rings view (SR8 of scope-rings)", () => {
  it("GraphHome reaches ../rings/RingsView by lazy(() => import(...)) only, never by a value import", () => {
    const fromIt = importLines(graphHomeSource).filter((line) => line.endsWith('"../rings/RingsView";'));
    for (const line of fromIt) {
      expect(line.startsWith("import type ")).toBe(true);
    }
    expect(graphHomeSource).toContain('const RingsView = lazy(() => import("../rings/RingsView").then((module) => ({ default: module.RingsView })));');
    // M: `import { RingsView } from "../rings/RingsView";` beside the lazy one.
    expect(graphHomeSource).not.toMatch(/^import \{[^}]*\bRingsView\b[^}]*\} from "\.\.\/rings\/RingsView";$/m);
    // The Graph view mounts the home; neither it nor the Shell reaches the rings by any import.
    expect(importLines(graphViewSource).filter((line) => line.endsWith('"./GraphHome";'))).toEqual(['import { GraphHome } from "./GraphHome";']);
    for (const text of [graphViewSource, shellSource]) {
      expect(importLines(text).filter((line) => line.includes("rings/"))).toEqual([]);
      expect(text).not.toContain('import("../rings/');
    }
  });

  it("stands the view in a Suspense whose fallback is its skeleton", () => {
    expect(graphHomeSource).toMatch(/<Suspense fallback=\{<Skeleton label=\{t\("rings\.loading"\)\} lines=\{6\} \/>\}>\s*<RingsView project=\{project\} \/>/);
  });
});

// docs/features/corpus-map.md "Acceptance criteria", CM11: the Map view and its layout engine are a
// chunk of their own, reached from the Graph's home by a dynamic import alone, standing in a Suspense
// whose fallback is its skeleton; neither the Graph view nor the Shell reaches src/map/ by any import.
// M: a static import of MapView.
describe("the Graph home's lazy Map view (CM11 of corpus-map)", () => {
  it("GraphHome reaches ../map/MapView by lazy(() => import(...)) only, never by a value import", () => {
    const fromIt = importLines(graphHomeSource).filter((line) => line.includes('"../map/'));
    for (const line of fromIt) {
      expect(line.startsWith("import type ")).toBe(true);
    }
    expect(graphHomeSource).toContain('const MapView = lazy(() => import("../map/MapView").then((module) => ({ default: module.MapView })));');
    expect(graphHomeSource).not.toMatch(/^import \{[^}]*\bMapView\b[^}]*\} from "\.\.\/map\/MapView";$/m);
    for (const text of [graphViewSource, shellSource]) {
      expect(importLines(text).filter((line) => line.includes("/map/"))).toEqual([]);
      expect(text).not.toContain('import("../map/');
    }
  });

  it("stands the view in a Suspense whose fallback is its skeleton, the Map first", () => {
    expect(graphHomeSource).toMatch(/<Suspense fallback=\{<Skeleton label=\{t\("map\.loading"\)\} lines=\{6\} \/>\}>\s*<MapView project=\{project\} \/>/);
    expect(graphHomeSource).toContain('const VIEWS: readonly GraphHomeView[] = ["map", "rings"];');
  });
});

// docs/canon/ui-languages.md "Size": Documents' chrome joins first load (docs/canon/spec-library.md
// "The screen"), so the Spec tree's Bindings tab, its lock diffs and drift lines, leaves it: a chunk of
// its own, reached from NodePane by a dynamic import alone, standing in a Suspense whose fallback is
// the tab's own skeleton. M: a static import of BindingsPanel.
describe("the Spec tree's lazy Bindings tab (doc-library's first-load move)", () => {
  it("NodePane reaches ./BindingsPanel by lazy(() => import(...)) only, never by a value import", () => {
    const fromIt = importLines(nodePaneSource).filter((line) => line.endsWith('"./BindingsPanel";'));
    for (const line of fromIt) {
      expect(line.startsWith("import type ")).toBe(true);
    }
    expect(nodePaneSource).toContain('const BindingsPanel = lazy(() => import("./BindingsPanel").then((module) => ({ default: module.BindingsPanel })));');
    expect(nodePaneSource).toMatch(/<Suspense fallback=\{<Skeleton label=\{t\("tree\.bindings\.loading", \{ ref: nodeRef \}\)\} lines=\{4\} \/>\}>\s*<BindingsPanel project=\{project\} nodeRef=\{nodeRef\} onFollow=\{onFollow\} \/>/);
  });
});

// docs/features/specengine-guide.md "Acceptance criteria", GU14; docs/canon/ui-languages.md "Size": the
// guide's views stay out of first load. A topic's page is a chunk of its own, reached from the Shell by
// a dynamic import alone, standing in a Suspense whose fallback is its skeleton; the shelf rides in
// Documents' chunk, imported by DocumentsView alone. M: a static import of GuideTopicView in the Shell.
describe("the guide's lazy views (GU14 of specengine-guide)", () => {
  it("reaches ../guide/GuideTopicView by lazy(() => import(...)) only, never by a value import; nothing of src/guide/ statically", () => {
    expect(importLines(shellSource).filter((line) => line.includes("/guide/"))).toEqual([]);
    expect(shellSource).toContain('const GuideTopicView = lazy(() => import("../guide/GuideTopicView").then((module) => ({ default: module.GuideTopicView })));');
    expect(shellSource).not.toMatch(/^import \{[^}]*\bGuideTopicView\b[^}]*\} from "\.\.\/guide\/GuideTopicView";$/m);
  });

  it("stands the topic in a Suspense whose fallback is its skeleton", () => {
    expect(shellSource).toMatch(/<Suspense key=\{`\$\{route\.project\}\/\$\{guideTopic\.topic\}`\} fallback=\{<Skeleton label=\{t\("app\.lazy\.guide"\)\} lines=\{6\} \/>\}>\s*<GuideTopicView /);
  });

  it("puts the shelf in Documents' chunk: DocumentsView imports GuideShelf, nothing else of src/guide/", () => {
    expect(importLines(documentsSource).filter((line) => line.includes("/guide/"))).toEqual(['import { GuideShelf } from "../guide/GuideShelf";']);
  });

  it("reaches a plain text's guide citations by a dynamic import alone: CitedText, in first load, holds none of their scanning (M: a static import of GuideCitedText)", () => {
    expect(importLines(citedTextSource).filter((line) => line.includes("GuideCitedText") || line.endsWith('"./guide";'))).toEqual(['import type { Shown } from "./GuideCitedText";']);
    expect(citedTextSource).toContain('const GuideCitedText = lazy(() => import("./GuideCitedText").then((module) => ({ default: module.GuideCitedText })));');
    expect(citedTextSource).toMatch(/<Suspense fallback=\{shown\(text\)\}>\s*<GuideCitedText text=\{text\} links=\{links\} shown=\{shown\} \/>/);
  });
});

// docs/features/comments.md "UI" and CM18 ("the first load stays under the bar"); docs/canon/ui-languages.md
// "Size": the comments stay out of first load. The part arrives in a chunk of its own through
// src/comments/lazy.tsx, the one module the work item, the document view and the proposal pane import
// of src/comments/; Mentions and the nav's badge are the Shell's lazy imports. No module outside
// src/comments/ imports any other of it statically. M: a static import of CommentsPart or MentionsView.
const appSources = import.meta.glob<string>(["/src/**/*.{ts,tsx}", "!/src/**/*.test.{ts,tsx}", "!/src/comments/**"], { query: "?raw", import: "default", eager: true });
const commentsLazySource = Object.values(import.meta.glob<string>("/src/comments/lazy.tsx", { query: "?raw", import: "default", eager: true }))[0] ?? "";

describe("the comments' lazy chunks (CM18 of comments)", () => {
  it("reaches the Comments part by lazy(() => import(...)) alone, in src/comments/lazy.tsx", () => {
    expect(commentsLazySource).toContain('const CommentsPart = lazy(() => import("./CommentsPart").then((module) => ({ default: module.CommentsPart })));');
    expect(importLines(commentsLazySource).filter((line) => line.includes("CommentsPart"))).toEqual([]);
  });

  it("imports nothing of src/comments/ statically outside it but lazy.tsx; the Shell reaches Mentions and its badge lazily", () => {
    const statics = Object.entries(appSources).flatMap(([path, text]) =>
      importLines(text)
        .filter((line) => !line.startsWith("import type ") && /\/comments\/(?!lazy";)/.test(line))
        .map((line) => `${path}: ${line}`),
    );
    expect(statics).toEqual([]);
    expect(Object.keys(appSources).filter((path) => (appSources[path] ?? "").includes('from "../comments/lazy";')).sort()).toEqual([
      "/src/board/CardPanel.tsx",
      "/src/doc/DocBody.tsx",
      "/src/inbox/ClosedProposal.tsx",
      "/src/inbox/ProposalCard.tsx",
    ]);
    expect(shellSource).toContain('const MentionsView = lazy(() => import("../comments/MentionsView").then((module) => ({ default: module.MentionsView })));');
    expect(shellSource).toContain('const MentionsBadge = lazy(() => import("../comments/MentionsBadge").then((module) => ({ default: module.MentionsBadge })));');
  });

  it("brings the comments' English with their chunks alone: src/i18n/enComments is imported by the three chunk entries, nothing of first load (M: an import of it in the Shell)", () => {
    const every = import.meta.glob<string>(["/src/**/*.{ts,tsx}", "!/src/**/*.test.{ts,tsx}"], { query: "?raw", import: "default", eager: true });
    const importers = Object.keys(every).filter((path) => importLines(every[path] ?? "").some((line) => !line.startsWith("import type ") && (/i18n\/enComments";$/.test(line) || line.endsWith('from "./enComments";'))));
    // The list of this tab's acts, a lazy chunk too (docs/features/ui-notifications.md "Rules and edge cases"): a comment's row reads in words.
    expect(importers.sort()).toEqual(["/src/app/NotificationsPanel.tsx", "/src/comments/CommentsPart.tsx", "/src/comments/MentionsBadge.tsx", "/src/comments/MentionsView.tsx"]);
  });
});

// docs/features/work-references.md "UI" (Language: "first load stays under 845 000 B") and RF21;
// docs/canon/ui-languages.md "Size": the references stay out of first load. The part arrives in a
// chunk of its own through src/references/lazy.tsx, the one module the work item, the document view
// and the proposal pane import of src/references/; its reads, its upload and its English ride in that
// chunk alone, `HttpClient` reaching ./referencesHttp by a dynamic import. M: a static import of
// ReferencesPart, of the references' requests or of their English in first load.
const outsideReferences = import.meta.glob<string>(["/src/**/*.{ts,tsx}", "!/src/**/*.test.{ts,tsx}", "!/src/references/**"], { query: "?raw", import: "default", eager: true });
const everySource = import.meta.glob<string>(["/src/**/*.{ts,tsx}", "!/src/**/*.test.{ts,tsx}"], { query: "?raw", import: "default", eager: true });

describe("the references' lazy chunk (RF21 of work-references)", () => {
  it("reaches the References part by lazy(() => import(...)) alone, in src/references/lazy.tsx", () => {
    const lazySource = everySource["/src/references/lazy.tsx"] ?? "";
    expect(lazySource).toContain('const ReferencesPart = lazy(() => import("./ReferencesPart").then((module) => ({ default: module.ReferencesPart })));');
    expect(importLines(lazySource).filter((line) => line.includes("ReferencesPart"))).toEqual([]);
  });

  it("imports nothing of src/references/ statically outside it but lazy.tsx, from the four places the part stands", () => {
    const statics = Object.entries(outsideReferences).flatMap(([path, text]) =>
      importLines(text)
        .filter((line) => !line.startsWith("import type ") && /\/references\/(?!lazy";)/.test(line))
        .map((line) => `${path}: ${line}`),
    );
    expect(statics).toEqual([]);
    expect(Object.keys(outsideReferences).filter((path) => (outsideReferences[path] ?? "").includes('from "../references/lazy";')).sort()).toEqual([
      "/src/board/CardPanel.tsx",
      "/src/doc/DocBody.tsx",
      "/src/inbox/ClosedProposal.tsx",
      "/src/inbox/ProposalCard.tsx",
    ]);
  });

  it("brings the references' English, reads and requests with the chunk alone (M: an import of any in first load)", () => {
    const importers = (pattern: RegExp) => Object.keys(everySource).filter((path) => importLines(everySource[path] ?? "").some((line) => !line.startsWith("import type ") && pattern.test(line))).sort();
    expect(importers(/(i18n\/enReferences|\.\/enReferences)";$/)).toEqual(["/src/app/NotificationsPanel.tsx", "/src/references/ReferencesPart.tsx"]);
    expect(importers(/referenceQueries";$/).every((path) => path.startsWith("/src/references/"))).toBe(true);
    expect(importers(/referencesHttp";$/)).toEqual([]);
    expect(everySource["/src/api/http.ts"] ?? "").toContain('return import("./referencesHttp");');
  });
});

// docs/features/ui-ergonomics.md "Rules and edge cases": Questions' item modal is a lazy chunk, no
// first-load module importing it; QuestionsView reaches it by a dynamic import alone. M: a static import.
describe("the Questions item modal's lazy chunk (UE5 of ui-ergonomics)", () => {
  it("reaches round/ProposalModal by lazy(() => import(...)) in QuestionsView alone", () => {
    const questions = everySource["/src/round/QuestionsView.tsx"] ?? "";
    expect(questions).toContain('const ProposalModal = lazy(() => import("./ProposalModal").then((module) => ({ default: module.ProposalModal })));');
    const statics = Object.entries(everySource).flatMap(([path, text]) => importLines(text).filter((line) => !line.startsWith("import type ") && /ProposalModal";$/.test(line)).map((line) => `${path}: ${line}`));
    expect(statics).toEqual([]);
  });
});

// docs/features/ui-notifications.md "Acceptance criteria", NT15: the list of this tab's acts is a chunk
// of its own, reached by the header's button through a dynamic import alone; no first-load module
// imports it. M: import the panel eagerly.
describe("the notifications list's lazy chunk (NT15 of ui-notifications)", () => {
  it("reaches app/NotificationsPanel by lazy(() => import(...)) in NotificationsButton alone", () => {
    const button = everySource["/src/app/NotificationsButton.tsx"] ?? "";
    expect(button).toContain('const NotificationsPanel = lazy(() => import("./NotificationsPanel").then((module) => ({ default: module.NotificationsPanel })));');
    const statics = Object.entries(everySource).flatMap(([path, text]) => importLines(text).filter((line) => !line.startsWith("import type ") && /NotificationsPanel";$/.test(line)).map((line) => `${path}: ${line}`));
    expect(statics).toEqual([]);
  });
});
