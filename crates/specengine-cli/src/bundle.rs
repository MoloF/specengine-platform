//! `spec bundle REF… [--budget N] [--discipline D]…` (task spec
//! `spec-cli-bundle`; 05 §6): one call that gives the context around named
//! targets within a budget of estimated tokens and names the rest by ID,
//! over the index-fed spec graph; MCP `get_context_bundle` wraps the same
//! function.
//!
//! - **Targets**: `spec show`'s `REF` forms and resolution; several holders
//!   → all, one warning; REFs naming one node count once; a target within
//!   another merges into it, one note.
//! - **Layers**: core's [`bundle_layers`], by link type and `[ids]` scope
//!   only. Targets print as `spec show` prints them; open questions as a
//!   header, the summary and `working answer: <header>`; criteria as a
//!   header and their text; ancestors, decisions, neighbours and terms as a
//!   header and a document's summary (a section: its header alone).
//! - **Code rows** (task spec `bundle-bindings`): with a `[code]` table,
//!   the binding rows of one judge ([`set_bindings`], `sync` as `spec
//!   verify --node` gives it) over the targets, the nodes within them and
//!   layer 4's candidates, kept by node, never by file: layer 5 (bindings)
//!   the rows of the targets and the nodes within them whose relation is
//!   not `verifies`, layer 9 (tests) the `verifies` rows of those and of
//!   layer 4's candidates. A row prints as `spec show --bindings`' row
//!   line without its indent, then `  sig <signature>`; left out, it is a
//!   not-included line named by its symbol (else its file), titled
//!   `<relation> <node>`. A code layer that cannot be read is one `note:
//!   bindings: <cause>`, never the bundle's failure; without `[code]`
//!   nothing is read and nothing said. `spec task show` reads its
//!   package's rows from the same judge ([`Beside`]).
//! - **`tested`** (task spec `tested-reads`): the same read's
//!   `[[tested]]` blocks, as `spec verify` judges them, one `tested |
//!   <state>[ <category>] | <node>` line each, by node bytes, under the
//!   header of a target in its text or outline form (its blocks and those
//!   of the nodes within it) and of a placed criterion (its own); never
//!   under a target's header alone nor in the frame, so the minimum never
//!   depends on them; part of the item they are under, in its fit. No
//!   JSON key: the body, its counts and `bundle_hash` move with them.
//! - **Budget**: `--budget N`, else `[budgets] bundle_node` (read alone,
//!   [`bundle_node_from_toml`]), else [`DEFAULT_BUNDLE_BUDGET`]. The body as
//!   printed stays within it ([`tokens_est`] of the whole text) and within
//!   [`OUTPUT_CAP_CHARS`], or within the smaller ceiling [`bundle_within`]
//!   takes, the room a card's lines leave (task spec `card-context` CC3):
//!   the frame (title, target headers marked
//!   ` | outline`, the not-included reserve, its count every candidate and
//!   row) is the minimum (below it: exit 2); then each item and row, in
//!   layer order, enters iff the body with it, the frame
//!   parts not placed yet and the reserve still fits. Running sums of the
//!   parts' characters and thousandths (`Measure`), rounded once
//!   ([`tokens_of`]), make that decision, so each part is estimated once
//!   and the body never again. A target degrades
//!   (text → outline → its header alone), never cut; the not-included list
//!   (an outlined target's child ID sections first) prints at most
//!   [`BUNDLE_TAIL_LINES`] lines, each while the body fits, the rest as
//!   `- <k> more`. The CLI never cuts a bundle.
//! - **Practices** (task spec `department-practices` and its decision
//!   record): with `--discipline D` (at most [`DISCIPLINES_MAX`], each a
//!   flow name), layer 10 holds the rules of the practices of those
//!   disciplines (the index's one query, by path, at most `PRACTICES_MAX`,
//!   32), each a header and its text, fitted after layers 1-9, which hold
//!   back only their own not-included line; a rule that does not fit is a
//!   not-included line, one past `PRACTICE_RULES_MAX` (128) of its practice
//!   is counted in `more`. Without a discipline nothing is queried and the
//!   body, the text and `bundle_hash` are those of a bundle before layer 10.
//! - **Claims** (task spec `bundle-claims`): with rows read, layer 11
//!   holds the nodes the markers on and beside the targets' bound code
//!   claim ([`claims_of`]), each a header, ` | claimed <relation> <same
//!   item|same file> <place>[ +<m>]` and a document's summary, then one
//!   also line counting the rest (mentions, unresolved IDs, `verifies`
//!   co-claims), fitted after layer 10 against the whole reserve. Every
//!   claim node (layer 11's and the earlier layers' claimed candidates)
//!   is named: placed, a tail line, or in one claims line, first under
//!   `## Not included`, reserved whole in the frame and held as it stands
//!   by every fit, so the minimum counts it and a fit never fails. No row
//!   read (no `[code]`, causes (1), (3), (8)): no layer, no line, no key's
//!   value but `null`.
//! - **`bundle_hash`**: `b3:` and the hex BLAKE3 of the body's bytes as
//!   printed; the text and the JSON carry the same value.
//!
//! ```text
//! # Bundle: <target names>
//!
//! ## Targets
//! <spec show's header>[ | outline]
//! [tested | <state>[ <category>] | <node>]
//! <text, or a document's summary when outlined>
//!
//! ## <Layer>
//! <name> | <kind or -> | <title or -> | <path>:<line>[ | status <s>][ | via <type> <in|out>, …]
//! [tested | <state>[ <category>] | <node>]
//! <summary or text>
//! [working answer: <header>]
//!
//! ## Bindings
//! <node> | <relation> | <place> | <binding> | layer <layer> | sync <sync>[ <category>][ <detail>]
//! [  sig <signature>]
//!
//! ## Tests
//! <node> | <relation> | <place> | <binding> | layer <layer> | sync <sync>[ <category>][ <detail>]
//! [  sig <signature>]
//!
//! ## Claims
//! <name> | <kind or -> | <title or -> | <path>:<line>[ | archived] | claimed <relation> <scope> <place>[ +<m>]
//! <summary>
//! also: [mentions <ID>, …[ +<k>]][; same-file mentions <n>][; unresolved <n>][; verifies <n>]
//!
//! ## Not included
//! - claims <ID>, …[ +<k>: spec symbols --file <path>]
//! - <name> | <title or -> | <n> tokens
//! - <k> more
//! bundle_hash b3:<64 hex digits>
//! tokens <t> of <budget>, chars <c>, bytes <b>, not included <n>
//! ```

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use serde::ser::SerializeMap as _;
use specengine_core::check::{
    BundleCandidate, BundleLayer, BundleLayers, CheckInput, Endpoint, LinkState, NodeAt, SpecGraph,
    bundle_layers_with, bundle_node_from_toml,
};
use specengine_core::lock::LockRelation;
use specengine_core::practice::{DISCIPLINES_MAX, discipline_name_problem};
use specengine_core::tokens::{thousandths, tokens_of};
use specengine_core::{CodeConfig, tokens_est};
use specengine_model::{BindingRow, TestedRow};
use specengine_store::{GitEnv, SqliteIndex, b3_hash};

use crate::bindings::{SetRow, set_bindings_with, tested_of};
use crate::bundle_claims::{
    CLAIMS_MENTIONS_MAX, CLAIMS_NAMED_MAX, ClaimNode, ClaimPlace, Claims, claims_of,
};
use crate::cap::{OUTPUT_CAP_CHARS, header as show_header, row_line};
use crate::corpus::{holders_warning, indexed_in, locate};
use crate::graph::FollowedType;
use crate::links::state_suffix;
use crate::location::open_index;
use crate::node_set::named_set;
use crate::practice::{PracticeAsk, PracticeFiles, distinct_paths, from_graph};
use crate::project::{ProjectRoot, discover_with_text};
use crate::refs::{Corpus, NodeKey};
use crate::search::notes;
use crate::show::{ShownNode, Target, classify, shown};
use crate::subset::seams::{self, Event};
use crate::subset::{self, Subset, SubsetRead, Wanted};
use crate::tested::tested_line;
use crate::verify::unprefixed;
use crate::{CliError, Env, Globals, Message, one_line, store_error};

/// The budget without `--budget` or `[budgets] bundle_node`, in estimated
/// tokens (05 §6: a node bundle, 2k).
pub const DEFAULT_BUNDLE_BUDGET: u32 = 2_000;

/// The most not-included lines a bundle prints before `- <k> more`.
pub const BUNDLE_TAIL_LINES: usize = 20;

/// `spec bundle` options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleRequest {
    /// Each `REF` as given, in order; at least one.
    pub references: Vec<String>,
    /// `--budget N`, estimated tokens; `None`: the config's, else the
    /// default.
    pub budget: Option<i64>,
    /// Git's environment: layers 5 and 9 judge their rows with it (task
    /// spec `bundle-bindings`).
    pub git: GitEnv,
    /// `--discipline D`, each as given: layer 10's practices (task spec
    /// `department-practices`); at most [`DISCIPLINES_MAX`], each a flow
    /// name. Empty: no practice is read.
    pub disciplines: Vec<String>,
}

/// What `spec bundle` answered: a bundle, or why a `REF` names nothing
/// (exit 1, no bundle).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleOutcome {
    /// Each `REF` as given.
    pub references: Vec<String>,
    pub reason: Option<String>,
    pub messages: Vec<Message>,
    /// `None` exactly when `reason` is set.
    pub bundle: Option<Bundle>,
}

/// One bundle: its body as printed and what it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bundle {
    /// Estimated tokens.
    pub budget: u32,
    /// [`tokens_est`] of `body`.
    pub tokens: u32,
    /// Unicode scalar values of `body`.
    pub chars: usize,
    /// UTF-8 bytes of `body`.
    pub bytes: usize,
    /// `b3:` and the lower-case hex BLAKE3 of `body`.
    pub bundle_hash: String,
    /// The text printed before the two closing lines.
    pub body: String,
    /// Every layer in print order, with the items placed in it (layers 5
    /// and 9 hold rows, never items: [`Self::bindings`], [`Self::tests`]).
    pub layers: Vec<(BundleLayer, Vec<BundleItem>)>,
    /// Layer 5's rows placed in the body, in verify's row order.
    pub bindings: Vec<BundleRow>,
    /// Layer 9's rows placed in the body, in verify's row order.
    pub tests: Vec<BundleRow>,
    /// The not-included lines printed.
    pub tail: Vec<TailEntry>,
    /// Not included and not listed: the `- <k> more` line's `k` (0: none).
    pub more: usize,
    /// Layer 11's summary (task spec `bundle-claims`): `None` when no code
    /// row was read.
    pub claims: Option<ClaimsSummary>,
}

/// What layer 11 left in the claims line and counted (task spec
/// `bundle-claims`, "Data").
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClaimsSummary {
    /// The claims line's IDs, in claim order, at most [`CLAIMS_NAMED_MAX`].
    pub unplaced: Vec<String>,
    /// The claims line's `+<k>`: claim nodes neither named nor placed.
    pub more: usize,
    /// `spec symbols --file <path>` when `more` is not 0, `<path>` the
    /// first unnamed node's first claim file.
    pub pointer: Option<String>,
    /// The same-item mentions' IDs, at most [`CLAIMS_MENTIONS_MAX`].
    pub mentions: Vec<String>,
    pub mentions_more: usize,
    pub file_mentions: usize,
    pub unresolved: usize,
    pub verifies: usize,
    /// The also line is in the body (the last of layer 11); `false` when
    /// it was left out (a not-included line or counted in `- <k> more`)
    /// and when there is none (every count zero).
    pub also_placed: bool,
}

