//! `spec impact --task T` (task spec `task-claims`, canon `code-claims`
//! "Outside a task"): the rules claimed on the code a task changed that its
//! context never named. Warn-only by construction: nothing here changes an
//! exit, a status or a verdict; it writes nothing.
//!
//! - **The task**, read as `spec task show` reads it from the queue, no
//!   schema step ([`SqliteQueue::open_existing`]): naming no task, exit 1;
//!   another repository's, exit 2 naming it; a queue that does not read,
//!   exit 2. Its **base** is its snapshot's `HEAD` (none before approval:
//!   a note, nothing compared); the rest is `--since <base>`'s read.
//! - **Claims on changed items** ([`delta_claims`]): each node an
//!   `implements`, `configures` or node-resolving `assumes` marker on a
//!   delta item (or an item enclosing one, never the file's module) names,
//!   the commit's markers for the removed and changed items, the disk's for
//!   the added and changed ones (`code_delta`'s comments), each node once at
//!   its first site: the disk's side first (the commit's lines only for a
//!   node no disk marker claims), then by (file, item line, marker line). File-level markers (the file's module, an item of no delta)
//!   counted, their claimed nodes listed nowhere; IDs naming no node and
//!   `verifies` markers on the items counted apart.
//! - **Context**, reasons in order: the task's targets and the nodes within
//!   them; its affected nodes and theirs (each resolved now); the task's
//!   bundle (`[budgets] bundle_task`, its cards' disciplines: the package's
//!   `bundle` reference) by its placed items and tail names of layers 1-10,
//!   and the nodes within an item of theirs placed whole (form `text`: its
//!   sections were read; an outline, a header or a summary reads none),
//!   never its claims (the worktree's); the base claims, layer 11's rule
//!   over the commit's markers for the targets, every claim
//!   ([`every_claim`]). The bundle and the base claims are read only when a
//!   node is outside the first two.
//! - **Outside**: each claimed node in no reason, its header and a
//!   document's summary (a section: none), its claim site, whether the
//!   disk's marker is absent at the base on that item (`added`), and its
//!   `verifies` rows of the radius's one judge (`None` when no row could be
//!   read: never "no test reaches it" then).
//! - **Mentions**: the resolving IDs in the comments delta items hold, not
//!   markers, in no reason and no outside claim, each node once at its
//!   first site (the disk's side first, then file and line); at most [`TASK_CLAIMS_MENTIONS_MAX`] listed, the rest
//!   counted.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use specengine_core::check::{BundleLayer, NodeAt, SpecGraph, bundle_task_from_toml};
use specengine_core::task::{DEFAULT_TASK_BUDGET, task_prefix_clash};
use specengine_model::{BindingRow, IdScheme, TaskStatus};
use specengine_store::{GitEnv, QueueError, SqliteQueue, Task, same_repository};

use crate::bundle::{BundleRequest, ItemForm, bundle_with, summary as document_summary};
use crate::bundle_claims::{MarkerNodes, every_claim, marker_nodes};
use crate::code_delta::{
    Compared, DeltaItem, DeltaMarker, DeltaMention, DeltaSpot, ReadSide, tree_markers,
};
use crate::code_walk::CodeTree;
use crate::impact::ImpactRow;
use crate::location::db_path;
use crate::node_set::named_set;
use crate::package::task_disciplines;
use crate::project::ProjectRoot;
use crate::proposals::{queue_cannot, repository_of};
use crate::refs::{Corpus, NodeKey};
use crate::task::{no_task, other_repository};
use crate::{CliError, Env, Globals, Message, one_line};

/// The most mentions `spec impact --task` lists before counting the rest
/// (task spec `task-claims`, "Data": a placeholder until the reference
/// test fixes it).
pub const TASK_CLAIMS_MENTIONS_MAX: usize = 16;

