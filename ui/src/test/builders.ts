import type {
  FeedDocument,
  FeedEntry,
  FeedNeedsMe,
  AssumedNode,
  AssumedProposal,
  AssumesRow,
  BindingRow,
  BundleBindingRow,
  BundleClaim,
  BundleClaimItem,
  BundleItem,
  BundleLayers,
  BundleView,
  ClaimsSummary,
  Card,
  CardColumnCount,
  CardCounts,
  CardFlow,
  CardFlowCount,
  CardList,
  CardPractice,
  CardRow,
  CardWrite,
  CheckCounts,
  CheckFinding,
  CheckReport,
  CatalogChange,
  CatalogDocument,
  CatalogRow,
  Cited,
  CommentDocument,
  CommentList,
  BlobStored,
  Reference,
  ReferenceList,
  DeliveryCounts,
  DeliveryDocument,
  DeliveryLate,
  DeliveryTask,
  DriftRow,
  FlowEdge,
  FlowGap,
  FlowNode,
  FlowView,
  GraphEdge,
  GraphNode,
  GraphView,
  GuideIndex,
  GuidePage,
  GuideRule,
  GuideTopic,
  HealthAssumes,
  HealthDrift,
  HealthOrphan,
  HealthOrphans,
  HealthReport,
  HealthUnbound,
  HistoryEntry,
  InboxEntry,
  LibraryChange,
  LibraryDecision,
  LibraryDocument,
  LibraryRow,
  LinkUsage,
  MapDocument,
  MapEdge,
  MapNode,
  Proposal,
  Ring,
  RingSector,
  RingsDocument,
  RoadmapDocument,
  RoadmapGroup,
  RoadmapItem,
  RoadmapSum,
  RoundItem,
  RoundSheet,
  SearchHit,
  SearchResults,
  ShownHistory,
  ShownLink,
  ShownNode,
  TaskListEntry,
  TaskPackage,
  TaskProposal,
  TaskRun,
  TestedRow,
  TraceCard,
  TraceDocument,
  TraceNode,
  TreeNode,
  TreeView,
  UnappliedAmendment,
  UnboundCoverage,
  UnboundMarker,
  UnboundRow,
  Workspace,
  WorkspaceDocument,
  WorkspaceModule,
} from "../api/types";

/** A whole review document for tests; omitted keys null or empty as the review JSON gives them. */
export function aProposal(fields: Partial<Proposal> & { id: string }): Proposal {
  return {
    project: "alpha",
    kind: "update",
    status: "open",
    target_id: null,
    target_path: null,
    worktree: null,
    branch: "main",
    base_commit: null,
    base_hash: null,
    base_text: null,
    new_text: null,
    patch_hash: null,
    rationale: null,
    author: null,
    diagnostics: [],
    diff: null,
    preview: null,
    conflict: null,
    revisions: null,
    drift: null,
    decided_by: null,
    decided_at: null,
    decision_note: null,
    applied_commit: null,
    created_at: "2026-10-01T10:00:00Z",
    updated_at: "2026-10-01T10:00:00Z",
    target_ids: [],
    severity: "normal",
    gap_type: null,
    summary: `Summary of ${fields.id}`,
    gist: null,
    matters: null,
    working_answer: null,
    price_of_other: null,
    evidence: [],
    pair: null,
    options: [],
    recommendation: null,
    distinct_from: [],
    linked: null,
    record_id: null,
    record_path: null,
    record_title: null,
    record_text: null,
    choice: null,
    task_id: null,
    staged: null,
    staged_at: null,
    interpretation: null,
    card_id: null,
    why: null,
    comment_id: null,
    ref_id: null,
    similar: null,
    notes: [],
    cited: null,
    ...fields,
  };
}

/** A review document's line in the inbox, its fields passed through (the stub cuts nothing). */
export function entryOf(proposal: Proposal): InboxEntry {
  const target = proposal.target_id ?? proposal.target_ids[0] ?? "";
  return {
    id: proposal.id ?? "",
    kind: proposal.kind ?? "",
    status: proposal.status ?? "",
    target_id: target,
    target_ids: proposal.target_ids.length > 0 ? [...proposal.target_ids] : target === "" ? [] : [target],
    branch: proposal.branch ?? "",
    created_at: proposal.created_at ?? "",
    rationale: proposal.rationale,
    severity: proposal.severity,
    summary: proposal.summary,
    gist: proposal.gist,
    record_id: proposal.record_id,
    staged_at: proposal.staged_at,
  };
}

/** `spec review PR --json` for a PR the queue lacks (exit 1, the daemon's 404 as data). */
export function noReview(id: string): Proposal {
  return {
    id: null,
    project: null,
    kind: null,
    status: null,
    target_id: null,
    target_path: null,
    worktree: null,
    branch: null,
    base_commit: null,
    base_hash: null,
    base_text: null,
    new_text: null,
    patch_hash: null,
    rationale: null,
    author: null,
    diagnostics: null,
    diff: null,
    preview: null,
    conflict: null,
    revisions: null,
    drift: null,
    decided_by: null,
    decided_at: null,
    decision_note: null,
    applied_commit: null,
    created_at: null,
    updated_at: null,
    target_ids: [],
    severity: null,
    gap_type: null,
    summary: null,
    gist: null,
    matters: null,
    working_answer: null,
    price_of_other: null,
    evidence: [],
    pair: null,
    options: [],
    recommendation: null,
    distinct_from: [],
    linked: null,
    record_id: null,
    record_path: null,
    record_title: null,
    record_text: null,
    choice: null,
    task_id: null,
    staged: null,
    staged_at: null,
    interpretation: null,
    card_id: null,
    why: null,
    comment_id: null,
    ref_id: null,
    similar: null,
    notes: [`no proposal \`${id}\` in this project's queue`],
    cited: null,
  };
}

/** A whole inbox entry for tests. */
export function anEntry(fields: Partial<Proposal> & { id: string }): InboxEntry {
  return entryOf(aProposal(fields));
}

/** A whole shown node for tests. */
export function aNode(fields: Partial<ShownNode> & Pick<ShownNode, "id">): ShownNode {
  return {
    kind: "widget",
    title: `Title of ${fields.id ?? "the node"}`,
    path: "docs/spec/a.md",
    line: 1,
    end_line: 3,
    status: null,
    rev: 1,
    tokens_est: 10,
    archived: false,
    utf8: true,
    sections: [],
    // A non-UTF-8 file's whole-file node has none (docs/features/norm-hash.md "Data").
    norm_hash: fields.utf8 === false ? null : "b3:1111111111111111111111111111111111111111111111111111111111111111",
    span_hash: "b3:0000000000000000000000000000000000000000000000000000000000000000",
    text: `## ${fields.id ?? "Node"}\n\nCurrent text.\n`,
    truncated: false,
    omitted: null,
    ancestors: [],
    links: null,
    bindings: null,
    history: null,
    ...fields,
  };
}

/** One history entry for tests: a hand commit unless told, absent keys null (docs/features/node-history.md "Acceptance criteria", NH12). */
export function aHistoryEntry(fields: Partial<HistoryEntry> & Pick<HistoryEntry, "id">): HistoryEntry {
  return {
    source: "commit",
    at: "2026-01-01T10:00:00Z",
    change: "hand",
    created: false,
    rev: 1,
    rev_before: 1,
    by: "Ann Owner <ann@example.org>",
    by_name: "Ann Owner",
    proposal: null,
    proposed_by: null,
    proposer: null,
    record: null,
    title: null,
    rationale: null,
    ...fields,
  };
}

