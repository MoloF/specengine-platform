//! A real task of the tasks file, measured between its base and head
//! worktrees (`docs/features/claims-recall.md`
//! "Description and interactions", its real tasks).
//!
//! The claims on the changed items are recomputed here, outside the code
//! that lists them: `git diff --name-status base head`, each changed code
//! file's items and direct markers from `spec symbols --file` on each side,
//! an item changed when its text without comments and whitespace differs,
//! the markers on a changed, added or removed item or on an item enclosing
//! it (base markers for removed and changed items, head markers for added
//! and changed ones), each written ID resolved in the head's documents.
//! The targets' bound code and the base claims come from `spec verify`'s
//! rows at the base. Before and after read the base bundle at each budget
//! (the library's, or `--spec-bin`'s). The independent check (RT2) puts the
//! context `spec impact --task` uses (the targets, the affected nodes, the
//! head bundle at the task budget, the base claims) against these claims
//! and compares the outside list with the one `spec impact --task` prints.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use serde::Serialize;

use crate::claims::code::{FileDelta, Listing, Spot, file_delta, ron_listing, spots};
use crate::claims::graph::{Graph, NodeName};
use crate::claims::library::{self, Library};
use crate::claims::read::{Bundled, RowsError, Tree};
use crate::claims::recall::{BudgetReaches, Context, Reach, Scope, ScopedClaims, classify};
use crate::claims::tasks::TaskSpec;
use crate::claims::{BUDGETS, CLAIM_RELATIONS, Run, VERIFIES, bound_of, whole_within};

/// A real task, measured or not.
pub enum Measured {
    Done(Box<RealOutcome>),
    /// `spec verify` had a run cause at one of its commits (a pilot only):
    /// never taken for fresh nor for no claims, the task is counted apart.
    Unmeasured(String),
}

/// One real task measured.
pub struct RealOutcome {
    pub detail: TaskDetail,
    /// Each claim on a changed item once, by (scope, path, name).
    pub claims: ScopedClaims,
    /// Per budget of [`BUDGETS`], each claim's reach.
    pub reaches: BudgetReaches,
    /// Per budget of [`BUDGETS`], the base bundle was refused.
    pub refused: Vec<bool>,
    pub file_level: usize,
    pub mentions: usize,
    /// The independent check's verdict; `None` when `impact --task` did
    /// not answer.
    pub check: Option<Verdict>,
}

/// The independent check's counts for one task.
#[derive(Debug, Clone, Copy)]
pub struct Verdict {
    /// No difference: the lists (a cut list: its printed part within the
    /// recomputed one, the rest its cut), the claims and file-level counts.
    pub agrees: bool,
    /// `impact --task` cut its outside list: an agreement then holds for
    /// the printed part and the sizes only, never fully checked.
    pub cut: bool,
    /// The lists agree, the claims or file-level counts do not.
    pub counts_differ: bool,
    pub missing: usize,
    pub extra: usize,
}

/// `tasks.json`'s entry: names allowed here, never on stdout.
#[derive(Serialize)]
pub struct TaskDetail {
    pub label: String,
    pub targets: Vec<String>,
    pub affected: Vec<String>,
    pub disciplines: Vec<String>,
    pub base: String,
    pub head: String,
    pub files: FilesDetail,
    pub bound_files: Vec<String>,
    /// The claims of the targets' bound code at the base.
    pub bound_claims: Vec<NodeName>,
    pub claims: Vec<ClaimDetail>,
    pub unresolved: Vec<String>,
    pub verifies: usize,
    pub file_level: Vec<NodeName>,
    pub budgets: BTreeMap<String, BudgetDetail>,
    pub library: Library,
    pub check: CheckDetail,
}

#[derive(Serialize, Default)]
pub struct FilesDetail {
    /// Code files the two commits differ in.
    pub changed: usize,
    /// Of them, those the code walk reads on neither side.
    pub skipped: Vec<String>,
    pub items_added: usize,
    pub items_removed: usize,
    pub items_changed: usize,
}

/// A claim on a changed item: its node, scope and first site.
#[derive(Serialize)]
pub struct ClaimDetail {
    pub id: String,
    pub path: String,
    pub scope: Scope,
    pub relation: String,
    pub file: String,
    pub symbol: String,
    /// `base` or `head`.
    pub side: &'static str,
    pub line: usize,
}

