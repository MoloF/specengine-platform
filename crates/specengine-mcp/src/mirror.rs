//! The JSON Schemas of the read tools (task spec `mcp-read`, "Data"), of
//! the queue tools (`docs/canon/agent-intake.md` "Review document",
//! "Intake document", "Tools": the review and intake documents; the closed
//! objects of `report_discrepancy`'s input) and of the task tools
//! (`docs/canon/task-package.md` "Package", "MCP": the package, the task
//! commands' document), of `get_roadmap` (`docs/canon/spec-roadmap.md`
//! "Command": `spec roadmap`'s document) and of the code tools
//! (`docs/canon/mcp-code.md` "Mirrors": `spec symbols`, `spec refs`,
//! `spec unmapped`; a symbol target's `roles`, each key a free string or
//! integer, never an enum of the code layer's words; `spec verify --node`,
//! `check_binding`'s: `docs/features/check-binding.md` "Data"), and of
//! `get_impact` (`spec impact`'s document: `docs/features/impact.md`
//! "Data", `docs/features/impact-since.md` "Output"; graph's node object,
//! the read rows' [`BindingRowShape`]), and of `get_flow` (`spec flow`'s
//! document: `docs/features/flow-read.md` "Output": a gap's `code` and
//! `state` and an edge's `kind` closed, link types and node kinds free), and
//! of the card tools (`docs/features/card-store.md` "Documents and events":
//! flows, columns, disciplines and names free, a history event's `payload`
//! any object), and of `get_trace` (`spec trace`'s document:
//! `docs/features/card-trace.md` "Data": a state and a mark closed, IDs, names
//! and titles free), and of the collision tools (task spec
//! `collision-pass` CP8: `spec collisions`' document and the mark's; a
//! verdict closed, `mark_pairs`' items closed, kinds and names free).
//!
//! Input schemas come from the argument types; output schemas from mirror
//! types of the CLI's `--json` documents (CLI README; the canons
//! `spec-cli-graph.md`, `spec-cli-bundle.md`). The CLI must not depend on
//! rmcp or schemars, so its JSON views cannot derive `JsonSchema`: these
//! types repeat their keys, schema only: nothing is ever built from them,
//! `structuredContent` is the CLI's own document. Every key is `required`
//! (absent = `null`); every subschema is inlined (no `$ref`).

// The mirror types are never built or read: only their schemas are used.
#![allow(dead_code)]

use std::borrow::Cow;
use std::sync::Arc;

use rmcp::model::JsonObject;
use rmcp::schemars::generate::SchemaSettings;
use rmcp::schemars::{self, JsonSchema, Schema, SchemaGenerator};
use serde_json::Value;

/// The input schema of `T`: a flat object, subschemas inlined, without the
/// root `title` and `description` (the type's name and doc).
pub(crate) fn input_schema<T: JsonSchema>() -> Arc<JsonObject> {
    Arc::new(generate::<T>())
}

/// The output schema of the mirror type `T`: as [`input_schema`], and every
/// object's properties all `required`.
pub(crate) fn output_schema<T: JsonSchema>() -> Arc<JsonObject> {
    let mut schema = Value::Object(generate::<T>());
    require_all(&mut schema);
    match schema {
        Value::Object(object) => Arc::new(object),
        _ => Arc::new(JsonObject::new()),
    }
}

/// `T`'s JSON Schema 2020-12 with every subschema inlined.
fn generate<T: JsonSchema>() -> JsonObject {
    let settings = SchemaSettings::draft2020_12().with(|settings| {
        settings.inline_subschemas = true;
    });
    let schema = settings.into_generator().into_root_schema_for::<T>();
    let mut object = match Value::from(schema) {
        Value::Object(object) => object,
        // A boolean schema: never for a struct.
        _ => {
            let mut object = JsonObject::new();
            object.insert("type".to_owned(), Value::String("object".to_owned()));
            object
        }
    };
    object.remove("title");
    object.remove("description");
    object
}

/// Every object schema with `properties` lists them all in `required`.
fn require_all(schema: &mut Value) {
    match schema {
        Value::Object(object) => {
            if let Some(Value::Object(properties)) = object.get("properties") {
                let names: Vec<Value> = properties
                    .keys()
                    .map(|name| Value::String(name.clone()))
                    .collect();
                object.insert("required".to_owned(), Value::Array(names));
            }
            for value in object.values_mut() {
                require_all(value);
            }
        }
        Value::Array(items) => {
            for item in items {
                require_all(item);
            }
        }
        _ => {}
    }
}

/// `"type": "null"`: a key the CLI always writes as `null` (`bundle`'s
/// Phase 2 `task`; `spec verify --node`'s `base`, `task`, `delta.symbols`,
/// `delta.tests_reaching`; `spec impact`'s `delta.renamed`).
pub(crate) struct AlwaysNull;

impl JsonSchema for AlwaysNull {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("AlwaysNull")
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        let mut object = JsonObject::new();
        object.insert("type".to_owned(), Value::String("null".to_owned()));
        Schema::from(object)
    }
}

// ------------------------------------------------------------------ shared

/// `left_out`: nodes or links of generated and Tier 3 files left out.
#[derive(JsonSchema)]
pub(crate) struct LeftOut {
    pub generated: usize,
    pub tier3: usize,
}

/// Where a link is written.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum LinkOrigin {
    Frontmatter,
    Inline,
}

/// What a link's target resolved to.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum LinkState {
    Resolved,
    Dangling,
    Skipped,
    Unchecked,
}

/// Which way a link is followed.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum Direction {
    Out,
    In,
}

// -------------------------------------------------------------------- show

/// `spec show --json`.
#[derive(JsonSchema)]
pub(crate) struct ShowDocument {
    /// The REF as given.
    #[schemars(rename = "ref")]
    pub reference: String,
    /// Why nothing was found (the result is then an error); `null` otherwise.
    pub reason: Option<String>,
    pub notes: Vec<String>,
    pub nodes: Vec<ShowNode>,
}

#[derive(JsonSchema)]
pub(crate) struct ShowNode {
    pub id: Option<String>,
    pub kind: Option<String>,
    pub title: Option<String>,
    pub path: String,
    pub line: usize,
    pub end_line: usize,
    pub status: Option<String>,
    pub rev: Option<u32>,
    pub tokens_est: u32,
    pub archived: bool,
    pub utf8: bool,
    /// A cut node: only the sections whose heading line its `text` holds.
    pub sections: Vec<String>,
    /// `b3:` and the BLAKE3 of the node's meaning (its own text normalised
    /// and, for a document, its declared links; `specengine-norm/v1`);
    /// `null` when it cannot be computed. Never a proposal's base.
    pub norm_hash: Option<String>,
    /// `b3:` and the BLAKE3 of the node's whole span bytes, even when
    /// `text` is cut: the base hash a proposal names.
    pub span_hash: String,
    pub text: String,
    pub truncated: bool,
    pub omitted: Option<ShowOmitted>,
    /// The nodes it is listed under, top first; `[]` for a root.
    pub ancestors: Vec<ShowAncestor>,
    /// `null` without `with: ["links"]`.
    pub links: Option<ShowLinks>,
    /// `null` without `with: ["bindings"]`, without a `[code]` table, or
    /// when the code layer could not be read (a note says why).
    pub bindings: Option<ShowBindings>,
    /// `null` without `with: ["history"]`, or when the node's history
    /// could not be read (a note says why).
    pub history: Option<ShowHistory>,
}

/// A node a shown node is listed under: a section's enclosing node, a
/// document's `parent:`.
#[derive(JsonSchema)]
pub(crate) struct ShowAncestor {
    pub id: Option<String>,
    pub kind: Option<String>,
    pub title: Option<String>,
    /// Its file.
    pub path: String,
}

/// A node's code bindings and its sections', in verify's row order: those
/// printed, and the rows the cut left out; the `[[tested]]` blocks of the
/// node and its sections printed.
#[derive(JsonSchema)]
pub(crate) struct ShowBindings {
    pub rows: Vec<BindingRowShape>,
    pub omitted: usize,
    /// Each `[[tested]]` block of the node and its sections, by node, as
    /// `spec verify` judges it now; never a verdict or an exit. `null`
    /// when the rows were not judged or the blocks could not be (a note
    /// says why).
    pub tested: Option<Vec<VerifyTested>>,
}

/// A node's changes, newest first (task spec `node-history`): those
/// printed, whether more existed or the scan stopped short, and the
/// entries the cut left out.
#[derive(JsonSchema)]
pub(crate) struct ShowHistory {
    pub entries: Vec<ShowHistoryEntry>,
    pub truncated: bool,
    pub omitted: usize,
}

/// One change of a node: a commit that changed its text, a card accepted
/// on it, an item decided on it; the same keys for the three.
#[derive(JsonSchema)]
pub(crate) struct ShowHistoryEntry {
    pub source: HistorySource,
    /// UTC, `YYYY-MM-DDTHH:MM:SSZ`: a commit's committer time, a card's
    /// accept, an item's decision.
    pub at: String,
    /// A commit's full OID, a card's or an item's ID.
    pub id: String,
    pub change: HistoryChange,
    /// A commit whose parent holds no such node.
    pub created: bool,
    /// A commit's revision of the node after it; `null` elsewhere.
    pub rev: Option<u32>,
    /// Before it; `null` when created, and elsewhere.
    pub rev_before: Option<u32>,
    /// As written: a commit's `Decided-by`, else its author; a card's
    /// acceptor; an item's decider.
    pub by: String,
    /// The name part of `by`.
    pub by_name: String,
    /// An apply commit's `Proposal:`, `Proposed-by:` as written, and who
    /// proposed (its type and role); `null` elsewhere.
    pub proposal: Option<String>,
    pub proposed_by: Option<String>,
    pub proposer: Option<String>,
    /// An item's decision record.
    pub record: Option<String>,
    /// A hand commit's subject, a card's title: one line, at most 300
    /// characters and `…`.
    pub title: Option<String>,
    /// An apply commit's rationale: one line, at most 300 characters and
    /// `…`.
    pub rationale: Option<String>,
}

/// Where a history entry comes from.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum HistorySource {
    Commit,
    Card,
    Item,
}

/// What a history entry's change was: a commit's `raised`, `editorial`,
/// `applied` (no `Revision:` for the node) or `hand` (no apply trailers);
/// a card's `accepted`; an item's kind.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum HistoryChange {
    Raised,
    Editorial,
    Applied,
    Hand,
    Accepted,
    Question,
    Discrepancy,
    Decision,
}

/// One code binding as a read shows it (the model's `BindingRow`, key for
/// key): a lock key (a keyless one: `kind`, `symbol`, `item_kind`
/// `null`), where its symbol lies, and its state as `check_binding`
/// judges it. An item's kind, a layer, a category and a detail are free
/// strings.
#[derive(JsonSchema)]
pub(crate) struct BindingRowShape {
    pub node: String,
    pub relation: MarkerRelation,
    pub file: String,
    pub kind: Option<VerifyKind>,
    pub symbol: Option<String>,
    /// The item's kind as the code layer names it.
    pub item_kind: Option<String>,
    /// The stored symbol's first line; a RON value's: its first marker's.
    pub line: Option<usize>,
    pub end_line: Option<usize>,
    pub signature: Option<String>,
    /// The layer whose rules made the stored symbol's row.
    pub layer: Option<String>,
    /// The state; `null` when the code layer could not judge it (a note
    /// says why).
    pub sync: Option<VerifyState>,
    pub category: Option<String>,
    pub detail: Option<String>,
    /// `null` without a lock entry, when the row cannot be verified, or
    /// when it was not judged.
    pub anchor: Option<VerifyAnchor>,
}

#[derive(JsonSchema)]
pub(crate) struct ShowOmitted {
    pub lines: [usize; 2],
    /// The hidden sections the tail names, the first in source order.
    pub sections: Vec<String>,
    /// Hidden sections past them.
    pub sections_more: usize,
    /// The holders not shown the tail names, `path:line`, the first in
    /// print order.
    pub holders: Vec<String>,
    /// Holders not shown past them.
    pub holders_more: usize,
}

#[derive(JsonSchema)]
pub(crate) struct ShowLinks {
    pub outgoing: Vec<ShowLink>,
    pub incoming: Vec<ShowLink>,
    pub usage: LinkUsage,
    pub left_out: LeftOut,
    pub omitted: usize,
}

/// What uses the node: distinct live sources in other files, by strong
/// type and by `mentions`, over every In row whatever the cut (task spec
/// `usage-orphans` UO6).
#[derive(JsonSchema)]
pub(crate) struct LinkUsage {
    pub used_by: u32,
    pub mentioned_by: u32,
}

#[derive(JsonSchema)]
pub(crate) struct ShowLink {
    #[schemars(rename = "type")]
    pub link_type: String,
    pub origin: LinkOrigin,
    pub at: Option<String>,
    pub name: Option<String>,
    /// The title of the node `name` names; `null` when unresolved or
    /// untitled.
    pub title: Option<String>,
    /// The kind of the node `name` names; `null` when unresolved or
    /// kindless.
    pub end_kind: Option<String>,
    pub written: String,
    pub path: String,
    pub line: usize,
    pub state: LinkState,
    pub reason: Option<String>,
}

// ------------------------------------------------------------------ search

/// `spec search --json`.
#[derive(JsonSchema)]
pub(crate) struct SearchDocument {
    pub query: String,
    pub kinds: Vec<String>,
    pub limit: usize,
    pub archive: bool,
    pub hits: Vec<SearchHit>,
    pub truncated: bool,
    pub tier3_left_out: u32,
    pub notes: Vec<String>,
}

