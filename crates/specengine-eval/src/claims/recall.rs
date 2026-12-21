//! What reaches an agent of a set of claims (`docs/features/claims-recall.md`
//! "Description and interactions"): **before**, the targets and the nodes
//! within them, and what the bundle's layers 1-10 and tail name (a node
//! within an item placed whole too); **after**, before plus the affected
//! nodes, layer 11's items and the claims line's IDs, and, while its `+k`
//! lasts, a claim of the targets' bound code the line leaves to its
//! pointer; **outside**, the rest. The counts, per scope, and the
//! distributions' figures.

use std::collections::BTreeSet;

use serde::Serialize;

use crate::claims::graph::NodeName;
use crate::claims::read::{Bundled, Named};

/// Where a claim sits against the targets' bound code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    SameItem,
    SameFile,
    /// A changed item in no file binding a target (real tasks only).
    Elsewhere,
}

/// How a claim reaches the agent at one budget.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reach {
    Before,
    After,
    /// In after only through the claims line's `+k` and its pointer.
    Pointer,
    Outside,
}

impl Reach {
    pub fn is_before(self) -> bool {
        self == Self::Before
    }

    pub fn is_after(self) -> bool {
        self != Self::Outside
    }
}

/// Claims with their scopes, in the order their reaches follow.
pub type ScopedClaims = Vec<(NodeName, Scope)>;
/// Per budget, each claim's reach.
pub type BudgetReaches = Vec<Vec<Reach>>;

/// What is in context for a task besides its bundle.
pub struct Context<'a> {
    /// The targets and every node within them.
    pub targets: &'a BTreeSet<NodeName>,
    /// The affected nodes and every node within them.
    pub affected: &'a BTreeSet<NodeName>,
    /// The claims of the targets' bound code: those the line's `+k` points
    /// at are among them.
    pub bound_claims: &'a BTreeSet<NodeName>,
}

/// Each claim's reach at one bundle, in the claims' order; `whole` the
/// nodes within the bundle's whole items. A refused bundle names nothing.
pub fn classify(
    claims: &[(NodeName, Scope)],
    context: &Context<'_>,
    bundle: &Bundled,
    whole: &BTreeSet<NodeName>,
) -> Vec<Reach> {
    let empty = Named::default();
    let named = match bundle {
        Bundled::Named(named) => named,
        Bundled::Refused(_) => &empty,
    };
    let mut pointer_left = named.line_more;
    claims
        .iter()
        .map(|(node, _)| {
            if context.targets.contains(node) || named.nodes.contains(node) || whole.contains(node)
            {
                Reach::Before
            } else if context.affected.contains(node)
                || named.claims.contains(node)
                || named.line.contains(&node.1)
            {
                Reach::After
            } else if pointer_left > 0 && context.bound_claims.contains(node) {
                pointer_left -= 1;
                Reach::Pointer
            } else {
                Reach::Outside
            }
        })
        .collect()
}

/// `{claims, before, after}` of one scope of real tasks.
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct RealScope {
    pub claims: usize,
    pub before: usize,
    pub after: usize,
}

#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct RealScopes {
    pub same_item: RealScope,
    pub same_file: RealScope,
    pub elsewhere: RealScope,
}

/// The real tasks' counts at one budget.
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct RealCounts {
    /// Base bundles refused at this budget (the frame, a REF naming
    /// nothing): they name nothing.
    pub refused: usize,
    pub claims: usize,
    pub file_level: usize,
    pub before: usize,
    pub after: usize,
    pub outside: usize,
    pub pointer_only: usize,
    pub mentions: usize,
    pub by_scope: RealScopes,
}

impl RealCounts {
    /// Adds one task's claims and their reaches.
    pub fn add(&mut self, claims: &[(NodeName, Scope)], reaches: &[Reach]) {
        for ((_, scope), reach) in claims.iter().zip(reaches) {
            self.claims += 1;
            let slot = match scope {
                Scope::SameItem => &mut self.by_scope.same_item,
                Scope::SameFile => &mut self.by_scope.same_file,
                Scope::Elsewhere => &mut self.by_scope.elsewhere,
            };
            slot.claims += 1;
            if reach.is_before() {
                self.before += 1;
                slot.before += 1;
            }
            if reach.is_after() {
                self.after += 1;
                slot.after += 1;
            } else {
                self.outside += 1;
            }
            if *reach == Reach::Pointer {
                self.pointer_only += 1;
            }
        }
    }
}

/// `{expected, before, after, pointer_only}` of one scope of synthetic
/// tasks.
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct SyntheticScope {
    pub expected: usize,
    pub before: usize,
    pub after: usize,
    /// In after only through the claims line's `+k`: counted, not named.
    pub pointer_only: usize,
}

#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct SyntheticScopes {
    pub same_item: SyntheticScope,
    pub same_file: SyntheticScope,
}

/// The synthetic tasks' counts at one budget.
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct SyntheticCounts {
    /// Target bundles refused at this budget: they name nothing.
    pub refused: usize,
    pub expected: usize,
    pub before: usize,
    pub after: usize,
    pub pointer_only: usize,
    pub by_scope: SyntheticScopes,
}

impl SyntheticCounts {
    pub fn add(&mut self, claims: &[(NodeName, Scope)], reaches: &[Reach]) {
        for ((_, scope), reach) in claims.iter().zip(reaches) {
            let slot = match scope {
                Scope::SameItem => &mut self.by_scope.same_item,
                Scope::SameFile | Scope::Elsewhere => &mut self.by_scope.same_file,
            };
            self.expected += 1;
            slot.expected += 1;
            if reach.is_before() {
                self.before += 1;
                slot.before += 1;
            }
            if reach.is_after() {
                self.after += 1;
                slot.after += 1;
            }
            if *reach == Reach::Pointer {
                self.pointer_only += 1;
                slot.pointer_only += 1;
            }
        }
    }
}

/// `{p50, p95, max}` by nearest rank; zeros for no values.
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct Spread {
    pub p50: usize,
    pub p95: usize,
    pub max: usize,
}

impl Spread {
    pub fn of(values: &[usize]) -> Self {
        let mut sorted = values.to_vec();
        sorted.sort_unstable();
        let at = |p: usize| {
            crate::w::nearest_rank(sorted.len(), p)
                .and_then(|rank| sorted.get(rank).copied())
                .unwrap_or(0)
        };
        Self {
            p50: at(50),
            p95: at(95),
            max: at(100),
        }
    }
}