impl Bundle {
    /// Every node and row not included: the tail lines, the `more` count,
    /// and the claims line's IDs and `+<k>`.
    pub fn not_included(&self) -> usize {
        let claims = self
            .claims
            .as_ref()
            .map_or(0, |claims| claims.unplaced.len() + claims.more);
        self.tail.len() + self.more + claims
    }

    /// The items or rows placed in `layer`.
    pub fn placed(&self, layer: BundleLayer) -> usize {
        let items: usize = self
            .layers
            .iter()
            .filter(|(placed, _)| *placed == layer)
            .map(|(_, items)| items.len())
            .sum();
        let rows = match layer {
            BundleLayer::Bindings => self.bindings.len(),
            BundleLayer::Tests => self.tests.len(),
            _ => 0,
        };
        items + rows
    }
}

/// A code binding row placed in layer 5 or 9 (task spec
/// `bundle-bindings`): the row as `spec show --bindings` gives it, and
/// what its lines cost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleRow {
    pub row: BindingRow,
    /// The row's lines' estimate, as printed in the body.
    pub tokens_est: u32,
}

/// How an item is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemForm {
    /// Its whole text.
    Text,
    /// A target's header marked ` | outline` and its document's summary.
    Outline,
    /// Its header alone (a target's marked ` | outline`).
    Header,
    /// Its header and its document's summary.
    Summary,
}

/// A node placed in the body; no text (the body holds it once).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleItem {
    /// Its ID, else its path.
    pub name: String,
    pub kind: Option<String>,
    pub title: Option<String>,
    pub path: String,
    pub line: usize,
    pub form: ItemForm,
    /// A target's or an open question's `status:`, verbatim.
    pub status: Option<String>,
    /// The links that put it in its layer; `None` for targets and
    /// ancestors.
    pub via: Option<Vec<FollowedType>>,
    /// An open question's working answer.
    pub working_answer: Option<WorkingAnswer>,
    /// The node's own estimate.
    pub tokens_est: u32,
    /// Its file is Tier 3 (a named target, or a claim of layer 11).
    pub archived: bool,
    /// Layer 11's: where its claim sits (task spec `bundle-claims`).
    pub claim: Option<ClaimPlace>,
}

/// An open question's `working_answer:`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkingAnswer {
    /// The answer's name; `None` when unresolved.
    pub name: Option<String>,
    /// As written.
    pub written: String,
    /// Where the `working_answer:` is written, in every state.
    pub path: String,
    pub line: usize,
    pub state: LinkState,
}

/// A not-included line: a node, or a code row (its symbol, else its file;
/// titled `<relation> <node>`; its place; its lines' estimate).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TailEntry {
    pub name: String,
    pub title: Option<String>,
    pub path: String,
    pub line: usize,
    /// The node's own estimate: what reading it costs.
    pub tokens_est: u32,
    /// The layer it stood in (an outlined target's section: targets).
    pub layer: BundleLayer,
}

/// A node set read beside a bundle from the bundle's one code read (task
/// spec `bundle-bindings`, "Task package": `spec task show` refreshes the
/// code index once, its bundle and its package's rows from one judge).
pub(crate) struct Beside<'a> {
    /// The REFs naming it, each with every section it contains.
    pub refs: &'a [String],
    /// More REFs whose `[[tested]]` blocks it shows, never their rows
    /// (task spec `tested-reads`: the package's criteria refs, so its
    /// `tested` is `spec verify --task`'s set's), each with every section
    /// it contains; judged only when the lock holds a block.
    pub tested_refs: &'a [String],
    /// Its rows, set once the bundle reads the code layer (without
    /// `[code]` too); `None`: the bundle stopped before, [`beside_rows`]
    /// reads them.
    pub rows: Option<BesideRows>,
}

/// A node set's rows read beside a bundle, the blocks of it and of its
/// `tested_refs`, and the read's one note.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct BesideRows {
    /// In verify's row order; none without `[code]` or when no row could
    /// be read.
    pub rows: Vec<BindingRow>,
    /// By node bytes, as `spec verify` judges them; `None` without
    /// `[code]`, when the rows were not judged or the blocks could not
    /// be (the note says why).
    pub tested: Option<Vec<TestedRow>>,
    /// `bindings: <cause>`, or `tested: <cause>`; none without `[code]`.
    pub note: Option<String>,
}

/// Where the budget came from, named in the minimum's error.
enum BudgetSource {
    Flag,
    Config { label: String, line: usize },
    Default,
}

impl BudgetSource {
    fn describe(&self, budget: u32) -> String {
        match self {
            Self::Flag => format!("--budget {budget}"),
            Self::Config { label, line } => {
                format!("`[budgets] bundle_node = {budget}` ({label}:{line})")
            }
            Self::Default => format!("the default budget of {budget}"),
        }
    }
}

/// `spec bundle`: updates the index, resolves every `REF`, reads the code
/// rows, assembles.
pub fn bundle(
    env: &Env,
    globals: &Globals,
    request: &BundleRequest,
) -> Result<BundleOutcome, CliError> {
    bundle_with(env, globals, request, None, None)
}

/// Test-only: [`bundle`] by the walk alone, the whole read the subset
/// read falls back to (the `store-reads` spec, D5), the same
/// function: the differential's oracle.
#[doc(hidden)]
pub fn bundle_walk(
    env: &Env,
    globals: &Globals,
    request: &BundleRequest,
) -> Result<BundleOutcome, CliError> {
    run_bundle(env, globals, request, None, true, OUTPUT_CAP_CHARS, None)
}

/// [`bundle`], with `beside`'s rows read by its code read too, and `ask`'s
/// practices and citations read over its graph (task spec
/// `department-practices`): a task's package, one read for both. With
/// `ask`'s `room`, the body fits within the room it gives instead of
/// [`OUTPUT_CAP_CHARS`]: a card's context, in the room its lines leave
/// once they hold the practices (task spec `card-context` CC3); the frame
/// over it is the same exit 2, naming the room.
pub(crate) fn bundle_with(
    env: &Env,
    globals: &Globals,
    request: &BundleRequest,
    beside: Option<&mut Beside<'_>>,
    ask: Option<&mut PracticeAsk<'_>>,
) -> Result<BundleOutcome, CliError> {
    run_bundle(env, globals, request, beside, false, OUTPUT_CAP_CHARS, ask)
}

/// Step 1 (every `REF` classified, the budget), then the subset read
/// (the `store-reads` spec), else the walk: `walk_only`, a code
/// layer read (D7), or a subset read that could not vouch for its files.
/// The body fits within `chars_max` characters, or `ask`'s room.
fn run_bundle(
    env: &Env,
    globals: &Globals,
    request: &BundleRequest,
    beside: Option<&mut Beside<'_>>,
    walk_only: bool,
    chars_max: usize,
    ask: Option<&mut PracticeAsk<'_>>,
) -> Result<BundleOutcome, CliError> {
    let flag = budget_of(request.budget)?;
    let disciplines = disciplines_of(&request.disciplines)?;
    if request.references.is_empty() {
        return Err(CliError::spec(
            "name at least one REF: an ID, an alias, `slug/ID`, `ID#SECTION` or a \
             root-relative `.md` path",
        ));
    }
    let (project, text) = discover_with_text(env, globals)?;
    project.slug()?;
    let (budget, source) = match flag {
        Some(budget) => (budget, BudgetSource::Flag),
        None => match bundle_node_from_toml(&text) {
            Ok(Some(node)) => (
                node.tokens,
                BudgetSource::Config {
                    label: project.config_label.clone(),
                    line: node.line,
                },
            ),
            Ok(None) => (DEFAULT_BUNDLE_BUDGET, BudgetSource::Default),
            Err(error) => {
                let message = error.at(&project.config_label);
                return Err(match error.line {
                    Some(_) => CliError::cannot(message),
                    None => CliError::spec(message),
                });
            }
        },
    };

    let scheme = &project.config.scheme;
    let mut messages = Vec::new();
    let outcome = BundleOutcome {
        references: request.references.clone(),
        reason: None,
        messages: Vec::new(),
        bundle: None,
    };
    // Every REF classified first: a usage error of any of them is exit 2.
    let mut asked = Vec::new();
    let mut reason = None;
    for reference in &request.references {
        let written = reference.trim();
        match classify(
            written,
            scheme,
            &mut messages,
            "`spec bundle` reads the current files",
        )? {
            Ok(target) => asked.push((written, target)),
            Err(why) => {
                reason.get_or_insert(why);
            }
        }
    }
    if let Some(reason) = reason {
        return Ok(not_found(outcome, reason, messages));
    }

    let asked_for = Asked {
        project: &project,
        text: &text,
        request,
        asked: &asked,
        budget,
        source: &source,
        chars_max,
        disciplines: &disciplines,
    };
    // A code layer (a `[code]` that is present or does not read, D7) keeps
    // the whole read.
    if walk_only || !matches!(CodeConfig::from_toml(&text), Ok(None)) {
        return walk(env, &asked_for, outcome, messages, beside, ask);
    }
    let references = ask.as_ref().map(|ask| ask.references()).unwrap_or_default();
    let wanted = Wanted::Bundle {
        asked: &asked,
        disciplines: &disciplines,
        references: &references,
    };
    let read = subset::read(env, &project, wanted)?;
    drop(references);
    match read {
        Subset::Read(subset) => {
            let SubsetRead {
                mut open,
                input,
                rows,
                warnings,
                practices,
                ..
            } = *subset;
            messages.extend(warnings);
            let graph = SpecGraph::from_rows(&input, scheme, &project.config.paths, rows);
            let read = Read {
                graph: &graph,
                input: &input,
                practices: &practices,
            };
            answer(
                &asked_for,
                &read,
                &mut open.index,
                outcome,
                messages,
                beside,
                ask,
            )
        }
        Subset::Walk { fallback } => subset::walk(fallback, || {
            walk(env, &asked_for, outcome, messages, beside, ask)
        }),
    }
}

/// What one `spec bundle` call asked for beside its graph.
struct Asked<'a> {
    project: &'a ProjectRoot,
    text: &'a str,
    request: &'a BundleRequest,
    /// Every `REF` as written, classified, in order.
    asked: &'a [(&'a str, Target)],
    budget: u32,
    source: &'a BudgetSource,
    /// The body's character ceiling: [`OUTPUT_CAP_CHARS`] (a card's room
    /// comes with its [`PracticeAsk`]).
    chars_max: usize,
    /// `--discipline`'s, judged, sorted, each once; empty: no practice.
    disciplines: &'a [String],
}

/// The graph a bundle is answered over, its input, and the practice files
/// of its disciplines (none without a discipline).
struct Read<'r, 'g> {
    graph: &'r SpecGraph<'g>,
    input: &'r CheckInput,
    practices: &'r PracticeFiles,
}

/// `--discipline`'s values judged (task spec `department-practices`): each
/// a flow name, at most [`DISCIPLINES_MAX`] given; sorted, each once.
pub(crate) fn disciplines_of(given: &[String]) -> Result<Vec<String>, CliError> {
    if given.len() > DISCIPLINES_MAX {
        return Err(CliError::spec(format!(
            "`--discipline` is given {} times; a bundle takes at most {DISCIPLINES_MAX}",
            given.len()
        )));
    }
    if let Some(problem) = given
        .iter()
        .find_map(|discipline| discipline_name_problem(discipline))
    {
        return Err(CliError::spec(problem));
    }
    let mut disciplines = given.to_vec();
    disciplines.sort_unstable();
    disciplines.dedup();
    Ok(disciplines)
}