/** A shown node's history for tests: the entries, not truncated, nothing omitted unless told. */
export function aHistory(entries: HistoryEntry[], fields: Partial<ShownHistory> = {}): ShownHistory {
  return { entries, truncated: false, omitted: 0, ...fields };
}

/** One tree row for tests: a live document at the given depth. */
export function aTreeNode(fields: Partial<TreeNode> & Pick<TreeNode, "id" | "depth">): TreeNode {
  return {
    kind: "widget",
    title: `Title of ${fields.id ?? "the node"}`,
    path: `docs/spec/${(fields.id ?? "node").toLowerCase()}.md`,
    line: 1,
    parent: null,
    mark: null,
    status: null,
    rev: 1,
    tokens_est: 10,
    archived: false,
    ...fields,
  };
}

/** A whole tree for tests: every key present, the rows as given. */
export function aTreeView(nodes: TreeNode[], fields: Partial<TreeView> = {}): TreeView {
  return {
    ref: null,
    reason: null,
    notes: [],
    depth: null,
    kinds: [],
    archive: false,
    left_out: { generated: 0, tier3: 0 },
    truncated: false,
    nodes,
    ...fields,
  };
}

/** One link of a shown node for tests: resolved unless told otherwise. */
export function aLink(fields: Partial<ShownLink> & Pick<ShownLink, "type" | "written">): ShownLink {
  return {
    origin: "frontmatter",
    at: null,
    name: fields.written,
    // The other end's title and kind (docs/features/doc-modal.md "Acceptance criteria", DM-1): none unless told.
    title: null,
    end_kind: null,
    path: "docs/spec/a.md",
    line: 2,
    state: "resolved",
    reason: null,
    ...fields,
  };
}

/** One search hit for tests. */
export function aSearchHit(fields: Partial<SearchHit> & Pick<SearchHit, "id">): SearchHit {
  return {
    kind: "widget",
    title: `Title of ${fields.id ?? "the node"}`,
    path: "docs/spec/a.md",
    line: 1,
    ord: 0,
    archived: false,
    snippet: { segments: [{ text: "some ", hit: false }, { text: "text", hit: true }], cut_start: false, cut_end: false },
    ...fields,
  };
}

/** Search results for tests: every key present. */
export function aSearchResults(hits: SearchHit[], fields: Partial<SearchResults> = {}): SearchResults {
  return {
    archive: false,
    hits,
    kinds: [],
    limit: 20,
    notes: [],
    query: "text",
    tier3_left_out: 0,
    truncated: false,
    ...fields,
  };
}

/** One bundle item for tests. */
export function aBundleItem(fields: Partial<BundleItem> & Pick<BundleItem, "name">): BundleItem {
  return {
    kind: "widget",
    title: `Title of ${fields.name}`,
    path: "docs/spec/a.md",
    line: 1,
    form: "text",
    status: null,
    via: null,
    working_answer: null,
    tokens_est: 10,
    archived: false,
    ...fields,
  };
}

/** A layer 11 item for tests: a header and summary claimed by `implements` on the same item, once; omitted keys as given. */
export function aClaimItem(fields: Partial<Omit<BundleClaimItem, "claim">> & Pick<BundleClaimItem, "name"> & { claim?: Partial<BundleClaim> | null }): BundleClaimItem {
  const { claim, ...item } = fields;
  return {
    ...aBundleItem({ form: "summary", ...item }),
    claim:
      claim === null
        ? null
        : { relation: "implements", scope: "same_item", file: "src/counter.rs", symbol: "crate::counter::f", item_kind: "function_item", line: 10, sites: 1, ...claim },
  };
}

/** Layer 11's claims line and counts for tests: nothing unplaced, no counts, so no also line placed; omitted keys as given. */
export function aClaimsSummary(fields: Partial<ClaimsSummary> = {}): ClaimsSummary {
  return { unplaced: [], more: 0, pointer: null, mentions: [], mentions_more: 0, file_mentions: 0, unresolved: 0, verifies: 0, also_placed: false, ...fields };
}

/** One code binding row for tests: an item judged in sync, exactly anchored; omitted keys as given. */
export function aBindingRow(fields: Partial<BindingRow> & Pick<BindingRow, "node">): BindingRow {
  return {
    relation: "implements",
    file: "src/a.rs",
    kind: "item",
    symbol: "crate::a::run",
    item_kind: "function_item",
    line: 10,
    end_line: 20,
    signature: "pub fn run()",
    layer: "a",
    sync: "ok",
    category: null,
    detail: null,
    anchor: { state: "exact", from: null, candidates: null },
    ...fields,
  };
}

/** A row the bundle placed for tests: the row, then its token estimate. */
export function aBundleRow(fields: Partial<BundleBindingRow> & Pick<BundleBindingRow, "node">): BundleBindingRow {
  const { tokens_est: tokens, ...row } = fields;
  return { ...aBindingRow(row), tokens_est: tokens ?? 12 };
}

/** The eleven layers, empty unless given. */
export function someLayers(layers: Partial<BundleLayers> = {}): BundleLayers {
  return {
    targets: [],
    open_questions: [],
    ancestors: [],
    criteria: [],
    bindings: [],
    decisions: [],
    neighbours: [],
    terms: [],
    tests: [],
    practices: [],
    claims: [],
    ...layers,
  };
}

/** A whole bundle for tests: one target, its body. */
export function aBundle(refs: string[], fields: Partial<BundleView> = {}): BundleView {
  const body = `# Bundle: ${refs.join(", ")}\n\n## Targets\n${refs.join("\n")}\n`;
  return {
    refs,
    reason: null,
    notes: [],
    task: null,
    budget: 2000,
    tokens: 12,
    chars: body.length,
    bytes: body.length,
    bundle_hash: "b3:1111111111111111111111111111111111111111111111111111111111111111",
    body,
    layers: someLayers({ targets: refs.map((name) => aBundleItem({ name })) }),
    tail: [],
    more: 0,
    claims_summary: null,
    ...fields,
  };
}

/** A row's line above 0, as `spec flow` words it; the policy keeps this file off the mocks, so `src/mocks/flow.test.ts` holds this table to theirs. */
export const GAP_REMEDIES: Readonly<Record<string, string>> = {
  "no-start": "no step here is a start: match the flow's first step in [[flow.start]], or, reading a part, add a follows link into it from outside",
  "two-starts": "more than one start: narrow [[flow.start]] to one",
  unreachable: "no path from a start reaches it: add a follows link on it, naming a step before it",
  "no-way-to-end": "no path from it reaches an end: have a later step follow it, or match it in [[flow.end]]",
  "trap-cycle": "a loop with no way out: have a step outside it follow a member, or match a member in [[flow.end]]",
  "unjoined-parallel": "a parallel fork with one branch, or branches that never meet: add a branch, or a later step following them all",
  "cycle-no-repeat": "a loop with no repeat edge: write the edge closing it as {to: ID, kind: repeat}",
  "definition-unused": "no document uses it: add a uses link to it, or drop it from [[flow.definition]]",
  "definition-once": "only one document uses it: add a uses link from a second document, or fold it into that document",
  "supply-unfed": "these only supply each other: add a supplies link into them from a node outside",
};

