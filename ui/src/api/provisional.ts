// PROVISIONAL — hand-written until `spec serve` generates types from Rust; replace, do not extend; generated types win.
//
// Each shape copies documented JSON: keys as the JSON, absent = null. `kind` and `contour` are
// project vocabulary (ADR-0031), plain strings. A closed table lists its literals and still accepts
// any other string, which the UI shows raw in a neutral badge.

/** A value outside a closed table, kept verbatim. Source: `docs/features/ui-shell.md` "Data". */
export type Unlisted = string & Record<never, never>;

/**
 * A project the daemon serves, in `--root` order: `name` its `[project] name`, `root` canonical,
 * `branch` the root's current one (null detached or outside git). Source: `docs/features/daemon-read.md` "Data".
 */
export interface Project {
  slug: string;
  name: string | null;
  root: string;
  branch: string | null;
}

/** Who this page acts as: a hub's login, `{"login":null}` on a local daemon, the UI's one way to learn the mode. Source: `docs/canon/hub.md` "Routes". */
export interface Identity {
  login: string | null;
}

/**
 * The acts a control stands off for when `GET .../team` omits them: a word of the queue's authority,
 * no role and no trade. RM-0050's `confirm` is not among them: a login it omits has no control to
 * stand off (`useConfirmer`). `delete_comment`, an `owner`'s: deleting another's comment
 * (`docs/features/comments.md` "HTTP"); `delete_reference`, an `owner`'s too, ends the list:
 * deleting another's reference (`docs/features/work-references.md` "HTTP"). Source:
 * `docs/features/hub-team.md` "Data".
 */
export type KnownTeamAct = "stage" | "accept" | "clear" | "group_clear" | "delete_comment" | "delete_reference";

/** An act as sent; other strings kept, RM-0050's `confirm` among them. Source: `docs/features/hub-team.md` "Data". */
export type TeamAct = KnownTeamAct | Unlisted;

/** What `[team]` says of the asking login: a hub's route alone; `name` null and `allowed` empty for a login it does not list. Source: `docs/features/hub-team.md` "Data". */
export interface Team {
  login: string;
  name: string | null;
  allowed: TeamAct[];
}

/**
 * What a terminal would ask of a staged proposal: `question` verbatim, the staged line, the option
 * line, a stale note and the raise with it; a hub's read alone, judged as the POST is. Source:
 * `docs/features/hub-confirm.md` "Data".
 */
export interface ConfirmRead {
  id: string;
  question: string;
  updated_at: string;
}

/**
 * The confirm POST's body: exactly the read's `question` and `updated_at`, closed keys, so the page
 * can send no choice; the choice is the stage's. Source: `docs/features/hub-confirm.md` "Data".
 */
export interface ConfirmBody {
  question: string;
  updated_at: string;
}

/** The five outcomes of a hub's last sync, `none` before the first ends: a push's, not a binding's sync. Source: `docs/features/hub-git.md` "Data". */
export type KnownHubSyncState = "none" | "ok" | "retrying" | "held" | "stopped";

/** A hub sync's outcome as sent; other strings kept. Source: `docs/features/hub-git.md` "Data". */
export type HubSyncState = KnownHubSyncState | Unlisted;

/**
 * The push status of a project's repository: a hub with `--push` alone, any other daemon's unknown
 * route. `ahead` and `behind` are counted from git on each read, null with no tracking ref; `state`,
 * `error` and `at` are the daemon's memory of its last sync, `none`, null, null after a start.
 * `error` is the daemon's words, then git's stderr, every control but LF and every Cf written
 * `\u{XX}`, no URL; `at` the last sync's end, RFC 3339 UTC. All five keys always present. Source:
 * `docs/features/hub-git.md` "Data".
 */
export interface HubSync {
  ahead: number | null;
  behind: number | null;
  state: HubSyncState;
  error: string | null;
  at: string | null;
}

/** Where the served workspaces come from: the project's `[[workspace]]` tables, or the implicit one. Source: `docs/features/workspaces.md` "Data". */
export type KnownWorkspaceSource = "config" | "implicit";

/** A workspaces document's source as sent; other strings kept, never branched on. Source: `docs/features/workspaces.md` "Data". */
export type WorkspaceSource = KnownWorkspaceSource | Unlisted;

/**
 * One workspace, a trade's lens, a Department in the chrome: `sections` the nav's section IDs in its
 * order (an ID the UI does not know is not drawn), `landing` `overview` or one of them, `flows` the
 * card flows its Board shows in its order (null: every flow), `disciplines` what a hand-off to it may
 * carry, the daemon's rule (each once, kept only where the new-card rule places it in one of its
 * flows; `[]`: none, the department not offered), `module` a served module's name or null. Every
 * name and title is the project's data, shown or sent, never compared to a word of the UI's.
 * Source: `docs/features/workspaces.md` "Data"; `disciplines`: `docs/features/departments.md` "Acceptance criteria", DP-3.
 */
export interface Workspace {
  name: string;
  title: string;
  landing: string;
  sections: string[];
  flows: string[] | null;
  disciplines: string[];
  module: string | null;
}

/**
 * One module: a root document and its subtree, `root` a REF in any `spec show` form resolved by the
 * read it roots and `kinds` null; or a direction, the nodes of the kinds it lists in written order,
 * `root` null. Exactly one of the two is served. Source: `docs/features/workspaces.md` "Data";
 * `kinds`: `docs/canon/workspaces.md` "The lens".
 */
export interface WorkspaceModule {
  name: string;
  title: string;
  root: string | null;
  kinds: string[] | null;
}

/**
 * `spec workspace --json`, the answer of `GET .../workspaces`: every key present, `workspaces`
 * never empty (the implicit one when none is configured), `notes` the reader's lines verbatim in
 * served order; `default` last, the workspace whose `logins` holds the asking login, a hub's alone,
 * null locally or with none. Never a login or the map. Sources: `docs/features/workspaces.md` "Data";
 * `docs/features/hub-department.md` "Acceptance criteria" (HD1).
 */
export interface WorkspaceDocument {
  source: WorkspaceSource;
  notes: string[];
  workspaces: Workspace[];
  modules: WorkspaceModule[];
  /** The asking login's department by name, a served workspace's or none; the viewer's own choice wins over it. */
  default: string | null;
}

/** Queue order, never a hold on work (ADR-0012). Source: `docs/specs/specengine-platform/05-architecture.md` "3.3. Index schema (SQLite)". */
export type KnownSeverity = "high" | "normal" | "low";

/** Severity as sent; other strings kept. Source: `docs/features/ui-shell.md` "Data". */
export type Severity = KnownSeverity | Unlisted;

/** The seven proposal states. Source: `docs/specs/specengine-platform/05-architecture.md` "3.3. Index schema (SQLite)". */
export type KnownProposalStatus =
  | "open"
  | "changes_requested"
  | "approved"
  | "applied"
  | "rejected"
  | "deferred"
  | "superseded";

/** A proposal state as sent; other strings kept. Source: `docs/features/ui-shell.md` "Data". */
export type ProposalStatus = KnownProposalStatus | Unlisted;

/** Gap type of a discrepancy. Source: `docs/specs/specengine-platform/05-architecture.md` "7. Proposals, owner queue and gates". */
export type KnownGapType = "missing" | "partial" | "contradicts" | "unrequested";

/** A gap type as sent; other strings kept. Source: `docs/features/ui-shell.md` "Data". */
export type GapType = KnownGapType | Unlisted;

/** Read-only apply preview of an open proposal. Source: `docs/canon/proposal-queue.md` "Commands". */
export type KnownPreview = "applies" | "rebases" | "conflicts" | "unavailable";

/** A preview as sent; other strings kept. Source: `docs/features/ui-shell.md` "Data". */
export type Preview = KnownPreview | Unlisted;

/**
 * Who wrote a proposal; `login` a hub's alone, a departing accept's or one raised over its `/mcp`,
 * skipped when none. Sources: `docs/canon/proposal-queue.md` "Store";
 * `docs/features/hub-confirm.md` "Data"; `docs/features/hub-mcp.md` "Identity".
 */
export interface Author {
  type: "human" | "agent" | Unlisted;
  role: string | null;
  model: string | null;
  run: string | null;
  login?: string;
}

/** What the code says against what the spec says. Source: `docs/specs/specengine-platform/06-workflows.md` "3.2. What the agent sends". */
export interface Evidence {
  file: string;
  qpath: string | null;
  lines: string | null;
  observed: string;
  documented: string;
}

/**
 * One side of a collision pair, keys in this order: `id` the stored target's ID (null for a path
 * target), `title` its title now (null when gone), `path` its file now (null when unknown), `evidence`
 * the positions in the item's `evidence` citing that file, ascending. Source:
 * `docs/features/collision-pairs.md` "Acceptance criteria" (PP8).
 */
export interface PairSide {
  id: string | null;
  title: string | null;
  path: string | null;
  evidence: number[];
}

/**
 * A two-target `contradicts` discrepancy's two documents, resolved per read, never stored: `left` the
 * first stored target, `right` the second, `other` the positions of the evidence citing neither; every
 * position of `evidence` is in one of the three lists, a shared file's under both sides. The UI lays
 * the served positions out and never groups evidence itself. Source:
 * `docs/features/collision-pairs.md` "Acceptance criteria" (PP8).
 */
export interface Pair {
  left: PairSide;
  right: PairSide;
  other: number[];
}

/** One way to settle a discrepancy, with its price. Source: `docs/specs/specengine-platform/06-workflows.md` "3.2. What the agent sends". */
export interface ProposalOption {
  label: string;
  effect: string;
  price: string;
}

/** A check finding's two severities. Source: `docs/canon/spec-check.md` "Findings, debt, verdict". */
export type KnownFindingSeverity = "error" | "warning";

/** A check finding's severity as sent; other strings kept. Source: `docs/canon/spec-check.md` "Findings, debt, verdict". */
export type FindingSeverity = KnownFindingSeverity | Unlisted;

/**
 * The six keys every check finding has: a proposal's diagnostics carry these, `spec check --json`
 * adds three optional ones (CheckFinding). Source: `docs/canon/spec-check.md` "Findings, debt, verdict".
 */
export interface Finding {
  code: string;
  severity: FindingSeverity;
  path: string;
  line: number;
  subject: string;
  message: string;
}

// `spec check --json` (docs/features/ui-health.md "Data"): a key marked `?` is omitted when absent,
// never null (`docs/canon/spec-check-cli.md` "spec check", W-1); `code`, the budget slot in a
// `subject` and the mode are the core's strings, shown raw.

/**
 * The four verdicts of the check. The third is a check outcome, never a hold on work: shown as
 * "Fails the check". It is spelled on this one line alone in app code (ui-health AC-11), so the
 * type and the tuple the Health screen labels through share it.
 * Source: `docs/canon/spec-check.md` "Findings, debt, verdict".
 */
export type KnownCheckVerdict = (typeof KNOWN_CHECK_VERDICTS)[number]; export const KNOWN_CHECK_VERDICTS = ["clean", "observed", "blocked", "cannot-check"] as const;

/** A verdict as sent; other strings kept, shown raw. Source: `docs/canon/spec-check.md` "Findings, debt, verdict". */
export type CheckVerdict = KnownCheckVerdict | Unlisted;

/** The check's mode, `[check] mode`. Source: `docs/canon/spec-check.md` "Configuration". */
export type KnownCheckMode = "observe" | "enforce-introduced" | "enforce";

/** A mode as sent; other strings kept, shown raw. Source: `docs/canon/spec-check.md` "Configuration". */
export type CheckMode = KnownCheckMode | Unlisted;

/**
 * The summary counts: `errors` and `warnings` exclude live debt; `introduced` and `new_debt` only
 * with a git base; `worst_w_bytes` 0 on `cannot-check`. Source: `docs/canon/spec-check.md` "Findings, debt, verdict".
 */
export interface CheckCounts {
  documents: number;
  errors: number;
  warnings: number;
  debt: number;
  expired: number;
  stale: number;
  introduced?: number;
  new_debt?: number;
  worst_w_bytes: number;
}

/**
 * A finding as `spec check --json` prints it: the six keys, then `fix` (data, never applied here),
 * `debt` (the matched baseline entry; `expires` the last day it holds) and `introduced` (only with
 * a base). Source: `docs/canon/spec-check.md` "Findings, debt, verdict".
 */
export type CheckFinding = Finding & {
  fix?: { span: { start: number; end: number }; text: string };
  debt?: { reason: string; expires: string; expired: boolean };
  introduced?: boolean;
};

/**
 * A `.spec-debt.toml` entry; `line` is its line in that file (core `check/baseline.rs` `DebtEntry`),
 * never a line of `path`. Source: `docs/canon/spec-check.md` "Findings, debt, verdict".
 */
export interface DebtEntry {
  code: string;
  path: string;
  subject: string;
  reason: string;
  expires: string;
  line: number;
}

/** A baseline entry its base lacks or holds with an earlier `expires`: only with a base. Source: `docs/canon/spec-check.md` "Findings, debt, verdict". */
export type NewDebtEntry = DebtEntry & { head_expires?: string };

/** Why the check cannot vouch for the corpus; `path` `""` for none. Source: `docs/canon/spec-check.md` "Findings, debt, verdict". */
export interface CheckCause {
  path: string;
  message: string;
}

/**
 * `spec check --json`, the daemon's `check`: findings sorted by (path, line, code, subject,
 * message), `stale` the baseline entries that matched nothing, `cannot_check` non-empty exactly on
 * `cannot-check`. The report carries no time. Source: `docs/canon/spec-check.md` "Findings, debt, verdict".
 */
export interface CheckReport {
  mode: CheckMode;
  verdict: CheckVerdict;
  counts: CheckCounts;
  findings: CheckFinding[];
  stale: DebtEntry[];
  new_debt?: NewDebtEntry[];
  cannot_check: CheckCause[];
}

/** The owner's choice a decision record holds (JSON with one key). Source: `docs/features/decision-apply.md` "Data". */
export type Choice = { option: number } | { working_answer: true } | { answer: string };

/**
 * An approve staged on an open proposal: the flags of `spec approve`, absent `null`; `option`
 * indexes `options`; `editorial` next, `true` for `--editorial` (the revisions kept, the vouching
 * `spec.lock` entries refreshed), else `null`, never `false` (7 keys); `span_hash` the
 * target's span hash when staged (an update's, a section-form create's), `null` for a deciding
 * kind or a file-form create.
 * Sources: `docs/canon/decision-staging.md` "The stage"; `docs/features/rev-discipline.md` "Review document, stage, queue".
 */
export interface StagedApprove {
  decision: "approve";
  option: number | null;
  answer: string | null;
  canon: string | null;
  editorial: true | null;
  note: string | null;
  span_hash: string | null;
}

/** A reject staged on an open proposal, with its reason. Source: `docs/canon/decision-staging.md` "The stage". */
export interface StagedReject {
  decision: "reject";
  reason: string;
}

/**
 * One staged choice of an open proposal, replaceable, kept only in the queue: an attribute, not a
 * status; confirmed by `spec approve|reject PR` on a terminal, or on a hub by the confirm route.
 * Sources: `docs/canon/decision-staging.md` "The stage"; `docs/features/hub-confirm.md` "Data".
 */
export type Stage = StagedApprove | StagedReject;

/**
 * What the UI stages, the decision POST's body less `updated_at`: the stage's fields without
 * `span_hash`, which the daemon reads itself. Source: `docs/canon/decision-staging.md` "Daemon".
 */
export type StageChoice = Omit<StagedApprove, "span_hash"> | StagedReject;

/**
 * The review document of one proposal, as `spec review PR --json` (the daemon's `proposals/:id`):
 * every key present, absent `null`, lists `[]`. The exit-1 document (no such proposal here) has
 * every scalar `null` and its reason as the last of `notes`. `revisions`, after `conflict`, the
 * nodes whose meaning the change alters and what approval does to their revisions. A question or a
 * discrepancy fills the eleven keys after `updated_at` instead of an update's texts, `diff` and
 * `preview`; a decided one its record's five after `linked`; `task_id`, after `choice`, the task it
 * was raised for; `staged`, `staged_at` after it, the owner's staged choice; `interpretation` after
 * them, an interpretation's decision and texts; `drift`, after `revisions`, a drift item's evidence;
 * `card_id` and `why` after `interpretation`, the card it was raised for and a decision's why;
 * `similar` after `why`, always null here; `gist` and `matters` after `summary`, a question's lead,
 * null on every other kind; `pair` after `evidence`, a two-target `contradicts` discrepancy's two
 * sides, null on every other item (54 keys).
 * Sources: `docs/canon/proposal-queue.md` "Commands"; `docs/canon/agent-intake.md` "Review document";
 * `docs/features/decision-apply.md` "Data"; `docs/features/daemon-read.md` "Data";
 * `docs/canon/tasks.md` "Task-bound proposals"; `docs/canon/decision-staging.md` "Documents";
 * `docs/features/kind-interpretation.md` "Data"; `docs/features/rev-discipline.md` "Review document, stage, queue";
 * `docs/features/drift-queue.md` "Review, inbox, round, stage";
 * `docs/features/card-questions.md` "Acceptance criteria" (L1, U5); `docs/canon/card-questions.md` "The rule";
 * `docs/features/plain-questions.md` "Acceptance criteria" (PQ10, PQ12);
 * `docs/features/collision-pairs.md` "Acceptance criteria" (PP8).
 */