/// The task `--task` names, as read.
pub(crate) struct TaskAsk {
    pub id: String,
    pub status: TaskStatus,
    /// Its snapshot's `HEAD`; `None` before approval.
    pub base: Option<String>,
    pub targets: Vec<String>,
    pub affected: Vec<String>,
    /// Its cards' disciplines (the package's), or the note saying why they
    /// were not read.
    pub disciplines: Result<Vec<String>, String>,
}

/// The task `id` of this repository (see the module documentation):
/// `Ok(Err(reason))` when the queue holds none (exit 1).
pub(crate) fn read_task(
    env: &Env,
    project: &ProjectRoot,
    slug: &str,
    git: &GitEnv,
    id: &str,
) -> Result<Result<TaskAsk, String>, CliError> {
    // `[ids]` taking the proposal or the task prefix, a root in no git
    // worktree: exit 2, as every task command.
    let (_, common_dir) = repository_of(project, git)?;
    if let Some(clash) = task_prefix_clash(&project.config.scheme) {
        return Err(CliError::spec(format!("{}: {clash}", project.config_label)));
    }
    let db = db_path(env, slug)?;
    let Some(queue) = SqliteQueue::open_existing(&db, slug).map_err(queue_cannot)? else {
        return Ok(Err(no_task(id)));
    };
    let listed = queue.list_existing_tasks().map_err(queue_cannot)?;
    if let Some(row) = listed.unreadable.into_iter().find(|row| row.id == id) {
        return Err(queue_cannot(QueueError::from(row)));
    }
    let Some(task) = listed.tasks.into_iter().find(|task| task.id == id) else {
        return Ok(Err(no_task(id)));
    };
    if !same_repository(&task.git_common_dir, &common_dir) {
        return Err(other_repository(
            id,
            slug,
            &task.git_common_dir,
            &common_dir,
        ));
    }
    let disciplines = queue
        .cards_listing_task(&task.id)
        .map(|cards| task_disciplines(&cards))
        .map_err(|error| one_line(&format!("claims: the task's cards not read: {error}")));
    let Task {
        id,
        status,
        snapshot,
        targets,
        affected_nodes,
        ..
    } = task;
    Ok(Ok(TaskAsk {
        id,
        status,
        base: snapshot.map(|snapshot| snapshot.place.commit),
        targets,
        affected: affected_nodes,
        disciplines,
    }))
}

// ------------------------------------------------------------ the claims

/// Why a claimed node is in context, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reason {
    Targets,
    Affected,
    Bundle,
    BaseClaims,
}

/// A claimed node's first site: its marker on a delta item, the item it
/// sits on, and whether the disk's marker is absent at the base there.
struct Site {
    at: NodeAt,
    marker: DeltaMarker,
    item: DeltaItem,
    added: bool,
}

/// What `--task` reads from the delta beside `--since`'s seeds, over the
/// read's corpus and graph (see the module documentation).
pub(crate) struct DeltaClaims {
    /// Each claimed node once, at its first site, in site order.
    sites: Vec<Site>,
    unresolved: usize,
    verifies: usize,
    file_level: usize,
    /// Each mentioned node once, at its first site, in site order.
    mentions: Vec<(NodeAt, DeltaMention)>,
    targets: BTreeSet<NodeAt>,
    affected: BTreeSet<NodeAt>,
    /// The base claims; `None` when every node is a target's or an
    /// affected node's (neither they nor the bundle are read).
    base: Option<BTreeSet<NodeAt>>,
    /// Per claimed node: it and the nodes within it, as the corpus keys
    /// them (its `verifies` rows').
    within: BTreeMap<NodeAt, BTreeSet<NodeKey>>,
}

/// What [`delta_claims`] reads.
pub(crate) struct ClaimsInput<'a, 'g> {
    pub task: &'a TaskAsk,
    pub compared: &'a Compared,
    /// The commit's code tree.
    pub old: &'a CodeTree,
    /// The walk on disk.
    pub new: &'a CodeTree,
    pub graph: &'a SpecGraph<'g>,
    pub scheme: &'a IdScheme,
}

