//! Measurement `claims` (`docs/features/claims-recall.md`): how many of the
//! rules the code claims reach an agent, before (the bundle's layers 1-10)
//! and after (`bundle-claims`' layer 11 and claims line, plus the affected
//! nodes), for the real tasks of a tasks file and for one synthetic task
//! per anchored `implements` or `configures` binding, at budgets 2 000 and
//! 10 000; the reference test's instrument (RT1, RT2, RT4's task half,
//! RT6's distributions).
//!
//! Read-only on the corpus: on it only `git rev-parse`. A pilot is cloned
//! once under `--out` (never nested with its repository; sharing its
//! objects, writing nothing there), each commit a task names checked out
//! as a worktree of that clone on a scratch branch (`task approve` refuses
//! a detached `HEAD`) and removed once no later task reads it; the
//! fixture's scratch repository is built under `--out` from
//! `fixtures/code-claims/` (its tree but `overlay/`, `tasks.toml` and
//! `expected*.json` tagged `base`, the overlay copied over tagged `head`).
//! Every read is the CLI library's (`spec bundle`, `spec verify`, `spec
//! symbols --file`, `spec impact --task`), under one scratch `HOME` with
//! the queue, or, with `--spec-bin`, that binary's `spec bundle --json`;
//! the claims the counts are over are recomputed here outside the code
//! that selects them (`real`, `synthetic`, `code`). Every child of the run
//! has a deadline within `--timeout` (`child`).
//!
//! A `spec verify` run cause at a real task's commit leaves that task
//! unmeasured on a pilot (counted, never taken for fresh nor for no
//! claims); at the synthetic head, or in fixture mode, it ends the run.
//!
//! stdout: counts only. Labels, IDs, paths and titles go to
//! `--out/claims/<label>/tasks.json` and `synthetic.json`.

mod child;
mod code;
mod git;
mod graph;
mod library;
mod read;
mod real;
mod recall;
mod synthetic;
mod tasks;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use serde::Serialize;
use specengine_core::check::bundle_task_from_toml;
use specengine_core::{CodeConfig, ProjectConfig};

use crate::ClaimsArgs;
use crate::census::write_json;
use crate::claims::code::{Listing, Target};
use crate::claims::git::{BASE_TAG, Git, HEAD_TAG};
use crate::claims::graph::{Documents, Graph, NodeName};
use crate::claims::read::{Bundled, Reader, Row, RowsError, Tree};
use crate::claims::real::Resolved;
use crate::claims::recall::{RealCounts, Scope, Spread, SyntheticCounts};
use crate::claims::tasks::TasksFile;
use crate::harness::{self, Corpus};
use crate::layout;

/// Fixture directory (relative to `fixtures/`) used without `--pilot`.
pub const FIXTURE: &str = "code-claims";
/// The measurement's name and its directory under `--out`.
pub const MEASUREMENT: &str = "claims";
/// The budgets every bundle is read at, estimated tokens.
pub(crate) const BUDGETS: [u32; 2] = [2_000, 10_000];
/// The relations whose markers claim a node (`code-claims.md` "Claims").
pub(crate) const CLAIM_RELATIONS: [&str; 3] = ["implements", "configures", "assumes"];
/// The relations whose anchored rows make a synthetic task.
pub(crate) const SYNTHETIC_RELATIONS: [&str; 2] = ["implements", "configures"];
pub(crate) const VERIFIES: &str = "verifies";
/// A verify row's kinds that name an item, an inline module or a RON value.
const BOUND_KINDS: [&str; 3] = ["item", "module", "ron"];
/// The scheme at the corpus root without `--scheme`, and the tasks file.
const DEFAULT_SCHEME: &str = "specengine.toml";
const DEFAULT_TASKS: &str = "tasks.toml";
/// The detail files and the run's own directories.
const TASKS_FILE: &str = "tasks.json";
const SYNTHETIC_FILE: &str = "synthetic.json";
const CONFIG_FILE: &str = "specengine.toml";
const SOURCE_DIR: &str = "source";
const CLONE_DIR: &str = "clone";
const WORKTREES_DIR: &str = "wt";
const HOMES_DIR: &str = "home";
/// Every library read's and the queue's `HOME`; `--spec-bin`'s; git's.
const LIBRARY_HOME: &str = "library";
const BINARY_HOME: &str = "binary";
const GIT_HOME: &str = "git";
/// How much earlier than `--timeout` every child is killed, so none is
/// still running when the harness prints its envelope and exits.
const RUN_END_MARGIN: Duration = Duration::from_millis(100);
/// The label of the code roots' variables in a refusal (as `code-index`).
const VARIABLES_LABEL: &str = "SPECENGINE_CODE_ROOTS";