/** A measured gap row for tests: above 0 it carries its remedy, at 0 `null`, as the daemon sends it. */
export function aFlowGap(code: string, items: string[][] = [], fields: Partial<FlowGap> = {}): FlowGap {
  // Each member untitled unless told (docs/features/doc-modal.md "Acceptance criteria", DM-3): `titles` has `items`' shape.
  const titles = items.map((item) => item.map(() => null));
  return { code, state: "measured", count: items.length, items, titles, cause: items.length > 0 ? (GAP_REMEDIES[code] ?? null) : null, ...fields };
}

/** The ten gap rows in table order, all measured at 0, `rows` replacing theirs by code. */
export function tenGapRows(rows: FlowGap[] = []): FlowGap[] {
  const codes = ["no-start", "two-starts", "unreachable", "no-way-to-end", "trap-cycle", "unjoined-parallel", "cycle-no-repeat", "definition-unused", "definition-once", "supply-unfed"];
  return codes.map((code) => rows.find((row) => row.code === code) ?? aFlowGap(code));
}

/** One box of a flow read for tests: a live step, not a group. */
export function aFlowNode(fields: Partial<FlowNode> & Pick<FlowNode, "id" | "distance">): FlowNode {
  return {
    kind: "widget",
    title: `Title of ${fields.id ?? "the node"}`,
    path: `docs/spec/${(fields.id ?? "node").toLowerCase()}.md`,
    line: 1,
    group: null,
    stage: null,
    start: false,
    end: false,
    in_flow: true,
    holds: 0,
    inner: [],
    gaps: 0,
    rollup: null,
    counts: null,
    ...fields,
  };
}

/** One edge of a flow read for tests: a plain edge of an invented type, written once. */
export function aFlowEdge(fields: Partial<FlowEdge> & Pick<FlowEdge, "from" | "to">): FlowEdge {
  return {
    type: "alpha_link",
    kind: null,
    when: null,
    count: 1,
    path: `docs/spec/${fields.to.toLowerCase()}.md`,
    line: 3,
    ...fields,
  };
}

/**
 * The served `types` of a test's flow reads: the stub's two invented types and a third, in the order
 * the daemon would serve its own (docs/features/flow-scenario.md D3); never a real link type's name.
 */
export const FLOW_TYPES: readonly string[] = ["alpha_link", "beta_link", "gamma_link"];

/** A whole flow read for tests: every key present, the ten rows at 0, the served types, no cut. */
export function aFlowView(nodes: FlowNode[], edges: FlowEdge[], fields: Partial<FlowView> = {}): FlowView {
  return {
    root: null,
    reason: null,
    depth: 0,
    notes: [],
    left_out: { generated: 0, tier3: 0 },
    truncated: false,
    omitted_nodes: 0,
    omitted_edges: 0,
    not_in_flow: null,
    types: [...FLOW_TYPES],
    gaps: tenGapRows(),
    nodes,
    edges,
    ...fields,
  };
}

/** One reached node for tests: a live document. */
export function aGraphNode(fields: Partial<GraphNode> & Pick<GraphNode, "id" | "distance">): GraphNode {
  return {
    kind: "widget",
    title: `Title of ${fields.id ?? "the node"}`,
    path: `docs/spec/${(fields.id ?? "node").toLowerCase()}.md`,
    line: 1,
    archived: false,
    ...fields,
  };
}

/** One edge for tests: resolved, written where its source is. */
export function aGraphEdge(fields: Partial<GraphEdge> & Pick<GraphEdge, "src" | "type" | "dst">): GraphEdge {
  return {
    written: fields.dst ?? "R-404",
    path: `docs/spec/${(fields.src ?? "node").toLowerCase()}.md`,
    line: 3,
    state: "resolved",
    reason: null,
    ...fields,
  };
}

/** A whole graph answer for tests: every key present; two invented types followed outgoing. */
export function aGraphView(nodes: GraphNode[], edges: GraphEdge[], fields: Partial<GraphView> = {}): GraphView {
  return {
    ref: nodes[0]?.id ?? "R-1",
    reason: null,
    impact: false,
    both: false,
    kinds: null,
    types: [
      { type: "zeta_type", direction: "out" },
      { type: "alpha_type", direction: "out" },
    ],
    depth: 2,
    archive: false,
    notes: [],
    left_out: { generated: 0, tier3: 0 },
    truncated: false,
    nodes,
    edges,
    ...fields,
  };
}

/** A task list row for tests. */
export function aTaskEntry(fields: Partial<TaskListEntry> & Pick<TaskListEntry, "id">): TaskListEntry {
  return {
    status: "draft",
    title: `Title of ${fields.id}`,
    targets: [],
    stale: null,
    updated_at: "2026-10-01T10:00:00Z",
    ...fields,
  };
}

/** A whole task package for tests, every key in the documented order; omitted keys null or empty. */
export function aTaskPackage(fields: Partial<TaskPackage> & Pick<TaskPackage, "id">): TaskPackage {
  return {
    schema_version: fields.schema_version ?? 1,
    id: fields.id,
    project: fields.project ?? "alpha",
    status: fields.status ?? "draft",
    title: fields.title === undefined ? `Title of ${fields.id}` : fields.title,
    goal: fields.goal ?? null,
    profile: fields.profile ?? null,
    stale: fields.stale ?? null,
    targets: fields.targets ?? [],
    criteria: fields.criteria ?? [],
    affected_nodes: fields.affected_nodes ?? [],
    plan: fields.plan ?? null,
    assumptions: fields.assumptions ?? [],
    open_proposals: fields.open_proposals ?? [],
    owner_notes: fields.owner_notes ?? [],
    bindings: fields.bindings ?? [],
    tested: fields.tested ?? null,
    spec_snapshot: fields.spec_snapshot ?? null,
    snapshot_diff: fields.snapshot_diff ?? null,
    claim: fields.claim ?? null,
    runs: fields.runs ?? [],
    bundle: fields.bundle ?? null,
    practices: fields.practices ?? [],
    comments: fields.comments ?? { total: 0, listed: [] },
    references: fields.references ?? { total: 0, listed: [] },
    spec_references: fields.spec_references ?? { total: 0, listed: [] },
    roadmap: fields.roadmap ?? null,
    author: fields.author ?? null,
    created_at: fields.created_at ?? "2026-10-01T09:00:00Z",
    updated_at: fields.updated_at ?? "2026-10-01T10:00:00Z",
    notes: fields.notes ?? [],
  };
}

/** A task's open proposal for tests. */
export function aTaskProposal(fields: Partial<TaskProposal> & Pick<TaskProposal, "id">): TaskProposal {
  return { kind: "update", status: "open", target_ids: [], task_id: null, summary: `Summary of ${fields.id}`, ...fields };
}

/** A run for tests; open unless `ended_at` is given. */
export function aTaskRun(fields: Partial<TaskRun> & Pick<TaskRun, "run">): TaskRun {
  return {
    role: "worker",
    started_at: "2026-10-01T11:00:00Z",
    ended_at: null,
    outcome: null,
    summary: null,
    changed_files: [],
    ...fields,
  };
}