/// The claims on the delta's items (see the module documentation), each
/// ID judged by `corpus` (the one `--since`'s seeds are judged by).
pub(crate) fn delta_claims(input: &ClaimsInput<'_, '_>, corpus: &mut Corpus<'_>) -> DeltaClaims {
    let graph = input.graph;
    let paths: Vec<&str> = corpus.resolver.paths().to_vec();
    let files: BTreeMap<&str, usize> = paths
        .iter()
        .enumerate()
        .map(|(file, path)| (*path, file))
        .collect();
    let at_of = |key: NodeKey| -> Option<NodeAt> {
        let path = paths.get(key.file)?;
        graph
            .file_of(path)
            .map(|file| NodeAt { file, ord: key.ord })
    };
    let key_of = |at: NodeAt| -> Option<NodeKey> {
        let path = graph.paths().get(at.file)?;
        files.get(path).map(|&file| NodeKey { file, ord: at.ord })
    };
    let comments = input.compared.comments(input.old, input.new, input.scheme);

    // Each marker judged once by layer 11's rule.
    let judged: Vec<MarkerNodes> = comments
        .markers
        .iter()
        .map(|marker| marker_nodes(corpus, &at_of, marker.relation, &marker.id))
        .collect();
    // The base's claiming markers on its items: (file, symbol, kind, node).
    let mut at_base: BTreeSet<(&str, &str, &str, NodeAt)> = BTreeSet::new();
    for (marker, named) in comments.markers.iter().zip(&judged) {
        if let (
            ReadSide::Base,
            Some(item),
            MarkerNodes::Named {
                rank: Some(_),
                nodes,
            },
        ) = (marker.side, &marker.item, named)
        {
            for &at in nodes {
                at_base.insert((&item.file, &item.symbol, &item.item_kind, at));
            }
        }
    }
    let mut unresolved: BTreeSet<&str> = BTreeSet::new();
    let mut verifies: BTreeSet<NodeAt> = BTreeSet::new();
    let mut file_level: BTreeSet<NodeAt> = BTreeSet::new();
    let mut candidates: Vec<(usize, Site)> = Vec::new();
    for (marker, named) in comments.markers.iter().zip(&judged) {
        match (marker.spot, named) {
            (DeltaSpot::OnItem, MarkerNodes::Unresolved) => {
                unresolved.insert(&marker.id);
            }
            (DeltaSpot::OnItem, MarkerNodes::Named { rank: None, nodes }) => {
                verifies.extend(nodes.iter().copied());
            }
            (
                DeltaSpot::OnItem,
                MarkerNodes::Named {
                    rank: Some(rank),
                    nodes,
                },
            ) => {
                let Some(item) = &marker.item else {
                    continue;
                };
                for &at in nodes {
                    let added = marker.side == ReadSide::Disk
                        && !at_base.contains(&(&item.file, &item.symbol, &item.item_kind, at));
                    candidates.push((
                        *rank,
                        Site {
                            at,
                            marker: marker.clone(),
                            item: item.clone(),
                            added,
                        },
                    ));
                }
            }
            (
                DeltaSpot::FileLevel,
                MarkerNodes::Named {
                    rank: Some(_),
                    nodes,
                },
            ) => {
                file_level.extend(nodes.iter().copied());
            }
            _ => {}
        }
    }
    let path_of = |at: NodeAt| graph.paths().get(at.file).copied().unwrap_or_default();
    candidates.sort_by(|(a_rank, a), (b_rank, b)| {
        site_order(a, *a_rank, path_of(a.at)).cmp(&site_order(b, *b_rank, path_of(b.at)))
    });
    let mut seen: BTreeSet<NodeAt> = BTreeSet::new();
    let sites: Vec<Site> = candidates
        .into_iter()
        .map(|(_, site)| site)
        .filter(|site| seen.insert(site.at))
        .collect();
    let claimed: BTreeSet<NodeAt> = sites.iter().map(|site| site.at).collect();
    let file_level = file_level.difference(&claimed).count();

    // Mentions: each resolving ID's nodes, each node once at its first site.
    let mut found: Vec<(NodeAt, DeltaMention)> = Vec::new();
    for mention in &comments.mentions {
        let judged = corpus.judge(&mention.written);
        if !judged.state.names_nodes() {
            continue;
        }
        for at in judged.nodes.iter().filter_map(|&key| at_of(key)) {
            found.push((at, mention.clone()));
        }
    }
    found.sort_by(|(a_at, a), (b_at, b)| {
        mention_order(a, *a_at, path_of(*a_at)).cmp(&mention_order(b, *b_at, path_of(*b_at)))
    });
    let mut seen: BTreeSet<NodeAt> = BTreeSet::new();
    let mentions: Vec<(NodeAt, DeltaMention)> = found
        .into_iter()
        .filter(|(at, _)| seen.insert(*at))
        .collect();

    // The first two reasons, each resolved now with the nodes within it.
    let scheme = input.scheme;
    let targets: BTreeSet<NodeAt> = named_set(corpus, scheme, &input.task.targets)
        .into_iter()
        .filter_map(at_of)
        .collect();
    let affected: BTreeSet<NodeAt> = named_set(corpus, scheme, &input.task.affected)
        .into_iter()
        .filter_map(at_of)
        .collect();
    let beyond = |at: &NodeAt| !targets.contains(at) && !affected.contains(at);
    let needed =
        sites.iter().any(|site| beyond(&site.at)) || mentions.iter().any(|(at, _)| beyond(at));
    let base = needed.then(|| {
        let markers = tree_markers(input.old);
        every_claim(&markers, corpus, &at_of, &targets)
    });
    let within = sites
        .iter()
        .map(|site| {
            let keys = graph
                .within(site.at)
                .into_iter()
                .filter_map(key_of)
                .collect();
            (site.at, keys)
        })
        .collect();
    DeltaClaims {
        sites,
        unresolved: unresolved.len(),
        verifies: verifies.len(),
        file_level,
        mentions,
        targets,
        affected,
        base,
        within,
    }
}