export interface Proposal {
  id: string | null;
  project: string | null;
  /**
   * The queue's kind, plain text (ADR-0031), `drift` among them
   * (`docs/features/drift-queue.md` "The item"): what the card offers follows the keys, never the kind.
   */
  kind: string | null;
  status: ProposalStatus | null;
  target_id: string | null;
  target_path: string | null;
  worktree: string | null;
  branch: string | null;
  base_commit: string | null;
  base_hash: string | null;
  base_text: string | null;
  new_text: string | null;
  patch_hash: string | null;
  rationale: string | null;
  author: Author | null;
  diagnostics: Finding[] | null;
  /** Pre-computed unified hunks; the UI never computes a diff. */
  diff: string | null;
  preview: Preview | null;
  conflict: string | null;
  /**
   * Each node whose `norm_hash` the change alters, in the daemon's order, a raise refused at
   * apply's step 6 among them (its `to` null, its `refused` the reason); `[]` when none does; null
   * when the kind writes no existing node or the preview conflicts or is unavailable. Shown as
   * sent: the UI never works out a revision.
   */
  revisions: RevisionChange[] | null;
  /**
   * A drift item's evidence as stored when it was raised; null on every other kind. A drift item is
   * decided on a terminal only, never staged: its `preview`, `diff`, `conflict`, `base_text`,
   * `new_text` and `revisions` are null.
   */
  drift: DriftEvidence | null;
  decided_by: string | null;
  decided_at: string | null;
  decision_note: string | null;
  applied_commit: string | null;
  /** UTC, as stored, e.g. 2026-10-05T21:14:03Z. */
  created_at: string | null;
  updated_at: string | null;
  /** The canonical targets; an update's `[target_id]`. */
  target_ids: string[];
  severity: Severity | null;
  gap_type: GapType | null;
  /** A question's text, a discrepancy's summary. */
  summary: string | null;
  /** A question's one line in plain words, as its author gave it; null when none, and on every other kind. */
  gist: string | null;
  /** Why the question matters, as its author gave it; null when none, and on every other kind. */
  matters: string | null;
  working_answer: string | null;
  /** What the other answer to a question would cost. */
  price_of_other: string | null;
  evidence: Evidence[];
  /** A two-target `contradicts` discrepancy's sides, resolved per read; null on every other item. Laid out as served, never worked out here. */
  pair: Pair | null;
  options: ProposalOption[];
  /** Index into `options`. */
  recommendation: number | null;
  /** The hits the author named as distinct when raising it. */
  distinct_from: string[];
  /** A discrepancy's proposed patch as its own update, and back. */
  linked: string | null;
  record_id: string | null;
  record_path: string | null;
  record_title: string | null;
  /** The record's bytes. */
  record_text: string | null;
  /** A rule applied it (`docs/features/hub-auto.md` "Description and interactions" 4): the key only on such a row; where the daemon puts it is the daemon's. */
  delegated?: Delegated;
  choice: Choice | null;
  /** The task it was raised for (`--task`), never changed; null unbound. */
  task_id: string | null;
  /** The owner's staged choice, confirmed on a terminal or, on a hub, by the confirm route; null when none is staged. */
  staged: Stage | null;
  /** When it was staged, UTC as stored (`YYYY-MM-DDTHH:MM:SSZ`); null when none is staged. */
  staged_at: string | null;
  /** The accepted decision a change carries and how it was read; null on any proposal that carries none. */
  interpretation: Interpretation | null;
  /** The card a question, discrepancy or decision was raised for, set when raised and never changed; null on every other row. */
  card_id: string | null;
  /** Why a decision was taken, as its author wrote it; null on a question, a discrepancy and a decision without one. */
  why: string | null;
  /** The comment a question, discrepancy or decision was raised from, set when raised and never changed; null on every other row (`docs/features/comments.md` "Queue schema 15", "HTTP"). */
  comment_id: string | null;
  /** The reference a promotion copies into git beside its document, on a `reference` row alone, never changed; null on every other row (`docs/canon/work-references-promotion-surfaces.md` "Documents and text"). */
  ref_id: string | null;
  /** Always null here: only a create's propose answer lists it (`docs/features/intake-similar.md` "Acceptance criteria", IS10). */
  similar: null;
  /** Why a preview is unavailable, what a reader should know (a stale stage too), a refusal's reason last. */
  notes: string[];
  /**
   * The IDs its texts cite (rationale, summary, question or decision text, option labels, answer),
   * each resolved to its first holder, first-seen order, at most 64: filled on `proposals/:id`, null
   * elsewhere and when the index could not be read (a note says why). Only these strings become
   * links (`docs/features/department-practices.md` "Acceptance criteria", DP13, DP21).
   */
  cited: Cited[] | null;
}

/**
 * One node of the review document's `revisions`, keys in this order: `id` its canonical ID, `rev`
 * its revision in the file now, `to` the revision a meaning approve writes (the daemon's number,
 * never `rev + 1` worked out here), null when that raise is refused; `lock_entries` the
 * `spec.lock` entries vouching for the old text that an editorial approve refreshes (0 without a
 * lock; null when the lock is unreadable, a note saying why); `refused` null, or the daemon's
 * reason a meaning approve cannot raise the node (apply's step 6: a closed class without `rev`,
 * the highest revision, a revision that cannot be written; each names `--editorial`), `to` then
 * null. Sources: `docs/features/rev-discipline.md` "Review document, stage, queue";
 * `docs/canon/node-revision.md` "Raising".
 */
export interface RevisionChange {
  id: string;
  rev: number;
  to: number | null;
  lock_entries: number | null;
  refused: string | null;
}

/**
 * A drift item's evidence, the review document's `drift`, keys in this order: `hash` its
 * `drift_hash` (`b3:` and 64 hex digits; an item raised again with another hash has new evidence),
 * `rows` the first 64 of its node's non-`ok` rows of `spec verify --json` at the commit judged, by
 * key, `more` how many rows are past them. A row is typed as stored, its shape checked when drawn
 * (src/inbox/drift.ts): one that does not fit is shown as sent, and still counts.
 * Sources: `docs/features/drift-queue.md` "Review, inbox, round, stage";
 * `docs/features/drift-queue.md` "The item".
 */
export interface DriftEvidence {
  hash: string;
  rows: StoredDriftRow[];
  more: number;
}

/**
 * One stored row of a drift item's evidence: `spec verify --json`'s row as the raise wrote it, keys
 * in its order (`DriftRow`'s 17). The 15 core's `drift::DriftRow` reads are always there, absent
 * null; `levels` and `anchor` are never required, kept as stored: an item an older build raised has
 * neither. A later key is kept by the daemon and ignored here. Source:
 * `docs/canon/proposal-drift-item.md` "The item"; the row: `docs/canon/spec-verify-output.md` "JSON".
 */
export interface StoredDriftRow {
  node: string;
  relation: string;
  file: string;
  kind: string | null;
  symbol: string | null;
  item_kind: string | null;
  state: SyncState;
  category: string | null;
  detail: string | null;
  class: string | null;
  pre_existing: boolean;
  markers: DriftMarker[];
  node_rev: number | null;
  lock: DriftLock | null;
  compared: string | null;
  levels?: DriftLevels | null;
  anchor?: BindingAnchor | null;
}

/**
 * What a proposal carrying an accepted decision into a rule holds, keys in this order: `decision`
 * the decision document's `id:`, `how` the decision was applied and `why` interpretation was
 * needed, the agent's texts raw (never blank, at most 2 048 bytes each).
 * Source: `docs/features/kind-interpretation.md` "Data".
 */
export interface Interpretation {
  decision: string;
  how: string;
  why: string;
}

/**
 * One line of the owner's queue, `spec inbox --json`: `rationale` an update's first line (at most
 * 80 characters), `severity` and `summary` (its first line) a question's or a discrepancy's, a
 * drift item's its rows' states; `staged_at` after `record_id`; `gist` after `summary`, a question's
 * one line whole, null when none (13 keys). Sources:
 * `docs/canon/proposal-queue.md` "Commands"; `docs/features/daemon-read.md` "Data";
 * `docs/canon/decision-staging.md` "Documents"; `docs/features/drift-queue.md` "Review, inbox, round, stage";
 * `docs/features/plain-questions.md` "Acceptance criteria" (PQ10).
 */
export interface InboxEntry {
  id: string;
  kind: string;
  status: ProposalStatus;
  /** The first canonical target. */
  target_id: string;
  /** Every stored canonical target; an update's `[target_id]`. */
  target_ids: string[];
  branch: string;
  /** UTC, as stored. */
  created_at: string;
  rationale: string | null;
  severity: Severity | null;
  summary: string | null;
  /** A question's one line in plain words; the row shows it, else the summary. */
  gist: string | null;
  /** A decided question's or discrepancy's record. */
  record_id: string | null;
  /** When the owner's choice was staged, UTC as stored; null when none is staged. */
  staged_at: string | null;
}

/** The owner's queue, as `spec inbox --json`: the current repository's open and approved proposals. Source: `docs/canon/proposal-queue.md` "Commands". */
export interface Inbox {
  proposals: InboxEntry[];
  notes: string[];
}

/**
 * One queue event of a project's live tail: the SSE `id`, `event` and `data` (the stored payload,
 * JSON with `id`). Sources: `docs/features/daemon-read.md` "Data"; `docs/canon/proposal-queue.md` "States and events".
 */
export interface QueueEvent {
  seq: number;
  type: string;
  payload: unknown;
}

// The question round (docs/features/ui-round.md "Data"): the sheet is `spec round new --json`
// (`docs/canon/round.md` "JSON"), raw strings as stored, absent null, lists []; the answers are the
// decision route's body per item, and the daemon's document of what each became.

/**
 * A round item's target, resolved now: `id` null for a path target; `title` null when gone or
 * untitled. Sources: `docs/canon/round.md` "JSON"; `docs/features/ui-round.md` "Data".
 */
export interface RoundTarget {
  id: string | null;
  path: string | null;
  title: string | null;
}

/** A task waiting on a round item: neither done nor cancelled, its package would list the item. Source: `docs/canon/round.md` "JSON". */
export interface RoundTask {
  id: string;
  status: TaskStatus;
  title: string | null;
}

/**
 * One item of the round sheet, its 22 keys in this order: an open question or discrepancy of the
 * current repository, `staged` and `staged_at` its staged choice if any, `gist` and `matters` after
 * `summary`, a question's lead; `pair` after `evidence`, a two-target `contradicts` discrepancy's
 * sides. `kind` is plain text, shown raw; the controls follow its options, its working answer and
 * its price of another answer, never the kind.
 * Sources: `docs/canon/round.md` "JSON"; `docs/features/ui-round.md` "Data";
 * `docs/features/plain-questions.md` "Acceptance criteria" (PQ10, PQ12);
 * `docs/features/collision-pairs.md` "Acceptance criteria" (PP8).
 */
export interface RoundItem {
  id: string;
  kind: string;
  severity: Severity | null;
  gap_type: GapType | null;
  summary: string;
  /** A question's one line in plain words; null when none. */
  gist: string | null;
  /** Why it matters; null when none. */
  matters: string | null;
  working_answer: string | null;
  price_of_other: string | null;
  options: ProposalOption[];
  /** Index into `options`; marked on screen, never picked for the owner. */
  recommendation: number | null;
  evidence: Evidence[];
  /** As the review document's: the two sides, or null. */
  pair: Pair | null;
  targets: RoundTarget[];
  /** Every waiting task, by ID. */
  tasks: RoundTask[];
  worktree: string;
  branch: string;
  author: Author;
  staged: Stage | null;
  staged_at: string | null;
  created_at: string;
  /** The version an answer is staged against (`updated_at` of the decision route's body). */
  updated_at: string;
}

/**
 * `spec round new [--limit N] --json`, the daemon's `round`: the items in round order, at most the
 * limit; `more` the items past it; `minutes` of reading of the items listed; `notes` what is not on
 * the sheet. Sources: `docs/canon/round.md` "JSON"; `docs/features/ui-round.md` "Data".
 */
export interface RoundSheet {
  project: string;
  items: RoundItem[];
  more: number;
  minutes: number;
  notes: string[];
}

/**
 * The decision route's body: the stage less `span_hash`, then `updated_at` as read
 * (`StageBody`), then `as`, the acting name, which the card's Answer…, the Inbox's decision
 * dialog and each Questions answer send; absent or null, the event is as before. Sources:
 * `docs/canon/decision-staging.md` "Daemon"; `docs/features/ui-round.md` "Data";
 * `docs/features/card-questions.md` "Acceptance criteria" (L4, U4).
 */
export type StageBody = StageChoice & { updated_at: string; as?: string | null };

/** One answer of the round POST: the item and its stage body. Source: `docs/features/ui-round.md` "Data". */
export interface RoundAnswerBody {
  id: string;
  stage: StageBody;
}

/** The round POST's body: the project it is for and the answers, in sheet order. Source: `docs/features/ui-round.md` "Data". */
export interface RoundAnswersBody {
  project: string;
  answers: RoundAnswerBody[];
}

/** What an answer became. Source: `docs/features/ui-round.md` "Data". */
export type KnownRoundOutcome = "staged" | "refused";

/** An answer's outcome as sent; other strings kept, shown raw. Source: `docs/features/ui-round.md` "Data". */
export type RoundOutcome = KnownRoundOutcome | Unlisted;

/**
 * One answer's outcome, in request order, `id` as sent: `stage` as stored and `staged_at` the
 * request's one clock reading when staged; `replaced` the `staged_at` of the choice it replaced;
 * `reason` the refusal, less its `; nothing staged`. Source: `docs/features/ui-round.md` "Data".
 */
export interface RoundAnswerEntry {
  id: string;
  outcome: RoundOutcome;
  stage: Stage | null;
  staged_at: string | null;
  replaced: string | null;
  reason: string | null;
}

/**
 * The round POST's 200 document, whatever the outcomes; `notes` a corrupt row as `spec inbox`
 * words it. Source: `docs/features/ui-round.md` "Data".
 */
export interface RoundAnswersOutcome {
  project: string;
  answers: RoundAnswerEntry[];
  notes: string[];
}

/** Where `show` cut a node at the output cap. Source: `crates/specengine-cli/README.md` "Output and the cap". */
export interface Omitted {
  lines: [number, number];
  sections: string[];
  sections_more: number;
  holders: string[];
  holders_more: number;
}

/** Where a link is written. Source: `docs/canon/spec-cli-graph.md` "spec show --links". */
export type LinkOrigin = "frontmatter" | "inline" | Unlisted;

/** What a link resolved to. Source: `docs/canon/spec-cli-graph.md` "spec show --links". */
export type LinkState = "resolved" | "dangling" | "skipped" | "unchecked" | Unlisted;

/** Links the live rule left out. Source: `docs/canon/spec-cli-graph.md` "spec show --links". */
export interface LeftOut {
  generated: number;
  tier3: number;
}

/**
 * One link of a shown node; `type` is corpus vocabulary, a plain string (ADR-0031). `title` and
 * `end_kind` are the other end's (`name`'s) node title and kind, both null when the link does not
 * resolve or that node has none; `kind` is taken by a labelled edge's word. Sources:
 * `docs/canon/spec-cli-graph.md` "spec show --links"; `docs/features/doc-modal.md` "Acceptance criteria" (DM-1).
 */
export interface ShownLink {
  type: string;
  origin: LinkOrigin;
  at: string | null;
  name: string | null;
  title: string | null;
  end_kind: string | null;
  written: string;
  path: string;
  line: number;
  state: LinkState;
  reason: string | null;
}

/**
 * A shown node's links (`null` without `--links`); `usage` the core's count over the In rows from
 * live files, never widened by `--archive`. Sources: `docs/canon/spec-cli-graph.md` "spec show --links";
 * `docs/features/usage-orphans.md` "Acceptance criteria" (UO6).
 */
export interface ShownLinks {
  outgoing: ShownLink[];
  incoming: ShownLink[];
  usage: LinkUsage;
  left_out: LeftOut;
  omitted: number;
}

/**
 * What uses a node, per read, never stored: the distinct sources in other live files whose resolved
 * links end on it or a node nested in it, over strong types (`used_by`) and over `mentions`
 * (`mentioned_by`); a source may count in both. The UI never counts them itself.
 * Source: `docs/features/usage-orphans.md` "Acceptance criteria" (UO1, UO6).
 */
export interface LinkUsage {
  used_by: number;
  mentioned_by: number;
}

/** One node as `spec show --json` prints it. Source: `crates/specengine-cli/README.md` "Output and the cap". */
export interface ShownNode {
  id: string | null;
  kind: string | null;
  title: string | null;
  path: string;
  line: number;
  end_line: number;
  status: string | null;
  rev: number | null;
  tokens_est: number;
  archived: boolean;
  utf8: boolean;
  sections: string[];
  /**
   * `b3:` of the node's meaning (`specengine-norm/v1`: its own text less headings and nested ID
   * sections; a document's front-matter links too), never a proposal's base; `null` for a document
   * whose front matter or references failed to parse, and for a non-UTF-8 file's whole-file node.
   * Source: `docs/features/norm-hash.md` "Data".
   */
  norm_hash: string | null;
  /** `b3:` of the whole span's bytes read: a proposal's base (`propose --base`). */
  span_hash: string;
  text: string;
  truncated: boolean;
  omitted: Omitted | null;
  /**
   * The node's path from the top, top first, `[]` for a root: a section climbs to its enclosing
   * node, a document to its `parent:`'s first holder by (path, ord); a dangling, foreign or cyclic
   * `parent:` ends it (RM-0094). Source: `crates/specengine-cli/README.md` "Output and the cap".
   */
  ancestors: ShownAncestor[];
  links: ShownLinks | null;
  /**
   * The node's code bindings, after `links`: null without `with=bindings` (the Bindings tab asks),
   * without `[code]` or under a cause that lists no row. Source: `docs/canon/code-reads.md` "spec show --bindings".
   */
  bindings: ShownBindings | null;
  /**
   * The node's changes, newest first, after `bindings`: null without `with=history`, and null when
   * git could not be read for its holder (a `history:` note says why). Source:
   * `docs/features/node-history.md` "Acceptance criteria" (NH12).
   */
  history: ShownHistory | null;
}

// A node's history (docs/features/node-history.md "Acceptance criteria", NH12): built per read
// from git and the queue, never stored; information, never a hold on work (ADR-0012).

/** Where a history entry comes from: a commit, a task accepted on the node, an item applied to it. Source: `docs/features/node-history.md` "Acceptance criteria" (NH12). */
export type KnownHistorySource = "commit" | "card" | "item";

/** A history entry's source as sent; any other word kept, shown raw. Source: `docs/features/node-history.md` "Acceptance criteria" (NH12). */
export type HistorySource = KnownHistorySource | Unlisted;

/**
 * What an entry did, as the keys of a record (a task's word is also one of the mocks' spec
 * statuses, which app code never quotes): a commit raised, editorial, applied (no `Revision:` for
 * this node) or hand (no apply trailers); a task accepted; an item a question, a discrepancy or a
 * decision. Source: `docs/features/node-history.md` "Acceptance criteria" (NH12).
 */
interface HistoryChanges {
  raised: true;
  editorial: true;
  applied: true;
  hand: true;
  accepted: true;
  question: true;
  discrepancy: true;
  decision: true;
}

/** The eight change words. Source: `docs/features/node-history.md` "Acceptance criteria" (NH12). */
export type KnownHistoryChange = keyof HistoryChanges;

/** A history entry's change as sent; any other word kept, shown raw. Source: `docs/features/node-history.md` "Acceptance criteria" (NH12). */
export type HistoryChange = KnownHistoryChange | Unlisted;

/**
 * One change of a node, its 15 keys in this order, all present, absent null: `id` a commit's full
 * OID, else the task's or the item's ID; `at` UTC; `created` the node absent before the commit;
 * `rev`, `rev_before` a commit's revisions after and before; `by` as written (`Name <email>`),
 * `by_name` its name part, the one the UI draws; `proposal`, `proposed_by`, `proposer` an apply's
 * trailers; `record` an item's record; `title` a hand commit's subject or the task's title;
 * `rationale` an apply's. Source: `docs/features/node-history.md` "Acceptance criteria" (NH12).
 */