/// Where the commits come from.
enum Source {
    /// The fixture: its scratch repository is built under `--out`.
    Fixture,
    /// A pilot: the top of its worktree, the corpus's prefix under it, its
    /// `HEAD` and each task's base and head, as full OIDs.
    Pilot {
        top: PathBuf,
        /// The main working tree when the corpus lies in a linked worktree
        /// (or in the main one: then `top`).
        main: Option<PathBuf>,
        prefix: String,
        head: String,
        commits: Vec<(String, String)>,
    },
}

/// What the run needs, read before anything is written.
pub struct Setup {
    /// The scheme with the code roots: every read's `--config`.
    config_text: String,
    project: ProjectConfig,
    /// `[budgets] bundle_task`, else the default: `spec impact --task`'s.
    task_budget: u32,
    tasks: Option<TasksFile>,
    source: Source,
    spec_bin: Option<PathBuf>,
    /// `--timeout`: the run's end is taken when the run starts (just
    /// after the harness's own timer), so a child killed then always
    /// leaves the `"timeout"` envelope to the harness.
    timeout: Duration,
}

/// The refusals of `claims`, in order: `--out` against the corpus, the
/// scheme and the code roots, the tasks file, `--spec-bin`, the commits,
/// `--out` against the corpus's repository. Any error is a refusal (exit
/// 2, nothing written).
pub fn prepare(root: &Path, args: &ClaimsArgs, run_label: &str) -> Result<Setup, String> {
    let timeout = Duration::from_secs(args.common.timeout);
    // The refusals' own git calls end within `--timeout` from here.
    let prepare_end = Instant::now().checked_add(timeout);
    layout::check_out(root, &args.common.out, MEASUREMENT, run_label)?;
    let label = args.common.label.as_deref();
    let fixture = args.common.pilot.is_none() && harness::PILOT_CORPUS.name(run_label).is_none();
    let scheme = harness::resolve_file(
        "--scheme",
        args.scheme.as_deref(),
        harness::PILOT_SCHEME,
        label,
        root,
        DEFAULT_SCHEME,
    )?;
    let shown = scheme.display().to_string();
    let text = fs::read_to_string(&scheme)
        .map_err(|error| format!("{shown}: cannot read the scheme: {error}"))?;
    let written = ProjectConfig::from_toml(&text).map_err(|error| error.at(&shown))?;
    written.slug().map_err(|error| error.at(&shown))?;
    let config_text = compose(&text, &shown, label)?;
    let project = ProjectConfig::from_toml(&config_text)
        .map_err(|error| format!("the scheme with the code roots: {}", error.at(&shown)))?;
    let code = CodeConfig::from_toml(&config_text)
        .map_err(|error| error.at(&shown))?
        .ok_or_else(|| format!("{shown} has no [code] table and no code roots are set"))?;
    specengine_cli::known_frameworks(&code, &shown).map_err(|error| error.message)?;
    let task_budget = bundle_task_from_toml(&config_text)
        .map_err(|error| error.at(&shown))?
        .map_or(specengine_cli::DEFAULT_TASK_BUDGET, |found| found.tokens);
    // A pilot's tasks file only from the flag or its variable, never from
    // inside the corpus; the fixture's at its root.
    let tasks_path = args
        .tasks
        .clone()
        .or_else(|| {
            harness::text_from_environment(harness::PILOT_CLAIMS_TASKS, label).map(PathBuf::from)
        })
        .or_else(|| {
            let path = root.join(DEFAULT_TASKS);
            (fixture && path.is_file()).then_some(path)
        });
    let tasks = tasks_path.as_deref().map(tasks::load).transpose()?;
    // Absolute: the binary runs in each worktree.
    let spec_bin = match &args.spec_bin {
        Some(bin) if bin.is_file() => Some(
            fs::canonicalize(bin)
                .map_err(|error| format!("--spec-bin {}: {error}", bin.display()))?,
        ),
        Some(bin) => return Err(format!("--spec-bin {} is not a file", bin.display())),
        None => None,
    };
    let source = if fixture {
        if let Some(file) = &tasks {
            for task in &file.tasks {
                for (key, written) in [("base", &task.base), ("head", &task.head)] {
                    if written.text != BASE_TAG && written.text != HEAD_TAG {
                        return Err(file.error_at(
                            written.line,
                            &task.label,
                            &format!(
                                "{key} `{}` is not a commit of the fixture's repository (its revisions are `{BASE_TAG}` and `{HEAD_TAG}`)",
                                written.text
                            ),
                        ));
                    }
                }
            }
        }
        Source::Fixture
    } else {
        pilot_source(root, tasks.as_ref(), prepare_end)?
    };
    // The clone and the worktrees go under `--out`: never inside the
    // corpus's repository, beside the corpus or not, nor around it; for a
    // linked worktree, nor inside or around its main working tree.
    if let Source::Pilot { top, main, .. } = &source {
        let out = harness::absolutize(&args.common.out);
        for tree in std::iter::once(top).chain(main) {
            let tree = fs::canonicalize(tree).unwrap_or_else(|_| tree.clone());
            if out.starts_with(&tree) || tree.starts_with(&out) {
                return Err(format!(
                    "--out {} and the corpus's repository {} are nested; nothing written",
                    out.display(),
                    tree.display()
                ));
            }
        }
    }
    Ok(Setup {
        config_text,
        project,
        task_budget,
        tasks,
        source,
        spec_bin,
        timeout,
    })
}