/** A check finding for tests: the six keys, no `fix`, `debt` or `introduced` unless given. */
export function aCheckFinding(fields: Partial<CheckFinding> & Pick<CheckFinding, "code">): CheckFinding {
  return {
    severity: "error",
    path: "docs/spec/doc-1.md",
    line: 1,
    subject: "",
    message: `${fields.code} found`,
    ...fields,
  };
}

/**
 * A `spec check --json` report for tests: `clean` under `enforce` with no finding unless given;
 * the counts are the test's own (the UI never derives them), seven of the nine keys by default.
 */
export function aCheckReport(fields: Partial<Omit<CheckReport, "counts">> & { counts?: Partial<CheckCounts> } = {}): CheckReport {
  const { counts, ...rest } = fields;
  return {
    mode: "enforce",
    verdict: "clean",
    findings: [],
    stale: [],
    cannot_check: [],
    ...rest,
    counts: { documents: 7, errors: 0, warnings: 0, debt: 0, expired: 0, stale: 0, worst_w_bytes: 4321, ...counts },
  };
}

/**
 * One unapplied amendment for tests, keys in `spec health --json`'s order: a draft spec with no ID
 * amending R-1, resolved, from its front matter's line 6 (docs/features/health-left.md "Data").
 */
export function anAmendment(fields: Partial<UnappliedAmendment> & Pick<UnappliedAmendment, "path">): UnappliedAmendment {
  const { path, ...rest } = fields;
  return {
    path,
    id: null,
    title: `Amending R-1 from ${path}`,
    class: "spec",
    status: "draft",
    links: [aLink({ type: "amends", written: "R-1", path, line: 6 })],
    ...rest,
  };
}

/** Row 4 or 5 of `spec health --json` for tests, the code layer off (docs/features/health-code.md "Data"). */
export function aCodeRowOff(): HealthAssumes & HealthUnbound {
  return { state: "off", causes: ["specengine.toml has no [code] table: the code layer is off (add [code] with roots)"], counts: null, rows: null };
}

/** Row 6 of `spec health --json` for tests, the code layer off: no counts, rows or tested, no note (docs/features/health-drift.md "Data"). */
export function aDriftOff(): HealthDrift {
  return { state: "off", causes: ["specengine.toml has no [code] table: the code layer is off (add [code] with roots)"], counts: null, rows: null, tested: null, notes: [] };
}

/** Row 4 or 5 of `spec health --json` for tests in a state the daemon does not measure: its causes, no counts, no rows. */
export function aCodeRow(state: string, causes: string[]): HealthAssumes & HealthUnbound {
  return { state, causes, counts: null, rows: null };
}

/** The queue item a row 4 line names, for tests, keys in the JSON's order: an open discrepancy, nothing decided. */
export function anAssumedProposal(fields: Partial<AssumedProposal> = {}): AssumedProposal {
  return { kind: "discrepancy", status: "open", choice: null, record_id: null, record_path: null, reason: null, ...fields };
}

/** The node an `@assumes` names, for tests, keys in the JSON's order: accepted, no successor, no open item. */
export function anAssumedNode(fields: Partial<AssumedNode> & Pick<AssumedNode, "id">): AssumedNode {
  const { id, ...rest } = fields;
  return { id, path: "docs/spec/rules.md", line: 7, status: "accepted", successor: null, proposals: [], ...rest };
}

/** One row 4 line for tests, keys in the JSON's order: an `@assumes` resting on an open discrepancy. */
export function anAssumesRow(fields: Partial<AssumesRow> & Pick<AssumesRow, "id">): AssumesRow {
  const { id, ...rest } = fields;
  return { id, state: "pending", path: "src/lib.rs", line: 3, column: 4, relation: "assumes", proposal: anAssumedProposal(), node: null, ...rest };
}

/** Row 4 measured for tests: `rows` as given, over `markers` judged markers, one count per state as listed. */
export function measuredAssumes(rows: AssumesRow[], markers: number = rows.length): HealthAssumes {
  const of = (state: string) => rows.filter((row) => row.state === state).length;
  return {
    state: "measured",
    causes: [],
    counts: {
      markers,
      rows: rows.length,
      pending: of("pending"),
      as_assumed: of("as_assumed"),
      otherwise: of("otherwise"),
      applied: of("applied"),
      rejected: of("rejected"),
      unknown: of("unknown"),
      archived: of("archived"),
      in_question: of("in_question"),
    },
    rows,
  };
}

/** A marker naming an unbound node without binding it, for tests, keys in the JSON's order: one that cannot be verified. */
export function anUnboundMarker(fields: Partial<UnboundMarker> = {}): UnboundMarker {
  return { path: "src/lib.rs", line: 9, column: 4, relation: "implements", id_state: "resolved", binding: "cannot_verify", reason: "cannot_verify", ...fields };
}

/** One unbound node for tests, keys in the JSON's order: a rule failing rule 1, no mention, no marker. */
export function anUnboundRow(fields: Partial<UnboundRow> & Pick<UnboundRow, "id">): UnboundRow {
  const { id, ...rest } = fields;
  return { id, kind: "rule", title: `Rule ${id}`, path: "docs/spec/rules.md", line: 5, rules: [1], mentions: 0, markers: [], ...rest };
}

/** Row 5 with neither relation group selected: no coverage line (docs/features/claims-coverage.md "Data"). */
export const NO_COVERAGE: UnboundCoverage = { code: null, tests: null };

/** Row 5 measured for tests: `rows` unbound of `selected` nodes under `rules` rules, `coverage` as given (none by default). */
export function measuredUnbound(rows: UnboundRow[], selected: number = rows.length + 3, rules = 1, coverage: UnboundCoverage = NO_COVERAGE): HealthUnbound {
  return { state: "measured", causes: [], counts: { rules, selected, bound: selected - rows.length, unbound: rows.length, coverage }, rows };
}

/**
 * One row 6 line for tests, `spec verify --json`'s row, its 17 keys in the JSON's order: an
 * `implements` binding of an item verify finds `unlocked` (class `check`), no lock entry, nothing
 * compared, no anchor (docs/features/health-drift.md "Data").
 */
export function aDriftRow(fields: Partial<DriftRow> & Pick<DriftRow, "node">): DriftRow {
  const { node, ...rest } = fields;
  return {
    node,
    relation: "implements",
    file: "src/lib.rs",
    kind: "item",
    symbol: "alpha::lib::run",
    item_kind: "function_item",
    state: "unlocked",
    category: null,
    detail: null,
    class: "check",
    pre_existing: false,
    markers: [{ line: 3, rev: 1 }],
    node_rev: 1,
    lock: null,
    compared: null,
    levels: null,
    anchor: null,
    ...rest,
  };
}

/** One `[[tested]]` entry for tests, keys in the JSON's order: stale, the spec changed since the run vouched for rev 1. */
export function aTestedRow(fields: Partial<TestedRow> & Pick<TestedRow, "node">): TestedRow {
  const { node, ...rest } = fields;
  return { node, state: "stale", category: "spec_changed", rev: 1, node_rev: 2, commit: "0123456789abcdef0123456789abcdef01234567", verified_at: "2026-10-08", ...rest };
}

