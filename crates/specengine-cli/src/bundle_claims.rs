//! Layer 11 of `spec bundle`, claims (task spec `bundle-claims`): the
//! nodes the markers on and beside the targets' bound code claim, from the
//! bundle's one code read (`bindings.rs` [`SetAround`]: the snapshot the
//! judge bound its selected files from, each BLAKE3-checked), by marker
//! relation and place only, never by a node's kind (a domain-free core).
//! Fitting, rendering and the claims line are `bundle.rs`'.
//!
//! - **Bound code**: the targets' layer 5 rows. Their files are the bound
//!   files (a keyless row's too); their items the bound items: a Rust
//!   item, an inline module (a row on the file's module binds no item), a
//!   RON value path but `root`.
//! - **Scope**: a marker is **same item** when it sits on a bound item, an
//!   item enclosing one (up the stored parent chain: inline modules,
//!   `impl`s, traits; never the file's module) or an item within one; a
//!   RON path when it is a bound path or encloses one or lies within one by
//!   whole segments (`.`, `[`, `{`), never `root`. Anywhere else in a bound
//!   file: **same file**.
//! - **Claims**: the nodes an `implements`, `configures` or `assumes`
//!   marker in a bound file resolves to (resolved, an alias, each holder of
//!   an ambiguous ID), never a target or a node within one. A site is a
//!   row's key (node, relation, file, binding); a node's first site is the
//!   least by (scope, relation in that order, file, first marker line,
//!   symbol); nodes by (first site's scope, its relation, path, position).
//! - **Counted**: the distinct written IDs of the bound files' markers of
//!   any relation that resolve to no node (dangling, queue, another
//!   project's, a look-alike, never its fix's node): `unresolved`; the
//!   distinct nodes their `verifies` markers resolve to, targets and the
//!   nodes within them aside: `verifies`.
//! - **Mentions**: the resolving IDs of the bound files' stored mentions,
//!   never a target, a node within one, a candidate of layers 2-10 or a
//!   claim node; same item by the mention's binding, as a marker's, named
//!   by (path, position); the rest of the bound files one count.

use std::collections::{BTreeMap, BTreeSet};

use specengine_code::{MOD_KIND, Relation};
use specengine_core::check::{BundleLayer, BundleLayers, NodeAt, SpecGraph};
use specengine_store::{StoredBinding, StoredSymbol};

use crate::bindings::{SetAround, SetRow};
use crate::code_index::RON_AMBIGUOUS;
use crate::refs::{Corpus, ITEM, IdState, MODULE, NodeKey, RON};

/// The most claim IDs the claims line names before `+<k>` and its pointer
/// (task spec `bundle-claims`, "Data": a placeholder until `claims-recall`
/// fixes it).
pub const CLAIMS_NAMED_MAX: usize = 32;

/// The most same-item mentions the also line names before `+<k>` (task
/// spec `bundle-claims`, "Data": a placeholder as [`CLAIMS_NAMED_MAX`]).
pub const CLAIMS_MENTIONS_MAX: usize = 8;

/// A RON file's own value: never an item, the rest of its file.
const RON_ROOT: &str = "root";

/// The marker relations that claim, in claim order.
const CLAIMING: [Relation; 3] = [
    Relation::Implements,
    Relation::Configures,
    Relation::Assumes,
];

/// Where a claim sits beside the targets' bound items.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ClaimScope {
    /// On a bound item, an item enclosing one or an item within one.
    SameItem,
    /// Elsewhere in a bound file.
    SameFile,
}

impl ClaimScope {
    /// Its JSON word.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SameItem => "same_item",
            Self::SameFile => "same_file",
        }
    }

    /// Its words in a claim item's header.
    pub fn words(self) -> &'static str {
        match self {
            Self::SameItem => "same item",
            Self::SameFile => "same file",
        }
    }
}