/// The pilot's git: its worktree's top and prefix, its `HEAD`, each
/// task's commits; `rev-parse` only.
fn pilot_source(
    root: &Path,
    tasks: Option<&TasksFile>,
    run_end: Option<Instant>,
) -> Result<Source, String> {
    let git = Git::new(None, run_end);
    let (top, prefix) = git
        .top_and_prefix(root)?
        .ok_or_else(|| format!("the corpus {} is in no git worktree", root.display()))?;
    let main = git.main_worktree(root)?;
    let head = git
        .commit_of(root, "HEAD")?
        .ok_or_else(|| format!("the corpus {} has no commit at HEAD", root.display()))?;
    let mut commits = Vec::new();
    if let Some(file) = tasks {
        for task in &file.tasks {
            let mut pair = Vec::with_capacity(2);
            for (key, written) in [("base", &task.base), ("head", &task.head)] {
                let oid = git.commit_of(root, &written.text)?.ok_or_else(|| {
                    file.error_at(
                        written.line,
                        &task.label,
                        &format!("{key} `{}` is not a commit of the corpus", written.text),
                    )
                })?;
                pair.push(oid);
            }
            let head_oid = pair.pop().unwrap_or_default();
            let base_oid = pair.pop().unwrap_or_default();
            commits.push((base_oid, head_oid));
        }
    }
    Ok(Source::Pilot {
        top,
        main,
        prefix,
        head,
        commits,
    })
}