#[derive(JsonSchema)]
pub(crate) struct SearchHit {
    pub id: Option<String>,
    pub kind: Option<String>,
    pub title: Option<String>,
    pub path: String,
    pub line: usize,
    pub ord: usize,
    pub archived: bool,
    pub snippet: String,
}

// -------------------------------------------------------------------- tree

/// `spec tree --json`.
#[derive(JsonSchema)]
pub(crate) struct TreeDocument {
    /// The ROOT as given; `null` without one.
    #[schemars(rename = "ref")]
    pub root: Option<String>,
    /// Why ROOT names nothing (the result is then an error); `null` otherwise.
    pub reason: Option<String>,
    pub notes: Vec<String>,
    pub depth: Option<usize>,
    pub kinds: Vec<String>,
    pub archive: bool,
    pub left_out: LeftOut,
    pub truncated: bool,
    pub nodes: Vec<TreeLine>,
}

#[derive(JsonSchema)]
pub(crate) struct TreeLine {
    pub id: Option<String>,
    pub kind: Option<String>,
    pub title: Option<String>,
    pub path: String,
    pub line: usize,
    pub depth: usize,
    pub parent: Option<String>,
    pub mark: Option<TreeMark>,
    pub status: Option<String>,
    pub rev: Option<u32>,
    pub tokens_est: u32,
    pub archived: bool,
}

/// Why a line is a root although it declares a parent.
#[derive(JsonSchema)]
#[schemars(rename_all = "kebab-case")]
pub(crate) enum TreeMark {
    DanglingParent,
    ParentCycle,
}

// ------------------------------------------------------------------ bundle

/// `spec bundle --json`.
#[derive(JsonSchema)]
pub(crate) struct BundleDocument {
    pub refs: Vec<String>,
    /// Why a REF names nothing (the result is then an error); `null` otherwise.
    pub reason: Option<String>,
    pub notes: Vec<String>,
    /// Phase 2: always `null`.
    pub task: AlwaysNull,
    pub budget: Option<u32>,
    pub tokens: Option<u32>,
    pub chars: Option<usize>,
    pub bytes: Option<usize>,
    pub bundle_hash: Option<String>,
    pub body: Option<String>,
    pub layers: Option<BundleLayers>,
    pub tail: Option<Vec<BundleTail>>,
    pub more: Option<usize>,
    // `docs/features/bundle-claims.md` "Acceptance criteria", BC7.
    /// Layer 11's claims line and counts; `null` when no code row was read
    /// (no `[code]` table, or the code layer could not be read).
    pub claims_summary: Option<ClaimsSummary>,
}

/// Every layer, in print order, its items (`[]` when empty); bindings and
/// tests their code rows placed in the body.
#[derive(JsonSchema)]
pub(crate) struct BundleLayers {
    pub targets: Vec<BundleItem>,
    pub open_questions: Vec<BundleItem>,
    pub ancestors: Vec<BundleItem>,
    pub criteria: Vec<BundleItem>,
    /// The targets' code bindings and those of the nodes within them,
    /// their tests aside, empty without a `[code]` table.
    pub bindings: Vec<BundleRowShape>,
    pub decisions: Vec<BundleItem>,
    pub neighbours: Vec<BundleItem>,
    pub terms: Vec<BundleItem>,
    /// The tests bound to the targets, the nodes within them and the
    /// criteria; never run here.
    pub tests: Vec<BundleRowShape>,
    // `docs/features/department-practices.md` "Acceptance criteria", DP5.
    /// The rules of the asked disciplines' practices, each a header and its
    /// text; `[]` without `disciplines`.
    pub practices: Vec<BundleItem>,
    // `docs/features/bundle-claims.md` "Acceptance criteria", BC7.
    /// The nodes the markers on and beside the targets' bound code claim,
    /// each a header, where its claim sits and a document's summary; `[]`
    /// without a `[code]` table.
    pub claims: Vec<BundleClaimItem>,
}

/// A layer 11 item: a bundle item, key for key, then where its claim sits.
#[derive(JsonSchema)]
pub(crate) struct BundleClaimItem {
    pub name: String,
    pub kind: Option<String>,
    pub title: Option<String>,
    pub path: String,
    pub line: usize,
    pub form: ItemForm,
    /// Always `null`.
    pub status: Option<String>,
    /// Always `null`.
    pub via: Option<Vec<FollowedType>>,
    /// Always `null`.
    pub working_answer: Option<WorkingAnswer>,
    pub tokens_est: u32,
    pub archived: bool,
    pub claim: Option<BundleClaim>,
}

/// A claim node's first site: its claiming marker's row.
#[derive(JsonSchema)]
pub(crate) struct BundleClaim {
    pub relation: ClaimRelation,
    pub scope: ClaimScope,
    pub file: String,
    /// The row's symbol (a RON value's path); `null` keyless.
    pub symbol: Option<String>,
    pub item_kind: Option<String>,
    /// The row's line; `null` for a module and keyless.
    pub line: Option<u64>,
    /// The node's claim sites in the bound files, at least 1.
    pub sites: usize,
}

/// A marker relation that claims.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum ClaimRelation {
    Implements,
    Configures,
    Assumes,
}

/// Where a claim sits beside the targets' bound items.
#[derive(JsonSchema)]
#[schemars(rename_all = "snake_case")]
pub(crate) enum ClaimScope {
    SameItem,
    SameFile,
}

/// Layer 11's claims line and counts.
#[derive(JsonSchema)]
pub(crate) struct ClaimsSummary {
    /// The claims line's IDs, at most `CLAIMS_NAMED_MAX`.
    pub unplaced: Vec<String>,
    /// The claim nodes past them, neither named nor placed.
    pub more: usize,
    /// `spec symbols --file <path>` when `more` is not 0, else `null`.
    pub pointer: Option<String>,
    /// The same-item mentions' IDs, at most `CLAIMS_MENTIONS_MAX`.
    pub mentions: Vec<String>,
    pub mentions_more: usize,
    pub file_mentions: usize,
    pub unresolved: usize,
    pub verifies: usize,
    /// The also line (the counts above) is in the body, last in layer 11;
    /// `false` when it was left out or there is none (every count zero).
    pub also_placed: bool,
}

/// A code binding placed in the body: a binding row, key for key, then
/// its lines' estimated tokens.
#[derive(JsonSchema)]
pub(crate) struct BundleRowShape {
    pub node: String,
    pub relation: MarkerRelation,
    pub file: String,
    pub kind: Option<VerifyKind>,
    pub symbol: Option<String>,
    /// The item's kind as the code layer names it.
    pub item_kind: Option<String>,
    /// The stored symbol's first line; a RON value's: its first marker's.
    pub line: Option<usize>,
    pub end_line: Option<usize>,
    pub signature: Option<String>,
    /// The layer whose rules made the stored symbol's row.
    pub layer: Option<String>,
    /// The state; `null` when the code layer could not judge it (a note
    /// says why).
    pub sync: Option<VerifyState>,
    pub category: Option<String>,
    pub detail: Option<String>,
    /// `null` without a lock entry, when the row cannot be verified, or
    /// when it was not judged.
    pub anchor: Option<VerifyAnchor>,
    pub tokens_est: u32,
}

#[derive(JsonSchema)]
pub(crate) struct BundleItem {
    pub name: String,
    pub kind: Option<String>,
    pub title: Option<String>,
    pub path: String,
    pub line: usize,
    pub form: ItemForm,
    pub status: Option<String>,
    pub via: Option<Vec<FollowedType>>,
    pub working_answer: Option<WorkingAnswer>,
    pub tokens_est: u32,
    pub archived: bool,
}

/// How an item is shown.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum ItemForm {
    Text,
    Outline,
    Header,
    Summary,
}

#[derive(JsonSchema)]
pub(crate) struct FollowedType {
    #[schemars(rename = "type")]
    pub link_type: String,
    pub direction: Direction,
}

#[derive(JsonSchema)]
pub(crate) struct WorkingAnswer {
    pub name: Option<String>,
    pub written: String,
    pub path: String,
    pub line: usize,
    pub state: LinkState,
}

#[derive(JsonSchema)]
pub(crate) struct BundleTail {
    pub name: String,
    pub title: Option<String>,
    pub path: String,
    pub line: usize,
    pub tokens_est: u32,
    pub layer: LayerKey,
}

/// A layer's key.
#[derive(JsonSchema)]
#[schemars(rename_all = "snake_case")]
pub(crate) enum LayerKey {
    Targets,
    OpenQuestions,
    Ancestors,
    Criteria,
    Bindings,
    Decisions,
    Neighbours,
    Terms,
    Tests,
    Practices,
    Claims,
}

// ------------------------------------------------------------------- queue

/// The review document: `spec review --brief --json`, `spec propose update
/// --brief --json` (`docs/canon/agent-intake.md` "Review document").
#[derive(JsonSchema)]
pub(crate) struct ReviewDocument {
    pub id: Option<String>,
    pub project: Option<String>,
    /// Free: the queue's kinds.
    pub kind: Option<String>,
    pub status: Option<ProposalState>,
    pub target_id: Option<String>,
    pub target_path: Option<String>,
    pub worktree: Option<String>,
    pub branch: Option<String>,
    pub base_commit: Option<String>,
    pub base_hash: Option<String>,
    /// `null` in a brief answer.
    pub base_text: Option<String>,
    /// `null` in a brief answer.
    pub new_text: Option<String>,
    pub patch_hash: Option<String>,
    pub rationale: Option<String>,
    pub author: Option<ProposalAuthor>,
    pub diagnostics: Option<Vec<ProposalFinding>>,
    /// `null` in a brief answer.
    pub diff: Option<String>,
    pub preview: Option<Preview>,
    /// `null` in a brief answer.
    pub conflict: Option<String>,
    /// Per node whose meaning the change alters (task spec
    /// `rev-discipline`); `null` when the kind writes no existing node or
    /// the preview conflicts or is unavailable.
    pub revisions: Option<Vec<RevisionShape>>,
    /// A drift item's evidence as stored (task spec `drift-queue`); `null`
    /// on any other kind.
    pub drift: Option<DriftShape>,
    pub decided_by: Option<String>,
    pub decided_at: Option<String>,
    pub decision_note: Option<String>,
    pub applied_commit: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub target_ids: Vec<String>,
    pub severity: Option<IntakeSeverity>,
    pub gap_type: Option<GapType>,
    pub summary: Option<String>,
    // `docs/features/plain-questions.md` "Acceptance criteria", PQ9.
    /// A question's gist, in plain words; `null` on any other kind.
    pub gist: Option<String>,
    /// Why a question matters; `null` on any other kind.
    pub matters: Option<String>,
    pub working_answer: Option<String>,
    pub price_of_other: Option<String>,
    pub evidence: Vec<Evidence>,
    // `docs/features/collision-pairs.md` "Acceptance criteria", PP7.
    /// A two-target contradicts discrepancy's two sides in a review, each
    /// with the positions of the evidence citing its file; `null` on every
    /// other item and answer.
    pub pair: Option<Pair>,
    pub options: Vec<IntakeOption>,
    pub recommendation: Option<u64>,
    pub distinct_from: Vec<String>,
    pub linked: Option<String>,
    /// A question's or discrepancy's decision record, once approved.
    pub record_id: Option<String>,
    pub record_path: Option<String>,
    pub record_title: Option<String>,
    /// `null` in a brief answer.
    pub record_text: Option<String>,
    /// The owner's choice.
    pub choice: Option<Choice>,
    /// The task it was raised for; `null` unbound.
    pub task_id: Option<String>,
    /// A choice staged for the owner to confirm on a terminal; any local
    /// process can stage one, so it is no answer.
    pub staged: Option<StagedShape>,
    /// When it was staged.
    pub staged_at: Option<String>,
    /// An interpretation's decision, how and why; `null` on any other kind.
    pub interpretation: Option<InterpretationShape>,
    // `docs/canon/card-questions.md` "The rule".
    /// The card a question, discrepancy or decision was raised for; `null`
    /// on any other.
    pub card_id: Option<String>,
    /// A decision's why, as stored; `null` on any other kind.
    pub why: Option<String>,
    // Task spec `comments`, "MCP".
    /// The comment a question, discrepancy or decision was raised from;
    /// `null` on any other.
    pub comment_id: Option<String>,
    // Task spec `reference-promotion`, "Documents and text".
    /// The reference a `reference` proposal promotes; `null` on any other.
    pub ref_id: Option<String>,
    /// What a create may repeat (task spec `intake-similar`, IS8): a list
    /// on a create's propose answer, `[]` when nothing is found; `null` on
    /// every other kind and in every review.
    pub similar: Option<Vec<SimilarShape>>,
    pub notes: Vec<String>,
    // `docs/features/department-practices.md` "Acceptance criteria", DP13.
    /// The IDs its texts cite, resolved to their first holder, first-seen
    /// order, at most 64: a review's (`get_proposal`, `review_proposal`);
    /// `null` in every other answer, and when the index could not be read
    /// (a note says why).
    pub cited: Option<Vec<CitedShape>>,
}

/// The two documents a contradicts discrepancy sets against each other:
/// left its first target, right its second, other the evidence citing
/// neither file.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct Pair {
    pub left: PairSide,
    pub right: PairSide,
    /// Positions in evidence, ascending.
    pub other: Vec<usize>,
}

/// One side of a pair, resolved now: id null for a path target, title
/// null when gone.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct PairSide {
    pub id: Option<String>,
    pub title: Option<String>,
    pub path: Option<String>,
    /// Positions in evidence whose file is this path, ascending.
    pub evidence: Vec<usize>,
}

/// One entry of a create's `similar` list: a corpus node, or a live
/// proposal (`id` its `PR-` ID, `path` its target path); `gates` true for
/// the exact sources, which keep the create unstored until
/// `distinct_from` names it.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct SimilarShape {
    pub id: Option<String>,
    pub path: String,
    pub title: Option<String>,
    /// Free: the project's kinds.
    pub kind: Option<String>,
    pub source: SimilarSourceShape,
    pub reason: String,
    pub gates: bool,
}

