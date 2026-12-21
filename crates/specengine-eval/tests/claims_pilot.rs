//! docs/features/claims-recall.md "Acceptance criteria" CR3 (code-claims
//! S4, RM-0154): `specengine-eval claims` on a pilot, manual, the owner's
//! run, never CI (`#[ignore]`). The child gets only `PATH`, an empty scratch
//! `HOME` (also its working directory, kept empty) and the label's
//! variables: `SPECENGINE_PILOT_<A|B>`, `SPECENGINE_CODE_ROOTS_<A|B>`
//! (comma-separated), `SPECENGINE_CLAIMS_TASKS_<A|B>` when set (the tasks
//! file, outside the corpus; unset, the run measures synthetic tasks only,
//! unless the corpus root holds a `tasks.toml`) and `SPECENGINE_SCHEME_<A|B>`
//! when set (else the corpus root's `specengine.toml`, which must exist). The run is proven
//! read-only as `tests/pilot/mod.rs` proves it: `git --no-optional-locks
//! status` and the (path, kind, size, mtime) listing of the whole corpus
//! (its `.git` and any build output included, so a checkout, a worktree, a
//! patch or a build in the corpus all show) are equal before and after.
//! stdout is checked counts only (every leaf an unsigned integer, no label,
//! target or affected ID of the tasks file, no corpus path or root) and
//! printed, counts only. Nothing here names a pilot; its paths come only
//! from the variables:
//!
//! ```text
//! cargo nextest run -p specengine-eval --test claims_pilot --no-run
//! SPECENGINE_PILOT_A=… SPECENGINE_CODE_ROOTS_A=dir,dir SPECENGINE_CLAIMS_TASKS_A=… \
//!   perl -e 'alarm 4000; exec @ARGV' cargo nextest run -p specengine-eval \
//!   --test claims_pilot cr3_pilot_a --run-ignored only --no-capture
//! ```
//!
//! (B alike.) It fails, never skips, naming an unset variable or a scheme
//! without `[paths]`. The run's `--timeout` is [`PILOT_TIMEOUT`] seconds
//! (the clone and two worktrees per task cost minutes on a large corpus:
//! docs/features/claims-recall.md "Risks"); a `"timeout"` result fails.
//! A concurrent build or editor in the corpus also moves the listing: run
//! it on a quiet corpus.
//!
//! The unignored test runs the same helper on a pilot-shaped scratch copy
//! of `fixtures/code-claims` (no `specengine.toml` in it; the scheme outside
//! without `[code]`, the roots from the variable; the tasks file outside,
//! by full commit hashes): the result is `expected-recall.json`, as fixture
//! mode prints it, so every variable is load-bearing.

#![cfg(unix)]

mod claims_common;
mod pilot;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use claims_common::*;
use serde_json::Value;

/// The `--timeout` of a pilot run, in seconds.
const PILOT_TIMEOUT: &str = "3600";

/// The variables of one pilot label.
struct Variables {
    corpus: &'static str,
    scheme: &'static str,
    roots: &'static str,
    tasks: &'static str,
}

fn variables(label: &str) -> Variables {
    match label {
        "pilot-a" => Variables {
            corpus: "SPECENGINE_PILOT_A",
            scheme: "SPECENGINE_SCHEME_A",
            roots: "SPECENGINE_CODE_ROOTS_A",
            tasks: "SPECENGINE_CLAIMS_TASKS_A",
        },
        "pilot-b" => Variables {
            corpus: "SPECENGINE_PILOT_B",
            scheme: "SPECENGINE_SCHEME_B",
            roots: "SPECENGINE_CODE_ROOTS_B",
            tasks: "SPECENGINE_CLAIMS_TASKS_B",
        },
        other => panic!("{other:?} is not a pilot label (pilot-a, pilot-b)"),
    }
}

/// One CR3 run's inputs. `scheme` is passed on only when `pass_scheme`.
struct Inputs {
    corpus: PathBuf,
    scheme: PathBuf,
    pass_scheme: bool,
    roots: String,
    tasks: Option<PathBuf>,
}