/// The walk (D5): today's whole read. One handle for the spec index and
/// the code index (as `spec show --bindings`).
fn walk(
    env: &Env,
    asked: &Asked<'_>,
    outcome: BundleOutcome,
    mut messages: Vec<Message>,
    beside: Option<&mut Beside<'_>>,
    ask: Option<&mut PracticeAsk<'_>>,
) -> Result<BundleOutcome, CliError> {
    let project = asked.project;
    let mut open = open_index(env, project)?;
    let input = indexed_in(&mut open.index, project, &mut messages, true)?;
    seams::note(Event::WholeGraph);
    let graph = SpecGraph::new(&input, &project.config.scheme, &project.config.paths);
    // The index's one query; a path is kept while it holds a document of
    // the graph, as the subset read keeps one whose rows decode to it.
    let practices = if asked.disciplines.is_empty() {
        PracticeFiles::default()
    } else {
        let asked_for: Vec<&str> = asked.disciplines.iter().map(String::as_str).collect();
        let rows = open.index.practices_of(&asked_for).map_err(store_error)?;
        PracticeFiles::kept(&distinct_paths(&rows), |path| {
            graph
                .file_of(path)
                .and_then(|file| graph.document(file))
                .is_some()
        })
    };
    let read = Read {
        graph: &graph,
        input: &input,
        practices: &practices,
    };
    answer(
        asked,
        &read,
        &mut open.index,
        outcome,
        messages,
        beside,
        ask,
    )
}

/// The bundle over `graph`: every `REF` located, the layers, the code
/// rows, the fit; the walk's graph or a subset read's alike.
fn answer(
    asked: &Asked<'_>,
    read: &Read<'_, '_>,
    index: &mut SqliteIndex,
    mut outcome: BundleOutcome,
    mut messages: Vec<Message>,
    beside: Option<&mut Beside<'_>>,
    ask: Option<&mut PracticeAsk<'_>>,
) -> Result<BundleOutcome, CliError> {
    let graph = read.graph;
    let input = read.input;
    // The caller's practices and citations over this graph, before any
    // target is located, so a bundle that is not made still gives them;
    // then the room the caller's lines leave with them.
    let mut chars_max = asked.chars_max;
    if let Some(ask) = ask {
        let citations = std::mem::take(&mut ask.citations);
        let practices = from_graph(
            graph,
            asked.project,
            asked.disciplines,
            read.practices,
            citations,
        );
        let room = ask.room.map(|room| room(&practices));
        ask.read = Some(practices);
        if let Some(room) = room {
            chars_max = room.map_err(CliError::spec)?;
        }
    }
    let mut targets = Vec::new();
    for (written, target) in asked.asked {
        match locate(graph, target, written)? {
            Ok(nodes) => {
                messages.extend(holders_warning(graph, written, &nodes, "all in the bundle"));
                targets.extend(nodes);
            }
            Err(why) => return Ok(not_found(outcome, why, messages)),
        }
    }
    let practices: Vec<usize> = read
        .practices
        .listed
        .iter()
        .filter_map(|path| graph.file_of(path))
        .collect();
    let layers = bundle_layers_with(graph, &targets, &practices);
    for &(inner, outer) in &layers.merged {
        messages.push(Message::Note(format!(
            "`{}` is within `{}`: bundled as part of it",
            graph.name(inner),
            graph.name(outer)
        )));
    }
    // Layers 5 and 9, the read's note after the bundle's own messages.
    let code_read = CodeRead {
        project: asked.project,
        text: asked.text,
        git: &asked.request.git,
        input,
    };
    let (code, claims) = code_rows(&code_read, index, graph, &layers, beside);
    messages.extend(code.note.clone().map(Message::Note));
    let (bundle, note) = assemble_claims(
        graph,
        &layers,
        &code,
        claims.as_ref(),
        asked.budget,
        asked.source,
        chars_max,
    )?;
    messages.extend(note.map(Message::Note));
    outcome.bundle = Some(bundle);
    outcome.messages = messages;
    Ok(outcome)
}

/// What the code rows read beside the graph: the project, its config's
/// text, git's environment, the spec corpus read again (every file's
/// bytes, from the handle the code index is read with).
struct CodeRead<'a> {
    project: &'a ProjectRoot,
    text: &'a str,
    git: &'a GitEnv,
    input: &'a CheckInput,
}

/// Layers 5 and 9's rows, the `[[tested]]` blocks printed under the
/// targets' and the criteria's headers, and the read's one note.
#[derive(Default)]
struct CodeRows {
    bindings: Vec<SetRow>,
    tests: Vec<SetRow>,
    /// Per target: the blocks of it and of the nodes within it; per
    /// layer-4 candidate: its own. None when not judged.
    tested: BTreeMap<(BundleLayer, NodeAt), Vec<TestedRow>>,
    note: Option<String>,
}

impl CodeRows {
    /// The lines under the header of `at` in `layer`: one `tested | …` per
    /// block, each with its line end.
    fn tested_lines(&self, layer: BundleLayer, at: NodeAt) -> String {
        self.tested
            .get(&(layer, at))
            .into_iter()
            .flatten()
            .map(|row| format!("{}\n", tested_line(row)))
            .collect()
    }
}

/// The rows of layers 5 and 9 (see the module documentation) from one
/// judge over the targets, the nodes within them and layer 4's candidates
/// (and `beside`'s set, its rows given to it), and layer 11's claims from
/// the same read (`None` when no row was read); without `[code]` none, no
/// note, the code index untouched.
fn code_rows(
    read: &CodeRead<'_>,
    index: &mut SqliteIndex,
    graph: &SpecGraph<'_>,
    layers: &BundleLayers,
    beside: Option<&mut Beside<'_>>,
) -> (CodeRows, Option<Claims>) {
    if matches!(CodeConfig::from_toml(read.text), Ok(None)) {
        if let Some(beside) = beside {
            beside.rows = Some(BesideRows::default());
        }
        return (CodeRows::default(), None);
    }
    let project = read.project;
    let scheme = &project.config.scheme;
    let corpus = Corpus::new(read.input, scheme, &project.config.paths);
    // A graph node as the corpus keys it: the same input, by path.
    let files: BTreeMap<&str, usize> = corpus
        .resolver
        .paths()
        .iter()
        .enumerate()
        .map(|(file, path)| (*path, file))
        .collect();
    let key = |at: NodeAt| -> Option<NodeKey> {
        let path = graph.paths().get(at.file)?;
        files.get(path).map(|&file| NodeKey { file, ord: at.ord })
    };
    let targets: BTreeSet<NodeKey> = layers
        .targets
        .iter()
        .flat_map(|&at| graph.within(at))
        .filter_map(key)
        .collect();
    let criteria: BTreeSet<NodeKey> = layers
        .candidates
        .iter()
        .filter(|candidate| candidate.layer == BundleLayer::Criteria)
        .filter_map(|candidate| key(candidate.node))
        .collect();
    let package: BTreeSet<NodeKey> = beside
        .as_ref()
        .map(|beside| named_set(&corpus, scheme, beside.refs))
        .unwrap_or_default();
    let also: Vec<NodeKey> = beside
        .as_ref()
        .map(|beside| named_set(&corpus, scheme, beside.tested_refs))
        .unwrap_or_default()
        .into_iter()
        .collect();
    let package_tested: BTreeSet<NodeKey> = package.iter().chain(&also).copied().collect();
    // Each target's nodes and each criterion, for their blocks.
    let headed: Vec<((BundleLayer, NodeAt), BTreeSet<NodeKey>)> = layers
        .targets
        .iter()
        .map(|&at| {
            let within = graph.within(at).into_iter().filter_map(key).collect();
            ((BundleLayer::Targets, at), within)
        })
        .chain(
            layers
                .candidates
                .iter()
                .filter(|candidate| candidate.layer == BundleLayer::Criteria)
                .map(|candidate| {
                    let own = key(candidate.node).into_iter().collect();
                    ((BundleLayer::Criteria, candidate.node), own)
                }),
        )
        .collect();
    drop(corpus);
    let keys: Vec<NodeKey> = targets
        .iter()
        .chain(&criteria)
        .chain(&package)
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();

    // The main read keeps its snapshot's markers and mentions: layer 11's.
    let read_rows = set_bindings_with(
        project, read.text, read.git, index, read.input, &keys, &also, true,
    );
    let tested = match &read_rows.tested {
        Some(tested) => headed
            .into_iter()
            .map(|(at, nodes)| (at, tested_of(tested, &nodes)))
            .filter(|(_, rows)| !rows.is_empty())
            .collect(),
        None => BTreeMap::new(),
    };
    if let Some(beside) = beside {
        beside.rows = Some(BesideRows {
            rows: read_rows
                .rows
                .iter()
                .flatten()
                .filter(|row| !row.nodes.is_disjoint(&package))
                .map(|row| row.row.clone())
                .collect(),
            tested: read_rows.tested_of(&package_tested),
            note: read_rows.note.clone(),
        });
    }
    let rows = read_rows.rows.unwrap_or_default();
    let (tests, bindings): (Vec<SetRow>, Vec<SetRow>) = rows.into_iter().partition(|row| {
        LockRelation::from_name(&row.row.relation) == Some(LockRelation::Verifies)
    });
    let code = CodeRows {
        bindings: bindings
            .into_iter()
            .filter(|row| !row.nodes.is_disjoint(&targets))
            .collect(),
        tests: tests
            .into_iter()
            .filter(|row| !row.nodes.is_disjoint(&targets) || !row.nodes.is_disjoint(&criteria))
            .collect(),
        tested,
        note: read_rows.note,
    };
    // Layer 11 (task spec `bundle-claims`): the snapshot's keys of the
    // bound files that the set dropped, judged by the spec corpus read
    // again, built once the code read is done (one corpus alive at a time).
    let claims = read_rows.around.as_ref().map(|around| {
        // No bound row, no bound file: nothing claimed, no corpus built.
        if code.bindings.is_empty() {
            return Claims::default();
        }
        let mut corpus = Corpus::new(read.input, scheme, &project.config.paths);
        let paths: Vec<&str> = corpus.resolver.paths().to_vec();
        let at_of = |key: NodeKey| -> Option<NodeAt> {
            let path = paths.get(key.file)?;
            graph
                .file_of(path)
                .map(|file| NodeAt { file, ord: key.ord })
        };
        claims_of(graph, layers, &mut corpus, &at_of, &code.bindings, around)
    });
    (code, claims)
}

/// [`Beside`]'s rows when its bundle stopped before reading the code
/// layer: the set's own read of it, the command's one code refresh (the
/// spec index read again, its messages not given: the command's are its
/// own). Never a failure: what cannot be read is the note.
pub(crate) fn beside_rows(
    env: &Env,
    globals: &Globals,
    git: &GitEnv,
    refs: &[String],
    tested_refs: &[String],
) -> BesideRows {
    let unread = |error: CliError| BesideRows {
        rows: Vec::new(),
        tested: None,
        note: Some(format!("bindings: {}", one_line(&unprefixed(&error)))),
    };
    let (project, text) = match discover_with_text(env, globals) {
        Ok(found) => found,
        Err(error) => return unread(error),
    };
    if matches!(CodeConfig::from_toml(&text), Ok(None)) {
        return BesideRows::default();
    }
    let mut open = match open_index(env, &project) {
        Ok(open) => open,
        Err(error) => return unread(error),
    };
    let mut ignored = Vec::new();
    let input = match indexed_in(&mut open.index, &project, &mut ignored, true) {
        Ok(input) => input,
        Err(error) => return unread(error),
    };
    let scheme = &project.config.scheme;
    let corpus = Corpus::new(&input, scheme, &project.config.paths);
    let set = named_set(&corpus, scheme, refs);
    let also = named_set(&corpus, scheme, tested_refs);
    drop(corpus);
    let keys: Vec<NodeKey> = set.iter().copied().collect();
    let also_keys: Vec<NodeKey> = also.iter().copied().collect();
    let read = set_bindings_with(
        &project,
        &text,
        git,
        &mut open.index,
        &input,
        &keys,
        &also_keys,
        false,
    );
    let all: BTreeSet<NodeKey> = set.union(&also).copied().collect();
    BesideRows {
        tested: read.tested_of(&all),
        rows: read
            .rows
            .unwrap_or_default()
            .into_iter()
            .filter(|row| !row.nodes.is_disjoint(&set))
            .map(|row| row.row)
            .collect(),
        note: read.note,
    }
}