/**
 * Row 6 measured for tests: `rows` as given, verify's counts by their classes, `ok` rows in sync and
 * `skipped` markers as given; the test evidence `[]` and no note unless given.
 */
export function measuredDrift(rows: DriftRow[], fields: { ok?: number; skipped?: number; tested?: TestedRow[] | null; notes?: string[] } = {}): HealthDrift {
  const { ok = 4, skipped = 0, tested = [], notes = [] } = fields;
  const of = (value: string) => rows.filter((row) => row.class === value).length;
  return {
    state: "measured",
    causes: [],
    counts: { rows: rows.length + ok, ok, fix: of("fix"), check: of("check"), cannot: of("cannot"), pre_existing: 0, skipped },
    rows,
    tested,
    notes,
  };
}

/** Row 6 for tests in a state the daemon does not measure: its causes; no counts, rows or test evidence, no note. */
export function aDriftIn(state: string, causes: string[]): HealthDrift {
  return { state, causes, counts: null, rows: null, tested: null, notes: [] };
}

/** `spec health --json` for tests: the amendments as given over 7 documents (aCheckReport's), no note, rows 4-6 off, no orphan over 7 live documents. */
export function aHealthReport(amendments: UnappliedAmendment[] = [], fields: Partial<Omit<HealthReport, "amendments">> = {}): HealthReport {
  return { documents: 7, amendments, notes: [], code: null, assumes: aCodeRowOff(), unbound: aCodeRowOff(), drift: aDriftOff(), orphans: anOrphans([], { live: 7 }), ...fields };
}

/** Row 8 for tests: the orphans as given over as many live documents as given, else 12, no note (docs/features/usage-orphans.md "Acceptance criteria", UO4). */
export function anOrphans(rows: HealthOrphan[], fields: Partial<Omit<HealthOrphans, "rows">> = {}): HealthOrphans {
  return { live: 12, rows, notes: [], ...fields };
}

/** One orphan for tests: a requirement at line 1 of its own file, its ID its name, accepted, no task, unless given. */
export function anOrphan(fields: Partial<HealthOrphan> & Pick<HealthOrphan, "name">): HealthOrphan {
  const { name, ...rest } = fields;
  return { name, id: name, kind: "requirement", title: `Title of ${name}`, path: `docs/records/${name.toLowerCase()}.md`, line: 1, status: "accepted", tasks: 0, tasks_open: 0, ...rest };
}

/** A links block's counts for tests: nothing uses it, nothing mentions it, unless given (docs/features/usage-orphans.md "Acceptance criteria", UO6). */
export function aUsage(fields: Partial<LinkUsage> = {}): LinkUsage {
  return { used_by: 0, mentioned_by: 0, ...fields };
}

/** One item of a round sheet for tests: a question without options, nothing staged; omitted keys as the sheet gives them. */
export function aRoundItem(fields: Partial<RoundItem> & { id: string }): RoundItem {
  return {
    kind: "question",
    severity: "normal",
    gap_type: null,
    summary: `Summary of ${fields.id}`,
    gist: null,
    matters: null,
    working_answer: null,
    price_of_other: null,
    options: [],
    recommendation: null,
    evidence: [],
    pair: null,
    targets: [],
    tasks: [],
    worktree: "/work/alpha",
    branch: "main",
    author: { type: "agent", role: "rust-developer", model: null, run: null },
    staged: null,
    staged_at: null,
    created_at: "2026-10-01T10:00:00Z",
    updated_at: "2026-10-01T10:00:00Z",
    ...fields,
  };
}

/** A round sheet of `items` as given, in that order: `more`, `minutes`, `notes` as passed or none. */
export function aRoundSheet(items: RoundItem[], fields: Partial<Omit<RoundSheet, "items">> = {}): RoundSheet {
  return { project: "alpha", items, more: 0, minutes: items.length === 0 ? 0 : 1, notes: [], ...fields };
}

/** A plan item for tests: open, `draft`, no priority, release, estimate, wait or task unless given. */
export function aRoadmapItem(fields: Partial<RoadmapItem> & Pick<RoadmapItem, "id">): RoadmapItem {
  return {
    position: null,
    title: `Title of ${fields.id}`,
    path: `plan/${fields.id}.md`,
    status: "draft",
    release: null,
    priority: null,
    estimate: null,
    waits_on: [],
    cycle: false,
    tasks: [],
    ...fields,
  };
}

/** The sum of items as the plan adds it: estimated bounds added, the rest counted. */
export function sumOfItems(items: readonly RoadmapItem[]): RoadmapSum {
  return items.reduce<RoadmapSum>(
    (sum, item) =>
      item.estimate === null
        ? { ...sum, unestimated: sum.unestimated + 1 }
        : { ...sum, min: sum.min + item.estimate.min, max: sum.max + item.estimate.max },
    { min: 0, max: 0, unestimated: 0 },
  );
}

/**
 * A group for tests: `release` with a name, else the pool or unplaced (name null); its items as
 * given, a release's numbered from 1 unless a position is given; open, done and sum from them.
 */
export function aRoadmapGroup(group: string, name: string | null, items: RoadmapItem[], fields: Partial<Omit<RoadmapGroup, "items">> = {}): RoadmapGroup {
  const placed = items.map((item, index) => (group === "release" && item.position === null ? { ...item, position: index + 1, release: item.release ?? name } : item));
  return { group, name, current: false, mvp_cut: false, open: placed.length, done: 0, sum: sumOfItems(placed), items: placed, ...fields };
}

/** A whole plan for tests, every key present: counts, current and total from the groups unless given; no cut. */
export function aRoadmap(groups: RoadmapGroup[], fields: Partial<RoadmapDocument> = {}): RoadmapDocument {
  const releases = groups.filter((group) => group.group === "release");
  return {
    release: null,
    pool: false,
    reason: null,
    prefix: "RM",
    dir: "plan",
    unit: "days",
    current: releases.find((group) => group.current)?.name ?? null,
    counts: { open: groups.reduce((count, group) => count + group.open, 0), done: groups.reduce((count, group) => count + group.done, 0) },
    cut: null,
    total: sumOfItems(releases.flatMap((group) => group.items)),
    groups,
    pool_tasks: [],
    notes: [],
    truncated: false,
    omitted: 0,
    ...fields,
  };
}

/** A flow for the Board's tests: invented columns, every ordered pair of the open ones a move, as a reader expands them. */
export function aCardFlow(fields: Partial<CardFlow> & { name?: string } = {}): CardFlow {
  return {
    name: "work",
    // Untitled, a flow's title is its name, as the daemon serves it.
    title: fields.name ?? "work",
    disciplines: [],
    columns: [
      { id: "todo", title: "To do" },
      { id: "doing", title: "Doing" },
      { id: "check", title: "Check" },
      { id: "closed", title: "Closed" },
    ],
    moves: [
      { from: "todo", to: "doing", by: [] },
      { from: "todo", to: "check", by: [] },
      { from: "doing", to: "todo", by: [] },
      { from: "doing", to: "check", by: [] },
      { from: "check", to: "todo", by: [] },
      { from: "check", to: "doing", by: [] },
    ],
    accept: { from: "check", to: "closed" },
    return: null,
    ...fields,
  };
}