/// A claim node's first site: its claiming marker's row and how many
/// claim sites the node has in the bound files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimPlace {
    /// `implements`, `configures` or `assumes`.
    pub relation: &'static str,
    pub scope: ClaimScope,
    pub file: String,
    /// The row's symbol: an item's or a module's qualified path, a RON
    /// value's path; `None` keyless.
    pub symbol: Option<String>,
    /// The item's kind; `None` but for an item.
    pub item_kind: Option<String>,
    /// The row's line: an item's stored first line, a RON value's first
    /// marker's; `None` for a module and keyless.
    pub line: Option<u64>,
    /// Its claim sites, at least 1.
    pub sites: usize,
    /// A RON row: its place prints `<file>#<symbol>`.
    pub ron: bool,
}

impl ClaimPlace {
    /// `<place>` in a claim item's header: the row's symbol (a RON row
    /// `<file>#<path>`), else its file.
    pub(crate) fn place_text(&self) -> String {
        match (&self.symbol, self.ron) {
            (Some(path), true) => format!("{}#{path}", self.file),
            (Some(symbol), false) => symbol.clone(),
            (None, _) => self.file.clone(),
        }
    }
}

/// A node the bound code claims, in claim order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ClaimNode {
    pub node: NodeAt,
    pub place: ClaimPlace,
    /// A candidate of layers 2-10: named there, a tail name, or in the
    /// claims line; never a layer 11 item.
    pub earlier: bool,
}

/// What the targets' bound code claims, mentions and counts (see the
/// module documentation).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Claims {
    /// Every claim node, each once, in claim order.
    pub nodes: Vec<ClaimNode>,
    /// The same-item mentions' nodes, by (path, position).
    pub mentions: Vec<NodeAt>,
    /// The same-file mentions' nodes, the same-item ones aside.
    pub file_mentions: usize,
    pub unresolved: usize,
    pub verifies: usize,
    /// The first bound file by path: the also line's place when it is a
    /// not-included entry.
    pub first_file: Option<String>,
}

/// A bound file's bound items: Rust item `ord`s, RON paths.
#[derive(Default)]
struct BoundItems<'r> {
    ords: BTreeSet<u32>,
    paths: Vec<&'r str>,
}

/// Where a marker or a mention sits in its file.
enum Spot<'s> {
    Item(u32),
    Ron(&'s str),
    File,
}

impl<'s> Spot<'s> {
    fn of(binding: &'s StoredBinding) -> Self {
        match binding.binding.as_str() {
            ITEM | MODULE => binding
                .symbol
                .as_ref()
                .map_or(Self::File, |symbol| Self::Item(symbol.ord)),
            RON | RON_AMBIGUOUS => binding.anchor.as_deref().map_or(Self::File, Self::Ron),
            _ => Self::File,
        }
    }
}

/// One file's same-item test: the `ord`s on, enclosing or within a bound
/// item, and the bound RON paths.
struct SameItem<'r> {
    ords: BTreeSet<u32>,
    paths: &'r [&'r str],
}

impl SameItem<'_> {
    fn scope(&self, spot: &Spot<'_>) -> ClaimScope {
        let same = match spot {
            Spot::Item(ord) => self.ords.contains(ord),
            Spot::Ron(path) => {
                *path != RON_ROOT
                    && self.paths.iter().any(|bound| {
                        bound == path || encloses(bound, path) || encloses(path, bound)
                    })
            }
            Spot::File => false,
        };
        if same {
            ClaimScope::SameItem
        } else {
            ClaimScope::SameFile
        }
    }
}

/// `outer` encloses `inner` by whole RON segments; `root` encloses nothing.
fn encloses(outer: &str, inner: &str) -> bool {
    outer != RON_ROOT
        && inner.len() > outer.len()
        && inner.starts_with(outer)
        && matches!(inner.as_bytes().get(outer.len()), Some(b'.' | b'[' | b'{'))
}

/// The `ord`s of `symbols` on a bound item, enclosing one up the stored
/// parent chain, or within one.
fn same_item_ords(symbols: &[StoredSymbol], bound: &BTreeSet<u32>) -> BTreeSet<u32> {
    let parent: BTreeMap<u32, Option<u32>> = symbols
        .iter()
        .map(|symbol| (symbol.ord, symbol.parent_ord))
        .collect();
    let parent = &parent;
    let longest = symbols.len() + 1;
    // A chain is at most as long as the file's items: a malformed parent
    // never loops.
    let chain = move |from: u32| {
        let mut at = Some(from);
        std::iter::from_fn(move || {
            let here = at?;
            at = parent.get(&here).copied().flatten();
            Some(here)
        })
        .take(longest)
    };
    let mut same: BTreeSet<u32> = bound.iter().flat_map(|&ord| chain(ord)).collect();
    for symbol in symbols {
        if chain(symbol.ord).any(|ord| bound.contains(&ord)) {
            same.insert(symbol.ord);
        }
    }
    same
}