/// The labels, target IDs and affected IDs of a tasks file: what stdout
/// must never carry.
fn task_names(tasks: &Path) -> (BTreeSet<String>, BTreeSet<String>) {
    let text = fs::read_to_string(tasks)
        .unwrap_or_else(|error| panic!("the tasks file is unreadable: {error}"));
    let table: toml::Table = text
        .parse()
        .unwrap_or_else(|error| panic!("the tasks file is not TOML: {error}"));
    let (mut labels, mut ids) = (BTreeSet::new(), BTreeSet::new());
    for task in table
        .get("task")
        .and_then(toml::Value::as_array)
        .expect("the tasks file holds [[task]] tables")
    {
        if let Some(label) = task.get("label").and_then(toml::Value::as_str) {
            labels.insert(label.to_owned());
        }
        for key in ["targets", "affected"] {
            for id in task
                .get(key)
                .and_then(toml::Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or_default()
            {
                if let Some(id) = id.as_str() {
                    ids.insert(id.to_owned());
                }
            }
        }
    }
    (labels, ids)
}

/// The entries the two proofs differ in, at most 20 of each side.
fn proof_difference(before: &pilot::Proof, after: &pilot::Proof) -> String {
    let gone: Vec<_> = before.entries.difference(&after.entries).take(20).collect();
    let new: Vec<_> = after.entries.difference(&before.entries).take(20).collect();
    format!(
        "status changed: {}\nonly before: {gone:?}\nonly after: {new:?}",
        before.status != after.status
    )
}

/// `specengine-eval claims --label <label> --out <scratch>/out --timeout
/// <timeout>` with only `PATH`, the empty `HOME` and the label's variables;
/// exit 0, the proof equal, `HOME` still empty, stdout counts only, the
/// detail under `--out`. Returns the envelope.
fn run(label: &str, inputs: &Inputs, timeout: &str) -> Value {
    let variables = variables(label);
    let scratch = Scratch::new(&format!("cr3-{label}"));
    assert!(
        !scratch.0.starts_with(&inputs.corpus) && !inputs.corpus.starts_with(&scratch.0),
        "{label}: the scratch directory and the corpus must not nest"
    );
    if let Some(tasks) = &inputs.tasks {
        assert!(
            !tasks.starts_with(&inputs.corpus),
            "{label}: {} must name a tasks file outside the corpus",
            variables.tasks
        );
    }
    let scheme_roots = pilot::scheme_roots(&inputs.scheme, variables.scheme);
    let (labels, ids) = inputs.tasks.as_deref().map(task_names).unwrap_or_default();

    let home = scratch.empty_dir("home");
    let out = scratch.join("out");
    let whole = [".".to_owned()];
    let before = pilot::proof(&inputs.corpus, &whole);
    let mut command = Command::new(BIN);
    command.env_clear();
    if let Some(path) = std::env::var_os("PATH") {
        command.env("PATH", path);
    }
    command
        .current_dir(&home)
        .env("HOME", &home)
        .env(variables.corpus, &inputs.corpus)
        .env(variables.roots, &inputs.roots);
    if let Some(tasks) = &inputs.tasks {
        command.env(variables.tasks, tasks);
    }
    if inputs.pass_scheme {
        command.env(variables.scheme, &inputs.scheme);
    }
    let output = command
        .args([
            "claims",
            "--label",
            label,
            "--out",
            out.to_str().expect("a UTF-8 scratch path"),
            "--timeout",
            timeout,
        ])
        .output()
        .expect("specengine-eval runs");
    let after = pilot::proof(&inputs.corpus, &whole);

    let envelope = envelope(&output, &format!("claims --label {label}"));
    assert!(
        before == after,
        "claims --label {label}: the read-only proof changed (git status or an entry under the \
         corpus)\n{}",
        proof_difference(&before, &after)
    );
    assert!(
        is_empty(&home),
        "claims --label {label}: the child wrote under HOME: {:?}",
        names_in(&home)
    );
    assert_eq!(envelope["measurement"], "claims");
    assert_eq!(envelope["label"], label);
    assert_ne!(
        envelope["result"],
        Value::from("timeout"),
        "claims --label {label}: timed out after {timeout} s"
    );

    let stdout = String::from_utf8(output.stdout.clone()).expect("UTF-8 stdout");
    let mut needles: Vec<String> = ids.into_iter().collect();
    needles.extend(labels.iter().map(|label| format!("\"{label}\"")));
    needles.push(inputs.corpus.to_string_lossy().into_owned());
    needles.push(scratch.0.to_string_lossy().into_owned());
    for root in scheme_roots
        .iter()
        .map(String::as_str)
        .chain(inputs.roots.split(','))
        .map(str::trim)
        .filter(|root| !root.is_empty() && *root != ".")
    {
        needles.push(format!("{}/", root.trim_end_matches('/')));
    }
    assert_absent(&stdout, &needles, &format!("claims --label {label}"));
    assert_counts_only(&envelope["result"], "result");

    let detail = out.join("claims").join(label);
    for file in ["tasks.json", "synthetic.json"] {
        assert!(
            detail.join(file).is_file(),
            "{label}: no {file} under --out/claims/{label}"
        );
    }
    println!(
        "[{label}] {}",
        serde_json::to_string(&envelope["result"]).expect("the result prints")
    );
    envelope
}

fn pilot_inputs(label: &str) -> Inputs {
    let variables = variables(label);
    let corpus = pilot::required(variables.corpus, "the pilot's worktree");
    let corpus =
        fs::canonicalize(&corpus).unwrap_or_else(|error| panic!("{}: {error}", variables.corpus));
    let roots = std::env::var(variables.roots)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| {
            panic!(
                "set {} to the pilot's code roots, comma-separated",
                variables.roots
            )
        });
    let tasks = pilot::optional(variables.tasks).map(|tasks| {
        fs::canonicalize(&tasks).unwrap_or_else(|error| panic!("{}: {error}", variables.tasks))
    });
    let (scheme, pass_scheme) = match pilot::optional(variables.scheme) {
        Some(scheme) => (scheme, true),
        None => {
            let own = corpus.join("specengine.toml");
            assert!(
                own.is_file(),
                "set {} to the pilot's scheme with [paths] (the corpus root holds no \
                 specengine.toml)",
                variables.scheme
            );
            (own, false)
        }
    };
    Inputs {
        corpus,
        scheme,
        pass_scheme,
        roots,
        tasks,
    }
}