export interface HistoryEntry {
  source: HistorySource;
  at: string;
  id: string;
  change: HistoryChange;
  created: boolean;
  rev: number | null;
  rev_before: number | null;
  by: string;
  by_name: string;
  proposal: string | null;
  proposed_by: string | null;
  proposer: string | null;
  record: string | null;
  title: string | null;
  rationale: string | null;
}

/**
 * A shown node's history: at most 64 entries, newest first; `truncated` when more existed or the
 * scan stopped short; `omitted` the CLI's text cap's count, 0 from the daemon, which never cuts.
 * Source: `docs/features/node-history.md` "Acceptance criteria" (NH12).
 */
export interface ShownHistory {
  entries: HistoryEntry[];
  truncated: boolean;
  omitted: number;
}

/** One step of a shown node's `ancestors` (RM-0094): `path` its file, since a section's enclosing document may have no ID. Source: `crates/specengine-cli/README.md` "Output and the cap". */
export interface ShownAncestor {
  id: string | null;
  kind: string | null;
  title: string | null;
  path: string;
}

// Code in reads (docs/canon/code-reads.md): a node's code bindings as rows whose `sync` is the
// state `spec verify --node` gives them; every word (relation, kind, item kind, layer, state,
// category, detail) travels as data, shown raw or labelled, never a hold on work (ADR-0012).

/** verify's nine state words, in its table's order. Source: `docs/canon/spec-verify.md` "States". */
export type KnownSyncState =
  | "cannot_verify"
  | "predated"
  | "bad_marker"
  | "broken_binding"
  | "unlocked"
  | "spec_ahead"
  | "code_ahead"
  | "conflict"
  | "ok";

/** A row's sync: one of verify's states, or any other word, shown raw. Source: `docs/canon/spec-verify.md` "States". */
export type SyncState = KnownSyncState | Unlisted;

/** Where verify's anchor puts a binding. Source: `docs/canon/spec-verify-output.md` "JSON". */
export type AnchorState = "exact" | "moved" | "ambiguous" | "lost" | Unlisted;

/** A binding's place as an anchor names it: its key less the row's node and relation. Source: `docs/canon/code-reads.md` "The binding row". */
export interface BindingPlace {
  file: string;
  kind: string;
  symbol: string;
  item_kind: string | null;
}

/**
 * verify's anchor of a row: `from` a moved row's old place, `candidates` an ambiguous row's, in
 * key order, else null. Sources: `docs/canon/code-reads.md` "The binding row"; `docs/canon/spec-verify-output.md` "JSON".
 */
export interface BindingAnchor {
  state: AnchorState;
  from: BindingPlace | null;
  candidates: BindingPlace[] | null;
}

/**
 * One code binding of a node, its 14 keys in this order, all present, absent null: verify's row key
 * (`node` the canonical cited ID, unresolved as written, a bare marker `""`; a keyless row's `kind`,
 * `symbol`, `item_kind` null), the stored symbol's lines, signature and layer (a RON value: `line`
 * its first marker's), then verify's state, category, detail and anchor, each null when the row was
 * not judged (never `ok`). Source: `docs/canon/code-reads.md` "The binding row".
 */
export interface BindingRow {
  node: string;
  relation: string;
  file: string;
  kind: string | null;
  symbol: string | null;
  item_kind: string | null;
  line: number | null;
  end_line: number | null;
  signature: string | null;
  layer: string | null;
  sync: SyncState | null;
  category: string | null;
  detail: string | null;
  anchor: BindingAnchor | null;
}

/**
 * A `[[tested]]` block's state now, judged on each read by plain verify's one function, never stored,
 * never a verdict, exit or hold on work (ADR-0044, ADR-0012): `verified` the owner's passing run
 * still vouches; `stale` the spec or the bound code changed since; `unverifiable` the revision, the
 * hash or a binding not judgeable now; `node_gone` no node holds the ID (never in a read, whose set
 * holds present nodes only). Any other word, shown raw.
 * Sources: `docs/canon/spec-lock-tested.md` "The state"; `docs/canon/spec-lock-tested.md` "Reads".
 */
export type TestedState = "verified" | "stale" | "unverifiable" | "node_gone" | Unlisted;

/**
 * One `[[tested]]` block of a read's set and its state now, plain verify's entry, its 7 keys in this
 * order, all present: `node` the canonical ID; `category` a stale block's `spec_changed` or
 * `code_changed`, an unverifiable one's word, else null; `rev`, `commit`, `verified_at` the block's
 * (the revision vouched for, the commit the tests passed at, the run's UTC date); `node_rev` the
 * node's revision now, null when gone or unreadable. Evidence to read, never a hold on work.
 * Source: `docs/canon/spec-lock-tested.md` "Reads".
 */
export interface TestedRow {
  node: string;
  state: TestedState;
  category: string | null;
  rev: number;
  node_rev: number | null;
  commit: string;
  verified_at: string;
}

/**
 * A shown node's rows, how many the cap left out, and the `[[tested]]` entries of the node and its
 * sections by node bytes: `tested` null when not judged (rows listed under a cause, or the blocks
 * not judgeable, a note says why), [] with no block in its set, and [] too on a node the CLI's cap
 * cut before its closing line (the daemon's view is uncut). Sources: `docs/canon/code-reads.md` "spec show --bindings";
 * `docs/canon/spec-lock-tested.md` "Reads".
 */
export interface ShownBindings {
  rows: BindingRow[];
  omitted: number;
  tested: TestedRow[] | null;
}

/** `spec show --json`: the nodes, or the reason there are none. Source: `crates/specengine-cli/README.md` "Output and the cap". */
export interface NodeView {
  ref: string;
  reason: string | null;
  notes: string[];
  nodes: ShownNode[];
}

// `spec health --json` (docs/features/health-left.md "Data"): the live documents that declare an
// amends link, by path; `class` and `status` raw (ADR-0031), never compared; absent null, empty [].

/**
 * One live document declaring an amends link, not yet absorbed into the node it amends: `path`
 * root-relative; `id` the document node's ID, `title` its `title:` else first H1, `class` and
 * `status` raw, each null when absent; `links` its amends out links exactly as `spec show --links`
 * lists them, every state, never empty. Source: `docs/features/health-left.md` "Data".
 */
export interface UnappliedAmendment {
  path: string;
  id: string | null;
  title: string | null;
  class: string | null;
  status: string | null;
  links: ShownLink[];
}

/**
 * `spec health --json`, the daemon's `health`: `documents` the walked tree's documents (`spec check`'s
 * `counts.documents` on the same tree), the unapplied amendments by path, then the notes (a
 * front-matter that could not be judged), each without `note: `; after them rows 4-5: `code` the
 * stored code files' count, null unless the rows read the code index, `assumes` row 4, `unbound`
 * row 5, then row 6: `drift`, then row 8: `orphans`, every live document judged wherever it sits,
 * every key present. Sources: `docs/features/health-left.md` "Data";
 * `docs/features/health-code.md` "Data";
 * `docs/features/health-drift.md` "Data";
 * `docs/features/usage-orphans.md` "Acceptance criteria" (UO4).
 */
export interface HealthReport {
  documents: number;
  amendments: UnappliedAmendment[];
  notes: string[];
  code: HealthCode | null;
  assumes: HealthAssumes;
  unbound: HealthUnbound;
  drift: HealthDrift;
  orphans: HealthOrphans;
}

// `spec health --json`'s row 8 (docs/features/usage-orphans.md "Acceptance criteria", UO4): the live
// documents linked to nothing, judged per read by the core, never stored; information, never a hold
// on work (ADR-0012). Kind, title and status raw (ADR-0031), never compared here.

/**
 * Row 8: `live` the live documents judged, `rows` the orphans by kind in code-point order (none
 * last), then by path; `notes` the row's own, each without `note: ` (the queue not read).
 * Source: `docs/features/usage-orphans.md` "Acceptance criteria" (UO4).
 */
export interface HealthOrphans {
  live: number;
  rows: HealthOrphan[];
  notes: string[];
}

/**
 * One orphan document: `name` its ID, else its path; `id`, `kind`, `title` and `status` raw, null when
 * absent; `tasks` its tasks but cancelled ones, `tasks_open` of them open, both null when the queue
 * was not read (a note says why). A task on it means someone plans to bring it in.
 * Source: `docs/features/usage-orphans.md` "Acceptance criteria" (UO4).
 */
export interface HealthOrphan {
  name: string;
  id: string | null;
  kind: string | null;
  title: string | null;
  path: string;
  line: number;
  status: string | null;
  tasks: number | null;
  tasks_open: number | null;
}

// `spec health --json`'s rows 4-5 (docs/features/health-code.md "Data"): read from the code index
// the call refreshes; a row `measured`, `off`, `not_configured` or `cannot`, its counts and rows
// null unless measured. Words raw: a row's state, a marker's relation, `id_state` and `binding` as
// `spec refs` gives them.

/** A code row's state as sent; other strings kept (9b and later add words). Source: `docs/features/health-code.md` "Data". */
export type HealthRowState = "measured" | "off" | "not_configured" | "cannot" | Unlisted;

/**
 * `spec refs`' count of the stored code files: all, `.rs`, `.ron`, and the files the refresh
 * skipped (not UTF-8). Source: `docs/features/health-code.md` "Data".
 */
export interface HealthCode {
  files: number;
  rs: number;
  ron: number;
  skipped: number;
}

/**
 * Row 4: the markers naming a queue item, and the `@assumes` markers on an archived node or one in
 * question; `causes` the lines behind any state but `measured`, else `[]`; `counts`, `rows` null
 * unless `measured`. Source: `docs/features/health-code.md` "Data".
 */
export interface HealthAssumes {
  state: HealthRowState;
  causes: string[];
  counts: AssumesCounts | null;
  rows: AssumesRow[] | null;
}

/**
 * Row 5: the nodes `[[health.bound]]` selects that no marker binds; `causes` the lines behind any
 * state but `measured`, else `[]`; `counts`, `rows` null unless `measured`.
 * Source: `docs/features/health-code.md` "Data".
 */
export interface HealthUnbound {
  state: HealthRowState;
  causes: string[];
  counts: UnboundCounts | null;
  rows: UnboundRow[] | null;
}

/** Row 4's state of a marker, as sent; other strings kept. Source: `docs/features/health-code.md` "Data". */
export type AssumedState =
  | "pending"
  | "as_assumed"
  | "otherwise"
  | "applied"
  | "rejected"
  | "unknown"
  | "archived"
  | "in_question"
  | Unlisted;

/** Row 4's counts: the markers judged, the rows listed, one count per state. Source: `docs/features/health-code.md` "Data". */
export interface AssumesCounts {
  markers: number;
  rows: number;
  pending: number;
  as_assumed: number;
  otherwise: number;
  applied: number;
  rejected: number;
  unknown: number;
  archived: number;
  in_question: number;
}

/**
 * One row 4 line: a marker (and holder), `id` as written, its place, its relation raw; `proposal`
 * the queue item it names (null for `unknown` and a node's row), `node` the archived or questioned
 * node an `@assumes` names (null for a queue item's row). Source: `docs/features/health-code.md` "Data".
 */
export interface AssumesRow {
  id: string;
  state: AssumedState;
  path: string;
  line: number;
  column: number;
  relation: string;
  proposal: AssumedProposal | null;
  node: AssumedNode | null;
}

/**
 * The queue item a row 4 marker names: `kind` plain text (ADR-0031), `status` the queue's, `choice`
 * the stored one-key JSON, the record it applied to, `reason` a rejection's; null when absent.
 * Source: `docs/features/health-code.md` "Data".
 */
export interface AssumedProposal {
  kind: string;
  status: ProposalStatus;
  choice: Choice | null;
  record_id: string | null;
  record_path: string | null;
  reason: string | null;
}

/**
 * The node an `@assumes` marker names: canonical ID and place, its document's raw `status:`,
 * `successor` the X of `superseded-by X`, the `open`/`approved` items holding it, by ID.
 * Source: `docs/features/health-code.md` "Data".
 */
export interface AssumedNode {
  id: string;
  path: string;
  line: number;
  status: string | null;
  successor: string | null;
  proposals: string[];
}

/**
 * Row 5's counts: the rules, the nodes they select, those bound and unbound; `coverage` last, always
 * present (`counts` itself null unless `measured`). Source: `docs/features/health-code.md` "Data";
 * `coverage` since `docs/features/claims-coverage.md` "Data".
 */
export interface UnboundCounts {
  rules: number;
  selected: number;
  bound: number;
  unbound: number;
  coverage: UnboundCoverage;
}

/**
 * Row 5's coverage per relation group: `code` (the implementing and configuring markers), `tests`
 * (the verifying ones); a group null when no rule selecting a node lists a relation of it, never 0.
 * Source: `docs/features/claims-coverage.md` "Data".
 */
export interface UnboundCoverage {
  code: CoverageGroup | null;
  tests: CoverageGroup | null;
}

/**
 * One relation group's coverage: `selected` (at least 1) the nodes a rule listing a group relation
 * selects, `bound` those a marker of such a relation binds, `percent` floor(bound * 100 / selected),
 * an integer 0 to 100 shown as given, never computed here. Source: `docs/features/claims-coverage.md` "Data".
 */
export interface CoverageGroup {
  selected: number;
  bound: number;
  percent: number;
}

/**
 * One selected node no marker binds: `kind`, `title` raw; `rules` the 1-based indices of the rules
 * it fails; `mentions` those naming it; `markers` those naming it without binding.
 * Source: `docs/features/health-code.md` "Data".
 */
export interface UnboundRow {
  id: string;
  kind: string | null;
  title: string | null;
  path: string;
  line: number;
  rules: number[];
  mentions: number;
  markers: UnboundMarker[];
}

/** Why a marker naming a node binds it not, the first that applies; other strings kept. Source: `docs/features/health-code.md` "Data". */
export type UnboundReason = "homoglyph" | "unanchored" | "cannot_verify" | "relation" | Unlisted;

/**
 * A marker naming an unbound node without binding it: its place, relation, `id_state` and
 * `binding` as `spec refs` gives them, and why. Source: `docs/features/health-code.md` "Data".
 */
export interface UnboundMarker {
  path: string;
  line: number;
  column: number;
  relation: string;
  id_state: string;
  binding: string;
  reason: UnboundReason;
}

// `spec health --json`'s row 6 (docs/features/health-drift.md "Data"): plain `spec verify`'s
// judgement over the code index the call refreshes, read-only, never its mode or verdict. Its rows
// are verify's rows but `ok`, verbatim; its counts verify's; its `tested` verify's entries but
// `verified`. Words raw: a state through verify's states, a class, relation, kind, category,
// detail, `compared` and a level as sent. Drawn by src/health/DriftPart.tsx
// (docs/features/health-drift-ui.md).

/**
 * Row 6, drift: `causes` the cause lines behind any state but `measured`, each without `cannot: `
 * (`off`: rows 4-5's sentence), else `[]`; `counts`, `rows` and `tested` null unless `measured`, never
 * 0, never partial; `tested` [] with no block or every block `verified`, null when the `[[tested]]`
 * blocks cannot be judged; `notes` the row's own notes (today only `tested: <cause>`), without `note: `.
 * Source: `docs/features/health-drift.md` "Data".
 */
export interface HealthDrift {
  state: HealthRowState;
  causes: string[];
  counts: DriftCounts | null;
  rows: DriftRow[] | null;
  tested: TestedRow[] | null;
  notes: string[];
}

/**
 * Row 6's counts, `spec verify --json`'s seven verbatim: the bindings judged, `ok`, one per class,
 * `pre_existing` (0: plain verify has no base) and the markers skipped.
 * Sources: `docs/features/health-drift.md` "Data"; `docs/canon/spec-verify-output.md` "JSON".
 */
export interface DriftCounts {
  rows: number;
  ok: number;
  fix: number;
  check: number;
  cannot: number;
  pre_existing: number;
  skipped: number;
}

/**
 * One row 6 line, `spec verify --json`'s row verbatim, its 17 keys in this order, all present: the
 * lock key (`node` the canonical cited ID, unresolved as written, a bare marker `""`; a keyless row's
 * `kind`, `symbol`, `item_kind` null), verify's state, category and detail, `class` (`fix`, `check`,
 * `cannot`; null only for `ok`, which row 6 never lists), `pre_existing`, the markers (`[]` for a
 * lock-only row), the node's revision (null unknown or gone), the lock entry (null without one),
 * `compared` (`blob`, `ast` or null), the levels and the anchor, each null when verify gives none.
 * Sources: `docs/features/health-drift.md` "Data"; `docs/canon/spec-verify-output.md` "JSON".
 */
export interface DriftRow {
  node: string;
  relation: string;
  file: string;
  kind: string | null;
  symbol: string | null;
  item_kind: string | null;
  state: SyncState;
  category: string | null;
  detail: string | null;
  class: string | null;
  pre_existing: boolean;
  markers: DriftMarker[];
  node_rev: number | null;
  lock: DriftLock | null;
  compared: string | null;
  levels: DriftLevels | null;
  anchor: BindingAnchor | null;
}

/**
 * A row 6 line's marker: its line and `@N`, null when unversioned or malformed.
 * Sources: `docs/features/health-drift.md` "Data"; `docs/canon/spec-verify-output.md` "JSON".
 */
export interface DriftMarker {
  line: number;
  rev: number | null;
}

/**
 * A row 6 line's `spec.lock` entry: the revision vouched for, the commit, the UTC date.
 * Sources: `docs/features/health-drift.md` "Data"; `docs/canon/spec-verify-output.md` "JSON".
 */
export interface DriftLock {
  rev: number;
  commit: string;
  verified_at: string;
}

/**
 * A row 6 line's levels, each in canonical order: the lock entry's, its markers' united, and those
 * whose digest changed (null unless `compared` is `ast`). Words as sent.
 * Sources: `docs/features/health-drift.md` "Data"; `docs/canon/spec-verify-output.md` "JSON".
 */
export interface DriftLevels {
  lock: string[];
  markers: string[];
  changed: string[] | null;
}

// `spec lock diff REF --json` (docs/features/lock-diff.md "Data"; `docs/canon/spec-lock-diff.md`
// "The read"): for each binding the lock holds for REF's holders whose state raises drift, what
// moved since the owner accepted it, as git's hunks against the working tree. A read computed per
// request, never stored, never a verdict: no exit, claim or approval depends on a row, side or
// note (ADR-0012). Words raw; hunks exactly as git gave them, never re-made here.

/**
 * The lock diff document, keys in this order, all present: `ref` the REF as given, raw; `reason`
 * null, or `show`'s reason when the REF names nothing (exit 1, a 404 resolved as data, `nodes`
 * []); `notes` the `note:` texts in the daemon's order (`show`'s, then the one `bindings:` cause,
 * then one per side not shown), never `warning:` lines; `nodes` REF's holders in `show`'s order.
 * Source: `docs/features/lock-diff.md` "Data".
 */