/// A site's order key: the disk's side first (the two sides' lines are
/// never compared), file, item line, marker line, relation, then the
/// node's (path, position).
type SiteOrder<'s> = (ReadSide, &'s str, usize, usize, usize, &'s str, usize);

fn site_order<'s>(site: &'s Site, rank: usize, path: &'s str) -> SiteOrder<'s> {
    (
        site.marker.side,
        &site.marker.file,
        site.item.line,
        site.marker.line,
        rank,
        path,
        site.at.ord,
    )
}

/// A mention's order: the disk's side first, file, line, then the node's
/// (path, position).
fn mention_order<'m>(
    mention: &'m DeltaMention,
    at: NodeAt,
    path: &'m str,
) -> (ReadSide, &'m str, usize, &'m str, usize) {
    (mention.side, &mention.file, mention.line, path, at.ord)
}

// ---------------------------------------------------------- the outcome

/// `spec impact --task`'s claims (task spec `task-claims`, "Data").
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TaskClaims {
    pub task: String,
    pub status: TaskStatus,
    /// The snapshot's commit, its full OID; `None` before approval.
    pub base: Option<String>,
    pub counts: ClaimCounts,
    /// In site order (the disk's sites, then the commit's).
    pub outside: Vec<OutsideClaim>,
    /// In site order, at most [`TASK_CLAIMS_MENTIONS_MAX`].
    pub mentions: Vec<ClaimMention>,
    /// The mentions past them.
    pub mentions_more: usize,
}

impl TaskClaims {
    /// A task never approved: nothing compared.
    pub(crate) fn unapproved(task: &TaskAsk) -> Self {
        Self {
            task: task.id.clone(),
            status: task.status,
            base: None,
            counts: ClaimCounts::default(),
            outside: Vec::new(),
            mentions: Vec::new(),
            mentions_more: 0,
        }
    }
}