/// A row's key as a site: relation, file, binding word, symbol or anchor,
/// item kind.
type SiteKey = (usize, String, String, Option<String>, Option<String>);

/// A site's facts: its scope, its first marker line and its place.
struct Site {
    scope: ClaimScope,
    first_line: u32,
    place: ClaimPlace,
}

/// The claims of the targets' bound code (see the module documentation):
/// `bound` the targets' layer 5 rows, `around` the read's snapshot,
/// `corpus` the spec corpus the read judged (its keys mapped to the graph
/// by `at_of`).
pub(crate) fn claims_of(
    graph: &SpecGraph<'_>,
    layers: &BundleLayers,
    corpus: &mut Corpus<'_>,
    at_of: &dyn Fn(NodeKey) -> Option<NodeAt>,
    bound: &[SetRow],
    around: &SetAround,
) -> Claims {
    let inside: BTreeSet<NodeAt> = layers
        .targets
        .iter()
        .flat_map(|&at| graph.within(at))
        .collect();
    let earlier: BTreeSet<NodeAt> = layers
        .candidates
        .iter()
        .filter(|candidate| candidate.layer != BundleLayer::Claims)
        .map(|candidate| candidate.node)
        .collect();

    // The bound files and their bound items.
    let mut files: BTreeMap<&str, BoundItems<'_>> = BTreeMap::new();
    for set_row in bound {
        let row = &set_row.row;
        let items = files.entry(row.file.as_str()).or_default();
        let stored = || around.symbols.get(&row.file).map_or(&[][..], Vec::as_slice);
        match (row.kind.as_deref(), row.symbol.as_deref()) {
            (Some(ITEM), Some(symbol)) => items.ords.extend(
                stored()
                    .iter()
                    .filter(|candidate| {
                        candidate.qpath == symbol
                            && Some(candidate.item_kind.as_str()) == row.item_kind.as_deref()
                    })
                    .map(|candidate| candidate.ord),
            ),
            // An inline module is a stored item (never a namesake of
            // another kind); the file's module is not.
            (Some(MODULE), Some(symbol)) => items.ords.extend(
                stored()
                    .iter()
                    .filter(|candidate| {
                        candidate.qpath == symbol && candidate.item_kind == MOD_KIND
                    })
                    .map(|candidate| candidate.ord),
            ),
            (Some(RON), Some(path)) if path != RON_ROOT => items.paths.push(path),
            _ => {}
        }
    }
    let same: BTreeMap<&str, SameItem<'_>> = files
        .iter()
        .map(|(&file, items)| {
            let symbols = around.symbols.get(file).map_or(&[][..], Vec::as_slice);
            let test = SameItem {
                ords: same_item_ords(symbols, &items.ords),
                paths: &items.paths,
            };
            (file, test)
        })
        .collect();

    let mut sites: BTreeMap<NodeAt, BTreeMap<SiteKey, Site>> = BTreeMap::new();
    let mut unresolved: BTreeSet<&str> = BTreeSet::new();
    let mut verifies: BTreeSet<NodeAt> = BTreeSet::new();
    for marker in &around.markers {
        let Some(test) = same.get(marker.path.as_str()) else {
            continue;
        };
        let Some(relation) = relation_of(&marker.relation) else {
            continue;
        };
        let (rank, nodes) = match marker_nodes(corpus, at_of, relation, &marker.id) {
            MarkerNodes::Unresolved => {
                unresolved.insert(marker.id.as_str());
                continue;
            }
            MarkerNodes::Named { rank, nodes } => (rank, nodes),
        };
        let nodes = nodes.into_iter().filter(|at| !inside.contains(at));
        let Some(rank) = rank else {
            verifies.extend(nodes);
            continue;
        };
        let spot = Spot::of(&marker.binding);
        let scope = test.scope(&spot);
        let (symbol, item_kind, line, ron) = row_place(&marker.binding, marker.line);
        for node in nodes {
            let key: SiteKey = (
                rank,
                marker.path.clone(),
                marker.binding.binding.clone(),
                symbol.clone().or_else(|| marker.binding.anchor.clone()),
                item_kind.clone(),
            );
            let site = sites
                .entry(node)
                .or_default()
                .entry(key)
                .or_insert_with(|| Site {
                    scope,
                    first_line: marker.line,
                    place: ClaimPlace {
                        relation: relation.as_str(),
                        scope,
                        file: marker.path.clone(),
                        symbol: symbol.clone(),
                        item_kind: item_kind.clone(),
                        line,
                        sites: 1,
                        ron,
                    },
                });
            if marker.line < site.first_line {
                site.first_line = marker.line;
                // A RON row's line is its first marker's.
                if site.place.ron {
                    site.place.line = Some(u64::from(marker.line));
                }
            }
        }
    }

    let path_of = |at: NodeAt| graph.paths().get(at.file).copied().unwrap_or_default();
    let mut nodes: Vec<(ClaimScope, usize, &str, usize, ClaimNode)> = sites
        .into_iter()
        .filter_map(|(node, sites)| {
            let count = sites.len();
            let (key, first) = sites.into_iter().min_by(|(a_key, a), (b_key, b)| {
                (a.scope, a_key.0, &a_key.1, a.first_line, &a.place.symbol).cmp(&(
                    b.scope,
                    b_key.0,
                    &b_key.1,
                    b.first_line,
                    &b.place.symbol,
                ))
            })?;
            let mut place = first.place;
            place.sites = count;
            let claim = ClaimNode {
                node,
                place,
                earlier: earlier.contains(&node),
            };
            Some((first.scope, key.0, path_of(node), node.ord, claim))
        })
        .collect();
    nodes.sort_by(|a, b| (a.0, a.1, a.2, a.3).cmp(&(b.0, b.1, b.2, b.3)));
    let nodes: Vec<ClaimNode> = nodes.into_iter().map(|(.., claim)| claim).collect();
    let claimed: BTreeSet<NodeAt> = nodes.iter().map(|claim| claim.node).collect();

    // Mentions: resolving, none already in the bundle or claimed.
    let mut item_mentions: BTreeSet<NodeAt> = BTreeSet::new();
    let mut file_mentions: BTreeSet<NodeAt> = BTreeSet::new();
    for mention in &around.mentions {
        let Some(test) = same.get(mention.path.as_str()) else {
            continue;
        };
        let judged = corpus.judge(&mention.written);
        if !matches!(
            judged.state,
            IdState::Resolved | IdState::Alias | IdState::Ambiguous
        ) {
            continue;
        }
        let scope = test.scope(&Spot::of(&mention.binding));
        for at in judged.nodes.iter().filter_map(|&key| at_of(key)) {
            if inside.contains(&at) || earlier.contains(&at) || claimed.contains(&at) {
                continue;
            }
            match scope {
                ClaimScope::SameItem => item_mentions.insert(at),
                ClaimScope::SameFile => file_mentions.insert(at),
            };
        }
    }
    let file_only = file_mentions.difference(&item_mentions).count();
    let mut mentions: Vec<NodeAt> = item_mentions.into_iter().collect();
    mentions.sort_by(|a, b| (path_of(*a), a.ord).cmp(&(path_of(*b), b.ord)));

    Claims {
        nodes,
        mentions,
        file_mentions: file_only,
        unresolved: unresolved.len(),
        verifies: verifies.len(),
        first_file: files.keys().next().map(|file| (*file).to_owned()),
    }
}

