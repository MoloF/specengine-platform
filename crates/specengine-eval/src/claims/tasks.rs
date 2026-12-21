//! The tasks file of `claims` (`docs/features/claims-recall.md` "Data"):
//! `[[task]]` tables, each a task's label, targets, affected nodes, its
//! cards' disciplines, and the two commits it lies between. Read before
//! anything is written; every error is `<file>:<line>: <message>`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde::Deserialize;
use toml::Spanned;

/// The file as written: nothing but `[[task]]` tables.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFile {
    #[serde(default)]
    task: Vec<RawTask>,
}

/// One `[[task]]` as written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTask {
    label: Spanned<String>,
    targets: Spanned<Vec<String>>,
    #[serde(default)]
    affected: Vec<String>,
    #[serde(default)]
    disciplines: Vec<String>,
    base: Spanned<String>,
    head: Spanned<String>,
}

/// A revision as written and the line it is written on.
#[derive(Debug, Clone)]
pub struct Written {
    pub text: String,
    pub line: usize,
}

/// One task of the file.
#[derive(Debug, Clone)]
pub struct TaskSpec {
    /// Names the task in the detail files only, never on stdout.
    pub label: String,
    pub targets: Vec<String>,
    pub affected: Vec<String>,
    pub disciplines: Vec<String>,
    /// The snapshot's `HEAD`: the work's start.
    pub base: Written,
    /// The work's last commit.
    pub head: Written,
}

/// The tasks file read: its name as given (for messages) and its tasks.
pub struct TasksFile {
    pub name: String,
    pub tasks: Vec<TaskSpec>,
}

impl TasksFile {
    /// `<file>:<line>: task "<label>": <message>`.
    pub fn error_at(&self, line: usize, label: &str, message: &str) -> String {
        format!("{}:{line}: task {label:?}: {message}", self.name)
    }
}

/// Reads and checks the tasks file at `path`: its shape (a missing key, a
/// wrong type, an unknown key), a label given once, at least one target,
/// non-empty revisions. Whether each revision is a commit is the caller's.
pub fn load(path: &Path) -> Result<TasksFile, String> {
    let name = path.display().to_string();
    let text = fs::read_to_string(path)
        .map_err(|error| format!("{name}:1: cannot read the tasks file: {error}"))?;
    let at = |offset: Option<usize>, message: &str| {
        let line = offset.map_or(1, |offset| line_of(&text, offset));
        format!("{name}:{line}: {message}")
    };
    let raw: RawFile = toml::from_str(&text)
        .map_err(|error| at(error.span().map(|span| span.start), error.message().trim()))?;
    let mut labels: BTreeSet<String> = BTreeSet::new();
    let mut tasks = Vec::with_capacity(raw.task.len());
    for task in raw.task {
        let label = task.label.get_ref().trim().to_owned();
        if label.is_empty() {
            return Err(at(Some(task.label.span().start), "`label` is empty"));
        }
        if !labels.insert(label.clone()) {
            return Err(at(
                Some(task.label.span().start),
                &format!("`label` {label:?} is given to another task too"),
            ));
        }
        if task
            .targets
            .get_ref()
            .iter()
            .all(|target| target.trim().is_empty())
        {
            return Err(at(
                Some(task.targets.span().start),
                &format!("task {label:?}: `targets` names no node"),
            ));
        }
        let revision = |value: &Spanned<String>, key: &str| -> Result<Written, String> {
            let written = value.get_ref().trim();
            if written.is_empty() {
                return Err(at(
                    Some(value.span().start),
                    &format!("task {label:?}: `{key}` is empty"),
                ));
            }
            Ok(Written {
                text: written.to_owned(),
                line: line_of(&text, value.span().start),
            })
        };
        let base = revision(&task.base, "base")?;
        let head = revision(&task.head, "head")?;
        tasks.push(TaskSpec {
            label,
            targets: trimmed(task.targets.into_inner()),
            affected: trimmed(task.affected),
            disciplines: trimmed(task.disciplines),
            base,
            head,
        });
    }
    Ok(TasksFile { name, tasks })
}

/// The non-empty entries, trimmed, in the order given.
fn trimmed(values: Vec<String>) -> Vec<String> {
    values
        .into_iter()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .collect()
}

/// The 1-based line of byte `offset` in `text`.
fn line_of(text: &str, offset: usize) -> usize {
    let end = offset.min(text.len());
    text.as_bytes()[..end]
        .iter()
        .filter(|&&byte| byte == b'\n')
        .count()
        + 1
}