#[test]
#[ignore = "manual pilot run: SPECENGINE_PILOT_A, SPECENGINE_CODE_ROOTS_A (SPECENGINE_CLAIMS_TASKS_A, SPECENGINE_SCHEME_A or the corpus's specengine.toml)"]
fn cr3_pilot_a_claims_run_is_read_only() {
    run("pilot-a", &pilot_inputs("pilot-a"), PILOT_TIMEOUT);
}

#[test]
#[ignore = "manual pilot run: SPECENGINE_PILOT_B, SPECENGINE_CODE_ROOTS_B (SPECENGINE_CLAIMS_TASKS_B, SPECENGINE_SCHEME_B or the corpus's specengine.toml)"]
fn cr3_pilot_b_claims_run_is_read_only() {
    run("pilot-b", &pilot_inputs("pilot-b"), PILOT_TIMEOUT);
}

// ------------------------------------------------- the helper's own proof

/// CR3's helper on a pilot-shaped copy of `fixtures/code-claims`: the
/// corpus a git repository at `head` holding no `specengine.toml`, its
/// scheme a copy outside it without `[code]` (the roots from
/// `SPECENGINE_CODE_ROOTS_A`), its tasks file outside it naming the
/// fixture's one task by full commit hashes (from
/// `SPECENGINE_CLAIMS_TASKS_A`). The run is read-only, its `HOME` stays
/// empty, and its `result` is `expected-recall.json`: the variables, not
/// the fixture, gave the corpus, the scheme, the roots and the task.
#[test]
fn the_pilot_run_works_on_a_pilot_shaped_copy() {
    let scratch = Scratch::new("cr3-copy");
    let corpus = build_corpus(&scratch.join("corpus"), false);
    assert!(
        !corpus.root.join("specengine.toml").exists(),
        "the copy carries no scheme of its own"
    );
    let scheme = scratch.join("scheme.toml");
    fs::write(&scheme, scheme_without_code()).expect("the scheme copy");
    let tasks = scratch.join("tasks.toml");
    fs::write(
        &tasks,
        format!(
            "[[task]]\nlabel = \"{FIXTURE_LABEL}\"\ntargets = [\"LAW-T\"]\nbase = \"{}\"\nhead = \"{}\"\n",
            corpus.base, corpus.head
        ),
    )
    .expect("the tasks file");
    let inputs = Inputs {
        corpus: corpus.root.clone(),
        scheme,
        pass_scheme: true,
        roots: FIXTURE_CODE_ROOTS.to_owned(),
        tasks: Some(tasks),
    };
    let envelope = run("pilot-a", &inputs, "600");
    assert_expected_recall(&envelope["result"], "the pilot-shaped copy");
}