/// The claims' counts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub(crate) struct ClaimCounts {
    /// Claimed nodes on changed items: in context and outside.
    pub claims: usize,
    pub in_context: InContext,
    pub outside: usize,
    /// Distinct IDs on changed items naming no node.
    pub unresolved: usize,
    /// Distinct nodes `verifies` markers on changed items name.
    pub verifies: usize,
    /// Distinct nodes claimed only file-level in the changed files.
    pub file_level: usize,
    /// Mentioned nodes: listed and past the list.
    pub mentions: usize,
}

/// The claims in context, each by its first reason.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub(crate) struct InContext {
    pub targets: usize,
    pub affected: usize,
    pub bundle: usize,
    pub base_claims: usize,
}

/// A claim outside the task's context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OutsideClaim {
    /// Its ID, else its path.
    pub id: String,
    pub kind: Option<String>,
    pub title: Option<String>,
    pub path: String,
    pub line: usize,
    /// A document's summary, trimmed; `None` for a section or none.
    pub summary: Option<String>,
    /// `implements`, `configures` or `assumes`.
    pub relation: &'static str,
    pub file: String,
    pub symbol: String,
    pub item_kind: String,
    pub item_line: usize,
    /// The disk's marker, absent at the base on that item.
    pub added: bool,
    /// Its `verifies` rows and those of the nodes within it, in verify's
    /// row order; `None` when no row could be read.
    pub tests: Option<Vec<ImpactRow>>,
}

/// A mention on a changed item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct ClaimMention {
    /// The node's ID, else its path.
    pub id: String,
    pub file: String,
    pub line: usize,
    pub symbol: String,
    pub item_kind: String,
}

/// What [`finish`] reads beside the claims.
pub(crate) struct FinishRead<'a, 'g> {
    pub env: &'a Env,
    pub globals: &'a Globals,
    /// The config's text (`[budgets] bundle_task`).
    pub text: &'a str,
    pub git: &'a GitEnv,
    pub graph: &'a SpecGraph<'g>,
    /// The radius's `verifies` rows, `None` when none could be read, and
    /// each one's set nodes, in step.
    pub tests: Option<&'a [ImpactRow]>,
    pub test_nodes: &'a [BTreeSet<NodeKey>],
}