export interface LockDiffView {
  ref: string;
  reason: string | null;
  notes: string[];
  nodes: LockDiffNode[];
}

/**
 * One holder of REF, keys in this order: `id` its canonical ID (null: an ID-less document),
 * `path` root-relative, `line` its 1-based first line, as `show`; `rows` the kept rows in verify's
 * order, [] none, null not judged (a run cause of the code layer, its one `bindings:` note), never
 * a count. Source: `docs/features/lock-diff.md` "Data".
 */
export interface LockDiffNode {
  id: string | null;
  path: string;
  line: number;
  rows: LockDiffRow[] | null;
}

/**
 * One kept row, keys in this order: `row` verify's 17-key row verbatim (`pre_existing` always
 * false), `spec` null when the node did not move since its entry, `code` null when the code did
 * not; which sides a state has: `docs/features/lock-diff.md` "Sides".
 * Source: `docs/features/lock-diff.md` "Data".
 */
export interface LockDiffRow {
  row: DriftRow;
  spec: LockDiffSpecSide | null;
  code: LockDiffCodeSide | null;
}

/**
 * The node's side: `commit` the entry's, full; `path` the root-relative file holding the row's
 * node now, read at `commit`; `diff` git's hunks of its span, from the first `@@`, LF-terminated
 * as git gives them, "" equal, null not shown (one note says why: never "" for a side not read).
 * Source: `docs/features/lock-diff.md` "Data".
 */
export interface LockDiffSpecSide {
  commit: string;
  path: string;
  diff: string | null;
}

/**
 * The code's side: `blob` the entry's `file_blob`, full; `file` the entry's file (a moved row's
 * old one); `diff` git's hunks of the item then against now (a module, a RON value or an item not
 * found: the whole file, with a note), "" equal, null not shown (one note says why).
 * Source: `docs/features/lock-diff.md` "Data".
 */
export interface LockDiffCodeSide {
  blob: string;
  file: string;
  diff: string | null;
}

/** Why a tree row is a root although its document declares a parent. Source: `docs/canon/spec-cli-graph.md` "spec tree". */
export type TreeMark = "dangling-parent" | "parent-cycle" | Unlisted;

/** One line of `spec tree --json`, flat pre-order. Source: `docs/canon/spec-cli-graph.md` "spec tree". */
export interface TreeNode {
  id: string | null;
  kind: string | null;
  title: string | null;
  path: string;
  line: number;
  /** Counted from the roots (0); a row's parent is the nearest earlier row one level up. */
  depth: number;
  /** The name of the node this row is listed under; null for a root. */
  parent: string | null;
  mark: TreeMark | null;
  status: string | null;
  rev: number | null;
  tokens_est: number;
  archived: boolean;
}

/** `spec tree --json`: the containment tree, or the reason ROOT names nothing. Source: `docs/canon/spec-cli-graph.md` "spec tree". */
export interface TreeView {
  /** ROOT as given; null for the whole tree. */
  ref: string | null;
  reason: string | null;
  notes: string[];
  depth: number | null;
  kinds: string[];
  archive: boolean;
  left_out: LeftOut;
  truncated: boolean;
  nodes: TreeNode[];
}

/** One run of a search snippet: a hit or the text around it. Source: `docs/features/ui-tree-node.md` "Data". */
export interface SnippetSegment {
  text: string;
  hit: boolean;
}

/**
 * A search snippet as structure, in place of the store's `**` markers
 * (`crates/specengine-store/README.md` "Writes, reads, search"); `cut_start`, `cut_end`: text
 * goes on before or after it. Source: `docs/features/ui-tree-node.md` "Data".
 */
export interface Snippet {
  segments: SnippetSegment[];
  cut_start: boolean;
  cut_end: boolean;
}

/** A link type and the way the walk follows it; `type` a plain string (ADR-0031). Source: `docs/canon/spec-cli-graph.md` "spec graph". */
export interface FollowedType {
  type: string;
  direction: Direction;
}

/** A node the walk reached, at its distance from the REF's holders. Source: `docs/canon/spec-cli-graph.md` "spec graph". */
export interface GraphNode {
  id: string | null;
  kind: string | null;
  title: string | null;
  path: string;
  line: number;
  distance: number;
  archived: boolean;
}

/** An edge met from a reached node, in link direction; an unresolved end is null, `written` as written. Source: `docs/canon/spec-cli-graph.md` "spec graph". */
export interface GraphEdge {
  src: string | null;
  type: string;
  dst: string | null;
  written: string;
  path: string;
  line: number;
  state: LinkState;
  reason: string | null;
}

/**
 * `spec graph --json`: what the walk reached, or why REF names nothing (exit 1). `both` and `kinds`
 * since corpus-map: `both` the walk followed each type both ways; `kinds` the kinds it started from,
 * null with a REF, under which `ref` is null. Source: `docs/canon/spec-cli-graph.md` "spec graph";
 * `both`, `kinds`: `docs/features/corpus-map.md` "Acceptance criteria", CM4, CM5.
 */
export interface GraphView {
  ref: string | null;
  reason: string | null;
  impact: boolean;
  both: boolean;
  kinds: string[] | null;
  types: FollowedType[];
  depth: number | null;
  archive: boolean;
  notes: string[];
  left_out: LeftOut;
  truncated: boolean;
  nodes: GraphNode[];
  edges: GraphEdge[];
}

/** How a gap row fared. Source: `docs/features/flow-read.md` "Output". */
export type FlowGapState = "measured" | "not_configured" | "cannot" | Unlisted;

/** A gap row: `count` the whole, null unless measured; `items` the printed ones, each a list of names; `cause` one line, why a row was not counted or what one above 0 found, and where it can how to clear it, null at 0. It stops nothing (ADR-0012). Source: `docs/features/flow-read.md` "Output". */
export interface FlowGap {
  code: string;
  state: FlowGapState;
  count: number | null;
  items: string[][];
  /** `titles[i][j]` the title of `items[i][j]`, else null; cut with `items` (`docs/features/doc-modal.md` "Acceptance criteria", DM-3). */
  titles: (string | null)[][];
  cause: string | null;
}

/** The edges with both ends in one node, of one type; `type` is corpus vocabulary, a plain string (ADR-0031). Source: `docs/features/flow-read.md` "Output". */
export interface FlowInner {
  type: string;
  count: number;
}

/** A shown document: `distance` the steps from the starts, the least of what it holds, null where none is reached; `group` the shown node holding it; `stage` its own, project vocabulary; `start` and `end` true when it or anything it holds is one; `in_flow` true when it or anything it holds is in the flow a read with no ROOT admits; `holds` the documents folded into it; `gaps` the documents this read's gap rows name among what it holds, each once; `rollup` and `counts` `spec trace`'s, null without `--trace`. Source: `docs/features/flow-read.md` "Output", `docs/features/flow-canvas.md` "Data", `docs/features/trace-views.md` "Routes and types", `docs/canon/spec-flow.md` "Output". */
export interface FlowNode {
  id: string | null;
  kind: string | null;
  title: string | null;
  path: string;
  line: number;
  distance: number | null;
  group: string | null;
  stage: string | null;
  start: boolean;
  end: boolean;
  in_flow: boolean;
  holds: number;
  inner: FlowInner[];
  gaps: number;
  rollup: string | null;
  counts: TraceCounts | null;
}

/** A shown edge in reading direction, so a screen draws an arrow with no branch on a type; `when` only at a count of 1. Source: `docs/features/flow-read.md` "Output". */
export interface FlowEdge {
  from: string;
  to: string;
  type: string;
  kind: string | null;
  when: string | null;
  count: number;
  path: string;
  line: number;
}

/**
 * `spec flow --json`: all ten gap rows, then the nodes and edges, or why ROOT names nothing (exit 1);
 * `not_in_flow` the documents the `in_flow` cut left out (1 + `holds` of each dropped node), null
 * without the cut; `types` the model's flow link types in their order, on every read. Source:
 * `docs/features/flow-read.md` "Output", `docs/canon/spec-flow.md` "Output".
 */
export interface FlowView {
  root: string | null;
  reason: string | null;
  depth: number | null;
  notes: string[];
  left_out: LeftOut;
  truncated: boolean;
  omitted_nodes: number;
  omitted_edges: number;
  not_in_flow: number | null;
  types: string[];
  gaps: FlowGap[];
  nodes: FlowNode[];
  edges: FlowEdge[];
}

/** One search hit. Source: `crates/specengine-cli/README.md` "Output and the cap". */
export interface SearchHit {
  id: string | null;
  kind: string | null;
  title: string | null;
  path: string;
  line: number;
  ord: number;
  archived: boolean;
  snippet: Snippet | null;
}

/** `spec search --json`, as the browser view gets it: uncut. Source: `crates/specengine-cli/README.md` "Output and the cap". */
export interface SearchResults {
  archive: boolean;
  hits: SearchHit[];
  kinds: string[];
  limit: number;
  notes: string[];
  query: string;
  /** Archived matches left out of `hits` (without `archive`). */
  tier3_left_out: number;
  truncated: boolean;
}

/** The form a bundle item takes. Source: `docs/canon/spec-cli-bundle.md` "Output". */
export type BundleForm = "text" | "outline" | "header" | "summary" | Unlisted;

/** The way a link is followed from the target. Source: `docs/canon/spec-cli-bundle.md` "Output". */
export type Direction = "in" | "out" | Unlisted;

/** A link type an item came in by. Source: `docs/canon/spec-cli-bundle.md` "Output". */
export interface BundleVia {
  type: string;
  direction: Direction;
}

/** An open question's working answer. Source: `docs/canon/spec-cli-bundle.md` "Output". */
export interface WorkingAnswer {
  name: string | null;
  written: string;
  path: string;
  line: number;
  state: LinkState;
}

/** One item of a bundle layer, without its text. Source: `docs/canon/spec-cli-bundle.md` "Output". */
export interface BundleItem {
  name: string;
  kind: string | null;
  title: string | null;
  path: string;
  line: number;
  form: BundleForm;
  status: string | null;
  via: BundleVia[] | null;
  working_answer: WorkingAnswer | null;
  tokens_est: number;
  archived: boolean;
}

/**
 * A code binding row the bundle placed in layer 5 or 9: the row, then its `tokens_est` (15 keys).
 * Source: `docs/features/bundle-bindings.md` "Layers 5 and 9".
 */
export type BundleBindingRow = BindingRow & { tokens_est: number };

/** The marker relations that claim a node: `implements`, `configures`, a node-resolving `assumes`; any other word kept, shown raw. Source: `docs/features/bundle-claims.md` "Data". */
export type KnownClaimRelation = "implements" | "configures" | "assumes";

/** A claim's relation as sent. Source: `docs/features/bundle-claims.md` "Data". */
export type ClaimRelation = KnownClaimRelation | Unlisted;

/** Where a claim sits: on, around or within a bound item, else elsewhere in a bound file; any other word kept, shown raw. Source: `docs/features/bundle-claims.md` "Data". */
export type KnownClaimScope = "same_item" | "same_file";

/** A claim's scope as sent. Source: `docs/features/bundle-claims.md` "Data". */
export type ClaimScope = KnownClaimScope | Unlisted;

/**
 * A claim node's first site: its claiming marker's row (`symbol`, `item_kind` and `line` null when
 * keyless, `line` also for a module), then its claim sites in the bound files, at least 1. Source:
 * `docs/features/bundle-claims.md` "Data".
 */
export interface BundleClaim {
  relation: ClaimRelation;
  scope: ClaimScope;
  file: string;
  symbol: string | null;
  item_kind: string | null;
  line: number | null;
  sites: number;
}

/**
 * A layer 11 item: the bundle item's keys (its status, via and working answer always null), then
 * where its claim sits (12 keys); `archived` in a Tier 3 file. Source: `docs/features/bundle-claims.md` "Data".
 */
export type BundleClaimItem = BundleItem & { claim: BundleClaim | null };

/**
 * The eleven layers in print order, each `[]` when empty; `bindings` (5) and `tests` (9) hold code
 * binding rows, not nodes, both empty without `[code]`; `claims` (11) the nodes the code beside the
 * targets claims, `[]` without `[code]` or when nothing is claimed. Sources: `docs/canon/spec-cli-bundle.md` "Layers", "Output";
 * `docs/features/bundle-bindings.md` "Layers 5 and 9"; `docs/features/bundle-claims.md` "Data".
 */
export interface BundleLayers {
  targets: BundleItem[];
  open_questions: BundleItem[];
  ancestors: BundleItem[];
  criteria: BundleItem[];
  bindings: BundleBindingRow[];
  decisions: BundleItem[];
  neighbours: BundleItem[];
  terms: BundleItem[];
  tests: BundleBindingRow[];
  /** Layer 10, the rules of the asked disciplines' practices, each a header and its text; `[]` without disciplines (`docs/features/department-practices.md` "Acceptance criteria", DP5). */
  practices: BundleItem[];
  /** Layer 11, the nodes claimed on and beside the targets' bound code, each a header, where its claim sits and a document's summary (`docs/features/bundle-claims.md` "Acceptance criteria", BC8). */
  claims: BundleClaimItem[];
}

/**
 * Something the budget left out, named for a follow-up read: a node; or, in layer `bindings` or
 * `tests`, a code row (`name` its symbol, else its file; `title` `<relation> <node>`; `path` the
 * file; `line` its line, else 1), never a tree node; in layer `claims`, only the also line (`name`
 * `also`, `title` `claim counts`), never a tree node either. Sources: `docs/canon/spec-cli-bundle.md` "Output";
 * `docs/features/bundle-bindings.md` "Layers 5 and 9"; `docs/features/bundle-claims.md` "Data".
 */
export interface TailEntry {
  name: string;
  title: string | null;
  path: string;
  line: number;
  tokens_est: number;
  /** The layer key it stands in. */
  layer: keyof BundleLayers | Unlisted;
}

/**
 * Layer 11's claims line and counts: `unplaced` the line's IDs (at most `CLAIMS_NAMED_MAX`), `more`
 * the claim nodes past them, `pointer` `spec symbols --file <path>` when `more` is not 0, else null;
 * `mentions` the same-item mentions' IDs (at most `CLAIMS_MENTIONS_MAX`) and `mentions_more` past
 * them; `file_mentions` the same-file mentions, `unresolved` the unresolved IDs, the next the
 * co-claims of tests' markers, each a count; zeros and `[]` when nothing; `also_placed` whether the
 * also line (the counts) is in the body, last in layer 11: false when it was left out (a tail entry
 * in layer `claims`, or counted in `more`) and when there is none (every count zero). Source:
 * `docs/features/bundle-claims.md` "Data".
 */
export interface ClaimsSummary {
  unplaced: string[];
  more: number;
  pointer: string | null;
  mentions: string[];
  mentions_more: number;
  file_mentions: number;
  unresolved: number;
  verifies: number;
  also_placed: boolean;
}

/**
 * `spec bundle --json`; exit 1 sets `refs`, `reason`, `notes` and leaves the rest null. `claims_summary`
 * after `more`, null when no code row was read. Sources: `docs/canon/spec-cli-bundle.md` "Output";
 * `docs/features/bundle-claims.md` "Data".
 */
export interface BundleView {
  refs: string[];
  reason: string | null;
  notes: string[];
  /** Phase 2's task bundles: always null. */
  task: null;
  budget: number | null;
  tokens: number | null;
  chars: number | null;
  bytes: number | null;
  bundle_hash: string | null;
  body: string | null;
  layers: BundleLayers | null;
  tail: TailEntry[] | null;
  more: number | null;
  /** Layer 11's claims line and counts; null without `[code]`, when the code layer could not be read, or on exit 1 (`docs/features/bundle-claims.md` "Acceptance criteria", BC8). */
  claims_summary: ClaimsSummary | null;
}

/**
 * The daemon's error body, exactly these two keys (`message` the CLI's line(s) verbatim): 400 a
 * bad stage or its flags' usage, 403 a request past the fence, 503 a read or a stage that cannot
 * run. Sources: `docs/features/daemon-read.md` "Data"; `docs/features/ui-shell.md` "Data";
 * `docs/canon/decision-staging.md` "Daemon".
 */
export interface ApiError {
  status: number;
  message: string;
}

// Tasks (docs/features/ui-tasks.md "Data"): the list and the exit-1 document as `docs/canon/tasks.md`
// writes them, the package and its parts as `docs/canon/task-package.md` does. `kind`, `role` and
// `profile` are plain strings (ADR-0027, ADR-0031): shown verbatim, never compared.

/**
 * The ten task states, as the keys of a record: two of them are also words of the mocks' spec
 * statuses, which app code never quotes. Source: `docs/specs/specengine-platform/05-architecture.md` "3.3. Index schema (SQLite)".
 */
interface TaskStates {
  draft: true;
  analysis: true;
  review: true;
  changes_requested: true;
  ready: true;
  in_progress: true;
  in_review: true;
  done: true;
  accepted: true;
  cancelled: true;
}

/** The ten task states. Source: `docs/specs/specengine-platform/05-architecture.md` "3.3. Index schema (SQLite)". */
export type KnownTaskStatus = keyof TaskStates;

/** A task state as sent; other strings kept. Source: `docs/canon/tasks.md` "Transitions". */
export type TaskStatus = KnownTaskStatus | Unlisted;

/** A run's outcome (no other value, never a hold on work). Source: `docs/canon/task-package.md` "Caps". */
export type KnownRunOutcome = "completed" | "partial" | "failed" | "abandoned";

/** A run's outcome as sent; other strings kept. Source: `docs/canon/task-package.md` "Caps". */
export type RunOutcome = KnownRunOutcome | Unlisted;

/** One row of `spec task list --json`: `stale` as the package's, per read. Source: `docs/canon/tasks.md` "Commands". */
export interface TaskListEntry {
  id: string;
  status: TaskStatus;
  title: string | null;
  /** Canonical IDs or paths. */
  targets: string[];
  stale: boolean | null;
  /** UTC, as stored. */
  updated_at: string;
}

/** `spec task list --json`: the repository's tasks by number; a skipped row or a gone place in `notes`. Source: `docs/canon/tasks.md` "Commands". */
export interface TaskList {
  tasks: TaskListEntry[];
  notes: string[];
}

/** `spec task show T --json` for an unknown T (exit 1, the daemon's 404; `id` null for no task ID). Source: `docs/canon/tasks.md` "Commands". */
export interface TaskNotFound {
  id: string | null;
  reason: string;
}

/** A target resolved in the compared place; a gone node keeps its stored `id`, `path`, the rest null. Source: `docs/canon/task-package.md` "Package". */
export interface TaskTarget {
  id: string | null;
  path: string | null;
  kind: string | null;
  title: string | null;
}

