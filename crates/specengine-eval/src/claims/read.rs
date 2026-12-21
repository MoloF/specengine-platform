//! The reads `claims` makes of a worktree through the CLI library, as
//! `spec` and MCP make them: `spec bundle --json` (or, with `--spec-bin`,
//! that binary's answer), `spec verify --json`'s rows and `spec symbols
//! --file`. The library's reads share one scratch `HOME` (rows keyed by
//! project and root), each worktree's root `specengine.toml` the composed
//! config (the queue reads no other); git's children get a cleared
//! environment, `--spec-bin` a deadline.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use serde_json::Value;
use specengine_cli::{
    BundleRequest, Env, Exit, GitEnv, Globals, Outcome, SymbolsForm, SymbolsRequest, VerifiedTree,
    VerifyRequest,
};

use crate::claims::code::{Listing, Target};
use crate::claims::graph::NodeName;
use crate::claims::{child, git};

/// The two refusals of the bundle's frame, by the CLI's own wording (as
/// `w` reads them): an answer, never a failure of the run.
const BELOW_MINIMUM: &str = "below this bundle's minimum";
const OVER_CEILING: &str = "-character ceiling";
/// Layer keys whose entries are rows, never nodes, and layer 11's.
const ROW_LAYERS: [&str; 2] = ["bindings", "tests"];
const CLAIMS_LAYER: &str = "claims";
/// `spec symbols --file`'s refusal of a file the code walk does not read.
const NOT_WALKED: &str = "is no code file the `[code]` walk reads";

/// A worktree read here: its corpus root, the commit checked out and the
/// scratch homes of the library's and the binary's reads.
#[derive(Debug, Clone)]
pub struct Tree {
    pub root: PathBuf,
    pub commit: String,
    pub home: PathBuf,
    pub bin_home: PathBuf,
}

/// Where every read gets its `PATH` and bundles, and the run's end (no
/// `--spec-bin` child outlives it).
pub struct Reader {
    pub spec_bin: Option<PathBuf>,
    path_var: Option<OsString>,
    run_end: Option<Instant>,
}

/// Why `spec verify`'s rows at a commit are not had.
#[derive(Debug, Clone)]
pub enum RowsError {
    /// A run cause: the rows it could not judge are never taken for none.
    Cause(String),
    /// The library could not run at all: the run ends.
    Failed(String),
}

/// What a bundle names, as `(path, name)` but the claims line's IDs.
#[derive(Debug, Clone, Default)]
pub struct Named {
    /// Layers 1-10's items (rows aside) and their tail entries.
    pub nodes: BTreeSet<NodeName>,
    /// Layers 1-10's items placed whole: the nodes within them were read.
    pub whole: BTreeSet<NodeName>,
    /// Layer 11's items.
    pub claims: BTreeSet<NodeName>,
    /// The claims line's IDs.
    pub line: BTreeSet<String>,
    /// The claims line's `+k`.
    pub line_more: usize,
}

/// A bundle's answer.
#[derive(Debug, Clone)]
pub enum Bundled {
    Named(Named),
    /// The frame's refusal, or a REF naming nothing: the reason.
    Refused(String),
}

/// One `spec verify` row with a marker.
#[derive(Debug, Clone)]
pub struct Row {
    pub node: String,
    pub relation: String,
    pub file: String,
    pub kind: Option<String>,
    pub symbol: Option<String>,
    /// Its first marker's line.
    pub line: usize,
}

impl Reader {
    pub fn new(spec_bin: Option<PathBuf>, run_end: Option<Instant>) -> Self {
        Self {
            spec_bin,
            path_var: std::env::var_os("PATH"),
            run_end,
        }
    }

    pub fn env(&self, root: &Path, home: &Path) -> Env {
        Env {
            cwd: root.to_path_buf(),
            home: Some(home.as_os_str().to_owned()),
            xdg_data_home: None,
        }
    }

    pub fn globals(&self, root: &Path) -> Globals {
        Globals {
            root: Some(root.to_path_buf()),
            config: None,
        }
    }

