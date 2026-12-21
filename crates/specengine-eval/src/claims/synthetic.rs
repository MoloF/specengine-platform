//! The synthetic tasks (`docs/features/claims-recall.md`
//! "Description and interactions"): one per node holding an anchored
//! `implements` or `configures` binding at the head, its REF the row's
//! canonical ID. What it expects is recomputed here from `spec verify`'s
//! rows and `spec symbols --file`, never from the bundle: the claims of
//! the files the target's own rows bind (their nodes but the target and
//! the nodes within it), each same item when its row's item is a bound
//! item, encloses one or lies within one, else same file; uncapped.
//! Before and after read the target's bundle at each budget, no diff.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::claims::code::{Listing, Target, TargetKind};
use crate::claims::graph::NodeName;
use crate::claims::read::{Bundled, RowsError, Tree};
use crate::claims::real::Resolved;
use crate::claims::recall::{BudgetReaches, Context, Reach, Scope, ScopedClaims, Spread, classify};
use crate::claims::{BUDGETS, CLAIM_RELATIONS, Run, SYNTHETIC_RELATIONS, bound_of, whole_within};

/// A verify row's kind for a RON value.
const RON_KIND: &str = "ron";

/// The synthetic tasks measured.
pub struct SyntheticRun {
    pub detail: SyntheticDetail,
    /// Per target: its expected claims and, per budget, their reaches.
    pub targets: Vec<(ScopedClaims, BudgetReaches)>,
    /// Per budget of [`BUDGETS`], the targets whose bundle was refused.
    pub refused: Vec<usize>,
    pub claims_per_target: Spread,
    pub mentions_per_item: Spread,
    pub file_mentions_per_file: Spread,
}

/// `synthetic.json`.
#[derive(Serialize)]
pub struct SyntheticDetail {
    pub head: String,
    pub targets: Vec<TargetDetail>,
}

#[derive(Serialize)]
pub struct TargetDetail {
    pub reference: String,
    pub bound_files: Vec<String>,
    pub expected: Vec<ExpectedDetail>,
    pub budgets: BTreeMap<String, TargetBudget>,
}

#[derive(Serialize)]
pub struct ExpectedDetail {
    pub id: String,
    pub path: String,
    pub scope: Scope,
}

#[derive(Serialize)]
pub struct TargetBudget {
    pub refused: Option<String>,
    /// Per expected claim, in `expected`'s order.
    pub reaches: Vec<Reach>,
}