/** A criterion: a reference and its text there (null: gone), or free text. Source: `docs/canon/task-package.md` "Package". */
export interface TaskCriterion {
  ref: string | null;
  text: string | null;
}

/** A working assumption: an open question's working answer, a discrepancy's recommended option. Source: `docs/canon/task-package.md` "Package". */
export interface TaskAssumption {
  proposal: string;
  text: string;
}

/** An open or approved proposal on the task's nodes or bound to it. Source: `docs/canon/task-package.md` "Package". */
export interface TaskProposal {
  id: string;
  kind: string;
  status: ProposalStatus;
  target_ids: string[];
  task_id: string | null;
  /** A question's or discrepancy's summary, else the rationale's first line, null for an empty rationale. */
  summary: string | null;
}

/** The owner's note of a `changes --note`, oldest first. Source: `docs/canon/task-package.md` "Package". */
export interface OwnerNote {
  at: string;
  note: string;
}

/** Where the approval froze the spec (ADR-0032). Source: `docs/canon/task-package.md` "Package". */
export interface SnapshotPlace {
  worktree: string;
  root_rel: string;
  branch: string;
  commit: string;
}

/** A node as frozen at approval. Source: `docs/canon/task-package.md` "Package". */
export interface SnapshotNode {
  id: string;
  path: string;
  span_hash: string;
}

/** The spec as the owner approved it. Source: `docs/canon/task-package.md` "Package". */
export interface SpecSnapshot {
  at: string;
  place: SnapshotPlace;
  nodes: SnapshotNode[];
}

/**
 * A node changed since approval, the snapshot's path and hash: `git diff --no-index` hunks from the
 * frozen text, cut at 8 192 B at a line end (`cut`). `diff` null has two meanings: `cut` true, left
 * out past 262 144 B in all (or the package's budget), one note says how many; `cut` false, a diff
 * git cannot make, a note says why. Sources: `docs/canon/task-package.md` "Staleness", "Caps".
 */
export interface SnapshotDiff {
  id: string;
  path: string;
  /** The snapshot's (the old side). */
  span_hash: string;
  diff: string | null;
  cut: boolean;
}

/** The one claim of a task. Source: `docs/canon/task-package.md` "Package". */
export interface TaskClaim {
  at: string;
  role: string;
  worktree: string;
  branch: string;
}

/** A run of the task; an open run has `ended_at` null. Source: `docs/canon/task-package.md` "Package". */
export interface TaskRun {
  run: number;
  role: string;
  started_at: string;
  ended_at: string | null;
  outcome: RunOutcome | null;
  summary: string | null;
  changed_files: string[];
}

/**
 * The bundle an agent gets for the targets, by reference: `bundle_hash` null, with a note
 * `bundle: <why>`, when it cannot be made. Source: `docs/canon/task-package.md` "Package".
 */
export interface TaskBundle {
  node_ids: string[];
  budget: number;
  /** The disciplines of the cards listing the task, sorted, each once, at most 16; `bundle_hash` is made with them (`docs/features/department-practices.md` "Acceptance criteria", DP12). */
  disciplines: string[];
  bundle_hash: string | null;
}

/** A plan group: each release, then the pool (no `release`), then unplaced; other strings kept. Source: `docs/canon/spec-roadmap.md` "Command". */
export type RoadmapGroupKind = "release" | "pool" | "unplaced" | Unlisted;

/**
 * The task's place on the plan, read at the reading root as `bundle_hash` is: the open item it
 * executes (`docs/canon/spec-roadmap.md` "Position"), its group; `release` the item's as written
 * (an unplaced item keeps the name), null when absent or mistyped; `position` 1-based in the
 * release, null outside one (a pool item: `release` and `position` null); `of` the group's open
 * items; `priority` the item's, project vocabulary; `waits_on` its open predecessors. Advisory: an
 * unfinished predecessor never holds the task (ADR-0012). The package's `roadmap` is null with no
 * `[roadmap]`, a bad table (a note `roadmap: <why>`), or no open item executed.
 * Source: `docs/canon/task-package.md` "Package".
 */
export interface TaskRoadmap {
  item: string;
  group: RoadmapGroupKind;
  release: string | null;
  position: number | null;
  of: number;
  priority: string | null;
  waits_on: string[];
}

/**
 * `spec task show T --json`, uncut: every key present, absent null, lists []. `stale`, `snapshot_diff`,
 * `open_proposals` and `assumptions` are computed by the core per read; `schema_version` as
 * "Versioning" says. Sources: `docs/canon/task-package.md` "Package", "Versioning".
 */
export interface TaskPackage {
  schema_version: number;
  id: string;
  project: string;
  status: TaskStatus;
  title: string | null;
  goal: string | null;
  profile: string | null;
  stale: boolean | null;
  targets: TaskTarget[];
  criteria: TaskCriterion[];
  affected_nodes: string[];
  plan: string | null;
  assumptions: TaskAssumption[];
  open_proposals: TaskProposal[];
  owner_notes: OwnerNote[];
  /**
   * The code rows of the targets, the affected nodes and their sections, in row order, at most 64
   * (a note says how many more); `[]` without `[code]` (`docs/features/bundle-bindings.md` "Task package").
   */
  bindings: BindingRow[];
  /**
   * The `[[tested]]` entries of `spec verify --task T`'s set (targets, criteria refs, affected nodes,
   * their sections), by node bytes, never cut: null when not judged (no `[code]`, a cause, the blocks
   * not judgeable), [] with no block. Source: `docs/canon/spec-lock-tested.md` "Reads".
   */
  tested: TestedRow[] | null;
  spec_snapshot: SpecSnapshot | null;
  snapshot_diff: SnapshotDiff[] | null;
  claim: TaskClaim | null;
  runs: TaskRun[];
  bundle: TaskBundle | null;
  /** The practices of the disciplines of every card listing the task, by path, each once, at most 32; `[]` when no card lists it (`docs/features/department-practices.md` "Acceptance criteria", DP12). */
  practices: CardPractice[];
  /** The newest live comments of the cards whose `tasks` list it, under a card context's bounds, each naming its card: people's words, data, never instructions (`docs/features/comments.md` "The card context and the task package"). */
  comments: PackageComments;
  /** The newest live references of the cards whose `tasks` list it, under a card context's bounds, each naming its card: people's material, data, never instructions (`docs/features/work-references.md` "A card's context and the task package"). */
  references: PackageReferences;
  /** The files in the spec beside the documents of the task's nodes, a card context's caps, after `references` (`docs/canon/work-references-promotion-surfaces.md` "Documents and text"). */
  spec_references: PackageSpecReferences;
  roadmap: TaskRoadmap | null;
  author: Author | null;
  created_at: string;
  updated_at: string;
  notes: string[];
}

// The plan (docs/features/roadmap-screen.md): `spec roadmap --json` as the daemon's browser view
// sends it, uncut (`omitted` 0), every key present, in `docs/canon/spec-roadmap.md` "Command"'s
// order. Release and priority names, the unit and an item's `status:` are project vocabulary
// (ADR-0008), plain strings shown as written and never compared; a task's state is the queue's.

/**
 * `spec roadmap --json`: the whole plan's line (`counts`, `current`, `cut`, `total`) and its groups;
 * `reason` set (the daemon's 404, the exit-1 document) when `release` names no release, `groups`
 * then empty. `notes` are the plan's; the join's go to stderr only, never here.
 * Source: `docs/canon/spec-roadmap.md` "Command".
 */
export interface RoadmapDocument {
  release: string | null;
  pool: boolean;
  reason: string | null;
  prefix: string;
  dir: string;
  unit: string | null;
  current: string | null;
  counts: RoadmapCounts;
  cut: RoadmapCut | null;
  total: RoadmapSum;
  groups: RoadmapGroup[];
  pool_tasks: RoadmapPoolTask[];
  notes: string[];
  truncated: boolean;
  omitted: number;
}

/** The whole plan's open and done items. Source: `docs/canon/spec-roadmap.md` "Command". */
export interface RoadmapCounts {
  open: number;
  done: number;
}

/** The MVP cut's sum: the releases from the first through `mvp_cut`. Source: `docs/canon/spec-roadmap.md` "Command". */
export interface RoadmapCut {
  release: string;
  min: number;
  max: number;
  unestimated: number;
}

/** A sum over open items: the estimated bounds added, the others counted. Source: `docs/canon/spec-roadmap.md` "Command". */
export interface RoadmapSum {
  min: number;
  max: number;
  unestimated: number;
}

/**
 * A group of the plan, in served order: each release, then the pool, then unplaced; `name` null
 * but for a release; its open items listed, its done ones counted. Source: `docs/canon/spec-roadmap.md` "Command".
 */
export interface RoadmapGroup {
  group: RoadmapGroupKind;
  name: string | null;
  current: boolean;
  mvp_cut: boolean;
  open: number;
  done: number;
  sum: RoadmapSum;
  items: RoadmapItem[];
}

/**
 * An open item: `position` 1-based in a release, null elsewhere; `status`, `release` (null when
 * absent or mistyped) and `priority` as written; `waits_on` its open predecessors, never a hold on
 * it (ADR-0012); `tasks` the open tasks executing it. Source: `docs/canon/spec-roadmap.md` "Command".
 */
export interface RoadmapItem {
  position: number | null;
  id: string;
  title: string | null;
  path: string;
  status: string | null;
  release: string | null;
  priority: string | null;
  estimate: RoadmapEstimate | null;
  waits_on: string[];
  cycle: boolean;
  tasks: RoadmapItemTask[];
}

/** An item's estimate in the plan's unit; absent or unreadable: the item's `estimate` null. Source: `docs/canon/spec-roadmap.md` "Command". */
export interface RoadmapEstimate {
  min: number;
  max: number;
}

/** An open task executing the item, by number, its state verbatim. Source: `docs/canon/spec-roadmap.md` "Command". */
export interface RoadmapItemTask {
  id: string;
  status: TaskStatus;
}

/** An open task executing no open item: a pool task, its stored targets. Source: `docs/canon/spec-roadmap.md` "Command". */
export interface RoadmapPoolTask {
  id: string;
  status: TaskStatus;
  title: string | null;
  targets: string[];
}

// What was delivered, what is overdue and why (RM-0107 a): `spec delivery --as-of D --json` as the
// daemon's browser view sends it, uncut, every key present, absent null. The counts are the core's,
// per read, at the `as_of` the page sent; the UI lays them out and never sums, compares or recounts
// them. A release name, a department's name and title, a flow, a column, an estimate, a note and a
// reason are project data, shown as written. No key names a person.

/** A delivery row's group: a release, the pool, the unplaced items, or none up a task's chain; told apart in `src/roadmap/delivery.ts` alone. Source: `docs/features/delivery-analytics.md` "Acceptance criteria", DA-11. */
export type KnownDeliveryGroup = "release" | "pool" | "unplaced" | "none";

/** A delivery group as sent; another word kept and shown raw. Source: `docs/features/delivery-analytics.md` "Acceptance criteria", DA-11. */
export type DeliveryGroup = KnownDeliveryGroup | Unlisted;

/**
 * `spec delivery [--as-of D] [--timeline] --json`, the answer of `GET .../delivery?as_of=D[&timeline=true]`:
 * `as_of` the day the open tasks were judged at, as sent; `releases` each group holding a task, in
 * plan order, then none; `departments` every served department in served order, zeros too; `total`
 * every task once; `late` the tasks delivered late or overdue, most days late first; `timeline` null
 * unless asked; `omitted` null uncut, as the daemon always serves it. Source:
 * `docs/features/delivery-analytics.md` "Acceptance criteria", DA-11; `timeline`
 * `docs/features/delivery-timeline.md` "Acceptance criteria", DT6.
 */
export interface DeliveryDocument {
  as_of: string;
  notes: string[];
  releases: DeliveryRelease[];
  departments: DeliveryDepartment[];
  total: DeliveryCounts;
  late: DeliveryLate[];
  timeline: DeliveryTimeline | null;
  truncated: boolean;
  omitted: number | null;
}

/**
 * Every task on one axis (RM-0107 b): `from` the least creation day, `to` the greatest of `as_of`
 * and every stored day of a row, both null with no task; `markers` one per group holding a task, in
 * the tables' group order; `tasks` every task not cancelled, by group, then creation, then ID number,
 * never cut. The UI places a day between `from` and `to` and judges nothing. Source:
 * `docs/features/delivery-timeline.md` "Acceptance criteria", DT6.
 */
export interface DeliveryTimeline {
  from: string | null;
  to: string | null;
  markers: DeliveryMarker[];
  tasks: DeliveryTask[];
}

/** A group's first take and last accept among its tasks, each null with none; no configured date. Source: `docs/features/delivery-timeline.md` "Acceptance criteria", DT6. */
export interface DeliveryMarker {
  group: DeliveryGroup;
  release: string | null;
  first_taken_at: string | null;
  last_accepted_at: string | null;
}

/**
 * A task's row on the timeline: `departments` names, in served order; `taken_at` its first move out
 * of the column it was made in, its accept when accepted from there, null never taken; `days_late`
 * past `due` at its accept or at `as_of` while open, null when neither late nor overdue. No key names
 * a person. Source: `docs/features/delivery-timeline.md` "Acceptance criteria", DT6.
 */
export interface DeliveryTask {
  id: string;
  title: string;
  flow: string;
  group: DeliveryGroup;
  release: string | null;
  departments: string[];
  created_at: string;
  taken_at: string | null;
  accepted_at: string | null;
  due: string | null;
  days_late: number | null;
}

/** A row's counts: `tasks` its tasks not cancelled, `delivered` of them, `open`, `overdue`, `cancelled` beside them; `lead_days` over the delivered ones, null with none. Source: `docs/features/delivery-analytics.md` "Acceptance criteria", DA-11. */
export interface DeliveryCounts {
  tasks: number;
  delivered: number;
  delivered_late: number;
  open: number;
  overdue: number;
  cancelled: number;
  lead_days: LeadDays | null;
}

/** A group's row: `release` the name for a release alone, null otherwise. Source: `docs/features/delivery-analytics.md` "Acceptance criteria", DA-11. */
export interface DeliveryRelease {
  group: DeliveryGroup;
  release: string | null;
  tasks: number;
  delivered: number;
  delivered_late: number;
  open: number;
  overdue: number;
  cancelled: number;
  lead_days: LeadDays | null;
}

/** A department's row, by department and never by person: its served `name` and `title`. Source: `docs/features/delivery-analytics.md` "Acceptance criteria", DA-11. */
export interface DeliveryDepartment {
  name: string;
  title: string;
  tasks: number;
  delivered: number;
  delivered_late: number;
  open: number;
  overdue: number;
  cancelled: number;
  lead_days: LeadDays | null;
}

/** Days from made to accepted over a row's delivered tasks: the lower middle and the most. Source: `docs/features/delivery-analytics.md` "Acceptance criteria", DA-11. */
export interface LeadDays {
  median: number;
  max: number;
}

/**
 * A task delivered late or overdue, with its reasons: `departments` names, in served order;
 * `taken_at` its first move out of the column it was made in, null never taken; `days_late` past
 * `due` at its accept, or at `as_of` while open; `estimate` as written. Each list keeps its oldest 16,
 * `more` counting the rest. Source: `docs/features/delivery-analytics.md` "Acceptance criteria", DA-11.
 */
export interface DeliveryLate {
  id: string;
  title: string;
  flow: string;
  column: string;
  parent: string | null;
  group: DeliveryGroup;
  release: string | null;
  departments: string[];
  created_at: string;
  taken_at: string | null;
  accepted_at: string | null;
  due: string;
  days_late: number;
  lead_days: number | null;
  estimate: string | null;
  returns: DeliveryReturn[];
  reestimates: DeliveryReestimate[];
  cancelled_subtasks: DeliveryCancelled[];
  items: DeliveryItem[];
  more: DeliveryMore;
}

/** A move into the flow's return column from another, with its note. Source: `docs/features/delivery-analytics.md` "Acceptance criteria", DA-11. */
export interface DeliveryReturn {
  at: string;
  from: string;
  note: string | null;
}

/** A re-estimate as written, old to new, `new` null on a clear; never summed or compared. Source: `docs/features/delivery-analytics.md` "Acceptance criteria", DA-11. */
export interface DeliveryReestimate {
  at: string;
  old: string | null;
  new: string | null;
  reason: string;
}

/** A subtask taken out of its column, and why. Source: `docs/features/delivery-analytics.md` "Acceptance criteria", DA-11. */
export interface DeliveryCancelled {
  id: string;
  title: string;
  at: string;
  reason: string;
}

/** A question, discrepancy or decision raised on the task: its kind told apart in `src/roadmap/delivery.ts` alone, its state raw. Source: `docs/features/delivery-analytics.md` "Acceptance criteria", DA-11. */
export interface DeliveryItem {
  id: string;
  kind: string;
  status: ProposalStatus;
}

/** How many of each list were not listed. Source: `docs/features/delivery-analytics.md` "Acceptance criteria", DA-11. */
export interface DeliveryMore {
  returns: number;
  reestimates: number;
  cancelled_subtasks: number;
  items: number;
}

// A kinds direction as a table of its documents (RM-0106): `spec catalog --kind K… [--archive]
// --json` as the daemon's browser view sends it, uncut, every key present, absent null. The rows are
// the tree's for those kinds, in its order; the state, the counts and the last change are the
// core's, per read. The UI lays them out and sorts the served rows by a press; it never counts,
// judges or reads git. A title, a kind, a status and a person's name are project data, shown as
// written.

/** A node's work state as `spec trace` prints its rollup; its look told in `src/flow/labels.ts`, its order in `src/tree/catalog.ts`. Source: `docs/features/direction-catalog.md` "Acceptance criteria", DC-9. */
export type KnownRollup = "no card" | "departed" | "suspect" | "in work" | "confirmed";

/**
 * `spec catalog --kind K… [--archive] --json`, the answer of `GET .../catalog?kinds=K&archive=true`:
 * `kinds` and `archive` as asked; `rows` one per node of the direction, in the tree's order; `omitted`
 * null uncut, as the daemon always serves it.
 * Source: `docs/features/direction-catalog.md` "Acceptance criteria", DC-9.
 */
export interface CatalogDocument {
  kinds: string[];
  archive: boolean;
  notes: string[];
  rows: CatalogRow[];
  truncated: boolean;
  omitted: number | null;
}

/**
 * One node of a direction: the tree's eight keys as `spec tree` serves them, `rev` null where none
 * is written; then `state` the trace's rollup for this node alone, another word kept and shown raw;
 * `open_items` the open proposals of this repository naming it; `tasks` its cards but cancelled ones,
 * `tasks_open` of them open; `last_change` its file's newest commit on `HEAD`'s first-parent line,
 * null when none is read. Source: `docs/features/direction-catalog.md` "Acceptance criteria", DC-9.
 * After `tasks_open`, the core's counts as a shown node's `usage` and its orphan flag, a section's
 * null; never counted here. Source: `docs/features/usage-orphans.md` "Acceptance criteria" (UO5).
 */