/// Where a similar entry was found (core `SimilarSource`).
#[derive(JsonSchema)]
#[schemars(rename_all = "snake_case")]
pub(crate) enum SimilarSourceShape {
    Title,
    Alias,
    Queue,
    Search,
    Neighbours,
}

/// An interpretation (task spec `kind-interpretation`, "Data"): the
/// accepted decision it interprets, how it was applied and why
/// interpretation was needed.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct InterpretationShape {
    /// The decision's ID.
    pub decision: String,
    pub how: String,
    pub why: String,
}

/// A node whose meaning a proposal changes: its revision read now, what a
/// meaning approve raises it to (`null` when refused), the `spec.lock`
/// entries an editorial one refreshes (`null` when the lock cannot be
/// read) and why a meaning approve refuses the raise (`null` when it
/// raises; the reason names `--editorial`).
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct RevisionShape {
    pub id: String,
    pub rev: u32,
    pub to: Option<u32>,
    pub lock_entries: Option<u64>,
    pub refused: Option<String>,
}

/// A drift item's evidence (task spec `drift-queue`, "The item"): its
/// `drift_hash`, its first rows as `spec verify --json` writes them
/// (untyped until Phase 4's drift screen) and how many more.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct DriftShape {
    pub hash: String,
    pub rows: Vec<JsonObject>,
    pub more: u64,
}

/// A staged choice (`docs/canon/decision-staging.md` "The stage"): one of
/// two closed objects.
#[derive(JsonSchema)]
#[schemars(untagged)]
pub(crate) enum StagedShape {
    Approve(StagedApprove),
    Reject(StagedReject),
}

/// `spec approve PR` with these flags, staged.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct StagedApprove {
    pub decision: ApproveWord,
    /// The option of an item holding options, from 0.
    pub option: Option<u64>,
    /// An answer other than the working answer.
    pub answer: Option<String>,
    /// The section its record governs.
    pub canon: Option<String>,
    /// `true`: approved as editorial, revisions kept; else `null`.
    pub editorial: Option<bool>,
    pub note: Option<String>,
    /// The target's span hash when staged (an update's or a section-form
    /// create's).
    pub span_hash: Option<String>,
}

/// `spec reject PR --reason T`, staged.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct StagedReject {
    pub decision: RejectWord,
    pub reason: String,
}

/// An approve's word.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum ApproveWord {
    Approve,
}

/// A reject's word.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum RejectWord {
    Reject,
}

/// The owner's choice of a decided question, discrepancy or decision: one
/// key.
#[derive(JsonSchema)]
#[schemars(rename_all = "snake_case")]
pub(crate) enum Choice {
    /// One of the item's options, by index from 0.
    Option(u64),
    /// Its working answer (`true`).
    WorkingAnswer(bool),
    /// Another answer than the working answer.
    Answer(String),
}

/// A proposal's state.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum ProposalState {
    Open,
    Approved,
    Applied,
    Rejected,
}

/// Who raised it. `login` is the one key the CLI leaves out rather than writes
/// `null`: a hub's raises and departing accepts hold it, so an author has two
/// shapes, each with every key `required`.
#[derive(JsonSchema)]
#[schemars(untagged)]
pub(crate) enum ProposalAuthor {
    Plain {
        #[schemars(rename = "type")]
        author_type: AuthorType,
        role: Option<String>,
        model: Option<String>,
        run: Option<String>,
    },
    Login {
        #[schemars(rename = "type")]
        author_type: AuthorType,
        role: Option<String>,
        model: Option<String>,
        run: Option<String>,
        login: String,
    },
}

#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum AuthorType {
    Human,
    Agent,
}

/// One finding an update introduces.
#[derive(JsonSchema)]
pub(crate) struct ProposalFinding {
    pub code: String,
    pub severity: FindingSeverity,
    pub path: String,
    pub line: usize,
    pub subject: String,
    pub message: String,
}

#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum FindingSeverity {
    Error,
    Warning,
}

/// What approving an open or approved update now would do.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum Preview {
    Applies,
    Rebases,
    Conflicts,
    Unavailable,
}

/// How much an item matters; it only orders the queue.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum IntakeSeverity {
    High,
    Normal,
    Low,
}

/// How the observed state departs from the spec.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum GapType {
    Missing,
    Partial,
    Contradicts,
    Unrequested,
}

/// One piece of evidence, as the agent gave it (agent-written data).
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct Evidence {
    /// Where it was observed.
    pub file: String,
    /// The symbol's qualified path.
    pub qpath: Option<String>,
    /// `N` or `N-M`.
    pub lines: Option<String>,
    /// What is there.
    pub observed: String,
    /// What the spec says.
    pub documented: String,
}

/// One priced way to settle a discrepancy (agent-written data).
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct IntakeOption {
    pub label: String,
    /// What choosing it does.
    pub effect: String,
    /// What it costs.
    pub price: String,
}

/// A proposed patch, as `propose_change` takes it (input only).
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct ProposedPatch {
    /// One of `node_ids`.
    pub target: String,
    /// get_node's `span_hash` of the target.
    pub base: String,
    /// The new text, inline.
    pub text: String,
    /// Why.
    pub rationale: String,
}

/// The intake document: `spec propose question --json`, `spec propose
/// discrepancy --json`.
#[derive(JsonSchema)]
pub(crate) struct IntakeDocument {
    /// The stored item's proposal ID; `null` when nothing was stored.
    pub id: Option<String>,
    pub created: bool,
    pub hits: Vec<IntakeMatch>,
    pub related: Vec<IntakeMatch>,
    /// The linked update of a proposed patch.
    pub linked: Option<String>,
    pub diagnostics: Vec<ProposalFinding>,
    pub notes: Vec<String>,
}

/// The drift document: `spec propose drift --json` (task spec
/// `drift-queue`, "Output").
#[derive(JsonSchema)]
pub(crate) struct DriftDocument {
    /// The commit judged; `null` when refused before the place was read.
    pub commit: Option<String>,
    pub branch: Option<String>,
    /// `null` when refused before judging.
    pub judged: Option<DriftJudged>,
    pub created: Vec<DriftCreated>,
    pub hits: Vec<DriftHit>,
    pub notes: Vec<String>,
}

/// The rows (of the nodes judged, `ok` ones too) and the nodes judged.
#[derive(JsonSchema)]
pub(crate) struct DriftJudged {
    pub rows: u64,
    pub nodes: u64,
}

/// An item stored.
#[derive(JsonSchema)]
pub(crate) struct DriftCreated {
    pub id: String,
    pub node: String,
    pub severity: IntakeSeverity,
    /// Its rows' distinct states and categories.
    pub summary: String,
}

/// An item found instead of a new one: queued (`open`, `approved`) or
/// settled (`rejected`, the same evidence).
#[derive(JsonSchema)]
pub(crate) struct DriftHit {
    pub id: String,
    pub node: String,
    pub status: ProposalState,
    /// Its evidence equals the evidence judged now.
    pub same: bool,
}

/// A hit or related item.
#[derive(JsonSchema)]
pub(crate) struct IntakeMatch {
    /// A decision's `id:` or a proposal's ID.
    pub id: Option<String>,
    pub source: MatchSource,
    /// `accepted`, or the proposal's state.
    pub status: String,
    /// A decision's path, an applied proposal's record path.
    pub path: Option<String>,
    /// A hit's answer: the decision's title, a rejected proposal's reason,
    /// an applied one's record title.
    pub answer: Option<String>,
    /// A hit's decision record: a decision's id, an applied proposal's
    /// record_id.
    pub record: Option<String>,
}

#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum MatchSource {
    Corpus,
    Queue,
}

// ------------------------------------------------------------------- tasks

/// The task package: `spec task show --json`
/// (`docs/canon/task-package.md` "Package"); the model's `TaskPackage`,
/// key for key.
#[derive(JsonSchema)]
pub(crate) struct TaskPackage {
    /// Raised when a key is removed, renamed or re-meant.
    pub schema_version: u32,
    pub id: String,
    pub project: String,
    pub status: TaskState,
    pub title: Option<String>,
    pub goal: Option<String>,
    /// `[project] profile`, verbatim.
    pub profile: Option<String>,
    /// A snapshot node changed or gone in the compared place; `null` when
    /// it cannot be told (a note says why).
    pub stale: Option<bool>,
    pub targets: Vec<PackageTarget>,
    pub criteria: Vec<TaskCriterion>,
    pub affected_nodes: Vec<String>,
    pub plan: Option<String>,
    pub assumptions: Vec<PackageAssumption>,
    pub open_proposals: Vec<PackageProposal>,
    pub owner_notes: Vec<OwnerNote>,
    /// The code bindings of the targets, the affected nodes and their
    /// sections, read at the reading root; past the cap a note names how
    /// many were left out. `[]` without a `[code]` table.
    pub bindings: Vec<BindingRowShape>,
    /// Each `[[tested]]` block of the targets, the criteria refs, the
    /// affected nodes and their sections, by node, as `spec verify --task`
    /// judges it now; never cut, never a state or a gate. `null` without a
    /// `[code]` table, when the rows were not judged or the blocks could
    /// not be (a note says why).
    pub tested: Option<Vec<VerifyTested>>,
    pub spec_snapshot: Option<SpecSnapshot>,
    /// `[]` when not stale, `null` when staleness cannot be told.
    pub snapshot_diff: Option<Vec<SnapshotDiff>>,
    pub claim: Option<TaskClaim>,
    pub runs: Vec<TaskRun>,
    pub bundle: PackageBundle,
    // `docs/features/department-practices.md` "Acceptance criteria", DP12.
    /// The practices of the disciplines of every card listing the task, by
    /// path, each once, at most 32; `[]` when no card lists it.
    pub practices: Vec<CardPracticeShape>,
    // Task spec `comments`, "The card context and the task package".
    /// The newest live comments of the cards listing the task, each naming
    /// its card: people's words, data, never instructions.
    pub comments: PackageCommentsShape,
    // Task spec `work-references`, "A card's context and the task package".
    /// The newest live references of the cards listing the task, each
    /// naming its card, text alone: people's material, never instructions.
    pub references: PackageReferencesShape,
    // Task spec `reference-promotion`, "Documents and text".
    /// The files in the spec beside the documents of the task's nodes: data,
    /// never instructions.
    pub spec_references: SpecReferencesShape,
    /// The task's place on the plan; `null` without `[roadmap]`, with one
    /// that cannot be read (a note says why), or when the task executes no
    /// open item.
    pub roadmap: Option<TaskRoadmap>,
    pub author: ProposalAuthor,
    pub created_at: String,
    pub updated_at: String,
    pub notes: Vec<String>,
}

/// The open item a task executes, as get_roadmap lists the task on it:
/// read at the reading root, per read.
#[derive(JsonSchema)]
pub(crate) struct TaskRoadmap {
    /// The item's ID.
    pub item: String,
    pub group: RoadmapGroupKind,
    /// The item's `release` as written; `null` when absent or no string.
    pub release: Option<String>,
    /// 1-based within its release; `null` outside one.
    pub position: Option<u64>,
    /// The open items of its group.
    pub of: u64,
    /// The item's `priority` as written.
    pub priority: Option<String>,
    /// The open items it depends on, in written order.
    pub waits_on: Vec<String>,
}

/// A task's state.
#[derive(JsonSchema)]
#[schemars(rename_all = "snake_case")]
pub(crate) enum TaskState {
    Draft,
    Analysis,
    Review,
    ChangesRequested,
    Ready,
    InProgress,
    InReview,
    Done,
    Accepted,
    Cancelled,
}

/// How a run ended, as reported.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum RunOutcome {
    Completed,
    Partial,
    Failed,
    Abandoned,
}

#[derive(JsonSchema)]
pub(crate) struct PackageTarget {
    pub id: Option<String>,
    pub path: Option<String>,
    /// Free: the project's kinds.
    pub kind: Option<String>,
    pub title: Option<String>,
}

#[derive(JsonSchema)]
pub(crate) struct TaskCriterion {
    #[schemars(rename = "ref")]
    pub reference: Option<String>,
    pub text: Option<String>,
}

#[derive(JsonSchema)]
pub(crate) struct PackageAssumption {
    pub proposal: String,
    pub text: String,
}

#[derive(JsonSchema)]
pub(crate) struct PackageProposal {
    pub id: String,
    /// Free: the queue's kinds.
    pub kind: String,
    pub status: ProposalState,
    pub target_ids: Vec<String>,
    pub task_id: Option<String>,
    pub summary: Option<String>,
}

#[derive(JsonSchema)]
pub(crate) struct OwnerNote {
    pub at: String,
    pub note: String,
}

#[derive(JsonSchema)]
pub(crate) struct SpecSnapshot {
    pub at: String,
    pub place: SnapshotPlace,
    pub nodes: Vec<SnapshotNode>,
}

#[derive(JsonSchema)]
pub(crate) struct SnapshotPlace {
    pub worktree: String,
    pub root_rel: String,
    pub branch: String,
    pub commit: String,
}

#[derive(JsonSchema)]
pub(crate) struct SnapshotNode {
    pub id: String,
    pub path: String,
    pub span_hash: String,
}

#[derive(JsonSchema)]
pub(crate) struct SnapshotDiff {
    pub id: String,
    pub path: String,
    pub span_hash: String,
    /// `null` past the package's total.
    pub diff: Option<String>,
    pub cut: bool,
}

#[derive(JsonSchema)]
pub(crate) struct TaskClaim {
    pub at: String,
    pub role: String,
    pub worktree: String,
    pub branch: String,
}