#[derive(Serialize)]
pub struct BudgetDetail {
    /// The base bundle's refusal; `None` when it was made.
    pub refused: Option<String>,
    /// Per claim, in `claims`' order.
    pub reaches: Vec<Reach>,
}

/// The independent check of `spec impact --task`'s outside list.
#[derive(Serialize, Default)]
pub struct CheckDetail {
    /// The task's bundle budget (`[budgets] bundle_task`).
    pub budget: u32,
    pub head_bundle_refused: Option<String>,
    /// The outside claims recomputed here.
    pub outside: Vec<NodeName>,
    /// Outside here, not printed by `impact --task` (with a cut, the cut
    /// ones among them).
    pub missing: Vec<NodeName>,
    /// Printed by `impact --task`, not outside here, or printed again.
    pub extra: Vec<NodeName>,
    /// The outside claims `impact --task`'s cut left unprinted: its list
    /// is then compared as cut.
    pub cut: u64,
    /// The differences counted: with a cut, the missing beyond it, and
    /// the extra plus any cut the recomputation does not fill.
    pub missing_count: usize,
    pub extra_count: usize,
    /// `impact --task`'s claims and file-level counts against these.
    pub library_claims: Option<u64>,
    pub library_file_level: Option<u64>,
    /// Whether the lists were compared (`impact --task` answered).
    pub compared: bool,
}

/// One side's file delta with its listing.
struct Side<'a> {
    word: &'static str,
    listing: &'a Listing,
    delta: &'a [usize],
}

/// A verify run cause: the task unmeasured on a pilot, the run's end in
/// fixture mode; a library failure always ends it.
fn settle(fixture: bool, label: &str, error: RowsError) -> Result<Measured, String> {
    match error {
        RowsError::Cause(cause) if !fixture => Ok(Measured::Unmeasured(cause)),
        RowsError::Cause(message) | RowsError::Failed(message) => {
            Err(format!("task {label:?}: {message}"))
        }
    }
}