/// The scheme as every read's `--config`: as written, or, when the label's
/// code roots variable is set (as `code-index` reads it), without its
/// `[code]` tables and with the variables' own.
fn compose(text: &str, shown: &str, label: Option<&str>) -> Result<String, String> {
    let frameworks = harness::text_from_environment(harness::PILOT_CODE_FRAMEWORKS, label);
    let Some(roots) = harness::text_from_environment(harness::PILOT_CODE_ROOTS, label) else {
        if let (Some(pilot), Some(_)) = (label, &frameworks)
            && let (Some(frameworks), Some(roots)) = (
                harness::PILOT_CODE_FRAMEWORKS.name(pilot),
                harness::PILOT_CODE_ROOTS.name(pilot),
            )
        {
            return Err(format!(
                "{VARIABLES_LABEL}: `{frameworks}` is set without `{roots}`"
            ));
        }
        return Ok(text.to_owned());
    };
    let quoted = |list: &str| -> Vec<String> {
        list.split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(|item| format!("{item:?}"))
            .collect()
    };
    let mut table = format!("[code]\nroots = [{}]\n", quoted(&roots).join(", "));
    if let Some(names) = &frameworks {
        table.push_str(&format!("frameworks = [{}]\n", quoted(names).join(", ")));
    }
    let kept = without_code_tables(text);
    let parsed: toml::Table = toml::from_str(&kept).map_err(|error| {
        format!(
            "{shown}: its [code] tables could not be set aside: {}",
            error.message()
        )
    })?;
    if parsed.contains_key("code") {
        return Err(format!(
            "{shown}: its [code] table could not be set aside for {VARIABLES_LABEL}: write it as one `[code]` table"
        ));
    }
    Ok(format!("{}\n\n{table}", kept.trim_end()))
}

/// `text` without its `[code]` and `[code.*]` tables, by header lines.
fn without_code_tables(text: &str) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut skipping = false;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with('[') {
            let name = trimmed
                .trim_start_matches('[')
                .split([']', '.'])
                .next()
                .unwrap_or_default()
                .trim()
                .trim_matches('"');
            skipping = name == "code";
        }
        if !skipping {
            kept.push_str(line);
        }
    }
    kept
}

/// The run's state: its reads, the clone, and what each commit's worktree
/// gave once. Every library read and the queue share one scratch `HOME`
/// (the index keys its rows by project and root), `--spec-bin` another.
pub(crate) struct Run<'a> {
    pub reader: Reader,
    pub git: Git,
    pub project: &'a ProjectConfig,
    pub task_budget: u32,
    /// The fixture's run: a verify run cause ends it.
    pub fixture: bool,
    /// The scheme with the code roots, written at each worktree's root.
    config_text: &'a str,
    dir: PathBuf,
    clone: PathBuf,
    prefix: String,
    trees: BTreeMap<String, Tree>,
    rows: BTreeMap<String, Result<Rc<Vec<Row>>, RowsError>>,
    listings: BTreeMap<(String, String), Option<Listing>>,
    documents: BTreeMap<String, Rc<Documents>>,
}