/// `--budget N`: a whole number from 1 to `u32::MAX`; a card's context
/// judges its `--budget` with the same line (task spec `card-context` CC4).
pub(crate) fn budget_of(budget: Option<i64>) -> Result<Option<u32>, CliError> {
    budget
        .map(|budget| {
            u32::try_from(budget)
                .ok()
                .filter(|&budget| budget >= 1)
                .ok_or_else(|| {
                    CliError::spec(format!(
                        "--budget {budget}: the budget is a whole number of estimated tokens \
                         from 1 to {}",
                        u32::MAX
                    ))
                })
        })
        .transpose()
}

fn not_found(mut outcome: BundleOutcome, reason: String, messages: Vec<Message>) -> BundleOutcome {
    outcome.reason = Some(one_line(&reason));
    outcome.messages = messages;
    outcome
}

/// A target ready to fit: its three forms.
struct TargetForms {
    item: BundleItem,
    /// `spec show`'s header, then its text.
    full: String,
    /// The header marked ` | outline`, without its line end.
    marked: String,
    /// The marked header and its document's summary.
    outline: Option<String>,
    /// Its direct child ID sections: the not-included list's head when it
    /// is outlined.
    children: Vec<TailEntry>,
}

/// A candidate or a code row ready to fit.
struct Prepared {
    layer: BundleLayer,
    placed: Placed,
    text: String,
    entry: TailEntry,
    /// The node it shows; `None` for a code row and the also line.
    node: Option<NodeAt>,
    /// Its index in the claims line when it is a claim node (task spec
    /// `bundle-claims`): placed or a tail line, it leaves the line.
    claim: Option<usize>,
}

/// What a placed candidate adds to its layer.
enum Placed {
    Item(BundleItem),
    Row(BundleRow),
    /// Layer 11's also line: the body alone (its counts are the summary's).
    Also,
}

/// What a text adds to the body: its characters and its thousandths of a
/// token. Summed over parts and rounded once ([`tokens_of`]), it decides
/// exactly what [`tokens_est`] of their concatenation decides, so each part
/// is estimated once (canon `spec-cli-bundle`, "Fitting").
#[derive(Clone, Copy, Default)]
struct Measure {
    chars: usize,
    thousandths: u64,
}

impl Measure {
    /// The one place a part is estimated.
    fn of(text: &str) -> Self {
        #[cfg(test)]
        fit_differential::MEASURED
            .with(|measured| measured.set(measured.get() + text.chars().count()));
        Self {
            chars: text.chars().count(),
            thousandths: thousandths(text),
        }
    }

    /// Both parts together; both fields saturating.
    fn plus(self, other: Self) -> Self {
        Self {
            chars: self.chars.saturating_add(other.chars),
            thousandths: self.thousandths.saturating_add(other.thousandths),
        }
    }

    /// Within `chars_max` characters ([`OUTPUT_CAP_CHARS`] but in a card's
    /// room) and within `budget` tokens.
    fn fits(self, budget: u32, chars_max: usize) -> bool {
        self.chars <= chars_max && tokens_of(self.thousandths) <= budget
    }
}

/// [`assemble_noted`]'s bundle alone (the fit differential's).
#[cfg(test)]
fn assemble(
    graph: &SpecGraph<'_>,
    layers: &BundleLayers,
    code: &CodeRows,
    budget: u32,
    source: &BudgetSource,
    chars_max: usize,
) -> Result<Bundle, CliError> {
    assemble_noted(graph, layers, code, budget, source, chars_max).map(|(bundle, _)| bundle)
}

/// [`assemble_claims`] without layer 11 (the fit differential's).
#[cfg(test)]
fn assemble_noted(
    graph: &SpecGraph<'_>,
    layers: &BundleLayers,
    code: &CodeRows,
    budget: u32,
    source: &BudgetSource,
    chars_max: usize,
) -> Result<(Bundle, Option<String>), CliError> {
    assemble_claims(graph, layers, code, None, budget, source, chars_max)
}

/// The not-included section's heading.
const NOT_INCLUDED: &str = "\n## Not included\n";