/// Measures `spec` between `base` and `head`.
pub fn measure(
    run: &mut Run<'_>,
    spec: &TaskSpec,
    base: &Tree,
    head: &Tree,
) -> Result<Measured, String> {
    let label = &spec.label;
    let failed = |error: String| format!("task {label:?}: {error}");
    // The base's rows first (a run cause leaves the task unmeasured), then
    // the base bundles, the code reads and the measured code's own answer.
    let rows = match run.rows(base) {
        Ok(rows) => rows,
        Err(error) => return settle(run.fixture, label, error),
    };
    let mut bundles = Vec::with_capacity(BUDGETS.len());
    for budget in BUDGETS {
        bundles.push(
            run.reader
                .bundle(base, &spec.targets, budget, &spec.disciplines)
                .map_err(failed)?,
        );
    }
    let changed = run
        .git
        .changed_files(&base.root, &base.commit, &head.commit)
        .map_err(failed)?;
    let mut files: Vec<(String, FileDelta)> = Vec::new();
    let mut detail_files = FilesDetail {
        changed: changed.len(),
        ..FilesDetail::default()
    };
    for (status, file) in &changed {
        let mut sides = [None, None];
        for (slot, (tree, absent)) in sides.iter_mut().zip([(base, 'A'), (head, 'D')]) {
            if *status == absent {
                continue;
            }
            match side_of(run, tree, file) {
                Ok(side) => *slot = side,
                Err(error) => return settle(run.fixture, label, error),
            }
        }
        let [old, new] = sides;
        if old.is_none() && new.is_none() {
            detail_files.skipped.push(file.clone());
            continue;
        }
        let delta = file_delta(file.ends_with(".ron"), old, new);
        detail_files.items_added += delta.added;
        detail_files.items_removed += delta.removed;
        detail_files.items_changed += delta.changed;
        files.push((file.clone(), delta));
    }
    let head_bundle = run
        .reader
        .bundle_in_library(head, &spec.targets, run.task_budget, &spec.disciplines)
        .map_err(failed)?;
    let queue_home = run.queue_home();
    let library = library::answer(&run.reader, spec, base, head, &queue_home);

    // The head's documents name every node; the base's give the nodes
    // within the base bundles' whole items.
    let project = run.project;
    let head_documents = run.documents(head).map_err(failed)?;
    let graph = head_documents.graph(project);
    let base_documents = run.documents(base).map_err(failed)?;
    let base_graph = base_documents.graph(project);
    let mut resolved = Resolved::new(&graph);
    let targets = graph.named_set(&spec.targets);
    let affected = graph.named_set(&spec.affected);
    let bound = bound_of(&rows, &targets, &mut resolved);
    let bound_claims: BTreeSet<NodeName> = rows
        .iter()
        .filter(|row| {
            CLAIM_RELATIONS.contains(&row.relation.as_str()) && bound.files.contains(&row.file)
        })
        .flat_map(|row| resolved.of(&row.node))
        .filter(|node| !targets.contains(node))
        .collect();

    // The claims on the changed items.
    let mut found = Found::default();
    for (file, delta) in &files {
        for side in [
            delta.old.as_ref().map(|listing| Side {
                word: "base",
                listing,
                delta: &delta.old_delta,
            }),
            delta.new.as_ref().map(|listing| Side {
                word: "head",
                listing,
                delta: &delta.new_delta,
            }),
        ]
        .into_iter()
        .flatten()
        {
            found.read_side(file, &side, &bound, &mut resolved);
        }
    }
    let claims: Vec<(NodeName, Scope)> = found.ordered();
    let file_level: BTreeSet<NodeName> = found
        .file_level
        .iter()
        .filter(|node| !found.claims.contains_key(*node))
        .cloned()
        .collect();

    // Before and after, per budget.
    let context = Context {
        targets: &targets,
        affected: &affected,
        bound_claims: &bound_claims,
    };
    let mut reaches = Vec::with_capacity(bundles.len());
    let mut budgets = BTreeMap::new();
    for (budget, bundle) in BUDGETS.iter().zip(&bundles) {
        let whole = whole_within(&base_graph, bundle);
        let reach = classify(&claims, &context, bundle, &whole);
        budgets.insert(
            budget.to_string(),
            BudgetDetail {
                refused: match bundle {
                    Bundled::Refused(reason) => Some(reason.clone()),
                    Bundled::Named(_) => None,
                },
                reaches: reach.clone(),
            },
        );
        reaches.push(reach);
    }

    // The independent check of `impact --task`'s outside list.
    let check = check_outside(
        &claims,
        &context,
        &head_bundle,
        &graph,
        &library,
        run.task_budget,
    );
    let verdict = check.compared.then(|| {
        let lists_agree = check.missing_count == 0 && check.extra_count == 0;
        let counts_agree = check.library_claims == Some(claims.len() as u64)
            && check.library_file_level == Some(file_level.len() as u64);
        Verdict {
            agrees: lists_agree && counts_agree,
            cut: check.cut > 0,
            counts_differ: lists_agree && !counts_agree,
            missing: check.missing_count,
            extra: check.extra_count,
        }
    });
    let refused = bundles
        .iter()
        .map(|bundle| matches!(bundle, Bundled::Refused(_)))
        .collect();
    let detail = TaskDetail {
        label: spec.label.clone(),
        targets: spec.targets.clone(),
        affected: spec.affected.clone(),
        disciplines: spec.disciplines.clone(),
        base: base.commit.clone(),
        head: head.commit.clone(),
        files: detail_files,
        bound_files: bound.files.iter().cloned().collect(),
        bound_claims: bound_claims.iter().cloned().collect(),
        claims: claims
            .iter()
            .filter_map(|(node, scope)| {
                let (_, site) = found.claims.get(node)?;
                Some(ClaimDetail {
                    id: node.1.clone(),
                    path: node.0.clone(),
                    scope: *scope,
                    relation: site.relation.clone(),
                    file: site.file.clone(),
                    symbol: site.symbol.clone(),
                    side: site.side,
                    line: site.line,
                })
            })
            .collect(),
        unresolved: found.unresolved.iter().cloned().collect(),
        verifies: found.verifies.len(),
        file_level: file_level.iter().cloned().collect(),
        budgets,
        library: library.clone(),
        check,
    };
    Ok(Measured::Done(Box::new(RealOutcome {
        detail,
        file_level: file_level.len(),
        mentions: library.mentions,
        claims,
        reaches,
        refused,
        check: verdict,
    })))
}