/// The claims sorted by reason (see the module documentation), the task's
/// bundle read when [`delta_claims`] found a node beyond the first two
/// reasons; its notes into `messages`.
pub(crate) fn finish(
    read: &FinishRead<'_, '_>,
    task: &TaskAsk,
    base: &str,
    claims: DeltaClaims,
    messages: &mut Vec<Message>,
) -> TaskClaims {
    let graph = read.graph;
    let bundle = match &claims.base {
        Some(_) => bundle_names(read, task, messages),
        None => BundleNames::default(),
    };
    let named = |at: NodeAt| -> (String, String) {
        let path = graph.paths().get(at.file).copied().unwrap_or_default();
        (path.to_owned(), graph.name(at))
    };
    // Every node within an item placed whole, the item itself too.
    let read_whole: BTreeSet<NodeAt> = bundle
        .whole
        .iter()
        .filter_map(|(path, name)| node_named(graph, path, name))
        .flat_map(|at| graph.within(at))
        .collect();
    let base_claims = claims.base.unwrap_or_default();
    let reason = |at: NodeAt| -> Option<Reason> {
        if claims.targets.contains(&at) {
            Some(Reason::Targets)
        } else if claims.affected.contains(&at) {
            Some(Reason::Affected)
        } else if bundle.names.contains(&named(at)) || read_whole.contains(&at) {
            Some(Reason::Bundle)
        } else if base_claims.contains(&at) {
            Some(Reason::BaseClaims)
        } else {
            None
        }
    };
    let mut counts = ClaimCounts {
        claims: claims.sites.len(),
        unresolved: claims.unresolved,
        verifies: claims.verifies,
        file_level: claims.file_level,
        ..ClaimCounts::default()
    };
    let mut outside = Vec::new();
    for site in &claims.sites {
        match reason(site.at) {
            Some(Reason::Targets) => counts.in_context.targets += 1,
            Some(Reason::Affected) => counts.in_context.affected += 1,
            Some(Reason::Bundle) => counts.in_context.bundle += 1,
            Some(Reason::BaseClaims) => counts.in_context.base_claims += 1,
            None => outside.push(outside_claim(read, site, claims.within.get(&site.at))),
        }
    }
    counts.outside = outside.len();
    let claimed: BTreeSet<NodeAt> = claims.sites.iter().map(|site| site.at).collect();
    let mut mentions: Vec<ClaimMention> = claims
        .mentions
        .iter()
        .filter(|(at, _)| reason(*at).is_none() && !claimed.contains(at))
        .map(|(at, mention)| ClaimMention {
            id: graph.name(*at),
            file: mention.file.clone(),
            line: mention.line,
            symbol: mention.item.symbol.clone(),
            item_kind: mention.item.item_kind.clone(),
        })
        .collect();
    counts.mentions = mentions.len();
    let mentions_more = mentions.len().saturating_sub(TASK_CLAIMS_MENTIONS_MAX);
    mentions.truncate(TASK_CLAIMS_MENTIONS_MAX);
    TaskClaims {
        task: task.id.clone(),
        status: task.status,
        base: Some(base.to_owned()),
        counts,
        outside,
        mentions,
        mentions_more,
    }
}

/// An outside claim: its node's header and summary, its site, and its
/// `verifies` rows (those whose set nodes meet `within`).
fn outside_claim(
    read: &FinishRead<'_, '_>,
    site: &Site,
    within: Option<&BTreeSet<NodeKey>>,
) -> OutsideClaim {
    let graph = read.graph;
    let at = site.at;
    let node = graph.node(at);
    let tests = read.tests.map(|rows| {
        rows.iter()
            .zip(read.test_nodes)
            .filter(|(_, nodes)| within.is_some_and(|within| !within.is_disjoint(nodes)))
            .map(|(row, _)| row.clone())
            .collect()
    });
    OutsideClaim {
        id: graph.name(at),
        kind: node.and_then(|node| node.kind.clone()),
        title: node.and_then(|node| node.title.clone()),
        path: graph
            .paths()
            .get(at.file)
            .copied()
            .unwrap_or_default()
            .to_owned(),
        line: graph.line(at),
        summary: document_summary(graph, at).map(|summary| summary.trim().to_owned()),
        relation: site.marker.relation.as_str(),
        file: site.item.file.clone(),
        symbol: site.item.symbol.clone(),
        item_kind: site.item.item_kind.clone(),
        item_line: site.item.line,
        added: site.added,
        tests,
    }
}

/// The node of `graph` at `path` named `name` (its ID, else its path), as
/// the bundle names its items; `None` when the graph holds none.
fn node_named(graph: &SpecGraph<'_>, path: &str, name: &str) -> Option<NodeAt> {
    let file = graph.file_of(path)?;
    (0..graph.nodes(file).len())
        .map(|ord| NodeAt { file, ord })
        .find(|&at| graph.name(at) == name)
}

/// What the task's bundle names in layers 1-10, each node as (path, ID
/// else path).
#[derive(Default)]
struct BundleNames {
    /// Each item placed and each tail name of a node.
    names: BTreeSet<(String, String)>,
    /// The items placed whole (form `text`): the nodes within them were
    /// read too.
    whole: BTreeSet<(String, String)>,
}