/// The frame, the minimum, then the greedy fit (see the module
/// documentation), every fit within `chars_max` characters; and the note
/// naming layer 10's rules when their not-included line found no room.
/// `claims`: layer 11 (task spec `bundle-claims`); `None`, no code row
/// read: no layer, no claims line.
fn assemble_claims(
    graph: &SpecGraph<'_>,
    layers: &BundleLayers,
    code: &CodeRows,
    claims: Option<&Claims>,
    budget: u32,
    source: &BudgetSource,
    chars_max: usize,
) -> Result<(Bundle, Option<String>), CliError> {
    let targets: Vec<TargetForms> = layers
        .targets
        .iter()
        .map(|&at| target_forms(graph, at, &code.tested_lines(BundleLayer::Targets, at)))
        .collect();
    // Every claim node, in claim order: a node named elsewhere leaves it.
    let mut line = ClaimsLine::new(graph, claims);
    let claim_items = claims
        .into_iter()
        .flat_map(|claims| claims.nodes.iter())
        .filter(|node| !node.earlier)
        .map(|node| prepare_claim(graph, node));
    let also = claims.and_then(|claims| prepare_also(graph, claims));
    let mut candidates: Vec<Prepared> = layers
        .candidates
        .iter()
        .map(|candidate| {
            let tested = code.tested_lines(candidate.layer, candidate.node);
            prepare(graph, candidate, &tested)
        })
        .chain(
            code.bindings
                .iter()
                .map(|row| prepare_row(row, BundleLayer::Bindings)),
        )
        .chain(
            code.tests
                .iter()
                .map(|row| prepare_row(row, BundleLayer::Tests)),
        )
        .chain(claim_items)
        .chain(also)
        .map(|mut candidate| {
            candidate.claim = candidate.node.and_then(|at| line.holds(at));
            candidate
        })
        .collect();
    // Layers 1-4, 5, 6-8, 9, 10, 11; within a layer the order given
    // (stable).
    candidates.sort_by_key(|candidate| candidate.layer);

    let names: Vec<String> = layers
        .targets
        .iter()
        .map(|&at| one_line(&graph.name(at)))
        .collect();
    let mut body = format!("# Bundle: {}\n\n## Targets\n", names.join(", "));
    // `body`'s measure: each part pushed onto it adds its own, so a fit is
    // decided over running sums, never over the body again.
    let mut measured = Measure::of(&body);
    // Layer 10's rules past their practice's cap: never a line, always
    // counted (task spec `department-practices`, "Caps").
    let uncounted = layers.practices_more;
    // The frame and layers 1-9 hold back the not-included line their own
    // candidates may need, as a bundle without a discipline does, so they
    // are that bundle's at any budget (DP7); layer 10 comes after them (the
    // practices' decision record), each rule fitted against the line
    // counting every candidate; layer 11 after it, against the same.
    let practices = candidates
        .iter()
        .filter(|candidate| candidate.layer == BundleLayer::Practices)
        .count()
        + uncounted;
    // Layer 11's items are never not-included entries: the claims line
    // names them (its also line may be one).
    let in_line = candidates
        .iter()
        .filter(|candidate| candidate.layer == BundleLayer::Claims && candidate.claim.is_some())
        .count();
    let reserved = candidates.len() + uncounted - practices - in_line
        + targets
            .iter()
            .map(|target| target.children.len())
            .sum::<usize>();
    let (reserved_more, reserve) = reserve_of(reserved);
    let reserve_measure = Measure::of(&reserve);
    let (whole_more, whole_reserve) = reserve_of(reserved + practices);
    let whole_reserve_measure = Measure::of(&whole_reserve);
    // The section alone, held with the claims line when no other entry
    // reserves it (the line never grows from empty).
    let section_measure = if line.is_empty() {
        Measure::default()
    } else {
        Measure::of(NOT_INCLUDED)
    };
    // What a fit holds back: the reserve (`whole`: layers 10 and 11's)
    // and the claims line as it stands once the part is placed.
    let held = |whole: bool, claims: Measure, claims_empty: bool| -> Measure {
        let (base, base_empty) = if whole {
            (whole_reserve_measure, whole_reserve.is_empty())
        } else {
            (reserve_measure, reserve.is_empty())
        };
        match (claims_empty, base_empty) {
            (true, _) => base,
            (false, true) => section_measure.plus(claims),
            (false, false) => base.plus(claims),
        }
    };
    // The frame parts of targets `i..`: their marked headers (none past the
    // end, so an empty target list cannot panic).
    let rest = |from: usize| -> String {
        targets
            .get(from..)
            .unwrap_or_default()
            .iter()
            .map(|target| format!("\n{}\n", target.marked))
            .collect()
    };

    // The minimum: the frame, the claims line whole in its reserve.
    let framed_reserve = match (line.is_empty(), reserve.is_empty()) {
        (true, _) => reserve.clone(),
        (false, true) => format!("{NOT_INCLUDED}{}", line.text),
        (false, false) => format!("{NOT_INCLUDED}{}{reserved_more}", line.text),
    };
    let frame = format!(
        "{body}{}\n{}{framed_reserve}",
        targets.first().map_or("", |target| target.marked.as_str()),
        rest(1)
    );
    let framed = Measure::of(&frame);
    let minimum = tokens_of(framed.thousandths);
    let frame_chars = framed.chars;
    if frame_chars > chars_max {
        return Err(CliError::spec(format!(
            "this bundle's frame (its title, target headers and not-included line) is \
             {frame_chars} characters, over the {chars_max}-character ceiling, \
             whatever the budget ({}); its minimum is {minimum} tokens: name fewer targets",
            source.describe(budget)
        )));
    }
    if budget < minimum {
        return Err(CliError::spec(format!(
            "{} is below this bundle's minimum of {minimum} tokens (its title, target \
             headers and not-included line): raise the budget to {minimum} or more",
            source.describe(budget)
        )));
    }

    // Layer 1: each target in its fullest form that fits; the header alone
    // always does (it is the frame's part).
    let mut placed: Vec<(BundleLayer, Vec<BundleItem>)> = BundleLayer::ALL
        .iter()
        .map(|&layer| (layer, Vec::new()))
        .collect();
    // Not-included entries, each with its index in the claims line when it
    // is a claim node.
    let mut not_included: Vec<(TailEntry, Option<usize>)> = Vec::new();
    let mut outlined: Vec<(TailEntry, Option<usize>)> = Vec::new();
    for (index, target) in targets.iter().enumerate() {
        let separator = if index > 0 { "\n" } else { "" };
        let separator_measure = Measure::of(separator);
        // The later targets' headers are measured anew for each target: the
        // frame's character ceiling bounds that.
        let around = measured
            .plus(separator_measure)
            .plus(Measure::of(&rest(index + 1)))
            .plus(held(false, line.measure, line.is_empty()));
        let header = format!("{}\n", target.marked);
        let mut forms = vec![(ItemForm::Text, &target.full)];
        if let Some(outline) = &target.outline {
            forms.push((ItemForm::Outline, outline));
        }
        let (form, text, text_measure) = forms
            .into_iter()
            .find_map(|(form, text)| {
                let text_measure = Measure::of(text);
                around
                    .plus(text_measure)
                    .fits(budget, chars_max)
                    .then_some((form, text, text_measure))
            })
            .unwrap_or_else(|| (ItemForm::Header, &header, Measure::of(&header)));
        body.push_str(separator);
        body.push_str(text);
        measured = measured.plus(separator_measure).plus(text_measure);
        if form != ItemForm::Text {
            outlined.extend(target.children.iter().cloned().map(|entry| (entry, None)));
        }
        let mut item = target.item.clone();
        item.form = form;
        placed[0].1.push(item);
    }

    // Layers 2 to 11, in order: an item or a row enters iff the body with
    // it, the reserve (layers 10 and 11: the whole one) and the claims line
    // as it would then stand fits.
    let mut current: Option<BundleLayer> = None;
    let mut bindings = Vec::new();
    let mut tests = Vec::new();
    let mut also_placed = false;
    for candidate in candidates {
        let heading = if current == Some(candidate.layer) {
            "\n".to_owned()
        } else {
            format!("\n## {}\n", layer_heading(candidate.layer))
        };
        let part = Measure::of(&heading).plus(Measure::of(&candidate.text));
        let whole = matches!(
            candidate.layer,
            BundleLayer::Practices | BundleLayer::Claims
        );
        let after = candidate.claim.map(|index| (index, line.without(index)));
        let (claims_measure, claims_empty) = after
            .as_ref()
            .map_or((line.measure, line.is_empty()), |(_, (text, measure))| {
                (*measure, text.is_empty())
            });
        if measured
            .plus(part)
            .plus(held(whole, claims_measure, claims_empty))
            .fits(budget, chars_max)
        {
            body.push_str(&heading);
            body.push_str(&candidate.text);
            measured = measured.plus(part);
            current = Some(candidate.layer);
            if let Some((index, (text, measure))) = after {
                line.name(index, text, measure);
            }
            match candidate.placed {
                Placed::Item(item) => {
                    if let Some((_, items)) = placed
                        .iter_mut()
                        .find(|(layer, _)| *layer == candidate.layer)
                    {
                        items.push(item);
                    }
                }
                Placed::Row(row) if candidate.layer == BundleLayer::Tests => tests.push(row),
                Placed::Row(row) => bindings.push(row),
                Placed::Also => also_placed = true,
            }
        } else if candidate.layer != BundleLayer::Claims || candidate.claim.is_none() {
            // A layer 11 item left out stays in the claims line.
            not_included.push((candidate.entry, candidate.claim));
        }
    }

    // The not-included list: the claims line first, then lines while the
    // body fits, the rest counted (a claim node's in the claims line).
    // Layer 10's rules are listed when the whole line fits after layers
    // 1-9; else (no rule was placed then) only theirs, which their reserve
    // keeps room for, and a note counts the rules left unlisted.
    outlined.extend(not_included);
    let mut listed = outlined;
    let mut counted = uncounted;
    let mut more_text = &whole_more;
    let mut unlisted = None;
    if practices > 0
        && !measured
            .plus(held(true, line.measure, line.is_empty()))
            .fits(budget, chars_max)
    {
        let before = listed.len();
        let in_claims = listed
            .iter()
            .filter(|(entry, claim)| entry.layer == BundleLayer::Practices && claim.is_some())
            .count();
        listed.retain(|(entry, _)| entry.layer != BundleLayer::Practices);
        unlisted = Some(before - listed.len() - in_claims + uncounted);
        counted = 0;
        more_text = &reserved_more;
    }
    // Per entry: the entries after it that `- <k> more` would count (a
    // claim node left out is the claims line's).
    let mut later = vec![0usize; listed.len()];
    let mut after_count = 0;
    for (index, (_, claim)) in listed.iter().enumerate().rev() {
        later[index] = after_count;
        if claim.is_none() {
            after_count += 1;
        }
    }
    let mut tail = Vec::new();
    if !listed.is_empty() || counted > 0 || !line.is_empty() {
        let section = NOT_INCLUDED;
        let section_measure = Measure::of(section);
        let more_measure = Measure::of(more_text);
        let mut lines = String::new();
        let mut lines_measure = Measure::default();
        for (index, (entry, claim)) in listed.iter().enumerate().take(BUNDLE_TAIL_LINES) {
            let text = tail_line(entry);
            let text_measure = Measure::of(&text);
            let named = claim.map(|index| (index, line.without(index)));
            let claims_measure = named
                .as_ref()
                .map_or(line.measure, |(_, (_, measure))| *measure);
            let more = if later[index] > 0 || counted > 0 {
                more_measure
            } else {
                Measure::default()
            };
            let with = measured
                .plus(section_measure)
                .plus(claims_measure)
                .plus(lines_measure)
                .plus(text_measure)
                .plus(more);
            if !with.fits(budget, chars_max) {
                break;
            }
            lines.push_str(&text);
            lines_measure = lines_measure.plus(text_measure);
            tail.push(entry.clone());
            if let Some((index, (text, measure))) = named {
                line.name(index, text, measure);
            }
        }
        body.push_str(section);
        body.push_str(&line.text);
        body.push_str(&lines);
        measured = measured
            .plus(section_measure)
            .plus(line.measure)
            .plus(lines_measure);
        let more = left_counted(&listed, tail.len()) + counted;
        if more > 0 {
            let more_line = format!("- {more} more\n");
            body.push_str(&more_line);
            measured = measured.plus(Measure::of(&more_line));
        }
    }
    let more = left_counted(&listed, tail.len()) + counted;
    let note = unlisted.map(|rules| {
        format!(
            "practices: {rules} rules left out and not listed: the budget leaves no room for \
             their not-included line"
        )
    });
    let claims = claims.map(|claims| {
        let (unplaced, line_more, pointer) = line.summary();
        ClaimsSummary {
            unplaced,
            more: line_more,
            pointer,
            mentions: claims
                .mentions
                .iter()
                .take(CLAIMS_MENTIONS_MAX)
                .map(|&at| graph.name(at))
                .collect(),
            mentions_more: claims.mentions.len().saturating_sub(CLAIMS_MENTIONS_MAX),
            file_mentions: claims.file_mentions,
            unresolved: claims.unresolved,
            verifies: claims.verifies,
            also_placed,
        }
    });

    Ok((
        Bundle {
            budget,
            tokens: tokens_of(measured.thousandths),
            chars: measured.chars,
            bytes: body.len(),
            bundle_hash: b3_hash(body.as_bytes()),
            body,
            layers: placed,
            bindings,
            tests,
            tail,
            more,
            claims,
        },
        note,
    ))
}

/// The entries of `listed` past its first `printed` that `- <k> more`
/// counts: a claim node's is the claims line's.
fn left_counted(listed: &[(TailEntry, Option<usize>)], printed: usize) -> usize {
    listed
        .get(printed..)
        .unwrap_or_default()
        .iter()
        .filter(|(_, claim)| claim.is_none())
        .count()
}

/// The claims line (task spec `bundle-claims`, "Data"): every claim node
/// in claim order with its first claim file; a node named elsewhere
/// (placed, or a tail line) leaves it. `- claims <ID>, …[ +<k>: spec
/// symbols --file <path>]`, at most [`CLAIMS_NAMED_MAX`] IDs; none when
/// every node is named elsewhere.
struct ClaimsLine {
    /// (name, first claim file), in claim order.
    nodes: Vec<(String, String)>,
    /// A node's index in `nodes`.
    index: BTreeMap<NodeAt, usize>,
    named: Vec<bool>,
    /// The nodes still in it.
    left: usize,
    /// The first index not named: the line reads from it.
    first: usize,
    /// Its text now, its line end included (empty: no line), and its
    /// measure.
    text: String,
    measure: Measure,
}

impl ClaimsLine {
    fn new(graph: &SpecGraph<'_>, claims: Option<&Claims>) -> Self {
        let order: &[ClaimNode] = claims.map_or(&[], |claims| claims.nodes.as_slice());
        let nodes: Vec<(String, String)> = order
            .iter()
            .map(|node| (graph.name(node.node), node.place.file.clone()))
            .collect();
        let index = order
            .iter()
            .enumerate()
            .map(|(index, node)| (node.node, index))
            .collect();
        let mut line = Self {
            named: vec![false; nodes.len()],
            left: nodes.len(),
            first: 0,
            nodes,
            index,
            text: String::new(),
            measure: Measure::default(),
        };
        line.text = line.text_without(None);
        if !line.text.is_empty() {
            line.measure = Measure::of(&line.text);
        }
        line
    }

    fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// The index of `at` while it is in the line.
    fn holds(&self, at: NodeAt) -> Option<usize> {
        self.index
            .get(&at)
            .copied()
            .filter(|&index| !self.named[index])
    }

    /// The nodes in the line, `skip` aside, the first [`CLAIMS_NAMED_MAX`]
    /// and one more at most, and how many there are.
    fn left_without(&self, skip: Option<usize>) -> (Vec<&(String, String)>, usize) {
        let skipped = skip.is_some_and(|index| !self.named.get(index).copied().unwrap_or(true));
        let count = self.left - usize::from(skipped);
        let shown = (self.first..self.nodes.len())
            .filter(|&index| !self.named[index] && Some(index) != skip)
            .take(CLAIMS_NAMED_MAX + 1)
            .map(|index| &self.nodes[index])
            .collect();
        (shown, count)
    }

    /// The line's text with `skip` named elsewhere.
    fn text_without(&self, skip: Option<usize>) -> String {
        let (shown, count) = self.left_without(skip);
        if count == 0 {
            return String::new();
        }
        let ids: Vec<String> = shown
            .iter()
            .take(CLAIMS_NAMED_MAX)
            .map(|(name, _)| one_line(name))
            .collect();
        let mut text = format!("- claims {}", ids.join(", "));
        if let Some((_, file)) = shown.get(CLAIMS_NAMED_MAX) {
            text.push_str(&format!(
                " +{}: spec symbols --file {}",
                count - CLAIMS_NAMED_MAX,
                one_line(file)
            ));
        }
        text.push('\n');
        text
    }

    /// The line's text and measure once `index` is named elsewhere.
    fn without(&self, index: usize) -> (String, Measure) {
        let text = self.text_without(Some(index));
        let measure = if text.is_empty() {
            Measure::default()
        } else {
            Measure::of(&text)
        };
        (text, measure)
    }

    /// `index` named elsewhere: the line becomes `text`, measured.
    fn name(&mut self, index: usize, text: String, measure: Measure) {
        if let Some(named) = self.named.get_mut(index)
            && !*named
        {
            *named = true;
            self.left -= 1;
        }
        while self.named.get(self.first).copied().unwrap_or(false) {
            self.first += 1;
        }
        self.text = text;
        self.measure = measure;
    }

    /// Its IDs, its `+<k>` and its pointer, as it stands.
    fn summary(&self) -> (Vec<String>, usize, Option<String>) {
        let (shown, count) = self.left_without(None);
        let unplaced = shown
            .iter()
            .take(CLAIMS_NAMED_MAX)
            .map(|(name, _)| name.clone())
            .collect();
        let more = count.saturating_sub(CLAIMS_NAMED_MAX);
        let pointer = shown
            .get(CLAIMS_NAMED_MAX)
            .map(|(_, file)| format!("spec symbols --file {file}"));
        (unplaced, more, pointer)
    }
}