/// A stored relation word as the marker grammar's relation; `None` for a
/// word it does not know.
fn relation_of(word: &str) -> Option<Relation> {
    Relation::ALL
        .into_iter()
        .find(|relation| relation.as_str() == word)
}

/// What one marker names under the module's rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum MarkerNodes {
    /// Its ID resolves to no node (dangling, queue, another project's, a
    /// look-alike, never its fix's node).
    Unresolved,
    /// The nodes its ID names (resolved, an alias, each holder of an
    /// ambiguous ID), at least one; `rank` its relation's place in claim
    /// order (`implements`, `configures`, `assumes`), `None` for
    /// `verifies`.
    Named {
        rank: Option<usize>,
        nodes: Vec<NodeAt>,
    },
}

/// The module's rule for one marker (layer 11's, and task spec
/// `task-claims`' over a delta's and a commit's markers): its ID judged by
/// `corpus`, its keys mapped to the graph by `at_of`.
pub(crate) fn marker_nodes(
    corpus: &mut Corpus<'_>,
    at_of: &dyn Fn(NodeKey) -> Option<NodeAt>,
    relation: Relation,
    id: &str,
) -> MarkerNodes {
    let judged = corpus.judge(id);
    let nodes: Vec<NodeAt> = match judged.state {
        IdState::Resolved | IdState::Alias | IdState::Ambiguous => {
            judged.nodes.iter().filter_map(|&key| at_of(key)).collect()
        }
        IdState::Homoglyph | IdState::OtherProject | IdState::Queue | IdState::Dangling => {
            Vec::new()
        }
    };
    if nodes.is_empty() {
        return MarkerNodes::Unresolved;
    }
    MarkerNodes::Named {
        rank: CLAIMING.iter().position(|claiming| *claiming == relation),
        nodes,
    }
}