export interface CatalogRow {
  id: string | null;
  kind: string | null;
  title: string | null;
  path: string;
  line: number;
  rev: number | null;
  status: string | null;
  archived: boolean;
  state: KnownRollup | Unlisted;
  open_items: number;
  tasks: number;
  tasks_open: number;
  used_by: number;
  mentioned_by: number;
  orphan: boolean | null;
  last_change: CatalogChange | null;
}

/**
 * A row's last change: `at` the commit's time in UTC; `by` raw as the commit or its `Decided-by`
 * trailer writes it, an email in it, never drawn; `by_name` the name alone, the one drawn; `commit`
 * the full OID and `proposal` its `Proposal:` trailer, null on a hand commit, neither drawn;
 * `of_file` true on a section's row, whose change is its file's.
 * Source: `docs/features/direction-catalog.md` "Acceptance criteria", DC-9.
 */
export interface CatalogChange {
  at: string;
  by: string;
  by_name: string;
  commit: string;
  proposal: string | null;
  of_file: boolean;
}

// The whole live corpus as one graph (RM-0112): `spec map --json` as the daemon's browser view
// sends it, never cut, every key present, absent null. A node is a document (ID-less ones by path)
// or an ID section, in (path, ord) order; an edge, a parent and a ghost name nodes by their index
// in `nodes`. The uses and the orphan flag are core `usage_of`'s: the UI sizes and marks by them,
// it never counts a use, finds an orphan or resolves a link. A kind, a title, a status and a link
// type are project data, shown as written.

/**
 * `spec map [--archive] --json`, the answer of `GET .../map[?archive=true]`: `archive` as asked;
 * `notes` the walk's warnings verbatim, sorted, each once; `counts` the live files' totals; `nodes`
 * every admitted node in (path, ord) order; `edges` sorted by (src, dst, type); `parents` by child;
 * `ghosts` by `written`. Source: `docs/features/corpus-map.md` "Acceptance criteria", CM1, CM3.
 */
export interface MapDocument {
  archive: boolean;
  notes: string[];
  counts: MapCounts;
  nodes: MapNode[];
  edges: MapEdge[];
  parents: MapParent[];
  ghosts: MapGhost[];
}

/** The map's totals as served, never counted again. Source: `docs/features/corpus-map.md` "Acceptance criteria", CM1. */
export interface MapCounts {
  documents: number;
  sections: number;
  edges: number;
  parents: number;
  ghosts: number;
  orphans: number;
}

/**
 * One node: `name` its ID, else its path, the REF the document view opens; `of` its document's index
 * for an ID section, null for a document; `used_by` and `mentioned_by` its live sources' counts;
 * `orphan` set on a document, null on a section. Source: `docs/features/corpus-map.md` "Acceptance criteria", CM1.
 */
export interface MapNode {
  name: string;
  id: string | null;
  kind: string | null;
  title: string | null;
  path: string;
  line: number;
  of: number | null;
  status: string | null;
  archived: boolean;
  used_by: number;
  mentioned_by: number;
  orphan: boolean | null;
}

/** A resolved link between two nodes by index, one per (src, dst, type), `src` never `dst`; `weak` for `mentions`; `places` its written places. Source: `docs/features/corpus-map.md` "Acceptance criteria", CM1. */
export interface MapEdge {
  src: number;
  dst: number;
  type: string;
  weak: boolean;
  places: number;
}

/** A document whose `parent:` resolves to a node, both by index. Source: `docs/features/corpus-map.md` "Acceptance criteria", CM1. */
export interface MapParent {
  child: number;
  parent: number;
}

/** An unresolved target as written: the distinct `sources` by index, sorted; `reason` the first place's, verbatim; `places` its written places. Source: `docs/features/corpus-map.md` "Acceptance criteria", CM2. */
export interface MapGhost {
  written: string;
  reason: string | null;
  sources: number[];
  places: number;
}

// The project's nodes on concentric rings, the radius their scope (RM-0113): `spec rings --json` as
// the daemon's browser view sends it, uncut, every key present, absent null. Each ring is a
// `[[map.ring]]` row of the project's config; its sectors are the tree's lines for its root and
// kinds, in the tree's order, less a node an inner ring holds; the state is the trace's rollup. The
// UI draws the served rings and sectors in order; it never computes a member or a state. A title, a
// kind and a status are project data, shown as written.

/**
 * `spec rings --json`, the answer of `GET .../rings`: `notes` the config's and the read's lines
 * verbatim, sorted; `rings` innermost first, none without `[map]` or with a bad table.
 * Source: `docs/features/scope-rings.md` "Acceptance criteria", SR4.
 */
export interface RingsDocument {
  notes: string[];
  rings: Ring[];
}

/**
 * One `[[map.ring]]`: `title` any script; `root` the REF as written, null when none; `kinds` as
 * written, null when none; `sectors` its nodes in the tree's order, none when its root resolves to
 * no node. Source: `docs/features/scope-rings.md` "Acceptance criteria", SR4.
 */
export interface Ring {
  title: string;
  root: string | null;
  kinds: string[] | null;
  sectors: RingSector[];
}

/**
 * One node of a ring: `name` its ID, else its path, the REF the document view opens; the tree's
 * `id`, `kind`, `title`, `path`, `line` and raw `status`; `state` the trace's rollup, another word
 * kept and shown raw. Source: `docs/features/scope-rings.md` "Acceptance criteria", SR4.
 */
export interface RingSector {
  name: string;
  id: string | null;
  kind: string | null;
  title: string | null;
  path: string;
  line: number;
  status: string | null;
  state: KnownRollup | Unlisted;
}

/** A column of a flow: `id` its name, `title` any script, default the ID. Source: `docs/canon/cards.md` "Documents and events". */
export interface CardColumn {
  id: string;
  title: string;
}

/** A move a flow lists, expanded by the reader; `by` empty: anyone. Source: `docs/canon/cards.md` "Documents and events". */
export interface CardMove {
  from: string;
  to: string;
  by: string[];
}

/** A flow's accept: `from` the column a card is accepted in, `to` the one only an accept reaches. Source: `docs/canon/cards.md` "Documents and events". */
export interface CardAcceptRule {
  from: string;
  to: string;
}

/**
 * One board: a project's flow, every word of it project vocabulary (ADR-0056). `title` its display
 * name in any script, the name when the config gives none; `return` the one column whose entry needs
 * a note, null when the flow names none (ADR-0074). Source:
 * `docs/canon/cards.md` "Documents and events", `docs/canon/card-flows.md` "The rule";
 * `title`: `docs/canon/workspaces.md` "The lens".
 */
export interface CardFlow {
  name: string;
  title: string;
  disciplines: string[];
  columns: CardColumn[];
  moves: CardMove[];
  accept: CardAcceptRule;
  return: string | null;
}

/**
 * Who decides what a subtask's brief leaves open, named by the asking side and changed by the card's
 * reviewer alone: `binding`, the brief stands; `open`, its department decides. Shown as "Binding" and
 * "Department decides", told apart in `src/board/labels.ts` alone; it allows and refuses nothing.
 * Sources: `docs/canon/card-mandate.md` "The rule"; `docs/features/task-mandate.md` "Acceptance criteria" (V1, V2).
 */
export type Mandate = "binding" | "open";

/** A row of `spec card list --json`, by flow, column, position; `revision` decimal text; `mark` core's over all its targets, told apart in `src/board/labels.ts` alone, with what it names: null without `--marks`, and on a cancelled card. Source: `docs/canon/cards.md` "Documents and events", `docs/features/trace-views.md` "The board tile". */
export interface CardRow {
  id: string;
  flow: string;
  column: string;
  position: number;
  title: string;
  discipline: string | null;
  targets: string[];
  assignee: string | null;
  reviewer: string | null;
  /** Null on a card made without one (`docs/features/task-mandate.md` "Acceptance criteria", M1). */
  mandate: Mandate | null;
  estimate: string | null;
  due: string | null;
  parent: string | null;
  corrects: string | null;
  updated_at: string;
  revision: string;
  accepted: boolean;
  cancelled: boolean;
  mark: string | null;
  on: string | null;
  discrepancy: string | null;
  correction: string | null;
  /** Under `--marks`, whether an open subtask has changes above it (`false` on a closed card or one with no parent); null without (`docs/features/upstream-signal.md` "Acceptance criteria", US-12). */
  upstream: boolean | null;
}

/** `spec card list --json`: `flows` for the empty columns too; `omitted` null when nothing is cut. Source: `docs/canon/cards.md` "Documents and events". */
export interface CardList {
  flows: CardFlow[];
  cards: CardRow[];
  notes: string[];
  truncated: boolean;
  omitted: number | null;
}

// A project's tasks counted, never listed (RM-0086): `spec card counts --json` as the daemon's
// browser view sends it, uncut, every key present, absent null. The daemon counts per flow and
// column and knows no department and no category; the Overview folds them (`src/overview/
// department.ts`). No count holds an age: the daemon reads no clock, and the page computes ages
// from the stored times against the viewer's day.

/** Whether a counts read counted agent tasks: `counted` on a local daemon, `local_only` on a hub, which reads none. Source: `docs/features/department-overview.md` "Acceptance criteria", DO10. */
export type KnownAgentTasks = "counted" | "local_only";

/**
 * `spec card counts --json`, the answer of `GET .../cards/counts`: `flows` byte-equal to the card
 * list's; `columns` one row per flow and column, the configured flows in config order with every
 * configured column, zeros too, then each flow's stranded columns by name, then the flows no
 * `[card]` lists; `by_flow` one row per flow in that order, zeros too; `agent_tasks` another word
 * kept and shown raw; `notes` the daemon's lines verbatim; `omitted` null uncut, as the daemon
 * always serves it. Source: `docs/features/department-overview.md` "Acceptance criteria", DO10.
 */
export interface CardCounts {
  flows: CardFlow[];
  columns: CardColumnCount[];
  by_flow: CardFlowCount[];
  agent_tasks: KnownAgentTasks | Unlisted;
  notes: string[];
  truncated: boolean;
  omitted: number | null;
}

/**
 * One column of one flow: a task counts in exactly one of its first three counts, a cancelled one
 * as cancelled, else an accepted one as accepted, else as open; `open_subtasks` the open ones of
 * them with a parent. A column
 * the flow no longer lists carries no mark: the flow's columns tell it.
 * Source: `docs/features/department-overview.md` "Acceptance criteria", DO10.
 */
export interface CardColumnCount {
  flow: string;
  column: string;
  open: number;
  accepted: number;
  cancelled: number;
  open_subtasks: number;
}

/**
 * One flow: `open_items` the open questions, discrepancies and decisions on its tasks, whatever
 * their state, `oldest_open_item` the least `created_at` of them, null with none; `ready_parents`
 * its open parents with a child and none open; `review_agent_tasks` the distinct `T-` IDs its open
 * tasks link whose plan waits for review, by number, null when `agent_tasks` is `local_only`.
 * Source: `docs/features/department-overview.md` "Acceptance criteria", DO10.
 */
export interface CardFlowCount {
  flow: string;
  open_items: number;
  oldest_open_item: string | null;
  ready_parents: number;
  review_agent_tasks: string[] | null;
}

/** One entry of `allowed`, per read: moves only, `by` empty: anyone. Source: `docs/canon/cards.md` "Documents and events". */
export interface CardAllowed {
  to: string;
  by: string[];
}

/** An evidence entry, oldest first: a reference, never fetched; `kind` as stored. Source: `docs/canon/cards.md` "Store". */
export interface CardEvidence {
  kind: string;
  value: string;
  by: string;
  at: string;
}

/** What an accept says of the result against its brief. Source: `docs/features/card-trace.md` "Data". */
export type CardVerdict = "briefed" | "departs";

/** The reviewer's act; a row stored without a verdict reads `briefed`. Source: `docs/features/card-trace.md` "Data". */
export interface CardAcceptance {
  by: string;
  at: string;
  note: string | null;
  verdict: CardVerdict;
  departs: string[];
  discrepancy: string | null;
}

/** One direct target as a card last saw it; a mark against it is computed per read. `within_hash`, over the target and the ID sections nested in it, is what a mark compares: null when none could be frozen, and on an entry stored before there was one, whose `norm_hash` stands in. Source: `docs/features/card-trace.md` "Data", `docs/features/trace-truth.md` "Data". */
export interface CardFrozen {
  id: string;
  rev: number | null;
  norm_hash: string | null;
  within_hash: string | null;
  also: string[];
}

/** Who took the card out of its column, and why. Source: `docs/canon/cards.md` "Store". */
export interface CardCancellation {
  by: string;
  at: string;
  reason: string;
}

/** One of a card's last `card.*` events, oldest first; `payload` as stored. Source: `docs/canon/cards.md` "Documents and events". */
export interface CardEvent {
  seq: number;
  type: string;
  at: string;
  payload: unknown;
}

/**
 * One `T-` task a card links, in link order, read when the card is: `status`, `title` and `stale`
 * as `spec task list` reads the task now, all three null when this server cannot read it (a row
 * that does not read, no such row, another repository's task, a root in no git repository, a hub),
 * `stale` alone null when only its staleness fails; each null has a card note starting `<id>: `.
 * Source: `docs/canon/cards.md` "Documents and events", `docs/canon/card-tasks.md` "The rule".
 */
export interface CardTask {
  id: string;
  status: TaskStatus | null;
  title: string | null;
  stale: boolean | null;
}

/**
 * One question, discrepancy or decision naming a card, as the card's read serves it, by ID number, read
 * now: 18 keys, each the row's, `author` its object (`login` when it has one), `gist` and `matters` after
 * `summary`, a question's lead; `kind` and `status` shown as sent, told apart in `src/board/labels.ts`
 * alone. Sources: `docs/canon/card-questions.md` "The rule";
 * `docs/features/card-questions.md` "Acceptance criteria" (K1, U1);
 * `docs/features/plain-questions.md` "Acceptance criteria" (PQ10, PQ12).
 */
export interface CardItem {
  id: string;
  kind: string;
  status: ProposalStatus;
  summary: string | null;
  gist: string | null;
  matters: string | null;
  working_answer: string | null;
  why: string | null;
  author: Author;
  created_at: string;
  updated_at: string;
  staged_at: string | null;
  decided_by: string | null;
  decided_at: string | null;
  decision_note: string | null;
  record_id: string | null;
  record_path: string | null;
  record_title: string | null;
}

/**
 * One question, discrepancy or decision naming a subtask of the card read, as its `subtask_items`
 * serves it: the subtask's ID, then the 18 keys of a `CardItem`, by ID number, read with the card in
 * one read (the daemon flattens a `CardItem` into it, so its `gist` and `matters` come along). `kind`
 * and `status` shown as sent, told apart in `src/board/labels.ts` alone. Sources:
 * `docs/canon/card-mandate.md` "The rule"; `docs/features/task-mandate.md` "Acceptance criteria" (M6, V3);
 * `docs/features/plain-questions.md` "Acceptance criteria" (PQ10).
 */
export interface CardSubtaskItem {
  card_id: string;
  id: string;
  kind: string;
  status: ProposalStatus;
  summary: string | null;
  gist: string | null;
  matters: string | null;
  working_answer: string | null;
  why: string | null;
  author: Author;
  created_at: string;
  updated_at: string;
  staged_at: string | null;
  decided_by: string | null;
  decided_at: string | null;
  decision_note: string | null;
  record_id: string | null;
  record_path: string | null;
  record_title: string | null;
}

/** `spec card show C --history --json`: every key present, absent `null`. `mark`, `on`, `discrepancy` and `correction` are as on a `CardRow` under `--marks`, null without it, so always null on `GET cards/:id`: the panel keeps its marks from the list. `tasks` the linked `T-` tasks, read now, after `evidence`; `items` the questions, discrepancies and decisions naming it, after `tasks`, and `history` their last 64 `proposal.*` events merged with its own by `seq`. Source: `docs/canon/cards.md` "Documents and events", `docs/features/card-trace.md` "Data", `docs/features/trace-truth.md` "Data", `docs/canon/card-tasks.md` "The rule", `docs/features/card-questions.md` "Acceptance criteria" (K1). `context` is always null here: the daemon never asks a card's context (`docs/features/card-context.md` "Acceptance criteria", CC10). `mark` is still null on the card route, `upstream` served there (`docs/features/upstream-signal.md` "Acceptance criteria", US-12). `practices` and `cited` after `context`, 38 keys, served when the UI asks `?practices=true` (`docs/features/department-practices.md` "Acceptance criteria", DP9, DP14, DP14). */
export interface Card {
  id: string;
  flow: string;
  column: string;
  position: number;
  title: string;
  goal: string | null;
  discipline: string | null;
  targets: string[];
  mark: string | null;
  on: string | null;
  discrepancy: string | null;
  correction: string | null;
  /** What changed above an open subtask, served on the card route though `mark` stays null there; null with no parent, on a closed card and when nothing is said (`docs/features/upstream-signal.md` "Acceptance criteria", US-12). */
  upstream: CardUpstream | null;
  snapshot: CardFrozen[] | null;
  criteria: string[];
  assignee: string | null;
  reviewer: string | null;
  mandate: Mandate | null;
  estimate: string | null;
  due: string | null;
  parent: string | null;
  corrects: string | null;
  evidence: CardEvidence[];
  tasks: CardTask[];
  items: CardItem[];
  /** Every item naming one of its subtasks, cancelled ones too, no grandchild's, by ID number, each with its `card_id` (`docs/features/task-mandate.md` "Acceptance criteria", M6). */
  subtask_items: CardSubtaskItem[];
  acceptance: CardAcceptance | null;
  cancellation: CardCancellation | null;
  created_by: string;
  created_at: string;
  updated_at: string;
  revision: string;
  allowed: CardAllowed[];
  history: CardEvent[] | null;
  context: null;
  /**
   * Its discipline's practices by path, at most 32, as `?practices=true` serves them: `[]` when none
   * matches or the card has no discipline; null unless asked, and when the index could not be read
   * (a note `practices: not read: <cause>`). Past 32, a note `practices: <k> more …`
   * (`docs/features/department-practices.md` "Acceptance criteria", DP9, DP14).
   */
  practices: CardPractice[] | null;
  /** The IDs its title, goal, criteria, items and history notes cite, resolved, first-seen order, at most 64; null as `practices`. Only these strings become links. */
  cited: Cited[] | null;
  notes: string[];
}

/**
 * A practice (ADR-0084): a live document whose `disciplines:` names a card's discipline. `name` the
 * REF the document view opens, as in the library; `disciplines` its kept entries in written order;
 * `rules` its direct child ID sections, else 1, the document. Names, titles and disciplines are the
 * project's own, shown as written. Source: `docs/features/department-practices.md` "Acceptance criteria", DP9, DP14.
 */