/// Measures every synthetic task at `head`.
pub fn measure(run: &mut Run<'_>, head: &Tree) -> Result<SyntheticRun, String> {
    // A run cause at the head ends the run: no synthetic task is
    // measured on rows the run could not judge.
    let rows = run.rows(head).map_err(|error| match error {
        RowsError::Cause(message) | RowsError::Failed(message) => {
            format!("the synthetic tasks' head: {message}")
        }
    })?;
    let project = run.project;
    let documents = run.documents(head)?;
    let graph = documents.graph(project);
    let mut resolved = Resolved::new(&graph);
    let references: BTreeSet<String> = rows
        .iter()
        .filter(|row| SYNTHETIC_RELATIONS.contains(&row.relation.as_str()) && row.kind.is_some())
        .map(|row| row.node.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter(|reference| !resolved.of(reference).is_empty())
        .collect();
    let empty: BTreeSet<NodeName> = BTreeSet::new();
    let mut read_files: BTreeSet<String> = BTreeSet::new();
    let mut targets = Vec::with_capacity(references.len());
    let mut details = Vec::with_capacity(references.len());
    let mut per_target: Vec<usize> = Vec::with_capacity(references.len());
    let mut refused = vec![0; BUDGETS.len()];
    for reference in references {
        let within = graph.named_set(std::slice::from_ref(&reference));
        let bound = bound_of(&rows, &within, &mut resolved);
        let mut best: BTreeMap<NodeName, Scope> = BTreeMap::new();
        for row in rows.iter().filter(|row| {
            CLAIM_RELATIONS.contains(&row.relation.as_str()) && bound.files.contains(&row.file)
        }) {
            let nodes: Vec<NodeName> = resolved
                .of(&row.node)
                .into_iter()
                .filter(|node| !within.contains(node))
                .collect();
            if nodes.is_empty() {
                continue;
            }
            let scope = match (row.kind.as_deref(), row.symbol.as_deref()) {
                // A RON value is placed by its path alone (kept from
                // before `spec symbols --file` listed RON values; redundant
                // now, harmless).
                (Some(RON_KIND), Some(symbol)) => {
                    let value = Target {
                        kind: TargetKind::Ron,
                        qpath: symbol.to_owned(),
                        item_kind: None,
                        start: row.line,
                        end: row.line,
                        mentions: 0,
                        marks: Vec::new(),
                    };
                    bound.scope(&row.file, &Listing::default(), &value)
                }
                (Some(kind), Some(symbol)) => {
                    let listing = run.listing(head, &row.file)?.unwrap_or_default();
                    listing
                        .find(kind, symbol)
                        .map_or(Scope::SameFile, |target| {
                            bound.scope(&row.file, &listing, target)
                        })
                }
                _ => Scope::SameFile,
            };
            for node in nodes {
                best.entry(node)
                    .and_modify(|current| *current = (*current).min(scope))
                    .or_insert(scope);
            }
        }
        read_files.extend(bound.files.iter().cloned());
        let mut expected: Vec<(NodeName, Scope)> = best.into_iter().collect();
        expected.sort_by(|a, b| (a.1, &a.0).cmp(&(b.1, &b.0)));
        let expected_set: BTreeSet<NodeName> =
            expected.iter().map(|(node, _)| node.clone()).collect();
        let context = Context {
            targets: &within,
            affected: &empty,
            bound_claims: &expected_set,
        };
        let mut reaches = Vec::with_capacity(BUDGETS.len());
        let mut budgets = BTreeMap::new();
        for (slot, budget) in BUDGETS.into_iter().enumerate() {
            let bundle = run
                .reader
                .bundle(head, std::slice::from_ref(&reference), budget, &[])?;
            if matches!(bundle, Bundled::Refused(_))
                && let Some(count) = refused.get_mut(slot)
            {
                *count += 1;
            }
            let whole = whole_within(&graph, &bundle);
            let reach = classify(&expected, &context, &bundle, &whole);
            budgets.insert(
                budget.to_string(),
                TargetBudget {
                    refused: match &bundle {
                        Bundled::Refused(reason) => Some(reason.clone()),
                        Bundled::Named(_) => None,
                    },
                    reaches: reach.clone(),
                },
            );
            reaches.push(reach);
        }
        per_target.push(expected.len());
        details.push(TargetDetail {
            reference,
            bound_files: bound.files.iter().cloned().collect(),
            expected: expected
                .iter()
                .map(|(node, scope)| ExpectedDetail {
                    id: node.1.clone(),
                    path: node.0.clone(),
                    scope: *scope,
                })
                .collect(),
            budgets,
        });
        targets.push((expected, reaches));
    }
    // The mentions of the files read: per item holding one, per file
    // holding one.
    let mut per_item: Vec<usize> = Vec::new();
    let mut per_file: Vec<usize> = Vec::new();
    for file in &read_files {
        let Some(listing) = run.listing(head, file)? else {
            continue;
        };
        tally_mentions(&listing, &mut per_item, &mut per_file);
    }
    Ok(SyntheticRun {
        detail: SyntheticDetail {
            head: head.commit.clone(),
            targets: details,
        },
        targets,
        refused,
        claims_per_target: Spread::of(&per_target),
        mentions_per_item: Spread::of(&per_item),
        file_mentions_per_file: Spread::of(&per_file),
    })
}

/// A file's mentions: each item or RON value holding some, and the file's
/// sum (its module's too) when not zero.
fn tally_mentions(listing: &Listing, per_item: &mut Vec<usize>, per_file: &mut Vec<usize>) {
    let mut total = 0;
    for target in &listing.targets {
        total += target.mentions;
        if target.kind != TargetKind::Module && target.mentions > 0 {
            per_item.push(target.mentions);
        }
    }
    if total > 0 {
        per_file.push(total);
    }
}