/** A row as `spec card list --json` gives it; omitted keys null or empty. */
export function aCardRow(fields: Partial<CardRow> & { id: string }): CardRow {
  return {
    flow: "work",
    column: "todo",
    position: 1,
    title: `Card ${fields.id}`,
    discipline: null,
    targets: [],
    assignee: null,
    reviewer: null,
    mandate: null,
    estimate: null,
    due: null,
    parent: null,
    corrects: null,
    updated_at: "2026-10-30T09:00:00Z",
    revision: "1",
    accepted: false,
    cancelled: false,
    mark: "open",
    on: null,
    discrepancy: null,
    correction: null,
    // A read with marks, as the Board asks: an open row with nothing above it (docs/features/upstream-signal.md "Acceptance criteria", US-12).
    upstream: false,
    ...fields,
  };
}

/** `spec card list --json` over rows; the flow is one by default. */
export function aCardList(cards: CardRow[], fields: Partial<CardList> = {}): CardList {
  return { flows: [aCardFlow()], cards, notes: [], truncated: false, omitted: null, ...fields };
}

/** `spec card show C --history --json`; omitted keys null or empty. */
export function aCard(fields: Partial<Card> & { id: string }): Card {
  return {
    flow: "work",
    column: "todo",
    position: 1,
    title: `Card ${fields.id}`,
    goal: null,
    discipline: null,
    targets: [],
    mark: null,
    on: null,
    discrepancy: null,
    correction: null,
    upstream: null,
    snapshot: null,
    criteria: [],
    assignee: null,
    reviewer: null,
    mandate: null,
    estimate: null,
    due: null,
    parent: null,
    corrects: null,
    evidence: [],
    tasks: [],
    items: [],
    subtask_items: [],
    acceptance: null,
    cancellation: null,
    created_by: "local",
    created_at: "2026-10-29T09:00:00Z",
    updated_at: "2026-10-30T09:00:00Z",
    revision: "1",
    allowed: [],
    history: [],
    context: null,
    // Not asked unless given: the part stays away (docs/features/department-practices.md "Acceptance criteria", DP9, DP14).
    practices: null,
    cited: null,
    notes: [],
    ...fields,
  };
}

/** A practice of a card's discipline: a canon document of three rules, its name its ID, unless given (docs/features/department-practices.md "Acceptance criteria", DP9, DP14). */
export function aPractice(fields: Partial<CardPractice> & Pick<CardPractice, "name">): CardPractice {
  return { title: `Title of ${fields.name}`, path: `docs/practices/${fields.name.toLowerCase()}.md`, disciplines: ["art"], rules: 3, ...fields };
}

/** An ID a text cites, resolved to the node it names (its `written` unless given). */
export function aCited(written: string, fields: Partial<Cited> = {}): Cited {
  return { written, name: written, title: `Title of ${written}`, path: "docs/practices/art.md", ...fields };
}

/** A write's document for a card. */
export function aCardWrite(id: string, fields: Partial<CardWrite> = {}): CardWrite {
  return { id, flow: "work", column: "todo", position: 1, revision: "2", allowed: [], notes: [], ...fields };
}

/** A card with its mark over a node, as `spec trace --json` gives it. */
export function aTraceCard(fields: Partial<TraceCard> & { id: string }): TraceCard {
  return { flow: "work", column: "todo", title: `Card ${fields.id}`, mark: "open", on: null, discrepancy: null, correction: null, ...fields };
}

/** One node of `spec trace --json`. */
export function aTraceNode(id: string, cards: TraceCard[], fields: Partial<TraceNode> = {}): TraceNode {
  return { id, title: null, path: `docs/spec/${id}.md`, stage: null, distance: null, rollup: "in work", counts: { no_card: 0, in_work: 1, suspect: 0, departed: 0, confirmed: 0 }, cards, uses: [], ...fields };
}

/** `spec trace --json` over nodes. */
export function aTrace(nodes: TraceNode[], fields: Partial<TraceDocument> = {}): TraceDocument {
  return { ref: null, reason: null, notes: [], counts: { no_card: 0, in_work: 0, suspect: 0, departed: 0, confirmed: 0 }, stages: [], nodes, truncated: false, omitted: null, ...fields };
}

/** The implicit workspace's eight sections: `sections.ts`'s nine but `tasks`, in order (docs/features/workspaces.md D3). */
export const IMPLICIT_SECTIONS = ["inbox", "board", "roadmap", "flow", "tree", "documents", "graph", "health", "questions"];

/** One workspace; omitted keys as the implicit one's (docs/features/workspaces.md "Data"). */
export function aWorkspace(fields: Partial<Workspace> & Pick<Workspace, "name">): Workspace {
  return { title: fields.name, landing: "overview", sections: [...IMPLICIT_SECTIONS], flows: null, disciplines: [], module: null, ...fields };
}

/** One rooted module: `kinds` null. */
export function aModule(fields: Partial<WorkspaceModule> & { name: string; root: string }): WorkspaceModule {
  return { title: fields.name, kinds: null, ...fields };
}

/** One direction: a module by node kind, `root` null (docs/canon/workspaces.md "The lens"). */
export function aDirection(fields: Partial<WorkspaceModule> & { name: string; kinds: string[] }): WorkspaceModule {
  return { title: fields.name, root: null, ...fields };
}

/** `spec workspace --json` over a project with no table: the implicit document of docs/features/workspaces.md "Data". */
export function anImplicitWorkspaces(notes: string[] = []): WorkspaceDocument {
  return { source: "implicit", notes, workspaces: [aWorkspace({ name: "all", title: "All sections" })], modules: [], default: null };
}

/** A configured workspaces document. */
export function aWorkspaces(workspaces: Workspace[], modules: WorkspaceModule[] = [], fields: Partial<WorkspaceDocument> = {}): WorkspaceDocument {
  return { source: "config", notes: [], workspaces, modules, default: null, ...fields };
}

/** A delivery row's counts: every one 0, no lead time, unless given (docs/features/delivery-analytics.md "Acceptance criteria", DA-11). */
export function aDeliveryCounts(fields: Partial<DeliveryCounts> = {}): DeliveryCounts {
  return { tasks: 0, delivered: 0, delivered_late: 0, open: 0, overdue: 0, cancelled: 0, lead_days: null, ...fields };
}

/** A delivery document judged at `asOf`: no task, no row, no timeline asked, uncut, unless given. */
export function aDelivery(asOf: string, fields: Partial<DeliveryDocument> = {}): DeliveryDocument {
  return { as_of: asOf, notes: [], releases: [], departments: [], total: aDeliveryCounts(), late: [], timeline: null, truncated: false, omitted: null, ...fields };
}

/** A task's timeline row: made 2026-11-01 in no release, of no department, untaken, not late, unless given (docs/features/delivery-timeline.md "Acceptance criteria", DT6). */
export function aDeliveryTask(fields: Partial<DeliveryTask> & Pick<DeliveryTask, "id">): DeliveryTask {
  return {
    title: `Task ${fields.id}`,
    flow: "work",
    group: "none",
    release: null,
    departments: [],
    created_at: "2026-11-01T09:00:00Z",
    taken_at: null,
    accepted_at: null,
    due: null,
    days_late: null,
    ...fields,
  };
}