impl Run<'_> {
    /// The worktree of commit `oid`, checked out on first use, the
    /// composed config written at its corpus root (a scratch checkout: the
    /// queue reads only the root's `specengine.toml`; no code file, so no
    /// delta changes).
    fn tree(&mut self, oid: &str) -> Result<Tree, String> {
        if let Some(tree) = self.trees.get(oid) {
            return Ok(tree.clone());
        }
        let path = self.worktree(oid);
        self.git.add_worktree(&self.clone, &path, oid)?;
        let root = path.join(self.prefix.trim_end_matches('/'));
        let config = root.join(CONFIG_FILE);
        fs::write(&config, self.config_text)
            .map_err(|error| format!("cannot write {}: {error}", config.display()))?;
        let homes = self.dir.join(HOMES_DIR);
        let tree = Tree {
            root: fs::canonicalize(&root)
                .map_err(|error| format!("cannot read {}: {error}", root.display()))?,
            commit: oid.to_owned(),
            home: homes.join(LIBRARY_HOME),
            bin_home: homes.join(BINARY_HOME),
        };
        fs::create_dir_all(&tree.home)
            .map_err(|error| format!("cannot create {}: {error}", tree.home.display()))?;
        self.trees.insert(oid.to_owned(), tree.clone());
        Ok(tree)
    }

    fn worktree(&self, oid: &str) -> PathBuf {
        self.dir.join(WORKTREES_DIR).join(oid)
    }

    /// Removes commit `oid`'s worktree and forgets what it gave: no later
    /// task reads it. Best-effort: a removal that fails is a note on
    /// stderr, the worktree left under `--out`.
    fn release(&mut self, oid: &str) {
        if self.trees.remove(oid).is_none() {
            return;
        }
        self.rows.remove(oid);
        self.documents.remove(oid);
        self.listings.retain(|(commit, _), _| commit != oid);
        if let Err(error) = self.git.remove_worktree(&self.clone, &self.worktree(oid)) {
            eprintln!("claims: note: a worktree was left under --out: {error}");
        }
    }

    /// `spec verify`'s rows at `tree`, read once (a run cause too).
    pub fn rows(&mut self, tree: &Tree) -> Result<Rc<Vec<Row>>, RowsError> {
        if let Some(rows) = self.rows.get(&tree.commit) {
            return rows.clone();
        }
        let rows = self.reader.verify_rows(tree).map(Rc::new);
        if let Err(RowsError::Failed(message)) = &rows {
            return Err(RowsError::Failed(message.clone()));
        }
        self.rows.insert(tree.commit.clone(), rows.clone());
        rows
    }

    /// `spec symbols --file` at `tree`, read once per file.
    pub fn listing(&mut self, tree: &Tree, file: &str) -> Result<Option<Listing>, String> {
        let key = (tree.commit.clone(), file.to_owned());
        if let Some(listing) = self.listings.get(&key) {
            return Ok(listing.clone());
        }
        let listing = self.reader.listing(tree, file)?;
        self.listings.insert(key, listing.clone());
        Ok(listing)
    }

    /// The walked documents at `tree`, read once.
    pub fn documents(&mut self, tree: &Tree) -> Result<Rc<Documents>, String> {
        if let Some(documents) = self.documents.get(&tree.commit) {
            return Ok(Rc::clone(documents));
        }
        let documents = Rc::new(Documents::read(&tree.root, self.project)?);
        self.documents
            .insert(tree.commit.clone(), Rc::clone(&documents));
        Ok(documents)
    }

    /// The scratch queue's `HOME`: the library's own.
    pub fn queue_home(&self) -> PathBuf {
        self.dir.join(HOMES_DIR).join(LIBRARY_HOME)
    }
}

/// The code a node set's rows bind: their files, and per file their items'
/// qpaths and RON values (`code-claims.md` "The layer": "Bound code").
pub(crate) struct Bound {
    pub files: BTreeSet<String>,
    pub items: BTreeMap<String, BTreeSet<String>>,
}

impl Bound {
    /// Where `target` (of `file`'s `listing`) sits against this code.
    pub fn scope(&self, file: &str, listing: &Listing, target: &Target) -> Scope {
        if !self.files.contains(file) {
            Scope::Elsewhere
        } else if self
            .items
            .get(file)
            .is_some_and(|items| listing.same_item(target, items))
        {
            Scope::SameItem
        } else {
            Scope::SameFile
        }
    }
}

/// The code the rows of `within`'s nodes bind, `verifies` aside.
pub(crate) fn bound_of(
    rows: &[Row],
    within: &BTreeSet<NodeName>,
    resolved: &mut Resolved<'_>,
) -> Bound {
    let mut bound = Bound {
        files: BTreeSet::new(),
        items: BTreeMap::new(),
    };
    for row in rows.iter().filter(|row| row.relation != VERIFIES) {
        if !resolved
            .of(&row.node)
            .iter()
            .any(|node| within.contains(node))
        {
            continue;
        }
        bound.files.insert(row.file.clone());
        if let (Some(kind), Some(symbol)) = (&row.kind, &row.symbol)
            && BOUND_KINDS.contains(&kind.as_str())
        {
            bound
                .items
                .entry(row.file.clone())
                .or_default()
                .insert(symbol.clone());
        }
    }
    bound
}