    /// Git's environment for the library: `PATH`, `home` and the run's
    /// fixed committer, nothing else inherited.
    pub fn git_env(&self, root: &Path, home: &Path) -> GitEnv {
        let mut vars: Vec<(OsString, OsString)> = vec![
            ("HOME".into(), home.as_os_str().to_owned()),
            ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
            ("GIT_LFS_SKIP_SMUDGE".into(), "1".into()),
            // `task approve` where git cannot guess an identity.
            ("GIT_COMMITTER_NAME".into(), git::IDENTITY.into()),
            ("GIT_COMMITTER_EMAIL".into(), git::EMAIL.into()),
        ];
        if let Some(path) = &self.path_var {
            vars.push(("PATH".into(), path.clone()));
        }
        GitEnv::new(root, vars)
    }

    /// `spec bundle REFs --budget B [--discipline D]…` at `tree`: through
    /// `--spec-bin` when given, else the library. An error other than the
    /// frame's refusals ends the run.
    pub fn bundle(
        &self,
        tree: &Tree,
        references: &[String],
        budget: u32,
        disciplines: &[String],
    ) -> Result<Bundled, String> {
        match &self.spec_bin {
            Some(bin) => self.bundle_by_binary(bin, tree, references, budget, disciplines),
            None => self.bundle_in_library(tree, references, budget, disciplines),
        }
    }

    /// The library's bundle, whatever `--spec-bin` says: the one `spec
    /// impact --task` reads.
    pub fn bundle_in_library(
        &self,
        tree: &Tree,
        references: &[String],
        budget: u32,
        disciplines: &[String],
    ) -> Result<Bundled, String> {
        let request = BundleRequest {
            references: references.to_vec(),
            budget: Some(i64::from(budget)),
            git: self.git_env(&tree.root, &tree.home),
            disciplines: disciplines.to_vec(),
        };
        let env = self.env(&tree.root, &tree.home);
        match specengine_cli::bundle(&env, &self.globals(&tree.root), &request) {
            Ok(outcome) => {
                if let Some(reason) = &outcome.reason {
                    return Ok(Bundled::Refused(reason.clone()));
                }
                let json = specengine_cli::render_json(&Outcome::Bundle(outcome));
                let value: Value = serde_json::from_str(&json)
                    .map_err(|error| format!("the bundle's JSON did not parse: {error}"))?;
                Ok(Bundled::Named(named(&value)))
            }
            Err(error) if is_frame_refusal(error.exit, &error.message) => {
                Ok(Bundled::Refused(error.message))
            }
            Err(error) => Err(format!("`spec bundle` could not run: {}", error.message)),
        }
    }

    fn bundle_by_binary(
        &self,
        bin: &Path,
        tree: &Tree,
        references: &[String],
        budget: u32,
        disciplines: &[String],
    ) -> Result<Bundled, String> {
        std::fs::create_dir_all(&tree.bin_home)
            .map_err(|error| format!("cannot create {}: {error}", tree.bin_home.display()))?;
        let mut command = Command::new(bin);
        command
            .current_dir(&tree.root)
            .env_clear()
            .env("HOME", &tree.bin_home)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_LFS_SKIP_SMUDGE", "1")
            .arg("--root")
            .arg(&tree.root)
            .arg("--json")
            .arg("bundle")
            .arg("--budget")
            .arg(budget.to_string());
        if let Some(path) = &self.path_var {
            command.env("PATH", path);
        }
        for discipline in disciplines {
            command.arg("--discipline").arg(discipline);
        }
        command.args(references);
        let output = child::output(&mut command, self.run_end, "--spec-bin's `spec bundle`")?;
        let stderr = String::from_utf8_lossy(&output.stderr);
        match output.status.code() {
            Some(0) => {
                let value: Value = serde_json::from_slice(&output.stdout)
                    .map_err(|error| format!("--spec-bin's bundle JSON did not parse: {error}"))?;
                Ok(Bundled::Named(named(&value)))
            }
            Some(1) => Ok(Bundled::Refused(stderr.trim().to_owned())),
            Some(2) if is_frame_refusal(Exit::CannotRun, &stderr) => {
                Ok(Bundled::Refused(stderr.trim().to_owned()))
            }
            _ => Err(format!(
                "--spec-bin's `spec bundle` could not run: {}",
                stderr.lines().next().unwrap_or("no message")
            )),
        }
    }