/// The not-included reserve of `n` entries: its `- <n> more` line, and
/// the section with it (none when `n` is 0).
fn reserve_of(n: usize) -> (String, String) {
    let more = format!("- {n} more\n");
    let reserve = if n > 0 {
        format!("\n## Not included\n{more}")
    } else {
        String::new()
    };
    (more, reserve)
}

/// A layer's JSON key.
pub fn layer_key(layer: BundleLayer) -> &'static str {
    match layer {
        BundleLayer::Targets => "targets",
        BundleLayer::OpenQuestions => "open_questions",
        BundleLayer::Ancestors => "ancestors",
        BundleLayer::Criteria => "criteria",
        BundleLayer::Bindings => "bindings",
        BundleLayer::Decisions => "decisions",
        BundleLayer::Neighbours => "neighbours",
        BundleLayer::Terms => "terms",
        BundleLayer::Tests => "tests",
        BundleLayer::Practices => "practices",
        BundleLayer::Claims => "claims",
    }
}

/// A layer's heading in the body.
pub fn layer_heading(layer: BundleLayer) -> &'static str {
    match layer {
        BundleLayer::Targets => "Targets",
        BundleLayer::OpenQuestions => "Open questions",
        BundleLayer::Ancestors => "Ancestors",
        BundleLayer::Criteria => "Criteria",
        BundleLayer::Bindings => "Bindings",
        BundleLayer::Decisions => "Decisions",
        BundleLayer::Neighbours => "Neighbours",
        BundleLayer::Terms => "Terms",
        BundleLayer::Tests => "Tests",
        BundleLayer::Practices => "Practices",
        BundleLayer::Claims => "Claims",
    }
}

/// `- <name> | <title or -> | <n> tokens` and its line end.
fn tail_line(entry: &TailEntry) -> String {
    format!(
        "- {} | {} | {} tokens\n",
        one_line(&entry.name),
        entry
            .title
            .as_deref()
            .map_or_else(|| "-".to_owned(), one_line),
        entry.tokens_est
    )
}

/// A target's forms: `spec show`'s header and text, the marked header, the
/// outline; `tested` (its blocks' lines, task spec `tested-reads`) under
/// the header of the text and of the outline, never of the header alone.
fn target_forms(graph: &SpecGraph<'_>, at: NodeAt, tested: &str) -> TargetForms {
    let node = shown_node(graph, at);
    let head = show_header(&node);
    let full = format!("{head}\n{tested}{}", with_line_end(&node.text));
    let marked = format!("{head} | outline");
    let outline = summary(graph, at).map(|summary| format!("{marked}\n{tested}{summary}"));
    let children = graph
        .children(at)
        .iter()
        .copied()
        .filter(|child| child.file == at.file && child.ord > 0)
        .map(|child| tail_entry(graph, child, BundleLayer::Targets))
        .collect();
    let item = BundleItem {
        name: graph.name(at),
        kind: node.kind.clone(),
        title: node.title.clone(),
        path: node.path.clone(),
        line: node.line,
        form: ItemForm::Text,
        status: node.status.clone(),
        via: None,
        working_answer: None,
        tokens_est: node.tokens_est,
        archived: node.archived,
        claim: None,
    };
    TargetForms {
        item,
        full,
        marked,
        outline,
        children,
    }
}

/// The target as `spec show` reads it, from the graph's bytes and parse
/// (re-read from the working tree after the update).
fn shown_node(graph: &SpecGraph<'_>, at: NodeAt) -> ShownNode {
    let path = graph.paths()[at.file];
    let file = graph.file(at.file);
    let bytes = file.map_or(&[][..], |file| file.bytes.as_slice());
    let archived = graph.is_tier3(at.file);
    let utf8 = std::str::from_utf8(bytes).is_ok();
    match file.and_then(|file| file.parsed.as_ref()) {
        Some(parsed) if at.ord < parsed.nodes.len() => {
            shown(path, bytes, parsed, at.ord, archived, utf8)
        }
        // Not reached: a target is a node of the graph, so of a parse.
        _ => ShownNode {
            id: None,
            kind: None,
            title: None,
            path: path.to_owned(),
            line: 1,
            end_line: 1,
            status: None,
            rev: None,
            tokens_est: 0,
            archived,
            utf8,
            sections: Vec::new(),
            norm_hash: None,
            span_hash: b3_hash(&[]),
            text: String::new(),
            ancestors: Vec::new(),
            links: None,
            bindings: None,
            history: None,
        },
    }
}

/// A candidate's item, text and not-included entry; `tested` (a
/// criterion's blocks' lines, task spec `tested-reads`) under its header.
fn prepare(graph: &SpecGraph<'_>, candidate: &BundleCandidate, tested: &str) -> Prepared {
    let at = candidate.node;
    let layer = candidate.layer;
    let node = graph.node(at);
    let status = (layer == BundleLayer::OpenQuestions)
        .then(|| node.and_then(|node| node.fields.as_ref()?.status.clone()))
        .flatten();
    // An ancestor and a practice's rule stand by no link: `via` is null.
    let via = (layer != BundleLayer::Ancestors && layer != BundleLayer::Practices).then(|| {
        candidate
            .via
            .iter()
            .map(|(link_type, direction)| FollowedType {
                link_type: link_type.clone(),
                direction: *direction,
            })
            .collect::<Vec<_>>()
    });
    let mut header = base_header(graph, at);
    if let Some(status) = &status {
        header.push_str(&format!(" | status {}", one_line(status)));
    }
    if let Some(via) = via.as_ref().filter(|via| !via.is_empty()) {
        let pairs: Vec<String> = via
            .iter()
            .map(|pair| format!("{} {}", one_line(&pair.link_type), pair.direction.as_str()))
            .collect();
        header.push_str(&format!(" | via {}", pairs.join(", ")));
    }
    let mut text = format!("{header}\n{tested}");
    let form = if layer == BundleLayer::Criteria || layer == BundleLayer::Practices {
        text.push_str(&with_line_end(&node_text(graph, at)));
        ItemForm::Text
    } else {
        match summary(graph, at) {
            Some(summary) => {
                text.push_str(&summary);
                ItemForm::Summary
            }
            None => ItemForm::Header,
        }
    };
    let working_answer = candidate
        .working_answer
        .map(|index| working_answer(graph, index));
    if let Some(index) = candidate.working_answer {
        text.push_str(&format!(
            "working answer: {}\n",
            working_answer_line(graph, index)
        ));
    }
    let item = BundleItem {
        name: graph.name(at),
        kind: node.and_then(|node| node.kind.clone()),
        title: node.and_then(|node| node.title.clone()),
        path: graph.paths()[at.file].to_owned(),
        line: graph.line(at),
        form,
        status,
        via,
        working_answer,
        tokens_est: node.map_or(0, |node| node.tokens_est),
        archived: graph.is_tier3(at.file),
        claim: None,
    };
    Prepared {
        layer,
        placed: Placed::Item(item),
        text,
        entry: tail_entry(graph, at, layer),
        node: Some(at),
        claim: None,
    }
}

/// A layer 11 item (task spec `bundle-claims`, "Data"): the header,
/// ` | archived` in a Tier 3 file, ` | claimed <relation> <scope>
/// <place>[ +<m>]`, then a document's summary (a section: the header
/// alone); its not-included entry is never printed (the claims line names
/// it).
fn prepare_claim(graph: &SpecGraph<'_>, claim: &ClaimNode) -> Prepared {
    let at = claim.node;
    let node = graph.node(at);
    let place = &claim.place;
    let archived = graph.is_tier3(at.file);
    let mut header = base_header(graph, at);
    if archived {
        header.push_str(" | archived");
    }
    header.push_str(&format!(
        " | claimed {} {} {}",
        place.relation,
        place.scope.words(),
        one_line(&place.place_text())
    ));
    if place.sites > 1 {
        header.push_str(&format!(" +{}", place.sites - 1));
    }
    let mut text = format!("{header}\n");
    let form = match summary(graph, at) {
        Some(summary) => {
            text.push_str(&summary);
            ItemForm::Summary
        }
        None => ItemForm::Header,
    };
    let item = BundleItem {
        name: graph.name(at),
        kind: node.and_then(|node| node.kind.clone()),
        title: node.and_then(|node| node.title.clone()),
        path: graph.paths()[at.file].to_owned(),
        line: graph.line(at),
        form,
        status: None,
        via: None,
        working_answer: None,
        tokens_est: node.map_or(0, |node| node.tokens_est),
        archived,
        claim: Some(place.clone()),
    };
    Prepared {
        layer: BundleLayer::Claims,
        placed: Placed::Item(item),
        text,
        entry: tail_entry(graph, at, BundleLayer::Claims),
        node: Some(at),
        claim: None,
    }
}

/// Layer 11's also line (task spec `bundle-claims`, "Data"): `also: `
/// and its parts that are not zero, `; `-joined (`mentions <ID>, …[
/// +<k>]`, `same-file mentions <n>`, `unresolved <n>`, `verifies <n>`);
/// none when every part is zero. Left out, the entry `also | claim
/// counts`, placed at the first bound file.
fn prepare_also(graph: &SpecGraph<'_>, claims: &Claims) -> Option<Prepared> {
    let mut parts = Vec::new();
    if !claims.mentions.is_empty() {
        let names: Vec<String> = claims
            .mentions
            .iter()
            .take(CLAIMS_MENTIONS_MAX)
            .map(|&at| one_line(&graph.name(at)))
            .collect();
        let mut part = format!("mentions {}", names.join(", "));
        let more = claims.mentions.len().saturating_sub(CLAIMS_MENTIONS_MAX);
        if more > 0 {
            part.push_str(&format!(" +{more}"));
        }
        parts.push(part);
    }
    for (word, count) in [
        ("same-file mentions", claims.file_mentions),
        ("unresolved", claims.unresolved),
        ("verifies", claims.verifies),
    ] {
        if count > 0 {
            parts.push(format!("{word} {count}"));
        }
    }
    if parts.is_empty() {
        return None;
    }
    let text = format!("also: {}\n", parts.join("; "));
    let entry = TailEntry {
        name: "also".to_owned(),
        title: Some("claim counts".to_owned()),
        path: claims.first_file.clone().unwrap_or_default(),
        line: 1,
        tokens_est: tokens_est(&text),
        layer: BundleLayer::Claims,
    };
    Some(Prepared {
        layer: BundleLayer::Claims,
        placed: Placed::Also,
        text,
        entry,
        node: None,
        claim: None,
    })
}

/// A code row's text (`spec show --bindings`' row line without its
/// indent, then `  sig <signature>`; one form, in or out), its placed row
/// and its not-included entry (its symbol, else its file; `<relation>
/// <node>`; its line, else 1).
fn prepare_row(row: &SetRow, layer: BundleLayer) -> Prepared {
    let binding = &row.row;
    let mut text = format!("{}\n", row_line(binding, &row.binding));
    if let Some(signature) = &binding.signature {
        text.push_str(&format!("  sig {}\n", one_line(signature)));
    }
    let tokens = tokens_est(&text);
    let entry = TailEntry {
        name: binding
            .symbol
            .clone()
            .unwrap_or_else(|| binding.file.clone()),
        title: Some(format!("{} {}", binding.relation, binding.node)),
        path: binding.file.clone(),
        line: binding
            .line
            .and_then(|line| usize::try_from(line).ok())
            .unwrap_or(1),
        tokens_est: tokens,
        layer,
    };
    Prepared {
        layer,
        placed: Placed::Row(BundleRow {
            row: binding.clone(),
            tokens_est: tokens,
        }),
        text,
        entry,
        node: None,
        claim: None,
    }
}