/** A late task: open in no release, of no department, with no reason, unless given. */
export function aDeliveryLate(fields: Partial<DeliveryLate> & Pick<DeliveryLate, "id" | "due" | "days_late">): DeliveryLate {
  return {
    title: `Task ${fields.id}`,
    flow: "work",
    column: "doing",
    parent: null,
    group: "none",
    release: null,
    departments: [],
    created_at: "2026-11-01T09:00:00Z",
    taken_at: null,
    accepted_at: null,
    lead_days: null,
    estimate: null,
    returns: [],
    reestimates: [],
    cancelled_subtasks: [],
    items: [],
    more: { returns: 0, reestimates: 0, cancelled_subtasks: 0, items: 0 },
    ...fields,
  };
}

/** A direction's table: the rows given, of the kind `scene`, uncut, unless given (docs/features/direction-catalog.md "Acceptance criteria", DC-9). */
export function aCatalog(rows: CatalogRow[], fields: Partial<CatalogDocument> = {}): CatalogDocument {
  return { kinds: ["scene"], archive: false, notes: [], rows, truncated: false, omitted: null, ...fields };
}

/** A last change: a hand commit by Ann Owner at `at`, of the row's own document, unless given. */
export function aCatalogChange(fields: Partial<CatalogChange> = {}): CatalogChange {
  return { at: "2026-01-02T10:00:00Z", by: "Ann Owner <ann@example.org>", by_name: "Ann Owner", commit: "a".repeat(40), proposal: null, of_file: false, ...fields };
}

/** A row of the kind `scene`: its document at line 1, version 1, no card, nothing open, no change read, unless given. */
export function aCatalogRow(fields: Partial<CatalogRow> & Pick<CatalogRow, "id">): CatalogRow {
  return {
    kind: "scene",
    title: `Title of ${fields.id ?? "the node"}`,
    path: `docs/spec/${(fields.id ?? "node").toLowerCase()}.md`,
    line: 1,
    rev: 1,
    status: null,
    archived: false,
    state: "no card",
    open_items: 0,
    tasks: 0,
    tasks_open: 0,
    used_by: 0,
    mentioned_by: 0,
    orphan: false,
    last_change: null,
    ...fields,
  };
}

/** A project's task counts: no flow, no row, agent tasks counted, uncut, unless given (docs/features/department-overview.md "Acceptance criteria", DO10). */
export function aCardCounts(fields: Partial<CardCounts> = {}): CardCounts {
  return { flows: [], columns: [], by_flow: [], agent_tasks: "counted", notes: [], truncated: false, omitted: null, ...fields };
}

/** One column's counts: every one 0, unless given. */
export function aColumnCount(fields: Partial<CardColumnCount> & Pick<CardColumnCount, "flow" | "column">): CardColumnCount {
  return { open: 0, accepted: 0, cancelled: 0, open_subtasks: 0, ...fields };
}

/** One flow's counts: no open item, no ready parent, no agent task in review, unless given. */
export function aFlowCount(fields: Partial<CardFlowCount> & Pick<CardFlowCount, "flow">): CardFlowCount {
  return { open_items: 0, oldest_open_item: null, ready_parents: 0, review_agent_tasks: [], ...fields };
}

/** The rings read: the rings given, no note, unless given (docs/features/scope-rings.md "Acceptance criteria", SR4). */
export function aRings(rings: Ring[], fields: Partial<RingsDocument> = {}): RingsDocument {
  return { notes: [], rings, ...fields };
}

/** A ring of the kind `scene` alone, no root, holding the sectors given, unless given. */
export function aRing(title: string, sectors: RingSector[], fields: Partial<Ring> = {}): Ring {
  return { title, root: null, kinds: ["scene"], sectors, ...fields };
}

/** A sector of the kind `scene`: its document at line 1, its title from its name, no status, no card, unless given. */
export function aRingSector(fields: Partial<RingSector> & Pick<RingSector, "name">): RingSector {
  return {
    id: fields.name,
    kind: "scene",
    title: `Title of ${fields.name}`,
    path: `docs/spec/${fields.name.toLowerCase()}.md`,
    line: 1,
    status: null,
    state: "no card",
    ...fields,
  };
}

/**
 * A map answer for tests (docs/features/corpus-map.md "Acceptance criteria", CM1): the nodes, edges,
 * parents and ghosts given, the counts taken from them as the daemon would serve them, unless given.
 */
export function aMap(nodes: MapNode[], edges: MapEdge[] = [], fields: Partial<MapDocument> = {}): MapDocument {
  const parents = fields.parents ?? [];
  const ghosts = fields.ghosts ?? [];
  return {
    archive: false,
    notes: [],
    counts: {
      documents: nodes.filter((node) => node.of === null).length,
      sections: nodes.filter((node) => node.of !== null).length,
      edges: edges.length,
      parents: parents.length,
      ghosts: ghosts.length,
      orphans: nodes.filter((node) => node.orphan === true).length,
    },
    nodes,
    edges,
    parents,
    ghosts,
    ...fields,
  };
}

/** A live document of the kind `scene` at line 1, its title from its name, used by none and no orphan, unless given. */
export function aMapNode(fields: Partial<MapNode> & Pick<MapNode, "name">): MapNode {
  return {
    id: fields.name,
    kind: "scene",
    title: `Title of ${fields.name}`,
    path: `docs/spec/${fields.name.toLowerCase()}.md`,
    line: 1,
    of: null,
    status: null,
    archived: false,
    used_by: 0,
    mentioned_by: 0,
    orphan: false,
    ...fields,
  };
}

/** A library row: a live canon document of the kind `scene`, its title from its name, version 1, no front-matter beyond, used by none, no change read, no decision, unless given (docs/canon/spec-library.md "Rows"). */
export function aLibraryRow(fields: Partial<LibraryRow> & Pick<LibraryRow, "name">): LibraryRow {
  return {
    id: fields.name,
    path: `docs/spec/${fields.name.toLowerCase()}.md`,
    title: `Title of ${fields.name}`,
    class: "canon",
    kind: "scene",
    status: null,
    archived: false,
    tier: null,
    owner: null,
    reviewed: null,
    scope: null,
    tags: [],
    disciplines: [],
    rev: 1,
    parent: null,
    modules: [],
    used_by: 0,
    mentioned_by: 0,
    orphan: false,
    last_change: null,
    decisions: [],
    behind: false,
    ...fields,
  };
}

/** A last change by Ann Owner at `at`, a hand commit, unless given. */
export function aLibraryChange(fields: Partial<LibraryChange> = {}): LibraryChange {
  return { at: "2026-01-02T10:00:00Z", by: "Ann Owner <ann@example.org>", by_name: "Ann Owner", commit: "a".repeat(40), proposal: null, ...fields };
}

/** An accepted decision with no section, no change read, unless given. */
export function aLibraryDecision(fields: Partial<LibraryDecision> & Pick<LibraryDecision, "name">): LibraryDecision {
  return {
    id: fields.name,
    title: `Decision ${fields.name}`,
    path: `docs/records/${fields.name}.md`,
    status: "accepted",
    group: "accepted",
    date: null,
    section: null,
    last_change: null,
    newer: null,
    ...fields,
  };
}