    /// `spec verify --json`'s rows at `tree` that carry a marker (a
    /// lock-only row binds nothing now); a run cause is its own error: rows
    /// the run could not judge are never taken for none.
    pub fn verify_rows(&self, tree: &Tree) -> Result<Vec<Row>, RowsError> {
        let request = VerifyRequest {
            tree: VerifiedTree::WorkingTree,
            task: None,
            node: None,
            symbol: None,
            git: self.git_env(&tree.root, &tree.home),
        };
        let env = self.env(&tree.root, &tree.home);
        let outcome =
            specengine_cli::verify(&env, &self.globals(&tree.root), &request).map_err(|error| {
                RowsError::Failed(format!("`spec verify` could not run: {}", error.message))
            })?;
        if !outcome.cannot.is_empty() {
            return Err(RowsError::Cause(format!(
                "`spec verify` could not judge the code: {}",
                outcome.cannot.join("; ")
            )));
        }
        Ok(outcome
            .rows
            .into_iter()
            .filter(|row| !row.markers.is_empty())
            .map(|row| Row {
                line: row.markers.first().map_or(1, |marker| marker.line),
                node: row.node,
                relation: row.relation.to_owned(),
                file: row.file,
                kind: row.kind.map(str::to_owned),
                symbol: row.symbol,
            })
            .collect())
    }

    /// `spec symbols --file PATH` at `tree`; `None` when the code walk does
    /// not read the file there (absent, outside `[code]`, unreadable).
    pub fn listing(&self, tree: &Tree, file: &str) -> Result<Option<Listing>, String> {
        let request = SymbolsRequest {
            form: SymbolsForm::File(file.to_owned()),
        };
        let env = self.env(&tree.root, &tree.home);
        match specengine_cli::symbols(&env, &self.globals(&tree.root), &request) {
            Ok(outcome) if outcome.reason.is_none() => Ok(Some(Listing {
                targets: outcome
                    .symbols
                    .iter()
                    .filter_map(Target::from_symbol)
                    .collect(),
            })),
            Ok(_) => Ok(None),
            Err(error) if error.exit == Exit::CannotRun && is_walk_refusal(&error.message) => {
                Ok(None)
            }
            Err(error) => Err(format!(
                "`spec symbols --file` could not run: {}",
                error.message
            )),
        }
    }
}

/// Exit 2 naming the frame's minimum or the ceiling.
fn is_frame_refusal(exit: Exit, message: &str) -> bool {
    exit == Exit::CannotRun && (message.contains(BELOW_MINIMUM) || message.contains(OVER_CEILING))
}

/// `--file` names no file the walk reads: the file's own refusal, by the
/// CLI's wording, never a project, config or database failure.
fn is_walk_refusal(message: &str) -> bool {
    message.contains(NOT_WALKED)
}

/// What a bundle's JSON names (`spec-cli-bundle.md` "JSON",
/// `code-claims.md` "JSON"): a build without layer 11 names no claim.
pub fn named(value: &Value) -> Named {
    let mut named = Named::default();
    let name_of = |item: &Value| -> Option<NodeName> {
        Some((
            item.get("path")?.as_str()?.to_owned(),
            item.get("name")?.as_str()?.to_owned(),
        ))
    };
    if let Some(layers) = value.get("layers").and_then(Value::as_object) {
        for (key, items) in layers {
            if ROW_LAYERS.contains(&key.as_str()) {
                continue;
            }
            for item in items.as_array().map_or(&[][..], Vec::as_slice) {
                let Some(name) = name_of(item) else {
                    continue;
                };
                if key == CLAIMS_LAYER {
                    named.claims.insert(name);
                    continue;
                }
                if item.get("form").and_then(Value::as_str) == Some("text") {
                    named.whole.insert(name.clone());
                }
                named.nodes.insert(name);
            }
        }
    }
    for entry in value
        .get("tail")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice)
    {
        let layer = entry
            .get("layer")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if ROW_LAYERS.contains(&layer) || layer == CLAIMS_LAYER {
            continue;
        }
        if let Some(name) = name_of(entry) {
            named.nodes.insert(name);
        }
    }
    if let Some(summary) = value
        .get("claims_summary")
        .filter(|summary| !summary.is_null())
    {
        named.line = summary
            .get("unplaced")
            .and_then(Value::as_array)
            .map_or(&[][..], Vec::as_slice)
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        named.line_more = summary
            .get("more")
            .and_then(Value::as_u64)
            .and_then(|more| usize::try_from(more).ok())
            .unwrap_or(0);
    }
    named
}