fn tail_entry(graph: &SpecGraph<'_>, at: NodeAt, layer: BundleLayer) -> TailEntry {
    let node = graph.node(at);
    TailEntry {
        name: graph.name(at),
        title: node.and_then(|node| node.title.clone()),
        path: graph.paths()[at.file].to_owned(),
        line: graph.line(at),
        tokens_est: node.map_or(0, |node| node.tokens_est),
        layer,
    }
}

/// `<name> | <kind or -> | <title or -> | <path>:<line>`: no token count,
/// so an edit elsewhere in its file leaves the line alone.
fn base_header(graph: &SpecGraph<'_>, at: NodeAt) -> String {
    let node = graph.node(at);
    let field = |value: Option<&String>| value.map_or_else(|| "-".to_owned(), |v| one_line(v));
    format!(
        "{} | {} | {} | {}:{}",
        one_line(&graph.name(at)),
        field(node.and_then(|node| node.kind.as_ref())),
        field(node.and_then(|node| node.title.as_ref())),
        one_line(graph.paths()[at.file]),
        graph.line(at)
    )
}

/// The open question's first `working_answer:` edge: the answer it names,
/// and where it is written, in every state (as `--links` places a link).
fn working_answer(graph: &SpecGraph<'_>, index: usize) -> WorkingAnswer {
    let edge = &graph.edges()[index];
    let answer = match &edge.target {
        Endpoint::Nodes(nodes) => nodes.first().copied(),
        _ => None,
    };
    WorkingAnswer {
        name: answer.map(|answer| graph.name(answer)),
        written: edge.written.clone(),
        path: graph.paths()[edge.file].to_owned(),
        line: edge.line,
        state: edge.state(),
    }
}

/// The resolved answer's header, else its written form, where it is
/// written and its state.
fn working_answer_line(graph: &SpecGraph<'_>, index: usize) -> String {
    let edge = &graph.edges()[index];
    let answer = match &edge.target {
        Endpoint::Nodes(nodes) => nodes.first().copied(),
        _ => None,
    };
    match answer {
        Some(answer) => base_header(graph, answer),
        None => format!(
            "{} | {}:{}{}",
            one_line(&edge.written),
            one_line(graph.paths()[edge.file]),
            edge.line,
            state_suffix(edge.state(), edge.reason())
        ),
    }
}

/// A document's summary as written, its line end added; `None` for a
/// section or a document without one.
pub(crate) fn summary(graph: &SpecGraph<'_>, at: NodeAt) -> Option<String> {
    if at.ord != 0 {
        return None;
    }
    let span = graph.node(at)?.summary?;
    let bytes = graph.file(at.file)?.bytes.get(span.range())?;
    let text = String::from_utf8_lossy(bytes);
    (!text.trim().is_empty()).then(|| with_line_end(&text))
}

/// A node's span as written (a document: the whole file).
fn node_text(graph: &SpecGraph<'_>, at: NodeAt) -> String {
    let span = graph.node(at).map(|node| node.span).unwrap_or_default();
    let bytes = graph
        .file(at.file)
        .and_then(|file| file.bytes.get(span.range()))
        .unwrap_or_default();
    String::from_utf8_lossy(bytes).into_owned()
}

/// `text` with a line end, as `spec show` prints it (an empty text stays
/// empty).
fn with_line_end(text: &str) -> String {
    if text.is_empty() || text.ends_with('\n') {
        text.to_owned()
    } else {
        format!("{text}\n")
    }
}

pub(crate) fn render_text(outcome: &BundleOutcome) -> String {
    let Some(bundle) = &outcome.bundle else {
        return String::new();
    };
    format!(
        "{}bundle_hash {}\ntokens {} of {}, chars {}, bytes {}, not included {}\n",
        bundle.body,
        bundle.bundle_hash,
        bundle.tokens,
        bundle.budget,
        bundle.chars,
        bundle.bytes,
        bundle.not_included()
    )
}

#[derive(Serialize)]
struct BundleJson<'a> {
    refs: &'a [String],
    reason: Option<&'a str>,
    notes: Vec<String>,
    /// Phase 2's `--task`: always `null`.
    task: Option<()>,
    budget: Option<u32>,
    tokens: Option<u32>,
    chars: Option<usize>,
    bytes: Option<usize>,
    bundle_hash: Option<&'a str>,
    body: Option<&'a str>,
    layers: Option<LayersJson<'a>>,
    tail: Option<Vec<TailJson<'a>>>,
    more: Option<usize>,
    /// Task spec `bundle-claims`: `null` when no code row was read.
    claims_summary: Option<ClaimsSummaryJson<'a>>,
}

#[derive(Serialize)]
struct ClaimsSummaryJson<'a> {
    unplaced: &'a [String],
    more: usize,
    pointer: Option<&'a str>,
    mentions: &'a [String],
    mentions_more: usize,
    file_mentions: usize,
    unresolved: usize,
    verifies: usize,
    also_placed: bool,
}

/// A layer 11 item: the bundle item's keys, then `claim`.
#[derive(Serialize)]
struct ClaimItemJson<'a> {
    #[serde(flatten)]
    item: ItemJson<'a>,
    claim: Option<ClaimJson<'a>>,
}

#[derive(Serialize)]
struct ClaimJson<'a> {
    relation: &'static str,
    scope: &'static str,
    file: &'a str,
    symbol: Option<&'a str>,
    item_kind: Option<&'a str>,
    line: Option<u64>,
    sites: usize,
}

/// Every layer's key, in print order, its items (`[]` when empty); layers
/// 5 and 9 their placed rows.
struct LayersJson<'a>(&'a Bundle);

impl Serialize for LayersJson<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(BundleLayer::ALL.len()))?;
        for layer in BundleLayer::ALL {
            let rows = match layer {
                BundleLayer::Bindings => Some(&self.0.bindings),
                BundleLayer::Tests => Some(&self.0.tests),
                _ => None,
            };
            if let Some(rows) = rows {
                let rows: Vec<RowJson<'_>> = rows
                    .iter()
                    .map(|placed| RowJson {
                        row: &placed.row,
                        tokens_est: placed.tokens_est,
                    })
                    .collect();
                map.serialize_entry(layer_key(layer), &rows)?;
                continue;
            }
            if layer == BundleLayer::Claims {
                let items: Vec<ClaimItemJson<'_>> = self
                    .0
                    .layers
                    .iter()
                    .filter(|(placed, _)| *placed == layer)
                    .flat_map(|(_, items)| items)
                    .map(|item| ClaimItemJson {
                        item: item_json(item),
                        claim: item.claim.as_ref().map(|place| ClaimJson {
                            relation: place.relation,
                            scope: place.scope.as_str(),
                            file: &place.file,
                            symbol: place.symbol.as_deref(),
                            item_kind: place.item_kind.as_deref(),
                            line: place.line,
                            sites: place.sites,
                        }),
                    })
                    .collect();
                map.serialize_entry(layer_key(layer), &items)?;
                continue;
            }
            let items: Vec<ItemJson<'_>> = self
                .0
                .layers
                .iter()
                .filter(|(placed, _)| *placed == layer)
                .flat_map(|(_, items)| items)
                .map(item_json)
                .collect();
            map.serialize_entry(layer_key(layer), &items)?;
        }
        map.end()
    }
}

/// A placed row: its 14 keys, then `tokens_est`.
#[derive(Serialize)]
struct RowJson<'a> {
    #[serde(flatten)]
    row: &'a BindingRow,
    tokens_est: u32,
}

#[derive(Serialize)]
struct ItemJson<'a> {
    name: &'a str,
    kind: Option<&'a str>,
    title: Option<&'a str>,
    path: &'a str,
    line: usize,
    form: ItemForm,
    status: Option<&'a str>,
    via: Option<&'a [FollowedType]>,
    working_answer: Option<WorkingAnswerJson<'a>>,
    tokens_est: u32,
    archived: bool,
}

#[derive(Serialize)]
struct WorkingAnswerJson<'a> {
    name: Option<&'a str>,
    written: &'a str,
    path: &'a str,
    line: usize,
    state: &'static str,
}

#[derive(Serialize)]
struct TailJson<'a> {
    name: &'a str,
    title: Option<&'a str>,
    path: &'a str,
    line: usize,
    tokens_est: u32,
    layer: &'static str,
}

fn item_json(item: &BundleItem) -> ItemJson<'_> {
    ItemJson {
        name: &item.name,
        kind: item.kind.as_deref(),
        title: item.title.as_deref(),
        path: &item.path,
        line: item.line,
        form: item.form,
        status: item.status.as_deref(),
        via: item.via.as_deref(),
        working_answer: item
            .working_answer
            .as_ref()
            .map(|answer| WorkingAnswerJson {
                name: answer.name.as_deref(),
                written: &answer.written,
                path: &answer.path,
                line: answer.line,
                state: answer.state.as_str(),
            }),
        tokens_est: item.tokens_est,
        archived: item.archived,
    }
}

fn view(outcome: &BundleOutcome) -> BundleJson<'_> {
    let bundle = outcome.bundle.as_ref();
    BundleJson {
        refs: &outcome.references,
        reason: outcome.reason.as_deref(),
        notes: notes(&outcome.messages),
        task: None,
        budget: bundle.map(|bundle| bundle.budget),
        tokens: bundle.map(|bundle| bundle.tokens),
        chars: bundle.map(|bundle| bundle.chars),
        bytes: bundle.map(|bundle| bundle.bytes),
        bundle_hash: bundle.map(|bundle| bundle.bundle_hash.as_str()),
        body: bundle.map(|bundle| bundle.body.as_str()),
        layers: bundle.map(LayersJson),
        tail: bundle.map(|bundle| {
            bundle
                .tail
                .iter()
                .map(|entry| TailJson {
                    name: &entry.name,
                    title: entry.title.as_deref(),
                    path: &entry.path,
                    line: entry.line,
                    tokens_est: entry.tokens_est,
                    layer: layer_key(entry.layer),
                })
                .collect()
        }),
        more: bundle.map(|bundle| bundle.more),
        claims_summary: bundle
            .and_then(|bundle| bundle.claims.as_ref())
            .map(|claims| ClaimsSummaryJson {
                unplaced: &claims.unplaced,
                more: claims.more,
                pointer: claims.pointer.as_deref(),
                mentions: &claims.mentions,
                mentions_more: claims.mentions_more,
                file_mentions: claims.file_mentions,
                unresolved: claims.unresolved,
                verifies: claims.verifies,
                also_placed: claims.also_placed,
            }),
    }
}

/// The same document as [`crate::render_json`]: every key present, absent =
/// `null`.
impl Serialize for BundleOutcome {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        view(self).serialize(serializer)
    }
}

/// flow-linear AC-11, "The differential" and "The counter": [`Measure`]
/// decides what the concatenating `fits` before the slice decided, and
/// [`assemble`] measures each part about once. Non-Latin characters are
/// Unicode escapes.
#[cfg(test)]
mod fit_differential {
    use std::cell::Cell;
    use std::collections::BTreeMap;

    use specengine_core::check::{CheckFile, CheckInput, NodeAt, SpecGraph, bundle_layers};
    use specengine_core::{IdSchemeToml as _, Paths, tokens_est};
    use specengine_model::IdScheme;

    use super::{
        BUNDLE_TAIL_LINES, BudgetSource, CodeRows, Measure, OUTPUT_CAP_CHARS, assemble,
        layer_heading, prepare, tail_line, target_forms,
    };