/// A file's listing and text on one side; `None` when the walk does not
/// read it there. A RON file's targets come from the side's verify rows.
fn side_of(
    run: &mut Run<'_>,
    tree: &Tree,
    file: &str,
) -> Result<Option<(Listing, String)>, RowsError> {
    let Some(mut listing) = run.listing(tree, file).map_err(RowsError::Failed)? else {
        return Ok(None);
    };
    if file.ends_with(".ron") {
        let rows = run.rows(tree)?;
        listing = ron_listing(
            file,
            rows.iter().filter(|row| row.file == file).map(|row| {
                (
                    row.node.as_str(),
                    row.relation.as_str(),
                    row.kind.as_deref(),
                    row.symbol.as_deref(),
                    row.line,
                )
            }),
        );
    }
    let path = tree.root.join(file);
    let text = fs::read_to_string(&path)
        .map_err(|error| RowsError::Failed(format!("cannot read {}: {error}", path.display())))?;
    Ok(Some((listing, text)))
}

/// Written IDs resolved once each in the head's documents.
pub struct Resolved<'g> {
    graph: &'g Graph<'g>,
    cache: BTreeMap<String, Vec<NodeName>>,
}

impl<'g> Resolved<'g> {
    pub fn new(graph: &'g Graph<'g>) -> Self {
        Self {
            graph,
            cache: BTreeMap::new(),
        }
    }

    pub fn of(&mut self, written: &str) -> Vec<NodeName> {
        if let Some(nodes) = self.cache.get(written) {
            return nodes.clone();
        }
        let nodes = self.graph.resolve(written);
        self.cache.insert(written.to_owned(), nodes.clone());
        nodes
    }
}

/// A claim's first site.
#[derive(Clone)]
struct Site {
    relation: String,
    file: String,
    symbol: String,
    side: &'static str,
    line: usize,
}

/// What the changed items' markers name.
#[derive(Default)]
struct Found {
    /// Each claimed node: its best scope and first site.
    claims: BTreeMap<NodeName, (Scope, Site)>,
    unresolved: BTreeSet<String>,
    verifies: BTreeSet<NodeName>,
    file_level: BTreeSet<NodeName>,
}

impl Found {
    fn read_side(
        &mut self,
        file: &str,
        side: &Side<'_>,
        bound: &crate::claims::Bound,
        resolved: &mut Resolved<'_>,
    ) {
        for (index, spot) in spots(side.listing, side.delta) {
            let target = &side.listing.targets[index];
            for mark in &target.marks {
                let nodes = resolved.of(&mark.id);
                let claim = CLAIM_RELATIONS.contains(&mark.relation.as_str());
                match spot {
                    Spot::FileLevel => {
                        if claim {
                            self.file_level.extend(nodes);
                        }
                    }
                    Spot::OnItem if nodes.is_empty() => {
                        self.unresolved.insert(mark.id.clone());
                    }
                    Spot::OnItem if mark.relation == VERIFIES => self.verifies.extend(nodes),
                    Spot::OnItem if claim => {
                        let scope = bound.scope(file, side.listing, target);
                        let site = Site {
                            relation: mark.relation.clone(),
                            file: file.to_owned(),
                            symbol: target.qpath.clone(),
                            side: side.word,
                            line: mark.line,
                        };
                        // Each node at its best scope, the first site of it.
                        for node in nodes {
                            self.claims
                                .entry(node)
                                .and_modify(|(best, first)| {
                                    if scope < *best {
                                        *best = scope;
                                        *first = site.clone();
                                    }
                                })
                                .or_insert_with(|| (scope, site.clone()));
                        }
                    }
                    Spot::OnItem => {}
                }
            }
        }
    }

    /// The claims by (scope, path, name).
    fn ordered(&self) -> Vec<(NodeName, Scope)> {
        let mut claims: Vec<(NodeName, Scope)> = self
            .claims
            .iter()
            .map(|(node, (scope, _))| (node.clone(), *scope))
            .collect();
        claims.sort_by(|a, b| (a.1, &a.0).cmp(&(b.1, &b.0)));
        claims
    }
}