/// One marker of a tree read whole (a commit's code: task spec
/// `task-claims`, "Context"): its file, relation and ID as written.
pub(crate) struct TreeMarker<'t> {
    pub file: &'t str,
    pub relation: Relation,
    pub id: String,
}

/// Every claim layer 11 would name over `markers` for the targets whose
/// nodes, with the nodes within them, are `inside` (task spec
/// `task-claims`, "the base claims"), the `+<k>` included: the bound files
/// are those holding a marker of any relation but `verifies` that names a
/// node of `inside` (a row of layer 5); the claims every node a claiming
/// marker in a bound file names, `inside` aside. The scope and the order
/// are layer 11's alone: a set, never ordered.
pub(crate) fn every_claim(
    markers: &[TreeMarker<'_>],
    corpus: &mut Corpus<'_>,
    at_of: &dyn Fn(NodeKey) -> Option<NodeAt>,
    inside: &BTreeSet<NodeAt>,
) -> BTreeSet<NodeAt> {
    let mut judged: Vec<MarkerNodes> = Vec::with_capacity(markers.len());
    let mut bound: BTreeSet<&str> = BTreeSet::new();
    for marker in markers {
        let named = marker_nodes(corpus, at_of, marker.relation, &marker.id);
        if marker.relation != Relation::Verifies
            && let MarkerNodes::Named { nodes, .. } = &named
            && nodes.iter().any(|at| inside.contains(at))
        {
            bound.insert(marker.file);
        }
        judged.push(named);
    }
    markers
        .iter()
        .zip(judged)
        .filter(|(marker, _)| bound.contains(marker.file))
        .filter_map(|(_, named)| match named {
            MarkerNodes::Named {
                rank: Some(_),
                nodes,
            } => Some(nodes),
            _ => None,
        })
        .flatten()
        .filter(|at| !inside.contains(at))
        .collect()
}

/// A marker's row place, as the read's row gives it (`bindings.rs`
/// `key_row`): an item's qualified path, kind and stored first line; a
/// module's qualified path (an inline one's item, else the file's
/// module's); a RON value's path and its marker's line; keyless nothing.
/// The last: a RON row.
fn row_place(
    binding: &StoredBinding,
    marker_line: u32,
) -> (Option<String>, Option<String>, Option<u64>, bool) {
    match (binding.binding.as_str(), &binding.symbol) {
        (ITEM, Some(symbol)) => (
            Some(symbol.qpath.clone()),
            Some(symbol.item_kind.clone()),
            Some(u64::from(symbol.start_line)),
            false,
        ),
        (MODULE, Some(symbol)) => (Some(symbol.qpath.clone()), None, None, false),
        (MODULE, None) => (binding.anchor.clone(), None, None, false),
        (RON | RON_AMBIGUOUS, _) if binding.anchor.is_some() => (
            binding.anchor.clone(),
            None,
            Some(u64::from(marker_line)),
            true,
        ),
        _ => (None, None, None, false),
    }
}