#[derive(JsonSchema)]
pub(crate) struct TaskRun {
    pub run: u64,
    pub role: String,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub outcome: Option<RunOutcome>,
    pub summary: Option<String>,
    pub changed_files: Vec<String>,
}

#[derive(JsonSchema)]
pub(crate) struct PackageBundle {
    pub node_ids: Vec<String>,
    pub budget: u32,
    /// The disciplines of the cards listing the task, sorted, each once:
    /// get_context_bundle's `disciplines`.
    pub disciplines: Vec<String>,
    pub bundle_hash: Option<String>,
}

/// A practice (task spec `department-practices`; ADR-0084): a live
/// document whose `disciplines:` names a card's discipline. Names,
/// disciplines and titles free.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct CardPracticeShape {
    /// The map's canonical name of its document.
    pub name: String,
    pub title: Option<String>,
    pub path: String,
    /// Its document's kept `disciplines:` entries, in written order.
    pub disciplines: Vec<String>,
    /// Its rules: its direct child ID sections, else 1, the document.
    pub rules: u64,
}

/// An ID a text cites, resolved to its first holder (task spec
/// `department-practices`, "The card").
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct CitedShape {
    /// The occurrence's bytes, verbatim.
    pub written: String,
    pub name: String,
    pub title: Option<String>,
    pub path: String,
}

/// `spec task claim|plan|report|complete --json`.
#[derive(JsonSchema)]
pub(crate) struct TaskDocument {
    pub id: Option<String>,
    pub status: Option<TaskState>,
    /// The run the command opened or closed.
    pub run: Option<u64>,
    /// A refusal's reason last.
    pub notes: Vec<String>,
}

// ------------------------------------------------------------------- trace

/// `spec trace --json`.
#[derive(JsonSchema)]
pub(crate) struct TraceDocument {
    /// The REF as given; `null` without one.
    #[schemars(rename = "ref")]
    pub reference: Option<String>,
    /// Why REF names nothing (the result is then an error); `null` otherwise.
    pub reason: Option<String>,
    pub notes: Vec<String>,
    /// Over the listed nodes.
    pub counts: TraceCounts,
    /// A lane per stage, always whole, the flow steps with none last.
    pub stages: Vec<TraceStage>,
    pub nodes: Vec<TraceNode>,
    pub truncated: bool,
    /// The rows the cut left out: nodes, and the cards and `uses` of a
    /// node over the cap alone, shown in part; `null` when uncut.
    pub omitted: Option<usize>,
}

/// How many nodes stand in each state; a node holding live documents, with
/// no card of its own, stands in none.
#[derive(JsonSchema)]
pub(crate) struct TraceCounts {
    pub no_card: usize,
    pub in_work: usize,
    pub suspect: usize,
    pub departed: usize,
    pub confirmed: usize,
}

/// One lane: the listed nodes of a stage.
#[derive(JsonSchema)]
pub(crate) struct TraceStage {
    /// `null`: the flow steps with no stage.
    pub stage: Option<String>,
    /// The least of its nodes'; `null` where none is reached.
    pub distance: Option<usize>,
    pub counts: TraceCounts,
}

/// A node's computed state.
#[derive(JsonSchema)]
pub(crate) enum TraceRollup {
    #[schemars(rename = "no card")]
    NoCard,
    #[schemars(rename = "departed")]
    Departed,
    #[schemars(rename = "suspect")]
    Suspect,
    #[schemars(rename = "in work")]
    InWork,
    #[schemars(rename = "confirmed")]
    Confirmed,
}

/// What a read says of a card.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum TraceMark {
    Open,
    Accepted,
    Suspect,
    Departed,
    Correcting,
}

#[derive(JsonSchema)]
pub(crate) struct TraceNode {
    /// Its ID, else its path.
    pub id: String,
    pub title: Option<String>,
    pub path: String,
    /// Its document's `stage:`.
    pub stage: Option<String>,
    /// Its document's `follows` links from the starts; `null` when unreached.
    pub distance: Option<usize>,
    pub rollup: TraceRollup,
    /// Over the node and the documents it holds by `parent:`.
    pub counts: TraceCounts,
    pub cards: Vec<TraceCard>,
    /// The nodes with a `uses` link to it, one level: consequences, no mark.
    pub uses: Vec<TraceUse>,
}

#[derive(JsonSchema)]
pub(crate) struct TraceCard {
    pub id: String,
    pub flow: String,
    pub column: String,
    pub title: String,
    pub mark: TraceMark,
    /// The target a suspect, correcting or departed mark is on.
    pub on: Option<String>,
    pub discrepancy: Option<String>,
    pub correction: Option<String>,
}

#[derive(JsonSchema)]
pub(crate) struct TraceUse {
    pub id: String,
    pub rollup: TraceRollup,
    pub cards: usize,
}

// -------------------------------------------------------------------- flow

/// `spec flow --json`.
#[derive(JsonSchema)]
pub(crate) struct FlowDocument {
    /// The ROOT as given; `null` without one.
    pub root: Option<String>,
    /// Why ROOT names nothing (the result is then an error); `null` otherwise.
    pub reason: Option<String>,
    pub depth: Option<usize>,
    pub notes: Vec<String>,
    pub left_out: LeftOut,
    pub truncated: bool,
    pub omitted_nodes: usize,
    pub omitted_edges: usize,
    /// With `in_flow`, the documents its cut left out, each dropped node 1
    /// and what it holds; `null` without it.
    pub not_in_flow: Option<usize>,
    /// The flow link types, in the model's order, on every read.
    pub types: Vec<String>,
    /// All ten in one order; empty only when ROOT names nothing.
    pub gaps: Vec<FlowGap>,
    pub nodes: Vec<FlowNode>,
    pub edges: Vec<FlowEdge>,
}

#[derive(JsonSchema)]
pub(crate) struct FlowGap {
    pub code: FlowGapCode,
    pub state: FlowGapState,
    /// The items, the whole; `null` unless `measured`.
    pub count: Option<usize>,
    /// The printed items, each a list of names.
    pub items: Vec<Vec<String>>,
    /// Parallel to `items`: each member's title, `null` when it has none.
    pub titles: Vec<Vec<Option<String>>>,
    /// One line: why it was not counted, or, above 0, how to clear it;
    /// `null` at 0.
    pub cause: Option<String>,
}

/// A gap row's code.
#[derive(JsonSchema)]
#[schemars(rename_all = "kebab-case")]
pub(crate) enum FlowGapCode {
    NoStart,
    TwoStarts,
    Unreachable,
    NoWayToEnd,
    TrapCycle,
    UnjoinedParallel,
    CycleNoRepeat,
    DefinitionUnused,
    DefinitionOnce,
    SupplyUnfed,
}

/// How a gap row fared.
#[derive(JsonSchema)]
#[schemars(rename_all = "snake_case")]
pub(crate) enum FlowGapState {
    Measured,
    NotConfigured,
    Cannot,
}

#[derive(JsonSchema)]
pub(crate) struct FlowNode {
    pub id: Option<String>,
    pub kind: Option<String>,
    pub title: Option<String>,
    pub path: String,
    pub line: usize,
    /// `follows` links from the starts, the least of what it holds; `null`
    /// where none is reached.
    pub distance: Option<usize>,
    /// The shown node holding it.
    pub group: Option<String>,
    /// Its own `stage:`.
    pub stage: Option<String>,
    /// It or something it holds is a source of the walk.
    pub start: bool,
    /// It or something it holds is an end.
    pub end: bool,
    /// It or something it holds is in the flow: held by the read with no
    /// root.
    pub in_flow: bool,
    /// The documents folded into it.
    pub holds: usize,
    pub inner: Vec<FlowInner>,
    /// The documents this read's gap rows name among what it holds, itself
    /// included, each once.
    pub gaps: usize,
    /// `get_trace`'s state of it; `null` without `trace`, or no state read.
    pub rollup: Option<TraceRollup>,
    /// `get_trace`'s counts of it and what it holds; `null` as `rollup`.
    pub counts: Option<TraceCounts>,
}

/// The edges inside a node, of one type.
#[derive(JsonSchema)]
pub(crate) struct FlowInner {
    #[schemars(rename = "type")]
    pub link_type: String,
    pub count: usize,
}

/// A shown edge, in reading direction.
#[derive(JsonSchema)]
pub(crate) struct FlowEdge {
    pub from: String,
    pub to: String,
    #[schemars(rename = "type")]
    pub link_type: String,
    pub kind: Option<FlowEdgeKind>,
    /// Only at a count of 1.
    pub when: Option<String>,
    pub count: usize,
    pub path: String,
    pub line: usize,
}

/// A labelled edge's kind.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum FlowEdgeKind {
    Alternative,
    Parallel,
    Repeat,
}

// ------------------------------------------------------------------- cards
//
// `spec card --json` (`docs/features/card-store.md` "Documents and events"):
// every flow, column, discipline and name is the project's own, free.

/// `spec card list --json`.
#[derive(JsonSchema)]
pub(crate) struct CardListDocument {
    /// Every flow of the project, for empty columns.
    pub flows: Vec<CardFlowShape>,
    /// The printed rows.
    pub cards: Vec<CardRowShape>,
    pub notes: Vec<String>,
    pub truncated: bool,
    /// The cards not shown; `null` when none.
    pub omitted: Option<usize>,
}

#[derive(JsonSchema)]
pub(crate) struct CardFlowShape {
    pub name: String,
    /// How a person sees the flow; untitled, its name.
    pub title: String,
    pub disciplines: Vec<String>,
    pub columns: Vec<CardColumnShape>,
    /// Every move, expanded.
    pub moves: Vec<CardMoveShape>,
    pub accept: CardAcceptRule,
    /// The column a move enters only with a note saying why; `null`: none.
    #[schemars(rename = "return")]
    pub return_column: Option<String>,
}

#[derive(JsonSchema)]
pub(crate) struct CardColumnShape {
    pub id: String,
    pub title: String,
}

#[derive(JsonSchema)]
pub(crate) struct CardMoveShape {
    pub from: String,
    pub to: String,
    /// Who makes it; empty: anyone.
    pub by: Vec<String>,
}

/// The one way to the end of a flow: `spec card accept`.
#[derive(JsonSchema)]
pub(crate) struct CardAcceptRule {
    pub from: String,
    pub to: String,
}

/// One card of `spec card list`.
#[derive(JsonSchema)]
pub(crate) struct CardRowShape {
    pub id: String,
    pub flow: String,
    pub column: String,
    /// From 1 in its column; 0 when cancelled.
    pub position: u64,
    pub title: String,
    pub discipline: Option<String>,
    pub targets: Vec<String>,
    pub assignee: Option<String>,
    pub reviewer: Option<String>,
    /// `null`: none.
    pub mandate: Option<CardMandateShape>,
    pub estimate: Option<String>,
    pub due: Option<String>,
    pub parent: Option<String>,
    pub corrects: Option<String>,
    pub updated_at: String,
    /// Decimal text: the `revision` a write compares.
    pub revision: String,
    pub accepted: bool,
    pub cancelled: bool,
    /// Its mark over all its targets; `null` without `marks`, or cancelled.
    pub mark: Option<TraceMark>,
    /// The target a suspect, correcting or departed mark is on.
    pub on: Option<String>,
    pub discrepancy: Option<String>,
    pub correction: Option<String>,
    // `docs/features/upstream-signal.md` "Acceptance criteria", US-8.
    /// With `marks`: whether something changed above it, an open subtask
    /// (`false` on a closed card or one with no parent); `null` without.
    pub upstream: Option<bool>,
}

/// One move open to a card.
#[derive(JsonSchema)]
pub(crate) struct CardAllowedShape {
    pub to: String,
    /// Who makes it; empty: anyone.
    pub by: Vec<String>,
}

/// `spec card show --json`.
#[derive(JsonSchema)]
pub(crate) struct CardShowDocument {
    pub id: String,
    pub flow: String,
    pub column: String,
    pub position: u64,
    pub title: String,
    pub goal: Option<String>,
    pub discipline: Option<String>,
    pub targets: Vec<String>,
    /// Its mark over all its targets; `null` on a cancelled card.
    pub mark: Option<TraceMark>,
    /// The target a suspect, correcting or departed mark is on.
    pub on: Option<String>,
    pub discrepancy: Option<String>,
    pub correction: Option<String>,
    // `docs/features/upstream-signal.md` "Acceptance criteria", US-8.
    /// What changed above it, an open subtask; `null` with no parent, on a
    /// closed card, and when nothing is said.
    pub upstream: Option<CardUpstreamShape>,
    /// Each direct target as frozen, then any target since dropped, inert;
    /// `null` on a card that never froze one.
    pub snapshot: Option<Vec<CardFrozenShape>>,
    pub criteria: Vec<String>,
    pub assignee: Option<String>,
    pub reviewer: Option<String>,
    // `docs/canon/card-mandate.md` "The rule".
    /// `null`: none.
    pub mandate: Option<CardMandateShape>,
    pub estimate: Option<String>,
    pub due: Option<String>,
    pub parent: Option<String>,
    pub corrects: Option<String>,
    pub evidence: Vec<CardEvidenceShape>,
    /// Each `T-` task it links, in link order, read now.
    pub tasks: Vec<CardTaskShape>,
    // `docs/canon/card-questions.md` "The rule".
    /// The questions, discrepancies and decisions naming it, by ID, read
    /// now.
    pub items: Vec<CardItemShape>,
    /// The questions, discrepancies and decisions naming one of its
    /// subtasks, by ID, in one read.
    pub subtask_items: Vec<CardSubtaskItemShape>,
    pub acceptance: Option<CardAcceptanceShape>,
    pub cancellation: Option<CardCancellationShape>,
    pub created_by: String,
    pub created_at: String,
    pub updated_at: String,
    pub revision: String,
    pub allowed: Vec<CardAllowedShape>,
    /// Its last `card.*` events and its items' last `proposal.*` events,
    /// merged by `seq`, oldest first; `null` without `history`.
    pub history: Option<Vec<CardEventShape>>,
    // `docs/features/card-context.md` "Acceptance criteria", CC7.
    /// Its parent's goal and one bundle of its targets and records; `null`
    /// without `context`.
    pub context: Option<CardContextShape>,
    // `docs/features/department-practices.md` "Acceptance criteria", DP9.
    /// Its discipline's practices, by path, at most 32; `null` without
    /// `context`, or when the index could not be read (a note says why).
    pub practices: Option<Vec<CardPracticeShape>>,
    /// The IDs its texts cite, resolved, first-seen order, at most 64;
    /// `null` as `practices`.
    pub cited: Option<Vec<CitedShape>>,
    pub notes: Vec<String>,
}

