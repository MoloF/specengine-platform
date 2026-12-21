//! A worktree's spec graph as `claims` reads it: core's graph over the
//! walked documents (the CLI's own reads aside), each node named as the
//! bundle names it, `(path, ID else path)`. Written IDs resolve as a
//! detached reference does: a look-alike, a mixed script or another
//! project's ID names nothing.

use std::collections::BTreeSet;
use std::path::Path;

use specengine_core::ProjectConfig;
use specengine_core::check::{CheckInput, Endpoint, NodeAt, SpecGraph};
use specengine_model::IdScript;
use specengine_model::grammar;
use specengine_store::{WorkingTree, check_input};

/// A node as every read here names it: its path, then its ID else its
/// path.
pub type NodeName = (String, String);

/// The walked documents of a worktree, read once.
pub struct Documents {
    input: CheckInput,
}

impl Documents {
    /// Reads the documents the config's `[paths]` walk finds under `root`.
    pub fn read(root: &Path, config: &ProjectConfig) -> Result<Self, String> {
        let tree = WorkingTree::new(root, &config.paths)
            .map_err(|error| format!("cannot walk {}: {error}", root.display()))?;
        Ok(Self {
            input: check_input(&tree, &config.scheme),
        })
    }

    /// The graph over them.
    pub fn graph<'a>(&'a self, config: &'a ProjectConfig) -> Graph<'a> {
        Graph {
            graph: SpecGraph::new(&self.input, &config.scheme, &config.paths),
            config,
        }
    }
}

/// Core's graph with the lookups `claims` needs.
pub struct Graph<'a> {
    graph: SpecGraph<'a>,
    config: &'a ProjectConfig,
}

impl Graph<'_> {
    fn name_of(&self, at: NodeAt) -> NodeName {
        let path = self
            .graph
            .paths()
            .get(at.file)
            .copied()
            .unwrap_or_default()
            .to_owned();
        (path, self.graph.name(at))
    }

    /// The nodes a written ID names; none when it names none.
    fn located(&self, written: &str) -> Vec<NodeAt> {
        let Some(found) = (!written.is_empty())
            .then(|| grammar::parse_reference(written, 0, &self.config.scheme))
            .flatten()
        else {
            return Vec::new();
        };
        let reference = &found.reference;
        if !found.homoglyphs.is_empty()
            || reference.script == IdScript::Mixed
            || reference.project.is_some()
        {
            return Vec::new();
        }
        match self.graph.locate(reference, written) {
            Endpoint::Nodes(nodes) => nodes,
            Endpoint::Dangling(_) | Endpoint::Skipped | Endpoint::Unchecked => Vec::new(),
        }
    }

    /// The nodes a marker's written ID names.
    pub fn resolve(&self, written: &str) -> Vec<NodeName> {
        self.located(written)
            .into_iter()
            .map(|at| self.name_of(at))
            .collect()
    }

    /// A REF as `task new --nodes` takes it (an ID or a document's path),
    /// each node it names with every node within it.
    pub fn named_set(&self, references: &[String]) -> BTreeSet<NodeName> {
        let mut set = BTreeSet::new();
        for reference in references {
            let mut nodes = self.located(reference);
            if nodes.is_empty()
                && let Some(file) = self.graph.file_of(reference)
            {
                nodes.push(NodeAt { file, ord: 0 });
            }
            for at in nodes {
                set.extend(self.graph.within(at).into_iter().map(|at| self.name_of(at)));
            }
        }
        set
    }

    /// The node named `name` and every node within it; none when the graph
    /// holds no such node.
    pub fn within(&self, name: &NodeName) -> Vec<NodeName> {
        let Some(file) = self.graph.file_of(&name.0) else {
            return Vec::new();
        };
        let Some(at) = (0..self.graph.nodes(file).len())
            .map(|ord| NodeAt { file, ord })
            .find(|&at| self.graph.name(at) == name.1)
        else {
            return Vec::new();
        };
        self.graph
            .within(at)
            .into_iter()
            .map(|at| self.name_of(at))
            .collect()
    }
}