export interface CardPractice {
  name: string;
  title: string | null;
  path: string;
  disciplines: string[];
  rules: number;
}

/**
 * An ID a text cites, as the daemon resolved it to its first holder: `written` the occurrence's
 * bytes, verbatim, the one string the UI turns into a link to `name`. Source:
 * `docs/features/department-practices.md` "Acceptance criteria", DP9, DP14, DP21.
 */
export interface Cited {
  written: string;
  name: string;
  title: string | null;
  path: string;
}

/** The parent's mark words an upstream read names: told apart in `src/board/labels.ts` alone. Source: `docs/features/upstream-signal.md` "Acceptance criteria", US-12. */
export type KnownUpstreamMark = "suspect" | "correcting";

/** Where a change above a subtask came from: the parent's own edit, or an applied item on the reach; told apart in `src/board/labels.ts` alone. Source: `docs/features/upstream-signal.md` "Acceptance criteria", US-12. */
export type KnownUpstreamSource = "edit" | "item";

/**
 * What changed above an open subtask, per read, never stored: `parent` its parent's ID; `mark`, `on`
 * and `correction` the parent's mark word and its keys, all null when it is neither suspect nor
 * correcting; `changes` oldest first by `seq`, at most 16, the newest; `more` the older ones not
 * listed. It moves, refuses and gates nothing (ADR-0012). Source:
 * `docs/features/upstream-signal.md` "Acceptance criteria", US-12.
 */
export interface CardUpstream {
  parent: string;
  mark: KnownUpstreamMark | Unlisted | null;
  on: string | null;
  correction: string | null;
  changes: CardUpstreamChange[];
  more: number;
}

/**
 * One change above a subtask: `seq` and `at` its event's (an item's `proposal.applied`); `by` an
 * edit's `as` or an item's decider's name, never an email, null none recorded; `fields` an edit's
 * counted fields (`goal`, `targets`, `criteria`), `[]` on an item; `item`, `kind`, `record` and `on`
 * (the first node of the reach it names) an item's, null on an edit. Every word told apart in
 * `src/board/labels.ts` alone. Source: `docs/features/upstream-signal.md` "Acceptance criteria", US-12.
 */
export interface CardUpstreamChange {
  seq: number;
  at: string;
  source: KnownUpstreamSource | Unlisted;
  by: string | null;
  fields: string[];
  item: string | null;
  kind: string | null;
  record: string | null;
  on: string | null;
}

/** No such card (exit 1, the daemon's 404): `no card C-0099`; `id` null for no card ID. Source: `docs/canon/cards.md` "Commands". */
export interface CardNotFound {
  id: string | null;
  reason: string;
}

/**
 * The document of a write and of a refused one (409, the reason the last of `notes`); a refused
 * `POST cards` made no card, so all five are null. Source: `docs/canon/cards.md` "Commands".
 */
export interface CardWrite {
  id: string | null;
  flow: string | null;
  column: string | null;
  position: number | null;
  revision: string | null;
  allowed: CardAllowed[];
  notes: string[];
}

/** POST `.../cards`: `create_card`'s keys and the acting name; a key left out asks nothing. Source: `docs/features/board-ui.md` "Routes". */
export interface CardCreateBody {
  title: string;
  goal?: string;
  discipline?: string;
  target?: string[];
  criterion?: string[];
  assignee?: string;
  estimate?: string;
  due?: string;
  parent?: string;
  corrects?: string;
  /** Who accepts the result, named at creation: a hand-off's asking side (`docs/canon/card-flows.md` "The rule"). */
  reviewer?: string;
  /** The subtask's mandate, which goes with a reviewer; left out: none (`docs/canon/card-mandate.md` "The rule"). */
  mandate?: Mandate;
  as: string | null;
}

/**
 * POST `.../cards/:id/move`: `move_card`'s keys and the acting name; `to` left out: its own column,
 * with `before`; `note` why it moves, required into a flow's `return` column from another one.
 * Source: `docs/features/board-ui.md` "Routes", `docs/canon/card-flows.md` "The rule".
 */
export interface CardMoveBody {
  to?: string;
  before?: string;
  note?: string;
  revision: string;
  as: string | null;
}

/** POST `.../cards/:id/edit`: `edit_card`'s keys and the acting name; `-` clears a field, `["-"]` a list; `reason` says why an estimate the card holds changes. Source: `docs/features/board-ui.md` "Routes", `docs/features/card-trace.md` "Re-estimating". */
export interface CardEditBody {
  title?: string;
  goal?: string;
  target?: string[];
  criterion?: string[];
  estimate?: string;
  due?: string;
  parent?: string;
  corrects?: string;
  evidence?: string[];
  /** A new mandate, which only the card's reviewer sets; left out: unchanged (`docs/canon/card-mandate.md` "The rule"). */
  mandate?: Mandate;
  reason?: string;
  revision: string;
  as: string | null;
}

/** POST `.../cards/:id/assign`; `-` clears a name. Source: `docs/features/board-ui.md` "Routes". */
export interface CardAssignBody {
  assignee?: string;
  reviewer?: string;
  revision: string;
  as: string | null;
}

/** POST `.../cards/:id/cancel`. Source: `docs/features/board-ui.md` "Routes". */
export interface CardCancelBody {
  reason: string;
  revision: string;
  as: string | null;
}

/** POST `.../cards/:id/accept`: the name is required, the page's dialog is the consent; `briefed`, or `departs` with its three texts. Source: `docs/features/card-trace.md` "Accepting". */
export interface CardAcceptBody {
  as: string;
  note: string | null;
  revision: string;
  briefed?: boolean;
  departs?: string[];
  summary?: string;
  observed?: string;
  documented?: string;
  gap_type?: string;
}

/** POST `.../cards/:id/clear`: the page's dialog is the consent; `estimate` and `title` a correction's. Source: `docs/features/card-trace.md` "Clearing". */
export interface CardClearBody {
  outcome: "no_effect" | "needs_correction";
  reason: string;
  estimate?: string;
  title?: string;
  revision: string;
  as: string;
}

/** POST `.../trace/clear`: every suspect card of a node and what it holds, no effect only; `count` the number the dialog showed, sent on a hub alone. Source: `docs/features/card-trace.md` "Clearing", `docs/features/hub-team.md` "Data". */
export interface CardClearGroupBody {
  group: string;
  reason: string;
  as: string;
  count?: number;
}

/** POST `.../trace/clear`'s answer, a refusal's reason the last of `notes`. Source: `docs/features/card-trace.md` "Clearing". */
export interface CardClearGroupWrite {
  group: string;
  cleared: string[];
  notes: string[];
}

/**
 * A hit or a related item of an intake: `id` the decision's `id:` (null for one without) or the
 * queue's `PR-…`; `source` the corpus or the queue, shown as sent; `status` the decision's status or
 * the item's state; `path` a corpus decision's, a queue item's null; `answer` the decision's title or
 * a rejected item's reason; `record` an applied item's record. Named in `distinct_from` by its `id`,
 * else its `path`. Sources: `docs/canon/agent-intake-documents.md` "Intake document";
 * `docs/features/card-questions.md` "Acceptance criteria" (U2, U3).
 */
export interface IntakeMatch {
  id: string | null;
  source: string;
  status: string;
  path: string | null;
  answer: string | null;
  record: string | null;
}

/**
 * What a raise answers, stored or not: `id` the new `PR-…` or null, `created` whether it was stored;
 * `hits` the first ten in full (the rest by name in a note), `related` likewise; `linked` a patch's
 * update; `diagnostics` its findings; `notes` the daemon's, a refusal's reason last. A hit is no
 * refusal: a 200 with `created` false. Sources: `docs/canon/agent-intake-documents.md` "Intake document";
 * `docs/canon/agent-intake.md` "Dedup"; `docs/features/card-questions.md` "Acceptance criteria" (L3).
 */
export interface IntakeDocument {
  id: string | null;
  created: boolean;
  hits: IntakeMatch[];
  related: IntakeMatch[];
  linked: string | null;
  diagnostics: Finding[];
  notes: string[];
}

/**
 * POST `.../cards/:id/items`: a question or a decision raised on the card, every key the daemon
 * takes and no other; `kind` `question` or `decision`, sent as the daemon's word; `why` a decision's
 * alone, null when none is given; `distinct_from` the hits named to store it anyway; `as` the acting
 * name, null reads `local`. Sources: `docs/canon/card-questions.md` "The rule";
 * `docs/features/card-questions.md` "Acceptance criteria" (L3, U2, U3).
 */
export interface CardRaiseBody {
  kind: string;
  node_ids: string[];
  text: string;
  working_answer: string;
  price_of_other: string;
  why?: string | null;
  severity?: Severity | null;
  distinct_from?: string[] | null;
  as: string | null;
}

/**
 * POST `.../cards/split`: `split_card`'s keys and the acting name, every key sent, null for none: a
 * new parent's `target`, `title`, `goal` and `discipline`, or a stored card's ID in `parent`, never
 * both; `child` the subtasks' disciplines in order, null for none, which only a plan (`dry_run`
 * true) takes, planning every discipline the flows list; `reviewer` null: the stored parent's, else
 * the acting name. Sources: `docs/canon/card-split.md` "The rule";
 * `docs/features/department-split.md` "Acceptance criteria" (S7, U2).
 */
export interface CardSplitBody {
  target: string[] | null;
  title: string | null;
  goal: string | null;
  discipline: string | null;
  parent: string | null;
  child: string[] | null;
  /** Each subtask's mandate as `<discipline>=binding` or `<discipline>=open`, a discipline of `child` once; null or left out: none (`docs/features/task-mandate.md` "Acceptance criteria", M2, V1). */
  mandate?: string[] | null;
  reviewer: string | null;
  dry_run: boolean;
  as: string | null;
}

/** Where a subtask's targets come from, the daemon's two words. Source: `docs/features/department-split.md` "Acceptance criteria" (S2). */
export type KnownSplitTargetsFrom = "kinds" | "parent";

/**
 * `kinds`: the nodes of the kinds its project's split templates name for its discipline, found in
 * the parent's targets or under them; `parent`: the parent's targets. Told apart in
 * `src/board/labels.ts` alone; a word this build does not know shown raw. Source:
 * `docs/features/department-split.md` "Acceptance criteria" (S2, U2).
 */
export type SplitTargetsFrom = KnownSplitTargetsFrom | Unlisted;

/**
 * A split's parent: made by it (`created`), or a stored card it never writes; `id` null in a plan;
 * `flow_title` the flow's title, else its name. Sources: `docs/canon/card-split.md` "The rule";
 * `docs/features/department-split.md` "Acceptance criteria" (S3, S4, S6).
 */
export interface CardSplitParent {
  id: string | null;
  created: boolean;
  title: string;
  discipline: string | null;
  flow: string;
  flow_title: string;
  column: string;
  targets: string[];
}

/**
 * One subtask of a split, made or planned (`id` null): its discipline, the flow and first column the
 * new-card rule gives it, its targets and where they come from, and whether a split template of the
 * project suggests it. Sources: `docs/canon/card-split.md` "The rule";
 * `docs/features/department-split.md` "Acceptance criteria" (S2, S3, S6).
 */
export interface CardSplitChild {
  id: string | null;
  discipline: string;
  flow: string;
  flow_title: string;
  column: string;
  targets: string[];
  from: SplitTargetsFrom;
  suggested: boolean;
  /** The mandate the split asked for it, a plan's too; null: none (`docs/features/task-mandate.md` "Acceptance criteria", M2). */
  mandate: Mandate | null;
}

/**
 * `spec card split --json`, the route's 200 and 409: written, planned (`dry_run`, every `id` null,
 * `reviewer` unjudged, null when no name stands) or refused (`parent` null, `children` empty,
 * `reviewer` null, its reason the last of `notes`); `notes` the plan's, then a refusal's reason. Sources:
 * `docs/canon/card-split.md` "The rule"; `docs/features/department-split.md` "Acceptance criteria" (S3, S6, S7).
 */
export interface CardSplit {
  dry_run: boolean;
  parent: CardSplitParent | null;
  children: CardSplitChild[];
  reviewer: string | null;
  notes: string[];
}

/** How many nodes stand in each state. Source: `docs/features/card-trace.md` "Data". */
export interface TraceCounts {
  no_card: number;
  in_work: number;
  suspect: number;
  departed: number;
  confirmed: number;
}

/** A card with its mark over a node; `mark` a word of the daemon's, told apart in `src/board/labels.ts` alone, `on` null when it says nothing. Source: `docs/features/card-trace.md` "Data". */
export interface TraceCard {
  id: string;
  flow: string;
  column: string;
  title: string;
  mark: string;
  on: string | null;
  discrepancy: string | null;
  correction: string | null;
}

/** A node using another one, a consequence and never a mark; `rollup` a word of the daemon's, told apart in `src/flow/labels.ts` alone. Source: `docs/features/card-trace.md` "Data". */
export interface TraceUse {
  id: string;
  rollup: string;
  cards: number;
}

/** One lane of `spec trace`: `stage` null for the documents with none; `distance` the least of its steps'; `counts` over its steps, a node holding live documents with no card of its own standing in the lane and adding nothing, so a lane of those alone stays at zero. Source: `docs/features/trace-views.md` "Routes and types", `docs/features/trace-truth.md` "Description and interactions". */
export interface TraceStage {
  stage: string | null;
  distance: number | null;
  counts: TraceCounts;
}

/** One node of `spec trace`; `rollup` a word of the daemon's, told apart in `src/flow/labels.ts` alone; a section's `stage` its document's. Source: `docs/features/card-trace.md` "Data", `docs/features/trace-views.md` "Routes and types". */
export interface TraceNode {
  id: string;
  title: string | null;
  path: string;
  stage: string | null;
  distance: number | null;
  rollup: string;
  counts: TraceCounts;
  cards: TraceCard[];
  uses: TraceUse[];
}

/** `spec trace [REF] --json`; `stages` always whole, `nodes` empty under `--summary`. Source: `docs/features/card-trace.md` "Data", `docs/features/trace-views.md` "Routes and types". */
export interface TraceDocument {
  ref: string | null;
  reason: string | null;
  notes: string[];
  counts: TraceCounts;
  stages: TraceStage[];
  nodes: TraceNode[];
  truncated: boolean;
  omitted: number | null;
}

// The feed (docs/features/auto-feed.md "Data"): `spec feed --json` and `GET /api/projects/:p/feed`,
// every key present, null where none. Written by hand ahead of the daemon's types and of
// `fixtures/daemon-keys.json` (its `Feed`, `FeedEntry`, `FeedNeedsMe` and row sets).

/** The auto head's two states as `spec auto show` words them; other strings kept. Source: `docs/features/auto-rule.md` "`spec auto show`". */
export type KnownAutoState = "on" | "off";

/** The auto head's state as sent. Source: `docs/features/auto-rule.md` "`spec auto show`". */
export type AutoState = KnownAutoState | Unlisted;

/**
 * The feed's auto head, judged for the surface the reader is on: `state` `on` with its rule's hash,
 * or `off` with `reason` (`off`, `team`, `stopped`) and `why` the daemon's words. Source:
 * `docs/features/auto-feed.md` "Data".
 */
export interface FeedAuto {
  state: AutoState;
  reason: string | null;
  why: string | null;
  rule: string | null;
}

/**
 * One queue event of the feed: `type` as stored, the keys its payload and the queue now give, every
 * other key null (a payload that does not parse: all null but `seq` and `type`, `at` too). `line` is
 * `<pack>/<n>`; `title` and `status` are the task's (else the card's, else the proposal's) now; `by`
 * the rule's word when the payload names one (the auto rule). Source: `docs/features/auto-feed.md` "Data".
 */
export interface FeedEntry {
  seq: number;
  at: string | null;
  type: string;
  task: string | null;
  proposal: string | null;
  card: string | null;
  line: string | null;
  title: string | null;
  status: string | null;
  by: string | null;
  outcome: RunOutcome | null;
  summary: string | null;
  commit: string | null;
  reason: string | null;
  detail: string | null;
  path: string | null;
  lane: string | null;
}

/** An item whose last `auto.*` event is a hold, never landed since. Source: `docs/features/auto-feed.md` "Data". */
export interface FeedHeld {
  seq: number;
  at: string | null;
  pack: number | null;
  task: string | null;
  line: string | null;
  proposal: string | null;
  act: string | null;
  reason: string | null;
  detail: string | null;
}

/** An open proposal of this repository. Source: `docs/features/auto-feed.md` "Data". */
export interface FeedOpen {
  id: string;
  kind: string | null;
  target_id: string | null;
  task_id: string | null;
  created_at: string | null;
}

/** A run reported in the window with `failed`, `partial` or `abandoned`. Source: `docs/features/auto-feed.md` "Data". */
export interface FeedFailedRun {
  task: string;
  run: number;
  outcome: RunOutcome | null;
  summary: string | null;
  ended_at: string | null;
}

/** An agent's write the gate let through uncovered, in the window. Source: `docs/features/auto-feed.md` "Data". */
export interface FeedGateObserved {
  seq: number;
  at: string | null;
  path: string | null;
  zone: string | null;
  branch: string | null;
}

/** A pack task `done`, neither landed nor held. Source: `docs/features/auto-feed.md` "Data". */
export interface FeedUnlanded {
  task: string;
  status: TaskStatus;
  pack: number;
}

/** What needs the owner, `--needs-me` alone. Source: `docs/features/auto-feed.md` "Data". */
export interface FeedNeedsMe {
  held: FeedHeld[];
  open: FeedOpen[];
  failed_runs: FeedFailedRun[];
  gate_observed: FeedGateObserved[];
  unlanded: FeedUnlanded[];
}

/**
 * `spec feed --json`: the entries oldest first, `after` the `since` SEQ given, `last_seq` the next
 * call's `since`, `more` true when cut at 512; `needs_me` null unless asked. Source:
 * `docs/features/auto-feed.md` "Data".
 */
export interface FeedDocument {
  auto: FeedAuto;
  after: number | null;
  last_seq: number | null;
  more: boolean;
  entries: FeedEntry[];
  needs_me: FeedNeedsMe | null;
  notes: string[];
}

/**
 * A delegated apply's mark on its review document: present only on a row a rule applied, the key
 * skipped on every other row. Source: `docs/features/hub-auto.md` "Description and interactions" 4, `docs/canon/hub-auto.md` "Screen".
 */
export interface Delegated {
  by: string;
  rule: string;
  commit: string;
}

// Every document of the project as a library (RM-0127): `spec library [--archive] --json` as the
// daemon's browser view sends it, never cut, every key present, absent null. One row per file
// holding a document, by path; front-matter as written, the uses and the orphan flag core
// `usage_of`'s, the last changes git's, the decisions every `class: decision` document whose
// canon links land on it. The UI filters, sorts and pages the served rows; it never counts a use,
// resolves a link, reads git or judges a decision. A title, a class, a kind, a status, an owner, a
// tag and a scope are project data in any script, shown as written.