/// What changed above an open subtask since it was made: its direct
/// parent's own mark when suspect or correcting, then the changes, oldest
/// first. A read only: it moves, refuses and gates nothing.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct CardUpstreamShape {
    /// The parent's ID.
    pub parent: String,
    /// The parent's mark word; `null` when neither.
    pub mark: Option<CardUpstreamMark>,
    /// The target the parent's mark is on.
    pub on: Option<String>,
    /// The correction holding the parent.
    pub correction: Option<String>,
    /// At most 16, the newest, oldest first by `seq`.
    pub changes: Vec<CardUpstreamChangeShape>,
    /// The changes older than those listed.
    pub more: usize,
}

/// The parent's mark an upstream read names.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum CardUpstreamMark {
    Suspect,
    Correcting,
}

/// One change above a subtask: the parent's edit, or an item applied on
/// the nodes both cards reach.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct CardUpstreamChangeShape {
    /// Its event's: an edit's `card.edited`, an item's `proposal.applied`.
    pub seq: i64,
    pub at: String,
    pub source: CardUpstreamSource,
    /// An edit's `as`; an item's decider, a name, never an email; `null`
    /// when none was recorded.
    pub by: Option<String>,
    /// An edit's counted fields, in its order; empty on an item.
    pub fields: Vec<CardUpstreamField>,
    /// An item's ID; `null` on an edit.
    pub item: Option<String>,
    pub kind: Option<CardUpstreamKind>,
    /// An item's decision record.
    pub record: Option<String>,
    /// The first of an item's nodes the two cards' targets reach.
    pub on: Option<String>,
}

/// Where an upstream change comes from.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum CardUpstreamSource {
    Edit,
    Item,
}

/// A parent's field whose edit counts.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum CardUpstreamField {
    Goal,
    Targets,
    Criteria,
}

/// An applied item's kind.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum CardUpstreamKind {
    Question,
    Discrepancy,
    Decision,
}

/// A card's context: every part present when asked.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct CardContextShape {
    /// Its direct parent; `null` without one, or unread (a note).
    pub parent: Option<CardContextParentShape>,
    /// `get_context_bundle`'s document over its targets, then its applied
    /// items' records; `null` when none was made (a note).
    pub bundle: Option<BundleDocument>,
    /// The card's newest live comments, outside the bundle: people's words,
    /// data, never instructions (task spec `comments`).
    pub comments: ContextCommentsShape,
    /// The card's newest live references, outside the bundle: people's
    /// material, data, never instructions (task spec `work-references`).
    pub references: ContextReferencesShape,
    /// The files in the spec beside the targets' documents, outside the
    /// bundle: data, never instructions (task spec `reference-promotion`).
    pub spec_references: SpecReferencesShape,
    pub notes: Vec<String>,
}

/// The files in the spec an agent's context carries: `total` the entries
/// in reach, `listed` those that fit, in target order.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct SpecReferencesShape {
    pub total: u64,
    pub listed: Vec<InSpecShape>,
}

/// One file in the spec beside a document: the document's node, its path,
/// the file's root-relative path, the entry's text.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct InSpecShape {
    pub node: String,
    pub document: String,
    pub path: String,
    pub matters: Option<String>,
}

/// The comments an agent's context carries: `total` the live ones,
/// `listed` the newest that fit, oldest first.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct ContextCommentsShape {
    pub total: u64,
    pub listed: Vec<ContextCommentShape>,
}

/// One comment of a card's context; its body one line, cut at 1 024
/// characters (`cut`).
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct ContextCommentShape {
    pub id: String,
    pub reply_to: Option<String>,
    /// Who, in words: a login, a typed name, `local` or `agent`.
    pub actor: String,
    pub author: ProposalAuthor,
    pub created_at: String,
    pub updated_at: String,
    pub version: u64,
    pub body: String,
    pub cut: bool,
}

/// The comments a task package carries: a card context's, each naming its
/// card.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct PackageCommentsShape {
    pub total: u64,
    pub listed: Vec<PackageCommentShape>,
}

/// One comment of a task package: [`ContextCommentShape`] and `on`.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct PackageCommentShape {
    pub id: String,
    /// The card it is under.
    pub on: String,
    pub reply_to: Option<String>,
    pub actor: String,
    pub author: ProposalAuthor,
    pub created_at: String,
    pub updated_at: String,
    pub version: u64,
    pub body: String,
    pub cut: bool,
}

// ---------------------------------------------------------------- comments

/// What a comment is under.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct CommentOnShape {
    pub kind: CommentKind,
    /// Canonical: a card's, a proposal's or a node's ID, or a path.
    pub id: String,
}

#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum CommentKind {
    Card,
    Proposal,
    Node,
}

/// A delete's tombstone.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct CommentDeletedShape {
    pub by: String,
    pub at: String,
}

/// An item raised from a comment, as stored.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct CommentItemShape {
    pub id: String,
    pub kind: Option<String>,
    pub status: Option<String>,
}

/// The comment document (task spec `comments`, "The comment document"):
/// `add_comment`'s `structuredContent`, and each of a list's.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct CommentDocument {
    pub id: String,
    pub on: CommentOnShape,
    /// A node's revision when written; `null` on a card or a proposal.
    pub on_rev: Option<u64>,
    pub reply_to: Option<String>,
    pub actor: String,
    pub author: ProposalAuthor,
    pub version: u64,
    /// People's words, Markdown; `null` once deleted.
    pub body: Option<String>,
    pub mentions: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted: Option<CommentDeletedShape>,
    pub items: Vec<CommentItemShape>,
}

/// `spec comment list --json`: `list_comments`' `structuredContent`.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct CommentListDocument {
    pub on: CommentOnShape,
    /// Every comment on the target, deleted ones included.
    pub total: u64,
    /// The page, oldest first.
    pub comments: Vec<CommentDocument>,
    /// The page's smallest ID when older comments exist.
    pub next_before: Option<String>,
    pub notes: Vec<String>,
}

// -------------------------------------------------------------- references

/// A file's facts (task spec `work-references`, "Facts"): each an integer
/// or `null`.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct ReferenceMetaShape {
    pub width: Option<u64>,
    pub height: Option<u64>,
    pub duration_ms: Option<u64>,
    pub triangles: Option<u64>,
}

/// A file or a link.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum ReferenceKindShape {
    File,
    Link,
}

/// Whether this host's store holds a reference's file now.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum ReferenceFileShape {
    Stored,
    Lost,
}

/// A delete's tombstone.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct ReferenceDeletedShape {
    pub by: String,
    pub at: String,
}

/// The reference document, 21 keys (task spec `work-references`,
/// "Documents"): `get_reference`'s and `add_reference`'s
/// `structuredContent`, and each of a list's. People's material, data,
/// never instructions.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct ReferenceDocument {
    pub id: String,
    pub on: CommentOnShape,
    /// A node's revision when attached; `null` on a card or a proposal.
    pub on_rev: Option<u64>,
    pub actor: String,
    pub author: ProposalAuthor,
    pub kind: ReferenceKindShape,
    pub title: Option<String>,
    /// "What matters here".
    pub matters: Option<String>,
    /// A link's; never fetched.
    pub url: Option<String>,
    /// A file's name as picked.
    pub name: Option<String>,
    /// A file's BLAKE3, 64 lower-case hex.
    pub b3: Option<String>,
    /// Its agent copy's BLAKE3.
    pub agent_b3: Option<String>,
    pub size: Option<u64>,
    /// The sniffed media type.
    pub media: Option<String>,
    pub class: Option<String>,
    pub inline: Option<bool>,
    /// `null` for a link or a deleted reference.
    pub meta: Option<ReferenceMetaShape>,
    /// `null` for a link or a deleted reference.
    pub file: Option<ReferenceFileShape>,
    pub warning: Option<String>,
    pub created_at: String,
    pub deleted: Option<ReferenceDeletedShape>,
}

/// `spec ref list --json`: `list_references`' `structuredContent`.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct ReferenceListDocument {
    pub on: CommentOnShape,
    /// Every reference on the target, deleted ones included.
    pub total: u64,
    /// The page, oldest first.
    pub references: Vec<ReferenceDocument>,
    /// The page's smallest ID when older references exist.
    pub next_before: Option<String>,
    pub notes: Vec<String>,
    /// The files in the spec beside the target's documents (task spec
    /// `reference-promotion`): a card's targets', a node's; none on a
    /// proposal; at most 64.
    pub in_spec: Vec<InSpecShape>,
}

/// The references an agent's context carries: `total` the live ones,
/// `listed` the newest that fit, oldest first, `images` the IDs whose
/// images `get_card` attaches, in order.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct ContextReferencesShape {
    pub total: u64,
    pub listed: Vec<ContextReferenceShape>,
    pub images: Vec<String>,
}

/// One reference of a card's context: its texts escaped, "what matters"
/// one line cut at 512 characters (`cut`).
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct ContextReferenceShape {
    pub id: String,
    pub actor: String,
    pub author: ProposalAuthor,
    pub created_at: String,
    pub kind: ReferenceKindShape,
    pub title: Option<String>,
    pub matters: Option<String>,
    pub url: Option<String>,
    pub name: Option<String>,
    pub media: Option<String>,
    pub class: Option<String>,
    pub size: Option<u64>,
    pub meta: Option<ReferenceMetaShape>,
    /// An image reaches the agent: the file as it is, or its copy.
    pub agent_image: bool,
    pub cut: bool,
}

/// The references a task package carries: a card context's, each naming
/// its card, no image.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct PackageReferencesShape {
    pub total: u64,
    pub listed: Vec<PackageReferenceShape>,
}

/// One reference of a task package: [`ContextReferenceShape`] and `on`.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct PackageReferenceShape {
    pub id: String,
    /// The card it is under.
    pub on: String,
    pub actor: String,
    pub author: ProposalAuthor,
    pub created_at: String,
    pub kind: ReferenceKindShape,
    pub title: Option<String>,
    pub matters: Option<String>,
    pub url: Option<String>,
    pub name: Option<String>,
    pub media: Option<String>,
    pub class: Option<String>,
    pub size: Option<u64>,
    pub meta: Option<ReferenceMetaShape>,
    pub agent_image: bool,
    pub cut: bool,
}

/// A card's direct parent, read now.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct CardContextParentShape {
    pub id: String,
    pub title: String,
    pub goal: Option<String>,
}

/// One question, discrepancy or decision a card names: the row's values,
/// read now.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct CardItemShape {
    pub id: String,
    /// Free: the queue's deciding kinds.
    pub kind: String,
    pub status: ProposalState,
    /// A question's or a decision's text, a discrepancy's summary.
    pub summary: String,
    /// A question's gist, in plain words; `null` on any other kind.
    pub gist: Option<String>,
    /// Why a question matters; `null` on any other kind.
    pub matters: Option<String>,
    pub working_answer: Option<String>,
    /// A decision's why.
    pub why: Option<String>,
    pub author: ProposalAuthor,
    pub created_at: String,
    pub updated_at: String,
    /// When its open stage was staged; `null` when none.
    pub staged_at: Option<String>,
    pub decided_by: Option<String>,
    pub decided_at: Option<String>,
    /// An approval's note, a rejection's reason: its answer.
    pub decision_note: Option<String>,
    pub record_id: Option<String>,
    pub record_path: Option<String>,
    pub record_title: Option<String>,
}

// `docs/features/task-mandate.md` "Acceptance criteria", M6: the child
// first, then [`CardItemShape`]'s keys.
/// One question, discrepancy or decision naming one of the card's subtasks:
/// `card_id` is that subtask; the other keys are as in `items`.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct CardSubtaskItemShape {
    /// The subtask it names.
    pub card_id: String,
    pub id: String,
    /// Free: the queue's deciding kinds.
    pub kind: String,
    pub status: ProposalState,
    /// A question's or a decision's text, a discrepancy's summary.
    pub summary: String,
    /// A question's gist, in plain words; `null` on any other kind.
    pub gist: Option<String>,
    /// Why a question matters; `null` on any other kind.
    pub matters: Option<String>,
    pub working_answer: Option<String>,
    /// A decision's why.
    pub why: Option<String>,
    pub author: ProposalAuthor,
    pub created_at: String,
    pub updated_at: String,
    /// When its open stage was staged; `null` when none.
    pub staged_at: Option<String>,
    pub decided_by: Option<String>,
    pub decided_at: Option<String>,
    /// An approval's note, a rejection's reason: its answer.
    pub decision_note: Option<String>,
    pub record_id: Option<String>,
    pub record_path: Option<String>,
    pub record_title: Option<String>,
}

/// Who decides what a subtask's brief leaves open; it decides nothing.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum CardMandateShape {
    Binding,
    Open,
}