    thread_local! {
        /// The characters [`Measure::of`] measured on this thread.
        pub(super) static MEASURED: Cell<usize> = const { Cell::new(0) };
    }

    /// `assemble`'s `fits` before this slice, verbatim but for `budget`
    /// passed in: the concatenation, estimated whole.
    fn concatenating_fits(parts: &[&str], budget: u32) -> bool {
        let text: String = parts.concat();
        text.chars().count() <= OUTPUT_CAP_CHARS && tokens_est(&text) <= budget
    }

    /// The same decision over running sums.
    fn measured_fits(parts: &[&str], budget: u32) -> bool {
        parts
            .iter()
            .fold(Measure::default(), |sum, part| sum.plus(Measure::of(part)))
            .fits(budget, OUTPUT_CAP_CHARS)
    }

    struct Lcg(u64);

    impl Lcg {
        fn new(seed: u64) -> Self {
            Self(seed.wrapping_mul(2_862_933_555_777_941_757).wrapping_add(3))
        }

        fn below(&mut self, n: u32) -> u32 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            u32::try_from((self.0 >> 33) % u64::from(n.max(1))).expect("below n")
        }

        fn pick(&mut self, from: &str) -> char {
            let all: Vec<char> = from.chars().collect();
            all[usize::try_from(self.below(u32::try_from(all.len()).expect("small")))
                .expect("small")]
        }

        /// A character of `class`: 0 ASCII letters and digits, 1 other
        /// ASCII, 2 whitespace, 3 Cyrillic, 4 CJK, 5 emoji.
        fn of_class(&mut self, class: u32) -> char {
            let at = |base: u32, span: u32, lcg: &mut Self| {
                char::from_u32(base + lcg.below(span)).expect("a scalar value")
            };
            match class {
                0 => self.pick("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789"),
                1 => self.pick("#-|.,:;!?()[]{}*_`'\"/\\<>=+~@$%^&"),
                2 => self.pick(" \n\t\r"),
                3 => at(0x0410, 0x40, self),
                4 => at(0x4E00, 0x0500, self),
                _ => at(0x1F600, 0x50, self),
            }
        }

        /// A character, any class.
        fn any(&mut self) -> char {
            let class = self.below(6);
            self.of_class(class)
        }

        /// A character, a multi-byte one nine times in ten.
        fn mostly_wide(&mut self) -> char {
            let class = if self.below(10) == 0 {
                self.below(3)
            } else {
                3 + self.below(3)
            };
            self.of_class(class)
        }
    }

    /// The token bound: 10 000 short seeded lists of 1 to 6 parts, at
    /// budgets within 2 tokens of the concatenation's estimate. M: round
    /// per part.
    #[test]
    fn the_running_sums_decide_as_the_concatenation_on_tokens() {
        let (mut fits, mut refused) = (0, 0);
        for seed in 0..10_000u64 {
            let mut lcg = Lcg::new(seed);
            let parts: Vec<String> = (0..1 + lcg.below(6))
                .map(|_| (0..lcg.below(9)).map(|_| lcg.any()).collect())
                .collect();
            let borrowed: Vec<&str> = parts.iter().map(String::as_str).collect();
            let whole = tokens_est(&borrowed.concat());
            let budget = (whole + lcg.below(5)).saturating_sub(2);
            let want = concatenating_fits(&borrowed, budget);
            assert_eq!(
                measured_fits(&borrowed, budget),
                want,
                "seed {seed}: {parts:?} at {budget} (whole {whole})"
            );
            if want {
                fits += 1;
            } else {
                refused += 1;
            }
        }
        assert!(
            fits >= 100 && refused >= 100,
            "{fits} fit, {refused} refused"
        );
    }

    /// The character bound: 400 seeded lists of mostly multi-byte
    /// characters, 1 to 6 parts, within 3 characters of the ceiling, at a
    /// budget their tokens never reach. M: count bytes.
    #[test]
    fn the_running_sums_decide_as_the_concatenation_on_characters() {
        let (mut fits, mut refused) = (0, 0);
        for seed in 0..400u64 {
            let mut lcg = Lcg::new(seed + 1_000_000);
            let length = usize::try_from(lcg.below(7)).expect("small") + OUTPUT_CAP_CHARS - 3;
            let count = 1 + usize::try_from(lcg.below(6)).expect("small");
            let mut cuts: Vec<usize> = (1..count)
                .map(|_| {
                    usize::try_from(lcg.below(u32::try_from(length).expect("small")))
                        .expect("small")
                })
                .collect();
            cuts.push(0);
            cuts.push(length);
            cuts.sort_unstable();
            let parts: Vec<String> = cuts
                .windows(2)
                .map(|pair| (pair[0]..pair[1]).map(|_| lcg.mostly_wide()).collect())
                .collect();
            let borrowed: Vec<&str> = parts.iter().map(String::as_str).collect();
            let concatenated = borrowed.concat();
            assert_eq!(concatenated.chars().count(), length);
            assert!(
                concatenated.len() > OUTPUT_CAP_CHARS + 3,
                "mostly multi-byte"
            );
            let budget = u32::MAX;
            assert!(tokens_est(&concatenated) < budget);
            let want = concatenating_fits(&borrowed, budget);
            assert_eq!(
                measured_fits(&borrowed, budget),
                want,
                "seed {seed}: {length} characters in {count} parts"
            );
            if want {
                fits += 1;
            } else {
                refused += 1;
            }
        }
        assert!(
            fits >= 100 && refused >= 100,
            "{fits} fit, {refused} refused"
        );
    }

    /// The worked decision of the spec's "Data": `abc` and ` d` fit a
    /// budget of 2 together (1 550 thousandths), though rounded apart they
    /// cost 3; and the characters of its escapes count one each.
    #[test]
    fn the_worked_decision_rounds_once() {
        assert!(concatenating_fits(&["abc", " d"], 2));
        assert!(measured_fits(&["abc", " d"], 2));
        assert!(!measured_fits(&["abc", " d"], 1));
        for (text, chars) in [
            ("\u{0434}", 1),
            ("\u{4E2D}", 1),
            ("\u{1F600}", 1),
            ("a\u{0434}\u{4E2D}\u{1F600}", 4),
        ] {
            assert_eq!(Measure::of(text).chars, chars, "{text:?}");
        }
    }

    /// The questions on the target.
    const QUESTIONS: usize = 12_000;

    /// The counter's corpus: a target, an answer and [`QUESTIONS`] open
    /// questions on the target, each with that working answer.
    const CONFIG: &str = "[project]\nslug = \"counter\"\n\n[ids]\n\
                          TGT = { kind = \"subject\", width = 2 }\n\
                          ANS = { kind = \"answer\", width = 2 }\n\
                          QST = { kind = \"question\", width = 5 }\n";

    /// "The counter": `assemble` in memory over one target and 12 000 open
    /// questions on it, at a budget that places some and refuses others,
    /// measures at least the candidates' characters and at most twice the
    /// characters of the frame, the reserve, the target's forms, the
    /// candidates' texts with their headings and the tail's lines with the
    /// more line. M: the concatenating `fits` restored through
    /// `Measure::of` (the upper bound) or through `tokens_est` (the lower
    /// bound).
    #[test]
    fn the_fit_measures_each_part_about_once() {
        let scheme = IdScheme::from_toml(CONFIG).expect("[ids]");
        let paths = Paths::from_toml(CONFIG).expect("[paths]");
        let mut files = vec![
            (
                "spec/tgt-01.md".to_owned(),
                "---\nid: TGT-01\nclass: canon\ntitle: The subject\nowner: owner\n\
                 reviewed: 2026-09-20\n---\n\n# The subject\n\nThe subject holds a lamp that \
                 burns through the night, and the night is long.\n"
                    .to_owned(),
            ),
            (
                "spec/ans-01.md".to_owned(),
                "---\nid: ANS-01\nclass: canon\ntitle: An answer\nowner: owner\n\
                 reviewed: 2026-09-20\n---\n\n# An answer\n\nUntil dawn.\n"
                    .to_owned(),
            ),
        ];
        for n in 0..QUESTIONS {
            files.push((
                format!("spec/questions/qst-{n:05}.md"),
                format!(
                    "---\nid: QST-{n:05}\nclass: canon\nstatus: open\nworking_answer: ANS-01\n\
                     refs: [TGT-01]\nowner: owner\nreviewed: 2026-09-20\n---\n\n\
                     # Question {n}\n\nHow long does the lamp burn at night?\n"
                ),
            ));
        }
        let input = CheckInput {
            files: files
                .into_iter()
                .map(|(path, text)| CheckFile::parse(path, text.into_bytes(), &scheme))
                .collect(),
            problems: Vec::new(),
        };
        let graph = SpecGraph::new(&input, &scheme, &paths);
        let target: NodeAt = (0..graph.paths().len())
            .flat_map(|file| (0..graph.nodes(file).len()).map(move |ord| NodeAt { file, ord }))
            .find(|&at| graph.name(at) == "TGT-01")
            .expect("the target");
        let layers = bundle_layers(&graph, &[target]);
        assert!(
            layers.candidates.len() >= QUESTIONS,
            "{} candidates",
            layers.candidates.len()
        );
        let code = CodeRows {
            bindings: Vec::new(),
            tests: Vec::new(),
            tested: BTreeMap::new(),
            note: None,
        };

        MEASURED.with(|measured| measured.set(0));
        let bundle = assemble(
            &graph,
            &layers,
            &code,
            2_000,
            &BudgetSource::Flag,
            OUTPUT_CAP_CHARS,
        )
        .expect("the frame fits");
        let counted = MEASURED.with(Cell::get);

        let placed: usize = bundle.layers.iter().map(|(_, items)| items.len()).sum();
        let refused = bundle.not_included();
        assert!(placed > 1, "placed {placed}");
        assert!(refused >= QUESTIONS / 2, "refused {refused}");

        // The parts as `assemble` builds them.
        let forms = target_forms(&graph, target, "");
        let prepared: Vec<_> = layers
            .candidates
            .iter()
            .map(|candidate| prepare(&graph, candidate, ""))
            .collect();
        let chars = |text: &str| text.chars().count();
        let reserved = prepared.len() + forms.children.len();
        let reserve = format!("\n## Not included\n- {reserved} more\n");
        let title = format!("# Bundle: {}\n\n## Targets\n", graph.name(target));
        let frame = chars(&title) + chars(&forms.marked) + 1 + chars(&reserve);
        let target_parts = chars(&forms.full)
            + forms.outline.as_deref().map_or(0, chars)
            + chars(&forms.marked)
            + 1;
        let candidates: usize = prepared.iter().map(|part| chars(&part.text)).sum();
        let headings: usize = prepared
            .iter()
            .map(|part| chars(&format!("\n## {}\n", layer_heading(part.layer))))
            .sum();
        let longest_line = prepared
            .iter()
            .map(|part| chars(&tail_line(&part.entry)))
            .max()
            .unwrap_or(0);
        let tail: usize = bundle
            .tail
            .iter()
            .map(|entry| chars(&tail_line(entry)))
            .sum::<usize>()
            + longest_line
            + chars("\n## Not included\n")
            + 2 * chars(&format!("- {reserved} more\n"));
        assert!(bundle.tail.len() <= BUNDLE_TAIL_LINES);
        let bound = frame + chars(&reserve) + target_parts + candidates + headings + tail;
        assert!(
            counted >= candidates,
            "measured {counted} characters, the candidates alone hold {candidates}"
        );
        assert!(
            counted <= 2 * bound,
            "measured {counted} characters, twice the parts is {}",
            2 * bound
        );
    }
}