/// The task's bundle's names (the package's `bundle` reference: its
/// targets, `[budgets] bundle_task` else [`DEFAULT_TASK_BUDGET`], its cards'
/// disciplines) in layers 1-10; none, with a note, when it cannot be made.
/// Never an exit.
fn bundle_names(
    read: &FinishRead<'_, '_>,
    task: &TaskAsk,
    messages: &mut Vec<Message>,
) -> BundleNames {
    let not_read = |why: &str| {
        Message::Note(one_line(&format!(
            "claims: the task's bundle not read: {why}"
        )))
    };
    if task.targets.is_empty() {
        return BundleNames::default();
    }
    let budget = match bundle_task_from_toml(read.text) {
        Ok(Some(found)) => found.tokens,
        Ok(None) => DEFAULT_TASK_BUDGET,
        Err(error) => {
            messages.push(not_read(&error.message));
            return BundleNames::default();
        }
    };
    let disciplines = match &task.disciplines {
        Ok(disciplines) => disciplines.clone(),
        Err(note) => {
            messages.push(Message::Note(note.clone()));
            Vec::new()
        }
    };
    let request = BundleRequest {
        references: task.targets.clone(),
        budget: Some(i64::from(budget)),
        git: read.git.clone(),
        disciplines,
    };
    let outcome = match bundle_with(read.env, read.globals, &request, None, None) {
        Ok(outcome) => outcome,
        Err(error) => {
            let message = error
                .message
                .strip_prefix("spec: ")
                .unwrap_or(&error.message);
            messages.push(not_read(message));
            return BundleNames::default();
        }
    };
    let Some(bundle) = outcome.bundle else {
        messages.push(not_read(outcome.reason.as_deref().unwrap_or("not made")));
        return BundleNames::default();
    };
    // Layers 5 and 9 hold rows and their tail entries are rows; layer 11's
    // items and names are the worktree's claims.
    let node_layer = |layer: BundleLayer| {
        !matches!(
            layer,
            BundleLayer::Bindings | BundleLayer::Tests | BundleLayer::Claims
        )
    };
    let mut names = BundleNames::default();
    for item in bundle
        .layers
        .iter()
        .filter(|(layer, _)| node_layer(*layer))
        .flat_map(|(_, items)| items)
    {
        let name = (item.path.clone(), item.name.clone());
        if item.form == ItemForm::Text {
            names.whole.insert(name.clone());
        }
        names.names.insert(name);
    }
    names.names.extend(
        bundle
            .tail
            .iter()
            .filter(|entry| node_layer(entry.layer))
            .map(|entry| (entry.path.clone(), entry.name.clone())),
    );
    names
}

// ------------------------------------------------------------ rendering

/// `task <T> | base <prefix hex or -> | <status>`.
pub(crate) fn claims_task_line(claims: &TaskClaims, prefix: usize) -> String {
    let base: String = claims.base.as_deref().map_or_else(
        || "-".to_owned(),
        |base| base.chars().take(prefix).collect(),
    );
    format!(
        "task {} | base {base} | {}",
        one_line(&claims.task),
        claims.status
    )
}

/// `claims: <n> on changed items: <i> in context, <o> outside[; unresolved
/// <u>][; verifies <v>][; file-level <l>][; mentions <m>]`, zero parts
/// omitted; none before approval.
pub(crate) fn claims_line(claims: &TaskClaims) -> Option<String> {
    claims.base.as_ref()?;
    let counts = claims.counts;
    let context = counts.in_context;
    let within = context.targets + context.affected + context.bundle + context.base_claims;
    let mut line = format!(
        "claims: {} on changed items: {within} in context, {} outside",
        counts.claims, counts.outside
    );
    for (count, word) in [
        (counts.unresolved, "unresolved"),
        (counts.verifies, "verifies"),
        (counts.file_level, "file-level"),
        (counts.mentions, "mentions"),
    ] {
        if count > 0 {
            line.push_str(&format!("; {word} {count}"));
        }
    }
    Some(line)
}