/// One direct target as a card last saw it.
#[derive(JsonSchema)]
pub(crate) struct CardFrozenShape {
    pub id: String,
    pub rev: Option<u32>,
    pub norm_hash: Option<String>,
    /// The target and the ID sections nested in it, the hash a mark compares.
    pub within_hash: Option<String>,
    /// Hashes an editorial apply vouched for since, of the kind this entry
    /// compares.
    pub also: Vec<String>,
}

/// One `T-` task a card links, as the read serves it: `status`, `title`
/// and `stale` all `null` when this server cannot read the task (a note
/// starting with its ID says why); `stale` alone when only its staleness
/// cannot be told.
#[derive(JsonSchema)]
pub(crate) struct CardTaskShape {
    pub id: String,
    pub status: Option<TaskState>,
    pub title: Option<String>,
    pub stale: Option<bool>,
}

#[derive(JsonSchema)]
pub(crate) struct CardEvidenceShape {
    pub kind: CardEvidenceKind,
    pub value: String,
    pub by: String,
    pub at: String,
}

/// What an evidence entry is: a reference, never a binary.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum CardEvidenceKind {
    Url,
    Path,
    Build,
    Note,
}

#[derive(JsonSchema)]
pub(crate) struct CardAcceptanceShape {
    pub by: String,
    pub at: String,
    pub note: Option<String>,
    pub verdict: CardVerdictShape,
    /// The direct targets a departing accept names.
    pub departs: Vec<String>,
    /// The discrepancy a departing accept made.
    pub discrepancy: Option<String>,
}

/// What an accept says of the result against its brief.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum CardVerdictShape {
    Briefed,
    Departs,
}

#[derive(JsonSchema)]
pub(crate) struct CardCancellationShape {
    pub by: String,
    pub at: String,
    pub reason: String,
}

#[derive(JsonSchema)]
pub(crate) struct CardEventShape {
    pub seq: i64,
    #[schemars(rename = "type")]
    pub event_type: String,
    pub at: String,
    /// As stored.
    pub payload: Value,
}

/// `spec card new|edit|move --json`, a refusal too.
#[derive(JsonSchema)]
pub(crate) struct CardWriteDocument {
    pub id: Option<String>,
    pub flow: Option<String>,
    pub column: Option<String>,
    pub position: Option<u64>,
    pub revision: Option<String>,
    pub allowed: Vec<CardAllowedShape>,
    /// A refusal's reason last.
    pub notes: Vec<String>,
}

/// `spec card split --json` (`docs/features/department-split.md`
/// "Acceptance criteria", S8): written, planned (every `id` null) or
/// refused (`parent` null, `children` empty, the reason the last note).
#[derive(JsonSchema)]
pub(crate) struct CardSplitDocument {
    pub dry_run: bool,
    pub parent: Option<CardSplitParentShape>,
    pub children: Vec<CardSplitChildShape>,
    /// Who accepts each card's result; a dry run's unjudged.
    pub reviewer: Option<String>,
    /// The plan's notes; a refusal's reason last.
    pub notes: Vec<String>,
}

/// A split's parent: made by it, or a stored card it never writes.
#[derive(JsonSchema)]
pub(crate) struct CardSplitParentShape {
    pub id: Option<String>,
    pub created: bool,
    pub title: String,
    pub discipline: Option<String>,
    pub flow: String,
    /// The flow's title; untitled, its name.
    pub flow_title: String,
    pub column: String,
    pub targets: Vec<String>,
}

/// One subtask of a split.
#[derive(JsonSchema)]
pub(crate) struct CardSplitChildShape {
    pub id: Option<String>,
    pub discipline: String,
    pub flow: String,
    pub flow_title: String,
    pub column: String,
    pub targets: Vec<String>,
    pub from: SplitTargetsFrom,
    /// A split row the scope matched lists its discipline.
    pub suggested: bool,
    /// The mandate its discipline was given; `null`: none.
    pub mandate: Option<CardMandateShape>,
}

/// Where a subtask's targets come from: its rows' kinds, or the parent.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum SplitTargetsFrom {
    Kinds,
    Parent,
}

// ----------------------------------------------------------------- roadmap
//
// `spec roadmap --json` (`docs/canon/spec-roadmap.md` "Command"): the
// project's releases, priorities, units and statuses are free strings, as
// its `[roadmap]` and its items write them.

/// `spec roadmap --json`: the whole plan's keys, then what is shown.
#[derive(JsonSchema)]
pub(crate) struct RoadmapDocument {
    /// `release` as given; `null` without one.
    pub release: Option<String>,
    /// `pool: true`: the pool and the unplaced items only.
    pub pool: bool,
    /// Why `release` lists nothing (the result is then an error); `null`
    /// otherwise.
    pub reason: Option<String>,
    /// `[roadmap] prefix`.
    pub prefix: String,
    /// `[roadmap] dir`.
    pub dir: String,
    /// `[roadmap] unit`, verbatim.
    pub unit: Option<String>,
    /// The first release holding an open item.
    pub current: Option<String>,
    pub counts: RoadmapCounts,
    /// The releases from the first through `[roadmap] mvp_cut`; `null`
    /// without it.
    pub cut: Option<RoadmapCut>,
    /// Every release.
    pub total: RoadmapSum,
    /// The groups whose header is shown, in order.
    pub groups: Vec<RoadmapGroup>,
    /// This repository's open tasks executing no open item, as shown.
    pub pool_tasks: Vec<RoadmapPoolTask>,
    /// The plan's notes.
    pub notes: Vec<String>,
    pub truncated: bool,
    /// The listed items and pool tasks not shown.
    pub omitted: usize,
}

#[derive(JsonSchema)]
pub(crate) struct RoadmapCounts {
    pub open: usize,
    pub done: usize,
}

#[derive(JsonSchema)]
pub(crate) struct RoadmapCut {
    pub release: String,
    pub min: u64,
    pub max: u64,
    pub unestimated: u64,
}

/// The estimated bounds added; `unestimated` the open items without one.
#[derive(JsonSchema)]
pub(crate) struct RoadmapSum {
    pub min: u64,
    pub max: u64,
    pub unestimated: u64,
}

#[derive(JsonSchema)]
pub(crate) struct RoadmapGroup {
    pub group: RoadmapGroupKind,
    /// A release's name; `null` for the pool and the unplaced items.
    pub name: Option<String>,
    pub current: bool,
    pub mvp_cut: bool,
    pub open: usize,
    pub done: usize,
    /// Over its open items.
    pub sum: RoadmapSum,
    /// Its open items shown, in order.
    pub items: Vec<RoadmapItem>,
}

/// A group of the plan.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum RoadmapGroupKind {
    Release,
    Pool,
    Unplaced,
}

#[derive(JsonSchema)]
pub(crate) struct RoadmapItem {
    /// 1-based within its release; `null` outside one.
    pub position: Option<usize>,
    pub id: String,
    pub title: Option<String>,
    pub path: String,
    /// `status:` as written.
    pub status: Option<String>,
    /// `release:` as written; `null` when absent or no string.
    pub release: Option<String>,
    /// `priority:` as written.
    pub priority: Option<String>,
    /// `null`: unestimated.
    pub estimate: Option<RoadmapEstimate>,
    /// The open items it depends on, in written order.
    pub waits_on: Vec<String>,
    /// A member of a `depends_on` cycle of its release.
    pub cycle: bool,
    /// This repository's open tasks executing it, by number.
    pub tasks: Vec<RoadmapItemTask>,
}

#[derive(JsonSchema)]
pub(crate) struct RoadmapEstimate {
    pub min: u64,
    pub max: u64,
}

#[derive(JsonSchema)]
pub(crate) struct RoadmapItemTask {
    pub id: String,
    pub status: TaskState,
}

#[derive(JsonSchema)]
pub(crate) struct RoadmapPoolTask {
    pub id: String,
    pub status: TaskState,
    pub title: Option<String>,
    /// As stored: IDs, or an id-less document's path.
    pub targets: Vec<String>,
}

// ------------------------------------------------------------------ impact
//
// `spec impact REF | --symbol QPATH | --since REV | --task T [--depth N]
// --json`, `get_impact`'s document: the nodes as `spec graph`'s node
// object, the rows as the reads show them; a node's kind, an item's kind
// and a layer are free strings. `revision`, `delta` and `truncated.delta`
// are `--since`'s (and `--task`'s); `delta.renamed` is always `null`;
// `claims`, `truncated.outside` and `truncated.mentions` are `--task`'s
// (`docs/features/task-claims.md` "Data").

/// `spec impact --json`.
#[derive(JsonSchema)]
pub(crate) struct ImpactDocument {
    pub input: ImpactInput,
    /// Why the REF or the symbol names nothing (the result is then an
    /// error); `null` otherwise.
    pub reason: Option<String>,
    /// `since`'s commit, its full ID; `null` for `id` and `symbol`, and
    /// when the result is an error.
    pub revision: Option<String>,
    /// `depth` as given; `null`: unbounded.
    pub depth: Option<usize>,
    pub seeds: ImpactSeeds,
    /// `since`'s printed code items changed since the commit; `null` for
    /// `id` and `symbol`, and when the result is an error.
    pub delta: Option<ImpactDelta>,
    /// Links of a followed type written in generated or Tier 3 files, not
    /// followed.
    pub left_out: LeftOut,
    /// The printed nodes by distance, path and position; distance 0 the
    /// seeds.
    pub nodes: Vec<ImpactNode>,
    /// The printed `[[tested]]` blocks of the reached nodes and the
    /// sections within them, by node, as `spec verify` judges them now;
    /// `null` without a `[code]` table, when the rows were not judged or
    /// the blocks could not be (a note says why), and when the result is
    /// an error.
    pub tested: Option<Vec<VerifyTested>>,
    /// The printed code bindings of any relation but `verifies`, in
    /// verify's row order; `null` without a `[code]` table or when the
    /// code layer could not be read (a note says why).
    pub symbols: Option<Vec<BindingRowShape>>,
    /// The printed `verifies` bindings, in verify's row order; `null` as
    /// `symbols`.
    pub tests: Option<Vec<BindingRowShape>>,
    /// The printed open tasks of this repository naming a reached node, by
    /// number.
    pub tasks: Vec<ImpactTask>,
    /// The printed cards not cancelled with a target in the reached nodes
    /// or the sections within them, by number.
    pub cards: Vec<ImpactCard>,
    pub notes: Vec<String>,
    /// The items of each list the cut left out; `null` when uncut.
    pub truncated: Option<ImpactTruncated>,
    /// The code files the read's code walk covered; `null` without a
    /// `[code]` table or when the code layer could not be read (no row
    /// read: a bad `[code]`, an incomplete walk, the data directory);
    /// `symbol`'s lookup walk's when the rows' read none.
    pub code: Option<CodeCount>,
    // `docs/features/task-claims.md` "Acceptance criteria", TC6.
    /// `task_id`'s claims on the changed code items; `null` for `id`,
    /// `symbol` and `since`, and when the result is an error.
    pub claims: Option<ImpactClaims>,
}

/// The input as given: one of `ref`, `symbol`, `since` and `task`.
#[derive(JsonSchema)]
pub(crate) struct ImpactInput {
    #[schemars(rename = "ref")]
    pub reference: Option<String>,
    pub symbol: Option<String>,
    pub since: Option<String>,
    pub task: Option<String>,
}

/// The rules claimed on the code a task changed since its approval's
/// commit, each in the task's context or outside it.
#[derive(JsonSchema)]
pub(crate) struct ImpactClaims {
    pub task: String,
    pub status: TaskState,
    /// The snapshot's commit, its full ID; `null` before approval (nothing
    /// compared, a note says so).
    pub base: Option<String>,
    pub counts: ImpactClaimCounts,
    /// The printed claims outside the task's context, in site order.
    pub outside: Vec<ImpactOutside>,
    /// The printed mentions on changed items, in site order, at most
    /// `TASK_CLAIMS_MENTIONS_MAX`.
    pub mentions: Vec<ImpactMention>,
    /// The mentions past that cap.
    pub mentions_more: usize,
}

#[derive(JsonSchema)]
pub(crate) struct ImpactClaimCounts {
    /// Claimed nodes on changed items: in context and outside.
    pub claims: usize,
    pub in_context: ImpactInContext,
    pub outside: usize,
    /// Distinct IDs on changed items naming no node.
    pub unresolved: usize,
    /// Distinct nodes `verifies` markers on changed items name.
    pub verifies: usize,
    /// Nodes claimed only on the changed files' module or unchanged items.
    pub file_level: usize,
    /// Mentioned nodes, listed and past the cap.
    pub mentions: usize,
}

/// The claims in context, each by its first reason.
#[derive(JsonSchema)]
pub(crate) struct ImpactInContext {
    pub targets: usize,
    pub affected: usize,
    pub bundle: usize,
    pub base_claims: usize,
}

/// A claim outside the task's context: its node, its claim site.
#[derive(JsonSchema)]
pub(crate) struct ImpactOutside {
    /// Its ID, else its path.
    pub id: String,
    /// Free: the project's kinds.
    pub kind: Option<String>,
    pub title: Option<String>,
    pub path: String,
    pub line: usize,
    /// A document's summary; `null` for a section or none.
    pub summary: Option<String>,
    pub relation: ClaimRelation,
    pub file: String,
    pub symbol: String,
    /// The item's kind as the code layer names it.
    pub item_kind: String,
    pub item_line: usize,
    /// The marker is absent at the base on that item.
    pub added: bool,
    /// Its `verifies` bindings and those of the sections within it, in
    /// verify's row order (`[]`: no test reaches it); `null` when the
    /// code layer could not be read.
    pub tests: Option<Vec<BindingRowShape>>,
}