/// The nodes within a bundle's whole items, in `graph`.
pub(crate) fn whole_within(graph: &Graph<'_>, bundle: &Bundled) -> BTreeSet<NodeName> {
    match bundle {
        Bundled::Named(named) => named
            .whole
            .iter()
            .flat_map(|name| graph.within(name))
            .collect(),
        Bundled::Refused(_) => BTreeSet::new(),
    }
}

/// The `result` object.
#[derive(Serialize)]
pub struct ClaimsResult {
    pub tasks: TaskTally,
    pub budgets: BTreeMap<String, BudgetCounts>,
    pub check: CheckCounts,
    pub distributions: Distributions,
}

#[derive(Serialize)]
pub struct TaskTally {
    /// The real tasks measured.
    pub real: usize,
    /// The real tasks not measured: a verify run cause at one of their
    /// commits (counted, never taken for fresh nor for no claims).
    pub unmeasured: usize,
    pub synthetic: usize,
}

/// The independent check of `spec impact --task`'s outside lists (RT2),
/// over the measured real tasks.
#[derive(Serialize, Default)]
pub struct CheckCounts {
    /// Tasks whose `impact --task` answered, so their lists were compared.
    pub compared: usize,
    /// Of them, those fully checked (an uncut list) with no difference.
    pub agreeing: usize,
    /// Of them, those whose outside list `impact --task` cut: checked by
    /// its printed part and its size only.
    pub cut: usize,
    /// Of the cut ones, those with no difference so far.
    pub agreeing_cut: usize,
    /// Of them, those whose lists agree but whose claims or file-level
    /// counts differ.
    pub counts_differ: usize,
    /// Tasks whose `impact --task` did not answer (no task made or
    /// approved, a refusal): not compared.
    pub not_compared: usize,
    /// Outside claims recomputed here that `impact --task` does not list
    /// (beyond its cut), summed.
    pub missing: usize,
    /// Claims `impact --task` lists outside that are not outside here (with
    /// any cut the recomputation does not fill), summed.
    pub extra: usize,
}

#[derive(Serialize, Default)]
pub struct BudgetCounts {
    pub synthetic: SyntheticCounts,
    pub real: RealCounts,
}

#[derive(Serialize)]
pub struct Distributions {
    pub claims_per_target: Spread,
    pub mentions_per_item: Spread,
    pub file_mentions_per_file: Spread,
}

/// `tasks.json`.
#[derive(Serialize)]
struct TasksDetail<'a> {
    tasks: Vec<&'a real::TaskDetail>,
    unmeasured: Vec<UnmeasuredDetail>,
}

/// A real task not measured, and why.
#[derive(Serialize)]
struct UnmeasuredDetail {
    label: String,
    base: String,
    head: String,
    reason: String,
}

/// After each task, the commits no later task (nor the synthetic head)
/// reads: their worktrees are removed then.
fn releases(commits: &[(String, String)], head: &str) -> Vec<Vec<String>> {
    let mut last: BTreeMap<&str, usize> = BTreeMap::new();
    for (index, (base, task_head)) in commits.iter().enumerate() {
        last.insert(base, index);
        last.insert(task_head, index);
    }
    let mut after = vec![Vec::new(); commits.len()];
    for (oid, index) in last {
        if oid != head
            && let Some(slot) = after.get_mut(index)
        {
            slot.push(oid.to_owned());
        }
    }
    after
}