/** The library over `rows`, its counts from them, no note, uncut, unless given. */
export function aLibrary(rows: LibraryRow[], fields: Partial<LibraryDocument> = {}): LibraryDocument {
  return {
    archive: false,
    notes: [],
    counts: {
      documents: rows.length,
      archived: rows.filter((row) => row.archived).length,
      decisions: rows.reduce((sum, row) => sum + row.decisions.length, 0),
      behind: rows.filter((row) => row.behind === true).length,
      orphans: rows.filter((row) => row.orphan === true).length,
    },
    rows,
    truncated: false,
    omitted: null,
    ...fields,
  };
}

/** A strong link of an invented type, one place, unless given. */
export function aMapEdge(src: number, dst: number, fields: Partial<MapEdge> = {}): MapEdge {
  return { src, dst, type: "alpha_type", weak: false, places: 1, ...fields };
}

/** The feed with no `[auto]` table and no entry, unless given (docs/features/auto-feed.md "Data"). */
export function aFeed(entries: FeedEntry[] = [], fields: Partial<FeedDocument> = {}): FeedDocument {
  return {
    auto: { state: "off", reason: "off", why: "no [auto] table in specengine.toml@HEAD", rule: null },
    after: null,
    last_seq: entries.at(-1)?.seq ?? null,
    more: false,
    entries,
    needs_me: null,
    notes: [],
    ...fields,
  };
}

/** One feed entry at `seq`, a task's claim by hand, every other key null, unless given. */
export function aFeedEntry(fields: Partial<FeedEntry> & Pick<FeedEntry, "seq">): FeedEntry {
  return {
    at: "2026-11-16T01:02:03Z",
    type: "task.claimed",
    task: null,
    proposal: null,
    card: null,
    line: null,
    title: null,
    status: null,
    by: null,
    outcome: null,
    summary: null,
    commit: null,
    reason: null,
    detail: null,
    path: null,
    lane: null,
    ...fields,
  };
}

/** Needs me with every list empty, unless given. */
export function aFeedNeedsMe(fields: Partial<FeedNeedsMe> = {}): FeedNeedsMe {
  return { held: [], open: [], failed_runs: [], gate_observed: [], unlanded: [], ...fields };
}

/** A guide topic of the index: its title and summary made from the topic, 2 rules, unless given. */
export function aGuideTopic(topic: string, fields: Partial<GuideTopic> = {}): GuideTopic {
  return { topic, title: `Title of ${topic}`, summary: `What ${topic} solves.`, rules: 2, ...fields };
}

/** The guide's index: these topics, in this order. */
export function aGuideIndex(topics: GuideTopic[]): GuideIndex {
  return { topics };
}

/** A rule of a guide page, its title made from the ID and its line 20, unless given. */
export function aGuideRule(id: string, fields: Partial<GuideRule> = {}): GuideRule {
  return { id, title: `Rule ${id}`, line: 20, ...fields };
}

/**
 * A guide topic's page: its text a blank line, the title's heading, the summary, the five parts and
 * each rule a `###` section under "What not to do" (the spec's page shape), unless given.
 */
export function aGuidePage(topic: string, rules: GuideRule[] = [aGuideRule(`GD-${topic.toUpperCase()}-FIRST`)], fields: Partial<GuidePage> = {}): GuidePage {
  const title = fields.title ?? `Title of ${topic}`;
  const summary = fields.summary ?? `What ${topic} solves.`;
  const sections = rules.map((rule) => `### ${rule.title} {#${rule.id}}\n\nWhy ${rule.id} holds.\n`).join("\n");
  const text = `\n# ${title}\n\n${summary} More words.\n\n## What it solves\n\nA need.\n\n## When to use it\n\nOften.\n\n## How\n\n### CLI\n\n\`spec guide ${topic}\`\n\n## Where it lives\n\nIn git.\n\n## What not to do\n\n${sections}`;
  return { topic, title, summary, summarises: [`docs/canon/${topic}.md`], reviewed: "2026-11-20", rules, text, ...fields };
}

/** A comment as `spec comment list --json` gives one (docs/features/comments.md "The comment document"): mira's on C-0007, version 1, live, no item. */
export function aComment(fields: Partial<CommentDocument> & { id: string }): CommentDocument {
  return {
    on: { kind: "card", id: "C-0007" },
    on_rev: null,
    reply_to: null,
    actor: "mira",
    author: { type: "human", role: null, model: null, run: null, login: "mira" },
    version: 1,
    body: `Body of ${fields.id}`,
    mentions: [],
    created_at: "2026-11-22T10:00:00Z",
    updated_at: "2026-11-22T10:00:00Z",
    deleted: null,
    items: [],
    ...fields,
  };
}

/** A page of a target's comments: every one given, oldest first, none older. */
export function aCommentList(comments: CommentDocument[], fields: Partial<CommentList> = {}): CommentList {
  return { on: comments[0]?.on ?? { kind: "card", id: "C-0007" }, total: comments.length, comments, next_before: null, notes: [], ...fields };
}

/** A BLAKE3 as the store names a file: 64 lower-case hex, `seed`'s digits repeated. */
export function aB3(seed: string): string {
  return seed.repeat(64).slice(0, 64);
}

/**
 * A reference as `spec ref list --json` gives one (docs/features/work-references.md "Documents"):
 * mira's PNG on C-0007, 1200x800, 300 KiB, stored, agent-ready (no copy), live.
 */
export function aReference(fields: Partial<Reference> & { id: string }): Reference {
  return {
    on: { kind: "card", id: "C-0007" },
    on_rev: null,
    actor: "mira",
    author: { type: "human", role: null, model: null, run: null, login: "mira" },
    kind: "file",
    title: `Title of ${fields.id}`,
    matters: null,
    url: null,
    name: "harbour.png",
    b3: aB3("a"),
    agent_b3: null,
    size: 307_200,
    media: "image/png",
    class: "image",
    inline: true,
    meta: { width: 1200, height: 800, duration_ms: null, triangles: null },
    file: "stored",
    warning: null,
    created_at: "2026-11-23T10:04:05Z",
    deleted: null,
    ...fields,
  };
}

/** A link reference: lev's moodboard on C-0007, no file. */
export function aLinkReference(fields: Partial<Reference> & { id: string }): Reference {
  return aReference({ actor: "lev", author: { type: "human", role: null, model: null, run: null, login: "lev" }, kind: "link", title: "Moodboard", url: "https://example.org/board", name: null, b3: null, size: null, media: null, class: null, inline: null, meta: null, file: null, ...fields });
}

/** A page of a target's references: every one given, oldest first, none older. */
export function aReferenceList(references: Reference[], fields: Partial<ReferenceList> = {}): ReferenceList {
  return { on: references[0]?.on ?? { kind: "card", id: "C-0007" }, total: references.length, references, next_before: null, notes: [], in_spec: [], ...fields };
}

/** What `PUT .../blobs` answers for a PNG within the agents' limits, stored new (docs/features/work-references.md "Documents"). */
export function aBlobStored(fields: Partial<BlobStored> = {}): BlobStored {
  return {
    b3: aB3("b"),
    size: 307_200,
    media: "image/png",
    class: "image",
    inline: true,
    meta: { width: 1200, height: 800, duration_ms: null, triangles: null },
    agent_ready: true,
    needs_matters: false,
    warning: null,
    stored: "new",
    ...fields,
  };
}