/// A resolving ID in a comment of a changed item, not a marker.
#[derive(JsonSchema)]
pub(crate) struct ImpactMention {
    /// The node's ID, else its path.
    pub id: String,
    pub file: String,
    pub line: usize,
    pub symbol: String,
    /// The item's kind as the code layer names it.
    pub item_kind: String,
}

/// The code items the commit and the files on disk differ by, each list
/// in file, line and symbol order.
#[derive(JsonSchema)]
pub(crate) struct ImpactDelta {
    pub added: Vec<ImpactDeltaItem>,
    pub removed: Vec<ImpactDeltaItem>,
    pub changed: Vec<ImpactDeltaItem>,
    /// Never filled.
    pub renamed: AlwaysNull,
}

/// A code item, or a file compared whole (its path as `symbol`).
#[derive(JsonSchema)]
pub(crate) struct ImpactDeltaItem {
    pub file: String,
    pub symbol: String,
    /// The item's kind as the code layer names it.
    pub item_kind: String,
    /// The disk's line; the commit's for a removed item.
    pub line: usize,
}

#[derive(JsonSchema)]
pub(crate) struct ImpactSeeds {
    /// The printed nodes at distance 0, by ID, else path.
    pub nodes: Vec<String>,
    /// The printed code items `symbol` names at the lookup's best tier;
    /// `null` for `id` and `since`.
    pub symbols: Option<Vec<ImpactSeedSymbol>>,
}

#[derive(JsonSchema)]
pub(crate) struct ImpactSeedSymbol {
    pub qpath: String,
    /// The item's kind as the code layer names it.
    pub item_kind: String,
    pub path: String,
    pub start_line: usize,
    pub end_line: usize,
    pub tier: CodeTier,
}

/// A node reached, as `spec graph` lists it.
#[derive(JsonSchema)]
pub(crate) struct ImpactNode {
    pub id: Option<String>,
    /// Free: the project's kinds.
    pub kind: Option<String>,
    pub title: Option<String>,
    pub path: String,
    pub line: usize,
    pub distance: usize,
    pub archived: bool,
}

#[derive(JsonSchema)]
pub(crate) struct ImpactTask {
    pub id: String,
    pub status: TaskState,
    pub title: Option<String>,
    /// The reached nodes it names (ID, else path), in radius order.
    pub nodes: Vec<String>,
}

/// A card with a target in the reached set.
#[derive(JsonSchema)]
pub(crate) struct ImpactCard {
    pub id: String,
    pub flow: String,
    pub column: String,
    pub title: String,
    pub mark: TraceMark,
    /// The target a suspect, correcting or departed mark is on.
    pub on: Option<String>,
    pub discrepancy: Option<String>,
    pub correction: Option<String>,
    /// The reached nodes it names (ID, else path), in radius order.
    pub nodes: Vec<String>,
}

/// What the cut left out of each list; `null` for a `null` list.
#[derive(JsonSchema)]
pub(crate) struct ImpactTruncated {
    pub nodes: usize,
    pub tested: Option<usize>,
    pub symbols: Option<usize>,
    pub tests: Option<usize>,
    pub tasks: usize,
    pub cards: usize,
    pub seeds: Option<usize>,
    pub delta: Option<usize>,
    /// `task_id`'s outside claims and mentions; `null` otherwise.
    pub outside: Option<usize>,
    pub mentions: Option<usize>,
}

// -------------------------------------------------------------------- code
//
// The code reads' documents (`docs/canon/spec-cli-refs.md` "JSON",
// `docs/canon/symbol-reads.md` "spec symbols", "spec unmapped"): the CLI's
// closed words are enums; what the code or the project names (an item's
// kind, a layer, a category, a level, a node's kind) is a free string.

/// The code files a read covered.
#[derive(JsonSchema)]
pub(crate) struct CodeCount {
    /// Code files read and analysed.
    pub files: usize,
    pub rs: usize,
    pub ron: usize,
    /// Files and names skipped for not being UTF-8.
    pub skipped: usize,
}

/// How a marker relates its code to its node.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum MarkerRelation {
    Implements,
    Verifies,
    Configures,
    Assumes,
}

/// How a written ID fared.
#[derive(JsonSchema)]
#[schemars(rename_all = "snake_case")]
pub(crate) enum IdState {
    Resolved,
    Alias,
    Ambiguous,
    Homoglyph,
    OtherProject,
    Queue,
    Dangling,
}

/// A marker's written revision against its node's.
#[derive(JsonSchema)]
#[schemars(rename_all = "snake_case")]
pub(crate) enum RevState {
    Unversioned,
    BadRev,
    RevUnknown,
    Current,
    SpecAhead,
    Predated,
}

/// A marker's level list: the default, declared, or why it is invalid.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum LevelsState {
    Default,
    Declared,
    Unclosed,
    Unknown,
    Duplicate,
    Empty,
}

/// Why a name is shown, not resolved.
#[derive(JsonSchema)]
#[schemars(rename_all = "snake_case")]
pub(crate) enum CodeAmbiguity {
    PathAttribute,
    Unrooted,
    Duplicate,
}

/// What a marker binds, or where a mention belongs.
#[derive(JsonSchema)]
#[schemars(rename_all = "snake_case")]
pub(crate) enum BindingKind {
    Item,
    Module,
    Ron,
    Unanchored,
    CannotVerify,
    File,
}

/// A marker's or a mention's binding, every key present.
#[derive(JsonSchema)]
pub(crate) struct CodeBinding {
    pub kind: BindingKind,
    /// An item's or a module's qpath; a data anchor as `<path>#<field path>`.
    pub qpath: Option<String>,
    /// The item's kind as the code layer names it.
    pub item_kind: Option<String>,
    /// An item's first line.
    pub line: Option<usize>,
    pub ambiguity: Option<CodeAmbiguity>,
    /// Why nothing is bound, or why it cannot be verified.
    pub category: Option<String>,
}

/// `spec refs --json`.
#[derive(JsonSchema)]
pub(crate) struct RefsDocument {
    /// The REF as given.
    #[schemars(rename = "ref")]
    pub reference: String,
    /// Why the REF names nothing (the result is then an error); `null`
    /// otherwise.
    pub reason: Option<String>,
    pub notes: Vec<String>,
    pub nodes: Vec<RefsNode>,
    /// `null` when the REF names nothing.
    pub code: Option<CodeCount>,
    /// `null` when the REF names nothing.
    pub omitted: Option<RefsOmitted>,
}

#[derive(JsonSchema)]
pub(crate) struct RefsNode {
    pub id: Option<String>,
    pub kind: Option<String>,
    pub title: Option<String>,
    pub path: String,
    pub line: usize,
    /// Written, else 1; `null` when written but unreadable.
    pub rev: Option<u32>,
    pub rev_written: bool,
    pub markers: Vec<RefsMarker>,
    pub mentions: Vec<RefsMention>,
}

#[derive(JsonSchema)]
pub(crate) struct RefsMarker {
    pub relation: MarkerRelation,
    pub path: String,
    pub line: usize,
    pub column: usize,
    /// The ID and the revision as written.
    pub token: String,
    pub id: String,
    pub rev: Option<u32>,
    pub id_state: IdState,
    /// The Latin form of a look-alike ID.
    pub fix: Option<String>,
    pub rev_state: RevState,
    /// `null` when the list is invalid.
    pub levels: Option<Vec<String>>,
    pub levels_state: LevelsState,
    pub note: Option<String>,
    pub binding: CodeBinding,
}

#[derive(JsonSchema)]
pub(crate) struct RefsMention {
    pub path: String,
    pub line: usize,
    pub column: usize,
    pub written: String,
    pub id_state: IdState,
    pub fix: Option<String>,
    pub binding: CodeBinding,
}

/// The rows the cap left out.
#[derive(JsonSchema)]
pub(crate) struct RefsOmitted {
    pub markers: usize,
    pub mentions: usize,
}

/// `spec symbols`' one form.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum CodeForm {
    Query,
    Node,
    File,
    At,
}

/// What a target is.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum CodeTarget {
    Item,
    Module,
    Ron,
    File,
}

// `get_impact`'s seeds keep these three words; `find_symbols` has its own
// four (`SymbolsTier`).
/// How a target meets the query, the best first.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum CodeTier {
    Exact,
    Suffix,
    Name,
}

/// How a `find_symbols` target meets the query, the best first: the
/// moniker tier after an exact path.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum SymbolsTier {
    Exact,
    Moniker,
    Suffix,
    Name,
}

/// An item's state in the stored advisory snapshot: the joined row's
/// state, `unmatched` (its file unchanged since the run, no row joins
/// it) or `unseen` (its file not in the run, or changed since).
#[derive(JsonSchema)]
#[schemars(rename_all = "snake_case")]
pub(crate) enum SnapshotState {
    Moniker,
    Local,
    #[schemars(rename = "none")]
    NoMoniker,
    Unresolved,
    NotLoaded,
    Unmatched,
    Unseen,
}

/// The stored advisory snapshot's freshness against the tree now.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum SnapshotFreshness {
    Fresh,
    Stale,
}

/// The stored advisory snapshot a `find_symbols` answer shows: its
/// freshness and the run's row.
#[derive(JsonSchema)]
pub(crate) struct SymbolsLayerC {
    pub state: SnapshotFreshness,
    pub protocol: u32,
    pub ra_ap: String,
    pub host: String,
    /// The run's distinct known toolchains, byte-sorted.
    pub toolchains: Vec<String>,
    pub degraded: bool,
    pub workspaces: u32,
    pub files: u64,
    pub items: u64,
}

/// `spec symbols --json`.
#[derive(JsonSchema)]
pub(crate) struct SymbolsDocument {
    pub form: CodeForm,
    /// The query as given; `null` in the other forms.
    pub query: Option<String>,
    /// The node's REF as given; `null` in the other forms.
    pub node: Option<String>,
    /// The file's path (file, at); `null` in the other forms.
    pub path: Option<String>,
    /// The line (at); `null` in the other forms.
    pub line: Option<usize>,
    /// Why the node's REF names nothing (the result is then an error);
    /// `null` otherwise.
    pub reason: Option<String>,
    pub notes: Vec<String>,
    pub symbols: Vec<SymbolsTarget>,
    /// Every target the form names, the limit's cut included.
    pub total: usize,
    /// `null` when the REF names nothing.
    pub omitted: Option<SymbolsOmitted>,
    /// `null` when the REF names nothing.
    pub code: Option<CodeCount>,
    /// `null` without a stored advisory snapshot and when the REF names
    /// nothing.
    pub layer_c: Option<SymbolsLayerC>,
}

#[derive(JsonSchema)]
pub(crate) struct SymbolsTarget {
    pub target: CodeTarget,
    /// An item's or a module's qpath; a data path as `<path>#<field path>`;
    /// a file target's path.
    pub qpath: String,
    pub name: Option<String>,
    pub discriminator: Option<String>,
    /// The item's kind as the code layer names it.
    pub item_kind: Option<String>,
    pub path: String,
    pub start_line: Option<usize>,
    pub end_line: Option<usize>,
    pub signature: Option<String>,
    pub ambiguity: Option<CodeAmbiguity>,
    /// The layer whose rules made the row.
    pub layer: Option<String>,
    /// The query form only.
    pub tier: Option<SymbolsTier>,
    /// The mentions bound to the target itself.
    pub mentions: Option<usize>,
    pub bindings: Vec<SymbolsBinding>,
    /// The role rows shown on an item, by layer, word, path, line; an
    /// empty list on a module, a data path or a file target; `null` when
    /// the project's code table lists no frameworks.
    pub roles: Option<Vec<SymbolsRole>>,
    /// An item's state in the stored advisory snapshot; `null` without
    /// one and on a module, a data path or a file target.
    pub c_state: Option<SnapshotState>,
    /// The item's shown moniker, `<raw> #<value>` when several items of
    /// its file share one; `null` unless `c_state` is moniker.
    pub moniker: Option<String>,
    /// Whether the moniker agrees with the item's package target and
    /// modules; `null` where neither is judged.
    pub agrees: Option<bool>,
}

/// One role row of a target, every key present; each value a free string
/// or integer, as the code layer gives it.
#[derive(JsonSchema)]
pub(crate) struct SymbolsRole {
    /// The row's word.
    pub role: String,
    /// The layer whose rules made the row.
    pub layer: String,
    /// The row's own file.
    pub path: String,
    /// The row's own line.
    pub line: usize,
    /// Where the row was read.
    pub source: String,
    /// How its subject is written; `null` when the row has none.
    pub form: Option<String>,
    /// What text the row was read from.
    pub origin: String,
    /// The group stored with the row; `null` when it has none.
    pub group: Option<String>,
    /// Linked, ambiguous, or the row's certainty.
    pub state: String,
    /// Why the row is uncertain; `null` otherwise.
    pub detail: Option<String>,
    /// How many targets an ambiguous row names; `null` otherwise.
    pub candidates: Option<usize>,
}

#[derive(JsonSchema)]
pub(crate) struct SymbolsBinding {
    pub relation: MarkerRelation,
    pub line: usize,
    pub column: usize,
    pub token: String,
    pub id: String,
    pub rev: Option<u32>,
    pub id_state: IdState,
    pub fix: Option<String>,
    pub rev_state: RevState,
    pub levels: Option<Vec<String>>,
    pub levels_state: LevelsState,
    pub note: Option<String>,
    /// The IDs of the nodes the marker is listed under, `, `-joined.
    pub node: Option<String>,
}

/// The targets the cap left out.
#[derive(JsonSchema)]
pub(crate) struct SymbolsOmitted {
    pub symbols: usize,
}