pub fn run(corpus: &Corpus, setup: Setup) -> Result<ClaimsResult, String> {
    let Setup {
        config_text,
        project,
        task_budget,
        tasks,
        source,
        spec_bin,
        timeout,
    } = setup;
    // Taken as the run starts, just after the harness's timer: a child is
    // killed a margin before the harness prints `"timeout"`.
    let run_end = Instant::now()
        .checked_add(timeout)
        .map(|end| end.checked_sub(RUN_END_MARGIN).unwrap_or(end));
    let dir = corpus.out.join(MEASUREMENT).join(&corpus.label);
    layout::clear(&dir).map_err(|error| format!("cannot clear {}: {error}", dir.display()))?;
    let git_home = dir.join(HOMES_DIR).join(GIT_HOME);
    fs::create_dir_all(&git_home)
        .map_err(|error| format!("cannot create {}: {error}", git_home.display()))?;
    let git = Git::new(Some(&git_home), run_end);
    let task_specs = tasks.as_ref().map_or(&[][..], |file| file.tasks.as_slice());
    let fixture = matches!(source, Source::Fixture);
    let (top, prefix, head, commits) = match source {
        Source::Fixture => {
            let repository = dir.join(SOURCE_DIR);
            git.build_fixture(&corpus.root, &repository)?;
            let tag = |name: &str| -> Result<String, String> {
                git.commit_of(&repository, name)?
                    .ok_or_else(|| format!("the fixture's repository has no `{name}`"))
            };
            let (base_oid, head_oid) = (tag(BASE_TAG)?, tag(HEAD_TAG)?);
            let pick = |written: &str| {
                if written == BASE_TAG {
                    base_oid.clone()
                } else {
                    head_oid.clone()
                }
            };
            let commits: Vec<(String, String)> = task_specs
                .iter()
                .map(|task| (pick(&task.base.text), pick(&task.head.text)))
                .collect();
            (repository, String::new(), head_oid.clone(), commits)
        }
        Source::Pilot {
            top,
            prefix,
            head,
            commits,
            ..
        } => (top, prefix, head, commits),
    };
    let clone = dir.join(CLONE_DIR);
    git.clone_shared(&top, &clone)?;
    let mut run = Run {
        reader: Reader::new(spec_bin, run_end),
        git,
        project: &project,
        task_budget,
        fixture,
        config_text: &config_text,
        dir: dir.clone(),
        clone,
        prefix,
        trees: BTreeMap::new(),
        rows: BTreeMap::new(),
        listings: BTreeMap::new(),
        documents: BTreeMap::new(),
    };

    let mut budgets: BTreeMap<String, BudgetCounts> = BUDGETS
        .iter()
        .map(|budget| (budget.to_string(), BudgetCounts::default()))
        .collect();
    let mut real_details = Vec::with_capacity(task_specs.len());
    let mut unmeasured = Vec::new();
    let mut check = CheckCounts::default();
    let released = releases(&commits, &head);
    // The synthetic head first: a run cause there ends the run before any
    // real task is read.
    let head_tree = run.tree(&head)?;
    run.rows(&head_tree).map_err(|error| match error {
        RowsError::Cause(message) | RowsError::Failed(message) => {
            format!("the synthetic tasks' head: {message}")
        }
    })?;
    for ((spec, (base_oid, head_oid)), done) in task_specs.iter().zip(&commits).zip(&released) {
        let base = run.tree(base_oid)?;
        let head_tree = run.tree(head_oid)?;
        match real::measure(&mut run, spec, &base, &head_tree)? {
            real::Measured::Done(measured) => {
                for (index, budget) in BUDGETS.iter().enumerate() {
                    let Some(counts) = budgets.get_mut(&budget.to_string()) else {
                        continue;
                    };
                    if let Some(reaches) = measured.reaches.get(index) {
                        counts.real.add(&measured.claims, reaches);
                    }
                    counts.real.refused += usize::from(measured.refused.get(index) == Some(&true));
                    counts.real.file_level += measured.file_level;
                    counts.real.mentions += measured.mentions;
                }
                match measured.check {
                    Some(verdict) => {
                        check.compared += 1;
                        if verdict.cut {
                            check.cut += 1;
                            check.agreeing_cut += usize::from(verdict.agrees);
                        } else {
                            check.agreeing += usize::from(verdict.agrees);
                        }
                        check.counts_differ += usize::from(verdict.counts_differ);
                        check.missing += verdict.missing;
                        check.extra += verdict.extra;
                    }
                    None => check.not_compared += 1,
                }
                real_details.push(measured.detail);
            }
            real::Measured::Unmeasured(reason) => unmeasured.push(UnmeasuredDetail {
                label: spec.label.clone(),
                base: base_oid.clone(),
                head: head_oid.clone(),
                reason,
            }),
        }
        for oid in done {
            run.release(oid);
        }
    }
    let synthetic = synthetic::measure(&mut run, &head_tree)?;
    for (index, budget) in BUDGETS.iter().enumerate() {
        let Some(counts) = budgets.get_mut(&budget.to_string()) else {
            continue;
        };
        for (claims, reaches) in &synthetic.targets {
            if let Some(reach) = reaches.get(index) {
                counts.synthetic.add(claims, reach);
            }
        }
        counts.synthetic.refused += synthetic.refused.get(index).copied().unwrap_or(0);
    }
    let unmeasured_count = unmeasured.len();
    write_json(
        &dir.join(TASKS_FILE),
        &TasksDetail {
            tasks: real_details.iter().collect(),
            unmeasured,
        },
    )?;
    write_json(&dir.join(SYNTHETIC_FILE), &synthetic.detail)?;
    let result = ClaimsResult {
        tasks: TaskTally {
            real: real_details.len(),
            unmeasured: unmeasured_count,
            synthetic: synthetic.targets.len(),
        },
        budgets,
        check,
        distributions: Distributions {
            claims_per_target: synthetic.claims_per_target,
            mentions_per_item: synthetic.mentions_per_item,
            file_mentions_per_file: synthetic.file_mentions_per_file,
        },
    };
    summarize(&result, &dir);
    Ok(result)
}