/// An outside claim's lines: `outside <id> | <kind or -> | <title or -> |
/// <path>:<line> | <relation> <file>:<item line> <symbol> <item kind>[ |
/// added by this task]`, then, two spaces in, its summary, then `no test
/// reaches it` or each row's lines (`row_text`'s, `test <row>` first);
/// neither when no row could be read.
pub(crate) fn outside_lines(
    claim: &OutsideClaim,
    row_text: impl Fn(&ImpactRow) -> Vec<String>,
) -> Vec<String> {
    let field = |value: Option<&String>| value.map_or_else(|| "-".to_owned(), |v| one_line(v));
    let mut head = format!(
        "outside {} | {} | {} | {}:{} | {} {}:{} {} {}",
        one_line(&claim.id),
        field(claim.kind.as_ref()),
        field(claim.title.as_ref()),
        one_line(&claim.path),
        claim.line,
        claim.relation,
        one_line(&claim.file),
        claim.item_line,
        one_line(&claim.symbol),
        one_line(&claim.item_kind)
    );
    if claim.added {
        head.push_str(" | added by this task");
    }
    let mut lines = vec![head];
    if let Some(summary) = &claim.summary {
        lines.push(format!("  {}", one_line(summary)));
    }
    match &claim.tests {
        Some(rows) if rows.is_empty() => lines.push("  no test reaches it".to_owned()),
        Some(rows) => {
            for row in rows {
                lines.extend(row_text(row).into_iter().map(|line| format!("  {line}")));
            }
        }
        None => {}
    }
    lines
}

/// `mention <id> | <file>:<line> | <symbol> <item kind>`.
pub(crate) fn mention_line(mention: &ClaimMention) -> String {
    format!(
        "mention {} | {}:{} | {} {}",
        one_line(&mention.id),
        one_line(&mention.file),
        mention.line,
        one_line(&mention.symbol),
        one_line(&mention.item_kind)
    )
}

/// `claims` as the JSON holds it: the first `outside` and `mentions`
/// printed.
#[derive(Serialize)]
pub(crate) struct ClaimsJson<'a> {
    task: &'a str,
    status: TaskStatus,
    base: Option<&'a str>,
    counts: ClaimCounts,
    outside: Vec<OutsideJson<'a>>,
    mentions: &'a [ClaimMention],
    mentions_more: usize,
}

#[derive(Serialize)]
struct OutsideJson<'a> {
    id: &'a str,
    kind: Option<&'a str>,
    title: Option<&'a str>,
    path: &'a str,
    line: usize,
    summary: Option<&'a str>,
    relation: &'a str,
    file: &'a str,
    symbol: &'a str,
    item_kind: &'a str,
    item_line: usize,
    added: bool,
    tests: Option<Vec<&'a BindingRow>>,
}

impl<'a> ClaimsJson<'a> {
    /// `claims` with its first `outside` and `mentions` items.
    pub(crate) fn printed(claims: &'a TaskClaims, outside: usize, mentions: usize) -> Self {
        let outside = &claims.outside[..outside.min(claims.outside.len())];
        Self {
            task: &claims.task,
            status: claims.status,
            base: claims.base.as_deref(),
            counts: claims.counts,
            outside: outside
                .iter()
                .map(|claim| OutsideJson {
                    id: &claim.id,
                    kind: claim.kind.as_deref(),
                    title: claim.title.as_deref(),
                    path: &claim.path,
                    line: claim.line,
                    summary: claim.summary.as_deref(),
                    relation: claim.relation,
                    file: &claim.file,
                    symbol: &claim.symbol,
                    item_kind: &claim.item_kind,
                    item_line: claim.item_line,
                    added: claim.added,
                    tests: claim
                        .tests
                        .as_ref()
                        .map(|rows| rows.iter().map(|row| &row.row).collect()),
                })
                .collect(),
            mentions: &claims.mentions[..mentions.min(claims.mentions.len())],
            mentions_more: claims.mentions_more,
        }
    }
}