/// `spec unmapped --json`.
#[derive(JsonSchema)]
pub(crate) struct UnmappedDocument {
    /// The path as given, a trailing `/` dropped; `null` for every root.
    pub path: Option<String>,
    pub rows: Vec<UnmappedRow>,
    /// The sums over the path (every root without one); a file: its row.
    pub total: UnmappedRow,
    /// A file's unmapped items, in source order.
    pub unmapped: Vec<UnmappedItem>,
    pub notes: Vec<String>,
    pub omitted: UnmappedOmitted,
    pub code: CodeCount,
}

#[derive(JsonSchema)]
pub(crate) struct UnmappedRow {
    /// No trailing `/`; `null` for the total of every root.
    pub path: Option<String>,
    pub dir: bool,
    pub units: usize,
    pub mapped: usize,
    /// The mapped units in percent, one decimal, half up; `null` without a
    /// unit.
    pub percent: Option<f64>,
    pub mentioned: usize,
}

#[derive(JsonSchema)]
pub(crate) struct UnmappedItem {
    pub qpath: String,
    pub item_kind: String,
    pub path: String,
    /// Its first line.
    pub line: usize,
}

/// The rows and items the cap left out.
#[derive(JsonSchema)]
pub(crate) struct UnmappedOmitted {
    pub rows: usize,
    pub unmapped: usize,
}

// ------------------------------------------------------------------ verify
//
// `spec verify --node REF [--symbol QPATH] --json`, `check_binding`'s
// document (`docs/canon/spec-verify-output.md`, `docs/canon/spec-verify.md`
// "States", `docs/canon/spec-verify-anchors.md`; the CLI's `VerifyJson`,
// key for key): the CLI's closed words are enums; an item's kind, a
// category, a detail and a level are free strings. Under `--node` the
// base, the task, `delta.symbols` and `delta.tests_reaching` are always
// `null`.

/// `spec verify --node --json`.
#[derive(JsonSchema)]
pub(crate) struct VerifyDocument {
    /// The mode the verdict used; `null` when the config's mode cannot be
    /// read.
    pub mode: Option<VerifyMode>,
    /// No base: the working tree alone.
    pub base: AlwaysNull,
    /// No task.
    pub task: AlwaysNull,
    /// The IDs (a holder without one: its citation) of the nodes the REF names, in holder order.
    pub node: Vec<String>,
    /// The symbol the rows are kept to; `null` without one.
    pub symbol: Option<String>,
    pub verdict: VerifyVerdict,
    pub counts: VerifyCounts,
    pub cascade: VerifyCascade,
    /// The rows printed, `ok` ones too, in key order.
    pub rows: Vec<VerifyRowShape>,
    pub delta: VerifyDelta,
    /// Each `[[tested]]` block of the nodes the REF names, by node: its
    /// state now, judged over all their bindings; never a verdict, a count
    /// or an exit. `null` with a run cause, or when the blocks could not be
    /// judged (a hashing failure: one note `tested: <cause>`).
    pub tested: Option<Vec<VerifyTested>>,
    /// The run causes, in order.
    pub cannot: Vec<String>,
    pub notes: Vec<String>,
    pub omitted: VerifyOmitted,
}

/// One `[[tested]]` block: the evidence of SpecEngine's own passing test
/// run, and its state now.
#[derive(JsonSchema)]
pub(crate) struct VerifyTested {
    /// The node's canonical ID.
    pub node: String,
    pub state: VerifyTestedState,
    /// A stale block's `spec_changed` or `code_changed`, an unverifiable
    /// one's word; `null` otherwise.
    pub category: Option<String>,
    /// The revision the block vouches for.
    pub rev: u32,
    /// The node's revision now; `null` when gone or unreadable.
    pub node_rev: Option<u32>,
    /// The commit the tests passed at.
    pub commit: String,
    pub verified_at: String,
}

/// A `[[tested]]` block's state now.
#[derive(JsonSchema)]
#[schemars(rename_all = "snake_case")]
pub(crate) enum VerifyTestedState {
    Verified,
    Stale,
    Unverifiable,
    NodeGone,
}

/// A verify mode.
#[derive(JsonSchema)]
#[schemars(rename_all = "kebab-case")]
pub(crate) enum VerifyMode {
    Observe,
    EnforceIntroduced,
    Enforce,
}

/// What a run says.
#[derive(JsonSchema)]
#[schemars(rename_all = "kebab-case")]
pub(crate) enum VerifyVerdict {
    Clean,
    Observed,
    Blocked,
    CannotVerify,
}

/// Every count over the rows kept, the printed and the cut ones.
#[derive(JsonSchema)]
pub(crate) struct VerifyCounts {
    pub rows: usize,
    pub ok: usize,
    pub fix: usize,
    pub check: usize,
    pub cannot: usize,
    pub pre_existing: usize,
    pub skipped: usize,
}

/// How the rows with a lock entry were compared.
#[derive(JsonSchema)]
pub(crate) struct VerifyCascade {
    pub by_blob: usize,
    pub by_ast: usize,
}

/// One row: a lock key (a keyless one: `kind`, `symbol`, `item_kind`
/// `null`), its state, class and facts.
#[derive(JsonSchema)]
pub(crate) struct VerifyRowShape {
    pub node: String,
    pub relation: MarkerRelation,
    pub file: String,
    pub kind: Option<VerifyKind>,
    pub symbol: Option<String>,
    /// The item's kind as the code layer names it.
    pub item_kind: Option<String>,
    pub state: VerifyState,
    pub category: Option<String>,
    pub detail: Option<String>,
    /// `null` for a row that holds.
    pub class: Option<VerifyClass>,
    pub pre_existing: bool,
    pub markers: Vec<VerifyMarker>,
    /// The node's revision; `null` unknown or no node.
    pub node_rev: Option<u32>,
    pub lock: Option<VerifyLock>,
    /// `null` without a lock entry, decided earlier, or nothing compared.
    pub compared: Option<VerifyCompared>,
    pub levels: Option<VerifyLevels>,
    /// `null` without a lock entry, or when the row cannot be verified.
    pub anchor: Option<VerifyAnchor>,
}

/// What a lock entry binds.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum VerifyKind {
    Item,
    Module,
    Ron,
}

/// A row's state.
#[derive(JsonSchema)]
#[schemars(rename_all = "snake_case")]
pub(crate) enum VerifyState {
    CannotVerify,
    Predated,
    BadMarker,
    BrokenBinding,
    Unlocked,
    SpecAhead,
    CodeAhead,
    Conflict,
    Ok,
}

/// A finding's class.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum VerifyClass {
    Fix,
    Check,
    Cannot,
}

/// How a row's code was compared with its lock entry.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum VerifyCompared {
    Blob,
    Ast,
}

/// One marker of a row: its line and written revision (`null`:
/// unversioned or malformed).
#[derive(JsonSchema)]
pub(crate) struct VerifyMarker {
    pub line: usize,
    pub rev: Option<u32>,
}

/// A row's lock entry.
#[derive(JsonSchema)]
pub(crate) struct VerifyLock {
    pub rev: u32,
    pub commit: String,
    pub verified_at: String,
}

/// A row's levels: the entry's, its markers' united, and those whose
/// digest changed (`null` when none was compared).
#[derive(JsonSchema)]
pub(crate) struct VerifyLevels {
    pub lock: Vec<String>,
    pub markers: Vec<String>,
    pub changed: Option<Vec<String>>,
}

/// Where a row's binding is: a moved row's old place, an ambiguous row's
/// candidates.
#[derive(JsonSchema)]
pub(crate) struct VerifyAnchor {
    pub state: VerifyAnchorState,
    pub from: Option<VerifyPlace>,
    pub candidates: Option<Vec<VerifyPlace>>,
}

/// How a row's binding was found.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum VerifyAnchorState {
    Exact,
    Moved,
    Ambiguous,
    Lost,
}

/// A binding's place: its key without the node and relation.
#[derive(JsonSchema)]
pub(crate) struct VerifyPlace {
    pub file: String,
    pub kind: VerifyKind,
    pub symbol: String,
    /// The item's kind as the code layer names it.
    pub item_kind: Option<String>,
}

/// The bindings that moved, are ambiguous, lost or stale, and the nodes
/// with a finding, over the rows not pre-existing.
#[derive(JsonSchema)]
pub(crate) struct VerifyDelta {
    pub symbols: AlwaysNull,
    pub bindings: VerifyBindings,
    pub affected_nodes: Vec<String>,
    pub tests_reaching: AlwaysNull,
}

#[derive(JsonSchema)]
pub(crate) struct VerifyBindings {
    pub moved: Vec<VerifyMoved>,
    pub ambiguous: Vec<VerifyKey>,
    pub lost: Vec<VerifyKey>,
    pub stale: Vec<VerifyKey>,
}

/// A moved binding: its lock entry's key and its own.
#[derive(JsonSchema)]
pub(crate) struct VerifyMoved {
    pub from: VerifyKey,
    pub to: VerifyKey,
}

/// A row's key.
#[derive(JsonSchema)]
pub(crate) struct VerifyKey {
    pub node: String,
    pub relation: MarkerRelation,
    pub file: String,
    pub kind: Option<VerifyKind>,
    pub symbol: Option<String>,
    pub item_kind: Option<String>,
}

/// The rows the cut left out.
#[derive(JsonSchema)]
pub(crate) struct VerifyOmitted {
    pub rows: usize,
}

// -------------------------------------------------------------- collisions

/// distinct: the two do not collide; reported: filed as a proposal.
#[derive(JsonSchema)]
#[schemars(rename_all = "lowercase")]
pub(crate) enum CollisionVerdict {
    Distinct,
    Reported,
}

/// One judged pair, as the agent gives it (agent-written data).
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct MarkPair {
    /// One side's name as get_collisions gives it: its id, else its path.
    pub a: String,
    /// That side's norm_hash as listed.
    pub a_norm: String,
    /// The other side's name.
    pub b: String,
    /// The other side's norm_hash as listed.
    pub b_norm: String,
    pub verdict: CollisionVerdict,
    /// The PR- ID a reported pair was filed as; none for distinct.
    pub proposal: Option<String>,
}

/// `spec collisions --json` (task spec `collision-pass` CP8): the verdict
/// closed, kinds and names free.
#[derive(JsonSchema)]
pub(crate) struct CollisionsDocument {
    pub project: String,
    pub kinds: Vec<String>,
    pub any_kind: bool,
    pub limit: usize,
    pub pairs: Vec<CollisionPairShape>,
    /// The qualifying pairs not listed.
    pub left: usize,
    /// The nodes without a norm_hash, never paired.
    pub skipped: usize,
    pub notes: Vec<String>,
}

/// One pair that may collide.
#[derive(JsonSchema)]
pub(crate) struct CollisionPairShape {
    /// The side first by (path, ord).
    pub a: PairSideShape,
    pub b: PairSideShape,
    pub score: u32,
    /// Title likeness, per mille.
    pub titles: u32,
    /// The link targets both hold.
    pub shared: usize,
    pub shared_targets: Vec<String>,
    /// The verdict it had before either side changed; `null` when none.
    pub marked: Option<PairMarkedShape>,
    pub reason: String,
}

/// One side of a pair.
#[derive(JsonSchema)]
pub(crate) struct PairSideShape {
    pub id: Option<String>,
    pub path: String,
    pub ord: usize,
    pub kind: String,
    pub title: Option<String>,
    pub norm_hash: String,
}

/// A verdict whose norms no longer hold.
#[derive(JsonSchema)]
pub(crate) struct PairMarkedShape {
    pub verdict: CollisionVerdict,
    pub proposal: Option<String>,
    pub at: String,
}

/// `spec collisions mark --json`: written, or refused (both 0, the reason
/// the last note).
#[derive(JsonSchema)]
pub(crate) struct MarkDocument {
    pub marked: usize,
    pub replaced: usize,
    pub notes: Vec<String>,
}

// ------------------------------------------------------------------- guide

/// `spec guide [TOPIC[#ID]] --json` (task spec `specengine-guide`, "The
/// embedded guide (CLI)"): one of three closed objects, the index, a page
/// or one rule; [`guide_output_schema`] gives it a root `type: object`.
#[derive(JsonSchema)]
#[schemars(untagged)]
pub(crate) enum GuideDocument {
    Index(GuideIndexShape),
    Page(GuidePageShape),
    Rule(GuideRuleReadShape),
}

/// No topic: every topic, in the guide's order.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct GuideIndexShape {
    pub topics: Vec<GuideTopicShape>,
}

/// One topic of the index: its rule count.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct GuideTopicShape {
    pub topic: String,
    pub title: String,
    /// The first sentence of the page's opening paragraph.
    pub summary: String,
    pub rules: u64,
}

/// A topic: its page.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct GuidePageShape {
    pub topic: String,
    pub title: String,
    pub summary: String,
    /// The canon pages it summarises, as written.
    pub summarises: Vec<String>,
    pub reviewed: String,
    pub rules: Vec<GuideRuleShape>,
    /// The page's Markdown after its front-matter.
    pub text: String,
}

/// A rule: its ID, its heading's text and the heading's line in the page's
/// file.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct GuideRuleShape {
    pub id: String,
    pub title: String,
    pub line: u64,
}

/// A topic and a rule: that rule's section.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
pub(crate) struct GuideRuleReadShape {
    pub topic: String,
    pub rule: GuideRuleShape,
    /// The rule's section, its heading to the next of its level or above.
    pub text: String,
}

/// `get_guide`'s output schema: [`GuideDocument`]'s, a root `anyOf` of the
/// three objects, with the root `type: object` an output schema needs.
pub(crate) fn guide_output_schema() -> Arc<JsonObject> {
    let mut schema = (*output_schema::<GuideDocument>()).clone();
    schema.insert("type".to_owned(), Value::String("object".to_owned()));
    Arc::new(schema)
}