/// The human summary on stderr: counts and the detail directory.
fn summarize(result: &ClaimsResult, dir: &Path) {
    eprintln!(
        "claims: {} real tasks ({} unmeasured), {} synthetic tasks",
        result.tasks.real, result.tasks.unmeasured, result.tasks.synthetic
    );
    for budget in BUDGETS {
        if let Some(counts) = result.budgets.get(&budget.to_string()) {
            eprintln!(
                "  at {budget}: real claims {} (before {}, after {}, outside {}); synthetic expected {} (before {}, after {})",
                counts.real.claims,
                counts.real.before,
                counts.real.after,
                counts.real.outside,
                counts.synthetic.expected,
                counts.synthetic.before,
                counts.synthetic.after
            );
        }
    }
    let check = &result.check;
    eprintln!(
        "  impact --task's outside list against the recomputation: {} of {} compared tasks agree, {} of {} cut ones by their printed part ({} with counts differing; {} not compared; missing {}, extra {}); detail in {}",
        check.agreeing,
        check.compared - check.cut,
        check.agreeing_cut,
        check.cut,
        check.counts_differ,
        check.not_compared,
        check.missing,
        check.extra,
        dir.display()
    );
}

#[cfg(test)]
mod tests {
    //! The scheme a pilot run composes: its `[code]` tables set aside by
    //! header lines before the code roots variable's own is written
    //! (docs/features/claims-recall.md "Acceptance criteria", CR3).
    //! `compose` itself reads the process environment: CR3's run on a
    //! pilot-shaped copy exercises it end to end.

    use super::without_code_tables;

    #[test]
    fn without_code_tables_drops_code_and_its_subtables_by_header() {
        let text = "[project]\nslug = \"x\"\n\n[code]\nroots = [\"a\"]\n\n[code.extra]\nk = 1\n\n\
                    [[code.list]]\nn = 2\n\n[codex]\nkeep = true\n\n[ \"code\" ]\nz = 3\n\
                    [paths]\nroots = [\n  \"docs\",\n]\n";
        assert_eq!(
            without_code_tables(text),
            "[project]\nslug = \"x\"\n\n[codex]\nkeep = true\n\n[paths]\nroots = [\n  \"docs\",\n]\n"
        );
    }

    #[test]
    fn without_code_tables_keeps_a_scheme_with_no_code_table() {
        let text =
            "# a scheme\n[project]\nslug = \"x\"\n[ids]\nA = { kind = \"k\", shape = \"name\" }\n";
        assert_eq!(without_code_tables(text), text);
    }
}