/// The outside claims under `spec impact --task`'s context (the targets,
/// the affected nodes, the head bundle's layers 1-10 and tail names at the
/// task budget, the base claims, the `+k` included) against its printed
/// list.
fn check_outside(
    claims: &[(NodeName, Scope)],
    context: &Context<'_>,
    head_bundle: &Bundled,
    graph: &Graph<'_>,
    library: &Library,
    budget: u32,
) -> CheckDetail {
    let whole = whole_within(graph, head_bundle);
    let named = match head_bundle {
        Bundled::Named(named) => named.nodes.clone(),
        Bundled::Refused(_) => BTreeSet::new(),
    };
    let outside: BTreeSet<NodeName> = claims
        .iter()
        .map(|(node, _)| node)
        .filter(|node| {
            !context.targets.contains(*node)
                && !context.affected.contains(*node)
                && !named.contains(*node)
                && !whole.contains(*node)
                && !context.bound_claims.contains(*node)
        })
        .cloned()
        .collect();
    let compared = library.exit == "answered" && library.counts.is_some();
    let printed: BTreeSet<NodeName> = library.outside.iter().cloned().collect();
    // A node printed twice is one extra entry each time past the first.
    let mut seen: BTreeSet<&NodeName> = BTreeSet::new();
    let repeated: Vec<NodeName> = library
        .outside
        .iter()
        .filter(|node| !seen.insert(*node))
        .cloned()
        .collect();
    let (missing, extra): (Vec<NodeName>, Vec<NodeName>) = if compared {
        (
            outside.difference(&printed).cloned().collect(),
            printed
                .difference(&outside)
                .cloned()
                .chain(repeated)
                .collect(),
        )
    } else {
        (Vec::new(), Vec::new())
    };
    // A cut list: its printed part must lie within the recomputed one and
    // the rest be exactly its cut.
    let cut = if compared {
        usize::try_from(library.outside_cut).unwrap_or(usize::MAX)
    } else {
        0
    };
    let missing_count = missing.len().saturating_sub(cut);
    let extra_count = extra.len() + cut.saturating_sub(missing.len());
    let counted = |key: &str| {
        library
            .counts
            .as_ref()
            .and_then(|counts| counts.get(key))
            .and_then(serde_json::Value::as_u64)
    };
    CheckDetail {
        budget,
        head_bundle_refused: match head_bundle {
            Bundled::Refused(reason) => Some(reason.clone()),
            Bundled::Named(_) => None,
        },
        missing,
        extra,
        cut: library.outside_cut,
        missing_count,
        extra_count,
        outside: outside.into_iter().collect(),
        library_claims: counted("claims"),
        library_file_level: counted("file_level"),
        compared,
    }
}

#[cfg(test)]
mod tests {
    //! The independent check's comparison of `impact --task`'s printed
    //! outside list with the recomputed one (docs/features/claims-recall.md
    //! "Acceptance criteria", RT2): what is missing and extra, a node
    //! printed twice as extra, a cut list judged by its printed part and its
    //! size, a printed node the recomputation has in context as extra, an
    //! unanswered `impact --task` not compared. The graph is an empty
    //! document walk: no bundle item is placed whole here.

    use std::collections::BTreeSet;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use serde_json::json;
    use specengine_core::ProjectConfig;

    use super::{CheckDetail, check_outside};
    use crate::claims::graph::{Documents, NodeName};
    use crate::claims::library::Library;
    use crate::claims::read::{Bundled, Named};
    use crate::claims::recall::{Context, Scope};

    static DIRS: AtomicUsize = AtomicUsize::new(0);

    fn node(id: &str) -> NodeName {
        ("docs/rules.md".to_owned(), id.to_owned())
    }

    fn ids(nodes: &[NodeName]) -> Vec<&str> {
        nodes.iter().map(|(_, id)| id.as_str()).collect()
    }