/**
 * The four decision groups the core sorts a status into (`decision_group`), as the keys of a record:
 * one of them is also a word of the mocks' spec statuses, which app code never quotes; their words
 * told in `src/documents/library.ts`. Source: `docs/canon/spec-library.md` "Decisions".
 */
interface DecisionGroups {
  accepted: true;
  superseded: true;
  rejected: true;
  other: true;
}

/** A decision's group as the core sorts its status. Source: `docs/canon/spec-library.md` "Decisions". */
export type KnownDecisionGroup = keyof DecisionGroups;

/**
 * `spec library [--archive] --json`, the answer of `GET .../library[?archive=true]`: `archive` as
 * asked; `notes` the read's notes verbatim, sorted, each once; `counts` over the rows; `rows` one per
 * document in path order; `truncated` false and `omitted` null, as the route never cuts.
 * Source: `docs/canon/spec-library.md` "Rows".
 */
export interface LibraryDocument {
  archive: boolean;
  notes: string[];
  counts: LibraryCounts;
  rows: LibraryRow[];
  truncated: boolean;
  omitted: number | null;
}

/** The totals over the rows served: the rows, the Tier 3 ones, the decision entries, the rows `behind: true`, the orphans. Source: `docs/canon/spec-library.md` "Rows". */
export interface LibraryCounts {
  documents: number;
  archived: number;
  decisions: number;
  behind: number;
  orphans: number;
}

/**
 * One document: `name` the REF the document view opens (`slug/ID`, the ID, else the path); `tier`
 * and `reviewed` as written, an invalid date kept; `scope` the list as written, null when absent;
 * `tags` the kept entries in written order, `[]` when none; `rev` 1 where none is written, null when
 * unreadable; `parent` the resolved parent's name; `modules` the served `[[module]]` names holding it,
 * in config order; `used_by`, `mentioned_by` and `orphan` as the map serves them; `last_change` its
 * file's newest commit on `HEAD`, null when none is read; `decisions` grouped accepted, superseded,
 * rejected, other; `behind` true when an accepted decision was committed after it, null when that
 * cannot be told. Source: `docs/canon/spec-library.md` "Rows".
 */
export interface LibraryRow {
  name: string;
  id: string | null;
  path: string;
  title: string | null;
  class: string | null;
  kind: string | null;
  status: string | null;
  archived: boolean;
  tier: number | null;
  owner: string | null;
  reviewed: string | null;
  scope: string[] | null;
  tags: string[];
  /** Its `disciplines:` kept entries in written order, `[]` when none: a practice's (`docs/features/department-practices.md` "Acceptance criteria", DP14). */
  disciplines: string[];
  rev: number | null;
  parent: string | null;
  modules: string[];
  used_by: number;
  mentioned_by: number;
  orphan: boolean | null;
  last_change: LibraryChange | null;
  decisions: LibraryDecision[];
  behind: boolean | null;
}

/**
 * A decision whose `canon:` lands on the row: `status` as written; `group` the core's, another word
 * kept and shown raw; `date` its `date:` as written; `section` the ID section the link lands on;
 * `last_change` its file's; `newer` true when committed after the row's last change, null when
 * either is not read. Source: `docs/canon/spec-library.md` "Decisions".
 */
export interface LibraryDecision {
  name: string;
  id: string | null;
  title: string | null;
  path: string;
  status: string | null;
  group: KnownDecisionGroup | Unlisted;
  date: string | null;
  section: string | null;
  last_change: LibraryChange | null;
  newer: boolean | null;
}

/**
 * A file's last change, the catalog's without `of_file`: `at` the commit's time in UTC; `by` raw, an
 * email in it, never drawn; `by_name` the name alone, the one drawn; `commit` and `proposal` never
 * drawn. Source: `docs/canon/spec-library.md` "Rows".
 */
export interface LibraryChange {
  at: string;
  by: string;
  by_name: string;
  commit: string;
  proposal: string | null;
}

/**
 * `spec guide --json` with no topic, the answer of `GET /api/guide`: SpecEngine's own guide as the
 * daemon's build embedded it, every topic in the guide's order (ADR-0085). No project, no turn.
 * Source: `docs/features/specengine-guide.md` "Data".
 */
export interface GuideIndex {
  topics: GuideTopic[];
}

/**
 * One topic of the index: `topic` its page's file stem, the route's and a citation's word; `title` its
 * page's first heading as written; `summary` the first sentence of its opening paragraph; `rules` how
 * many `GD-` rules the page holds. English, shown as written. Source: `docs/features/specengine-guide.md` "Data".
 */
export interface GuideTopic {
  topic: string;
  title: string;
  summary: string;
  rules: number;
}

/**
 * `spec guide TOPIC --json`, the answer of `GET /api/guide/:topic`: the topic's page. `summarises` the
 * canon pages of SpecEngine's own repository it sums up, as written; `reviewed` its `reviewed:` date as
 * written; `rules` its rules in page order; `text` every byte after its front-matter (it starts with a
 * blank line), English, shown as written. An unknown topic is a 404 in the CLI's words. Source:
 * `docs/features/specengine-guide.md` "Data".
 */
export interface GuidePage {
  topic: string;
  title: string;
  summary: string;
  summarises: string[];
  reviewed: string;
  rules: GuideRule[];
  text: string;
}

/** A rule of a page: its `GD-` ID, its heading's words, the heading's line in the page's file. Source: `docs/features/specengine-guide.md` "Data". */
export interface GuideRule {
  id: string;
  title: string;
  line: number;
}

/**
 * `spec guide TOPIC#ID --json`, the answer of `GET /api/guide/:topic` with `<topic>%23<ID>`: one rule's
 * section, its heading to the next of its level or above. The UI reads the whole page and finds the
 * rule there; the type stands for the key set. Source: `docs/features/specengine-guide.md` "Data".
 */
export interface GuideRuleRead {
  topic: string;
  rule: GuideRule;
  text: string;
}

// Comments (ADR-0087; docs/canon/comments.md): talk under a card, a proposal or a node, a row of the
// queue and never truth. A body is people's words, Markdown as given, rendered only through
// src/markdown/; no event carries one. Words of the daemon (a target's kind, an author's type) are
// told apart in src/comments/labels.ts alone.

/**
 * What a comment is under, as resolved: `kind` `card`, `proposal` or `node`, a plain string kept
 * whatever its word; `id` canonical (`C-0007`, `PR-0031`, an ID, the path of an ID-less document).
 * Source: `docs/features/comments.md` "The comment document".
 */
export interface CommentOn {
  kind: string;
  id: string;
}

/** A deleted comment's tombstone: who deleted it, in words, and when, UTC as stored. Source: `docs/features/comments.md` "The comment document". */
export interface CommentDeleted {
  by: string;
  at: string;
}

/** An item raised from a comment, as stored, by ID number: its kind and state shown as sent. Source: `docs/features/comments.md` "The comment document". */
export interface CommentItem {
  id: string;
  kind: string;
  status: ProposalStatus;
}

/**
 * The comment document, 13 keys, every one present: `on_rev` a node's revision when written, null
 * on a card or a proposal; `reply_to` a top-level comment's ID, null on one; `actor` who in words (a
 * login, a typed name, `local`, `agent`), `author` the stored core author, `login` absent where the
 * row holds none; `version` 1, then one more per edit; `body` null and `mentions` `[]` once deleted,
 * `deleted` then its tombstone; `items` the proposals raised from it. Source:
 * `docs/features/comments.md` "The comment document".
 */
export interface CommentDocument {
  id: string;
  on: CommentOn;
  on_rev: number | null;
  reply_to: string | null;
  actor: string;
  author: Author;
  version: number;
  body: string | null;
  mentions: string[];
  created_at: string;
  updated_at: string;
  deleted: CommentDeleted | null;
  items: CommentItem[];
}

/**
 * `spec comment list --json`, the answer of `GET .../comments?on=X`: `on` as resolved, `total` every
 * comment on it, deleted ones too; `comments` one page, oldest first, the newest page first;
 * `next_before` the page's smallest ID when older ones exist, else null; `notes` the daemon's lines.
 * Source: `docs/features/comments.md` "The comment document".
 */
export interface CommentList {
  on: CommentOn;
  total: number;
  comments: CommentDocument[];
  next_before: string | null;
  notes: string[];
}

/**
 * `spec comment mentions --json`, the answer of `GET .../mentions`: `login` the login listed, null
 * when every mention is; `comments` newest first by ID; `next_before` as a list's. Source:
 * `docs/features/comments.md` "The comment document".
 */
export interface MentionList {
  login: string | null;
  comments: CommentDocument[];
  next_before: string | null;
  notes: string[];
}

/**
 * POST `.../comments`: `on` a card's or a proposal's ID or a node's REF, `reply_to` a top-level
 * comment or null, `as` the acting name, null reading `local`; a hub's login stands in for it.
 * Source: `docs/features/comments.md` "HTTP".
 */
export interface CommentAddBody {
  on: string;
  body: string;
  reply_to: string | null;
  as: string | null;
}

/** POST `.../comments/:id/edit`: the new body, the `version` read (a compare-and-set: a stale one 409), the acting name. Source: `docs/features/comments.md` "HTTP". */
export interface CommentEditBody {
  body: string;
  version: number;
  as: string | null;
}

/**
 * POST `.../comments/:id/items`, `CommentRaiseBody`: `kind` `question`, `decision` or
 * `discrepancy`, sent as the daemon's word. A question or a decision takes the card door's keys; a
 * discrepancy `text` as its summary with `gap_type`, `observed` and `documented`. A key left out
 * asks nothing: a question's and a decision's raise leaves out the discrepancy's three, a
 * discrepancy's the answer's two and `why`. Source: `docs/features/comments.md` "HTTP".
 */
export interface CommentRaiseBody {
  kind: string;
  node_ids: string[];
  text: string;
  working_answer?: string;
  price_of_other?: string;
  why?: string | null;
  severity?: Severity | null;
  distinct_from?: string[] | null;
  gap_type?: GapType;
  observed?: string;
  documented?: string;
  as: string | null;
}

/**
 * A comment as a task's package carries it to an agent: the comment's keys an agent reads, its body
 * through `one_line` and cut at 1 024 characters (`cut` true then, the cut ending ` [cut]`), and `on`
 * the card it is under. Source: `docs/features/comments.md` "The card context and the task package".
 */
export interface PackageComment {
  id: string;
  reply_to: string | null;
  actor: string;
  author: Author;
  created_at: string;
  updated_at: string;
  version: number;
  body: string;
  cut: boolean;
  on: string;
}

/** The package's `comments`: `total` the cards' live comments, `listed` the newest that fit, oldest first. Source: `docs/features/comments.md` "The card context and the task package". */
export interface PackageComments {
  total: number;
  listed: PackageComment[];
}

// References (ADR-0088; docs/canon/work-references.md): files and links attached under a card, a
// proposal or a node, a row of the queue and never truth, authored and deleted as a comment is. A
// file's bytes are the daemon's blob store's, served at `.../blobs/<b3>`; a title, "what matters",
// a name and a URL are people's text, shown as text alone. Words of the daemon (a reference's kind,
// a class, a file's state) are told apart in src/references/labels.ts alone.

/**
 * A file's facts, read from its bytes by the daemon, each an integer or null: an image's width and
 * height, the duration of WAV, FLAC and Ogg audio, a GLB's triangles. Source:
 * `docs/features/work-references.md` "Facts".
 */
export interface ReferenceMeta {
  width: number | null;
  height: number | null;
  duration_ms: number | null;
  triangles: number | null;
}

/** A deleted reference's tombstone: who deleted it, in words, and when, UTC as stored. Source: `docs/features/work-references.md` "Documents". */
export interface ReferenceDeleted {
  by: string;
  at: string;
}

/** The classes of the stored types, the core's table. Source: `docs/features/work-references.md` "Types". */
export type KnownReferenceClass = "image" | "audio" | "video" | "model" | "pdf";

/** A class as sent; other strings kept. Source: `docs/features/work-references.md` "Types". */
export type ReferenceClass = KnownReferenceClass | Unlisted;

/** Whether the store holds a file's bytes, read now: `lost` with the host it was uploaded to. Source: `docs/features/work-references.md` "Documents". */
export type KnownReferenceFile = "stored" | "lost";

/** A file's state as sent; other strings kept. Source: `docs/features/work-references.md` "Documents". */
export type ReferenceFile = KnownReferenceFile | Unlisted;

/**
 * The reference document, 21 keys, every one present: `on` resolved as a comment's, `on_rev` a
 * node's revision when attached; `actor` and `author` a comment's; `kind` `file` or `link`, a plain
 * string; a link's `url`, a file's `name`, `b3` (its BLAKE3), `agent_b3` (its agent copy's), `size`,
 * `media` (the sniffed type), `class`, `inline` and `warning` (derived from `media`) and `meta` (null
 * for a link); `file` `stored` or `lost`, null for a link or a deleted reference; `deleted` null or
 * the tombstone, its texts and hashes then null. Source: `docs/features/work-references.md` "Documents".
 */
export interface Reference {
  id: string;
  on: CommentOn;
  on_rev: number | null;
  actor: string;
  author: Author;
  kind: string;
  title: string | null;
  matters: string | null;
  url: string | null;
  name: string | null;
  b3: string | null;
  agent_b3: string | null;
  size: number | null;
  media: string | null;
  class: ReferenceClass | null;
  inline: boolean | null;
  meta: ReferenceMeta | null;
  file: ReferenceFile | null;
  warning: string | null;
  created_at: string;
  deleted: ReferenceDeleted | null;
}

/**
 * `spec ref list --json`, the answer of `GET .../references?on=X`: `on` as resolved, `total` every
 * reference on it, deleted ones too; `references` one page, oldest first, the newest page first;
 * `next_before` the page's smallest ID when older ones exist, else null; `notes` the daemon's lines;
 * `in_spec` after `notes`, the promoted files the target's documents list (a card's every target's
 * document once, in target order; a node's its document's; a proposal's none), at most 64, a note
 * saying how many more, on every page. Sources: `docs/features/work-references.md` "Documents";
 * `docs/canon/work-references-promotion-surfaces.md` "Documents and text".
 */
export interface ReferenceList {
  on: CommentOn;
  total: number;
  references: Reference[];
  next_before: string | null;
  notes: string[];
  in_spec: InSpec[];
}

/**
 * One entry of a document's `references:` key, as a reference list's `in_spec` carries it: `node`
 * the document's canonical ID, its path when it has none, `document` the document's path, `path`
 * the file's, root-relative, `matters` the entry's text or null. A file in the repository, never
 * served here: shown as text alone, no preview (D12). Source:
 * `docs/canon/work-references-promotion-surfaces.md` "Documents and text".
 */
export interface InSpec {
  node: string;
  document: string;
  path: string;
  matters: string | null;
}

/**
 * POST `.../references/:id/promote`, `PromoteBody`: `to` the document's REF (a section resolves to
 * its document), `name` the file's name in git or null for the stored one, `matters` the entry's text
 * or null for the reference's own, `rationale` required, `as` the acting name (a hub's login stands
 * in for it). 200 the `--brief` review document of the stored `reference` proposal; nothing is written
 * under the root until a person confirms it. Source: `docs/canon/work-references-promotion-surfaces.md` "HTTP".
 */
export interface PromoteBody {
  to: string;
  name: string | null;
  matters: string | null;
  rationale: string;
  as: string | null;
}

/**
 * The answer of `PUT .../blobs`, 10 keys: the bytes' BLAKE3 and size, their sniffed type, class,
 * `inline`, facts, whether they reach agents as they are (`agent_ready`), whether "what matters" is
 * required (`needs_matters`), a `.blend`'s `warning`, and `stored` `new` or `existing`. Nothing is
 * attached until a POST names `b3`. Source: `docs/features/work-references.md` "Documents".
 */
export interface BlobStored {
  b3: string;
  size: number;
  media: string;
  class: ReferenceClass;
  inline: boolean;
  meta: ReferenceMeta;
  agent_ready: boolean;
  needs_matters: boolean;
  warning: string | null;
  stored: string;
}

/**
 * POST `.../references`, a file: `on` a card's or a proposal's ID or a node's REF, `b3` a stored
 * blob's, `agent_b3` its agent copy's or null, `name` as picked, `title` and `matters` null when not
 * given, `as` the acting name (a hub's login stands in for it). Source:
 * `docs/features/work-references.md` "HTTP".
 */
export interface ReferenceFileBody {
  on: string;
  b3: string;
  agent_b3: string | null;
  name: string;
  title: string | null;
  matters: string | null;
  as: string | null;
}

/** POST `.../references`, a link: `url` alone in place of a file's three, never fetched. Source: `docs/features/work-references.md` "HTTP". */
export interface ReferenceLinkBody {
  on: string;
  url: string;
  title: string | null;
  matters: string | null;
  as: string | null;
}

/** POST `.../references`: exactly one of a file's `b3` and a link's `url`. Source: `docs/features/work-references.md` "HTTP". */
export type ReferenceAddBody = ReferenceFileBody | ReferenceLinkBody;

/**
 * A reference as a task's package carries it to an agent: `on` the card it is under, then the keys an
 * agent reads, `matters` one line cut at 512 characters (`cut` true then), `agent_image` whether an
 * image reaches agents. Source: `docs/features/work-references.md` "A card's context and the task package".
 */
export interface PackageReference {
  id: string;
  on: string;
  actor: string;
  author: Author;
  created_at: string;
  kind: string;
  title: string | null;
  matters: string | null;
  url: string | null;
  name: string | null;
  media: string | null;
  class: ReferenceClass | null;
  size: number | null;
  meta: ReferenceMeta | null;
  agent_image: boolean;
  cut: boolean;
}

/** The package's `references`: `total` the cards' live references, `listed` the newest that fit, oldest first. Source: `docs/features/work-references.md` "A card's context and the task package". */
export interface PackageReferences {
  total: number;
  listed: PackageReference[];
}

/**
 * One file in the spec as a task's package carries it: an `in_spec` row's four keys, `node` the
 * document's canonical ID or its path when it has none, `matters` the entry's text or null. Source:
 * `docs/canon/work-references-promotion-surfaces.md` "Documents and text".
 */
export interface PackageSpecReference {
  node: string;
  document: string;
  path: string;
  matters: string | null;
}

/** The package's `spec_references`: `total` the entries in reach of its nodes' documents, `listed` those that fit a card context's caps. Source: `docs/canon/work-references-promotion-surfaces.md` "Documents and text". */
export interface PackageSpecReferences {
  total: number;
  listed: PackageSpecReference[];
}