    /// An answered `impact --task` printing `outside`, its cut `cut`, its
    /// counts `claims` and file-level 0.
    fn answered(outside: &[&str], cut: u64, claims: u64) -> Library {
        Library {
            task: Some("T-0001".to_owned()),
            exit: "answered",
            counts: Some(json!({"claims": claims, "file_level": 0})),
            outside: outside.iter().map(|id| node(id)).collect(),
            outside_cut: cut,
            mentions: 0,
            notes: Vec::new(),
        }
    }

    /// The check of `claims` (scope elsewhere), `in_context` among the
    /// targets, against `library`.
    fn checked(claims: &[&str], in_context: &[&str], library: &Library) -> CheckDetail {
        let dir: PathBuf = std::env::temp_dir().join(format!(
            "specengine-eval-claims-unit-{}-{}",
            std::process::id(),
            DIRS.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir_all(dir.join("docs")).expect("an empty walk");
        let config = ProjectConfig::from_toml("[paths]\nroots = [\"docs\"]\n").expect("a config");
        let documents = Documents::read(&dir, &config).expect("the walk");
        let graph = documents.graph(&config);
        let targets: BTreeSet<NodeName> = in_context.iter().map(|id| node(id)).collect();
        let empty = BTreeSet::new();
        let context = Context {
            targets: &targets,
            affected: &empty,
            bound_claims: &empty,
        };
        let claims: Vec<(NodeName, Scope)> = claims
            .iter()
            .map(|id| (node(id), Scope::Elsewhere))
            .collect();
        let check = check_outside(
            &claims,
            &context,
            &Bundled::Named(Named::default()),
            &graph,
            library,
            4_000,
        );
        let _ = fs::remove_dir_all(&dir);
        check
    }

    #[test]
    fn equal_lists_agree_and_the_counts_are_read() {
        let check = checked(&["A", "B"], &[], &answered(&["A", "B"], 0, 2));
        assert!(check.compared);
        assert_eq!(ids(&check.outside), ["A", "B"]);
        assert_eq!((check.missing_count, check.extra_count), (0, 0));
        assert_eq!(
            (check.library_claims, check.library_file_level),
            (Some(2), Some(0))
        );
    }

    #[test]
    fn a_node_printed_twice_is_one_extra() {
        let check = checked(&["A", "B"], &[], &answered(&["A", "B", "B"], 0, 2));
        assert_eq!(ids(&check.extra), ["B"]);
        assert!(check.missing.is_empty());
        assert_eq!((check.missing_count, check.extra_count), (0, 1));
    }

    #[test]
    fn a_cut_list_is_judged_by_its_printed_part_and_its_size() {
        // The cut is exactly what is not printed.
        let exact = checked(&["A", "B", "C", "D"], &[], &answered(&["A", "B"], 2, 4));
        assert_eq!(ids(&exact.missing), ["C", "D"]);
        assert_eq!((exact.missing_count, exact.extra_count), (0, 0));
        // One more unprinted than the cut names: one missing.
        let short = checked(&["A", "B", "C", "D"], &[], &answered(&["A", "B"], 1, 4));
        assert_eq!((short.missing_count, short.extra_count), (1, 0));
        // A cut the recomputation does not fill: the rest is extra.
        let over = checked(&["A", "B", "C"], &[], &answered(&["A", "B"], 3, 5));
        assert_eq!(ids(&over.missing), ["C"]);
        assert_eq!((over.missing_count, over.extra_count), (0, 2));
    }

    #[test]
    fn a_printed_node_in_context_here_is_extra_and_an_unprinted_one_missing() {
        let check = checked(&["A", "B", "C"], &["A"], &answered(&["A", "B"], 0, 3));
        assert_eq!(ids(&check.outside), ["B", "C"]);
        assert_eq!(ids(&check.extra), ["A"]);
        assert_eq!(ids(&check.missing), ["C"]);
        assert_eq!((check.missing_count, check.extra_count), (1, 1));
    }

    #[test]
    fn an_unanswered_impact_is_not_compared() {
        let mut library = answered(&["A"], 0, 1);
        library.exit = "cannot_run";
        library.counts = None;
        let check = checked(&["A", "B"], &[], &library);
        assert!(!check.compared);
        assert!(check.missing.is_empty() && check.extra.is_empty());
        assert_eq!((check.missing_count, check.extra_count), (0, 0));
        assert_eq!(check.library_claims, None);
    }
}
