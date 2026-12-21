//! docs/features/claims-recall.md "Acceptance criteria" CR1 and CR2
//! (code-claims S4, RM-0154) through the real `specengine-eval claims`
//! binary on `fixtures/code-claims`, and the tasks file's refusals of its
//! "Data" and "Rules and edge cases" on scratch git copies of it.
//!
//! **What the fixture run must print**, `fixtures/code-claims/expected-recall.json`,
//! derived by hand from the spec and the canon (`docs/canon/code-claims.md`
//! "The layer", `docs/canon/spec-cli-bundle.md` "Layers"), never copied
//! from a run. At `head` (the overlay: the body of `h` changed, the first
//! paragraph of `LAW-N` about 2 600 estimated tokens) eight nodes hold an
//! anchored `implements` or `configures` binding: the synthetic targets of
//! [`SYNTHETIC`]. A target's co-claims are the nodes the `implements`,
//! `configures` and `assumes` markers of its bound files resolve to, never
//! the target or a node within it, uncapped, layer 2-10 candidates
//! included; `verifies` markers and unresolved IDs are none. `before` is the
//! co-claims the target's bundle names in layers 1-10 or its tail (`LAW-N`
//! for `LAW-T`, in layer 7 at 10 000 and a tail entry at 2 000; `LAW-T` for
//! `LAW-T-SUB` as its ancestor and for `LAW-N` in layer 7), `after` every
//! co-claim (layer 11 and the claims line name the rest): expected 31
//! (same item 19, same file 12), before 3 (all same item), after 31, at
//! both budgets. The real task (`LAW-T`, `base` to `head`) changes `h`
//! alone: one claim, `LAW-V`, on an item of `src/ledger.rs`, a file binding
//! no target (scope elsewhere); `LAW-U` on the unchanged `k` is file-level;
//! the base bundle of `LAW-T` names `LAW-V` nowhere (it only counts its
//! `verifies`), so before 0, after 0, outside 1, no pointer, no mention.
//! The one task is measured (`tasks.unmeasured` 0) and its RT2 check
//! agrees: `check` compared 1, agreeing 1, not compared 0, missing 0,
//! extra 0, its list not cut (cut 0, agreeing cut 0) and its counts equal
//! (counts differ 0); no bundle is refused and no claim is reached only through
//! the claims line's pointer (`refused`, `pointer_only` 0 everywhere).
//! Distributions at head: co-claims per synthetic target `[1, 1, 4, 5, 5,
//! 5, 5, 5]`, mentions per item holding one `[1, 1]` (`f`, `g`), mentions
//! per code file holding one `[2]` (`src/counter.rs`), by nearest rank.
//!
//! [`cr1_the_figures_are_what_the_bundles_name`] checks that derivation
//! against the CLI library's own bundles (the accepted `bundle-claims`) on
//! a copy at `head` and at `base`, so the expected file cannot drift from
//! what the spec defines `before` and `after` by. The named mutation of
//! CR1 (tail names counted as not named) loses `LAW-N` at 2 000 and turns
//! [`cr1_the_fixture_run_prints_expected_recall_twice`] red.
//!
//! Nothing here names a pilot; every run writes only under a scratch `--out`.

mod claims_common;

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::path::Path;

use claims_common::*;
use serde_json::Value;
use specengine_cli::{Bundle, BundleOutcome, BundleRequest, ClaimScope, Env, GitEnv, Globals};
use specengine_core::check::BundleLayer;

/// One synthetic target at `head`: its same-item and same-file co-claims
/// and the co-claims its bundle names in layers 1-10 or the tail, at both
/// budgets (the module comment).
struct Synthetic {
    target: &'static str,
    same_item: &'static [&'static str],
    same_file: &'static [&'static str],
    named: &'static [&'static str],
}

/// The synthetic targets by ID. `f` (src/counter.rs) carries the markers
/// of `LAW-T`, `LAW-Y`, `LAW-Z`, `LAW-T-SUB`, `LAW-N` (and `LAW-GONE`,
/// `PR-0007`, `verifies LAW-V`: none a co-claim), `g` `LAW-W`; `h`
/// (src/ledger.rs) `LAW-V`, `k` `LAW-U`; `verifies` binds no file.
const SYNTHETIC: [Synthetic; 8] = [
    Synthetic {
        target: "LAW-N",
        same_item: &["LAW-T", "LAW-T-SUB", "LAW-Y", "LAW-Z"],
        same_file: &["LAW-W"],
        named: &["LAW-T"],
    },
    Synthetic {
        target: "LAW-T",
        same_item: &["LAW-N", "LAW-Y", "LAW-Z"],
        same_file: &["LAW-W"],
        named: &["LAW-N"],
    },
    Synthetic {
        target: "LAW-T-SUB",
        same_item: &["LAW-N", "LAW-T", "LAW-Y", "LAW-Z"],
        same_file: &["LAW-W"],
        named: &["LAW-T"],
    },
    Synthetic {
        target: "LAW-U",
        same_item: &[],
        same_file: &["LAW-V"],
        named: &[],
    },
    Synthetic {
        target: "LAW-V",
        same_item: &[],
        same_file: &["LAW-U"],
        named: &[],
    },
    Synthetic {
        target: "LAW-W",
        same_item: &[],
        same_file: &["LAW-N", "LAW-T", "LAW-T-SUB", "LAW-Y", "LAW-Z"],
        named: &[],
    },
    Synthetic {
        target: "LAW-Y",
        same_item: &["LAW-N", "LAW-T", "LAW-T-SUB", "LAW-Z"],
        same_file: &["LAW-W"],
        named: &[],
    },
    Synthetic {
        target: "LAW-Z",
        same_item: &["LAW-N", "LAW-T", "LAW-T-SUB", "LAW-Y"],
        same_file: &["LAW-W"],
        named: &[],
    },
];

/// What stdout must never carry on the fixture (CR2): its IDs, paths, the
/// task's label, the titles, the file names.
const NAMES: [&str; 20] = [
    "LAW-",
    "PR-0007",
    "src/",
    "docs/",
    "tests/",
    ".rs",
    ".md",
    FIXTURE_LABEL,
    "ledger",
    "counter",
    "norms",
    "laws",
    "Tally",
    "Vale",
    "Yield",
    "Zone",
    "Ward",
    "Norm",
    "Second mark",
    "overlay",
];

fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// `specengine-eval claims --out <out>` in fixture mode.
fn fixture_run(out: &Path) -> std::process::Output {
    eval_command()
        .args([
            "claims",
            "--out",
            out.to_str().expect("a UTF-8 scratch path"),
        ])
        .output()
        .expect("specengine-eval runs")
}

/// `specengine-eval claims --pilot <corpus> --tasks <tasks> --out <out>`.
fn pilot_run(corpus: &Path, tasks: &Path, out: &Path) -> std::process::Output {
    eval_command()
        .args([
            "claims",
            "--pilot",
            corpus.to_str().expect("UTF-8"),
            "--tasks",
            tasks.to_str().expect("UTF-8"),
            "--out",
            out.to_str().expect("UTF-8"),
        ])
        .output()
        .expect("specengine-eval runs")
}

// ------------------------------------------------- the CLI library, own Env

/// `spec bundle <target> --budget <budget>` through the CLI library on
/// `tree`, with a scratch `HOME` of the test's own.
fn library_bundle(tree: &Path, home: &Path, target: &str, budget: u32) -> Bundle {
    fs::create_dir_all(home).expect("the library's home");
    let env = Env {
        cwd: tree.to_path_buf(),
        home: Some(OsString::from(home.as_os_str())),
        xdg_data_home: None,
    };
    let globals = Globals {
        root: Some(tree.to_path_buf()),
        config: None,
    };
    let request = BundleRequest {
        references: vec![target.to_owned()],
        budget: Some(i64::from(budget)),
        git: GitEnv::new(tree, [("HOME", home.as_os_str())]),
        disciplines: Vec::new(),
    };
    match specengine_cli::bundle(&env, &globals, &request) {
        Ok(BundleOutcome {
            bundle: Some(bundle),
            ..
        }) => bundle,
        Ok(outcome) => panic!(
            "spec bundle {target} --budget {budget}: no bundle: {:?}",
            outcome.reason
        ),
        Err(error) => panic!("spec bundle {target} --budget {budget}: {}", error.message),
    }
}

/// The names a bundle gives in layers 1-10 and its tail (the also line's
/// entry, layer 11's, left out).
fn named_before(bundle: &Bundle) -> BTreeSet<String> {
    let mut named: BTreeSet<String> = bundle
        .layers
        .iter()
        .filter(|(layer, _)| *layer != BundleLayer::Claims)
        .flat_map(|(_, items)| items.iter().map(|item| item.name.clone()))
        .collect();
    named.extend(
        bundle
            .tail
            .iter()
            .filter(|entry| entry.layer != BundleLayer::Claims)
            .map(|entry| entry.name.clone()),
    );
    named
}

fn layer_names(bundle: &Bundle, layer: BundleLayer) -> BTreeSet<String> {
    bundle
        .layers
        .iter()
        .filter(|(at, _)| *at == layer)
        .flat_map(|(_, items)| items.iter().map(|item| item.name.clone()))
        .collect()
}

fn tail_names(bundle: &Bundle) -> BTreeSet<String> {
    bundle.tail.iter().map(|entry| entry.name.clone()).collect()
}

/// Layer 11's items: name, scope and claim file.
fn claim_items(bundle: &Bundle) -> Vec<(String, ClaimScope, String)> {
    bundle
        .layers
        .iter()
        .filter(|(layer, _)| *layer == BundleLayer::Claims)
        .flat_map(|(_, items)| items)
        .map(|item| {
            let claim = item
                .claim
                .as_ref()
                .unwrap_or_else(|| panic!("layer 11's {} has its claim", item.name));
            (item.name.clone(), claim.scope, claim.file.clone())
        })
        .collect()
}

// --------------------------------------------------------------- CR1

/// CR1: in fixture mode stdout's `result` equals
/// `fixtures/code-claims/expected-recall.json`, byte-identical across two
/// runs (stdout with `wall_ms` masked: the envelope's one timing); the
/// second run's child holds only `PATH` and an empty `HOME`, which stays
/// empty, so the result depends on no git identity, global config or
/// `HOME`; the fixture's bytes and `git status -- fixtures/` are the same
/// after; each run's detail is under its `--out`. Named mutation: count
/// tail names as not named, `budgets/2000/synthetic/before` 2, red.
#[test]
fn cr1_the_fixture_run_prints_expected_recall_twice() {
    let scratch = Scratch::new("cr1");
    let root = repository_root();
    let status_before = git(
        &root,
        &[
            "--no-optional-locks",
            "status",
            "--porcelain",
            "--untracked-files=all",
            "--",
            "fixtures/",
        ],
    );
    let fixture_before = snapshot(&fixture_dir());

    let first_out = scratch.join("first");
    let first = fixture_run(&first_out);
    let home = scratch.empty_dir("home");
    let second_out = scratch.join("second");
    let second = hermetic_command(&home)
        .args(["claims", "--out", second_out.to_str().expect("UTF-8")])
        .output()
        .expect("specengine-eval runs");

    let one = envelope(&first, "the first run");
    let two = envelope(&second, "the second run (PATH and an empty HOME only)");
    for (printed, context) in [(&one, "first"), (&two, "second")] {
        assert_eq!(printed["measurement"], "claims", "{context}");
        assert_eq!(printed["label"], "fixtures", "{context}");
        assert_expected_recall(&printed["result"], context);
    }
    assert_eq!(
        masked_wall_ms(&first.stdout),
        masked_wall_ms(&second.stdout),
        "two runs of one state print one stdout (wall_ms aside)"
    );
    assert!(
        is_empty(&home),
        "the child wrote under its HOME: {:?}",
        names_in(&home)
    );
    for out in [&first_out, &second_out] {
        let detail = out.join("claims").join("fixtures");
        for file in ["tasks.json", "synthetic.json"] {
            assert!(
                detail.join(file).is_file(),
                "no {file} under {}",
                detail.display()
            );
        }
    }

    assert!(
        snapshot(&fixture_dir()) == fixture_before,
        "the run changed fixtures/code-claims"
    );
    assert_eq!(
        git(
            &root,
            &[
                "--no-optional-locks",
                "status",
                "--porcelain",
                "--untracked-files=all",
                "--",
                "fixtures/"
            ]
        ),
        status_before,
        "git status -- fixtures/ moved during the runs"
    );
}

/// Byte-for-byte snapshot of a directory tree, by relative path.
fn snapshot(dir: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, out: &mut std::collections::BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(dir).expect("readable") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                let bytes = fs::read(&path).expect("readable file");
                let relative = path.strip_prefix(root).expect("under the root");
                out.insert(relative.to_string_lossy().into_owned(), bytes);
            }
        }
    }
    let mut out = std::collections::BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

/// CR1's derivation against the CLI library's own bundles on a scratch copy
/// (no eval involved): at `head`, for each synthetic target and budget, the
/// co-claims named in layers 1-10 or the tail are the table's `named`,
/// layer 11 holds only co-claims and in the table's scope, and named, layer
/// 11 and the claims line together are every co-claim (`after` =
/// `expected`); the sums are `expected-recall.json`'s synthetic figures and
/// the table's sizes its `claims_per_target`. The mutation's teeth: at
/// `head` `LAW-T`'s bundle names `LAW-N` only in the tail at 2 000 and in
/// layer 7 at 10 000. At `base` (the real task): `LAW-T`'s bundle names
/// `LAW-V` nowhere and counts it as its one `verifies`; its claims all sit
/// in src/counter.rs (the bound file), while the overlay changes only the
/// body of `h` in src/ledger.rs.
#[test]
fn cr1_the_figures_are_what_the_bundles_name() {
    let scratch = Scratch::new("cr1-bundles");
    let corpus = build_corpus(&scratch.join("corpus"), true);
    let home = scratch.join("library-home");
    let expected = expected_recall();

    for budget in BUDGETS {
        let (mut total, mut before) = (0, 0);
        let (mut item_total, mut item_before, mut file_total, mut file_before) = (0, 0, 0, 0);
        for row in &SYNTHETIC {
            let context = format!("{} at {budget}", row.target);
            let bundle = library_bundle(&corpus.root, &home, row.target, budget);
            let same_item = set(row.same_item);
            let same_file = set(row.same_file);
            let co: BTreeSet<String> = same_item.union(&same_file).cloned().collect();
            let named: BTreeSet<String> =
                named_before(&bundle).intersection(&co).cloned().collect();
            assert_eq!(
                named,
                set(row.named),
                "{context}: the co-claims named in layers 1-10 or the tail"
            );
            let claims = claim_items(&bundle);
            for (name, scope, _) in &claims {
                let want = if same_item.contains(name) {
                    ClaimScope::SameItem
                } else if same_file.contains(name) {
                    ClaimScope::SameFile
                } else {
                    panic!("{context}: layer 11 names {name}, no co-claim of the table");
                };
                assert_eq!(*scope, want, "{context}: the scope of {name}");
            }
            let summary = bundle
                .claims
                .as_ref()
                .unwrap_or_else(|| panic!("{context}: a code row was read"));
            assert_eq!(summary.more, 0, "{context}: no claim behind the pointer");
            let mut after = named.clone();
            after.extend(claims.iter().map(|(name, _, _)| name.clone()));
            after.extend(summary.unplaced.iter().cloned());
            assert_eq!(after, co, "{context}: after is every co-claim");

            total += co.len();
            before += named.len();
            item_total += same_item.len();
            item_before += named.intersection(&same_item).count();
            file_total += same_file.len();
            file_before += named.intersection(&same_file).count();
        }
        let synthetic = &expected["budgets"][budget.to_string()]["synthetic"];
        // Every bundle answered (`library_bundle` fails on a refusal) and
        // none left a claim behind the pointer: no refused, no pointer_only.
        let figures = serde_json::json!({
            "expected": total, "before": before, "after": total,
            "pointer_only": 0, "refused": 0,
            "by_scope": {
                "same_item": {
                    "expected": item_total, "before": item_before, "after": item_total,
                    "pointer_only": 0,
                },
                "same_file": {
                    "expected": file_total, "before": file_before, "after": file_total,
                    "pointer_only": 0,
                },
            },
        });
        assert_eq!(
            *synthetic,
            figures,
            "expected-recall.json budgets/{budget}/synthetic against the bundles:\n{}",
            diff(synthetic, &figures)
        );
    }
    assert_eq!(
        expected["tasks"]["synthetic"],
        SYNTHETIC.len(),
        "one synthetic task per target"
    );
    let sizes: Vec<usize> = SYNTHETIC
        .iter()
        .map(|row| row.same_item.len() + row.same_file.len())
        .collect();
    let per_target = &expected["distributions"]["claims_per_target"];
    assert_eq!(
        *per_target,
        serde_json::json!({
            "p50": nearest_rank(&sizes, 50),
            "p95": nearest_rank(&sizes, 95),
            "max": sizes.iter().max().copied().unwrap_or(0),
        }),
        "claims_per_target from the table's sizes {sizes:?}"
    );

    // The named mutation's teeth: LAW-N only as a tail entry at 2 000.
    let tight = library_bundle(&corpus.root, &home, "LAW-T", 2_000);
    assert!(
        tail_names(&tight).contains("LAW-N")
            && !layer_names(&tight, BundleLayer::Neighbours).contains("LAW-N"),
        "premise: at head and 2 000 LAW-T's bundle names LAW-N only in its tail; \
         neighbours {:?}, tail {:?}",
        layer_names(&tight, BundleLayer::Neighbours),
        tail_names(&tight)
    );
    let roomy = library_bundle(&corpus.root, &home, "LAW-T", 10_000);
    assert!(
        layer_names(&roomy, BundleLayer::Neighbours).contains("LAW-N"),
        "premise: at head and 10 000 LAW-T's bundle places LAW-N in layer 7"
    );

    // The real task at base.
    let base_tree = scratch.join("base-tree");
    git(
        &corpus.root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            base_tree.to_str().expect("UTF-8"),
            "base",
        ],
    );
    for budget in BUDGETS {
        let bundle = library_bundle(&base_tree, &home, "LAW-T", budget);
        let claims = claim_items(&bundle);
        let summary = bundle.claims.as_ref().expect("a code row was read at base");
        let mut named = named_before(&bundle);
        named.extend(claims.iter().map(|(name, _, _)| name.clone()));
        named.extend(summary.unplaced.iter().cloned());
        assert!(
            !named.contains("LAW-V"),
            "base, {budget}: LAW-T's bundle names LAW-V (before and after would be 1): {named:?}"
        );
        assert_eq!(
            summary.verifies, 1,
            "base, {budget}: LAW-V is counted as a verifies"
        );
        assert_eq!(summary.more, 0, "base, {budget}: no pointer");
        assert!(
            claims.iter().all(|(_, _, file)| file == "src/counter.rs"),
            "base, {budget}: LAW-T's bound file is src/counter.rs alone: {claims:?}"
        );
    }
    let base = fs::read_to_string(fixture_dir().join("src/ledger.rs")).expect("the base file");
    let head =
        fs::read_to_string(fixture_dir().join("overlay/src/ledger.rs")).expect("the overlay");
    let changed: Vec<(&str, &str)> = base
        .lines()
        .zip(head.lines())
        .filter(|(was, is)| was != is)
        .collect();
    assert_eq!(
        base.lines().count(),
        head.lines().count(),
        "premise: the overlay keeps src/ledger.rs's lines"
    );
    assert_eq!(
        changed,
        [("    1", "    2 - 1")],
        "premise: the overlay changes the body of h alone"
    );
    let real = &expected["budgets"]["2000"]["real"];
    assert_eq!(
        (
            &real["claims"],
            &real["file_level"],
            &real["before"],
            &real["after"],
            &real["outside"]
        ),
        (
            &Value::from(1),
            &Value::from(1),
            &Value::from(0),
            &Value::from(0),
            &Value::from(1)
        ),
        "the real figures this premise derives"
    );
}

// --------------------------------------------------------------- CR2

/// CR2: stdout holds counts only, no fixture ID (`LAW-`), path (`src/`,
/// `docs/`), label, title or file name and not the scratch path; every
/// `result` leaf is an unsigned integer. The names stay under `--out`:
/// `claims/fixtures/tasks.json` holds the label, the claim's ID and the
/// changed file, `synthetic.json` the targets' IDs. `anonymity.rs` is the
/// repository half of CR2 (run with the suite).
#[test]
fn cr2_stdout_holds_counts_only_and_the_names_stay_under_out() {
    let scratch = Scratch::new("cr2");
    let out = scratch.join("out");
    let output = fixture_run(&out);
    let envelope = envelope(&output, "the fixture run");
    let stdout = String::from_utf8(output.stdout.clone()).expect("UTF-8");
    let mut needles: Vec<String> = NAMES.iter().map(|name| (*name).to_owned()).collect();
    needles.push(scratch.0.to_string_lossy().into_owned());
    needles.push(repository_root().to_string_lossy().into_owned());
    assert_absent(&stdout, &needles, "the fixture run");
    assert_counts_only(&envelope["result"], "result");

    let detail = out.join("claims").join("fixtures");
    let tasks = fs::read_to_string(detail.join("tasks.json")).expect("tasks.json under --out");
    let _: Value = serde_json::from_str(&tasks).expect("tasks.json is JSON");
    for name in [FIXTURE_LABEL, "LAW-V", "src/ledger.rs"] {
        assert!(tasks.contains(name), "tasks.json holds {name}:\n{tasks}");
    }
    let synthetic =
        fs::read_to_string(detail.join("synthetic.json")).expect("synthetic.json under --out");
    let _: Value = serde_json::from_str(&synthetic).expect("synthetic.json is JSON");
    for row in &SYNTHETIC {
        assert!(
            synthetic.contains(row.target),
            "synthetic.json holds {}",
            row.target
        );
    }
}

// --------------------------------------------- the tasks file's refusals

/// A tasks file of one task.
fn task_text(label: &str, base: &str, head: &str) -> String {
    format!(
        "[[task]]\nlabel = \"{label}\"\ntargets = [\"LAW-T\"]\nbase = \"{base}\"\nhead = \"{head}\"\n"
    )
}

/// docs/features/claims-recall.md "Data": a missing key, a wrong type, an
/// unknown key, a `base` or `head` not a commit, a TOML syntax error: exit
/// 2 with `<file>:<line>: ` on stderr, nothing on stdout, `--out` not
/// created. Each bad task is the second of its file (lines 7 on), so the
/// line is the bad key's own (a missing key: its task's `[[task]]` header),
/// never a default 1. A not-commit given as a full hash absent from the
/// corpus is also "gone from the corpus" ("Rules and edge cases"): its
/// refusal names the task's label too. The positive control first: the
/// same copy, the fixture's one task by full hashes, prints
/// `expected-recall.json` with label `pilot`, the corpus's status and bytes
/// unchanged.
#[test]
fn tasks_file_refusals_name_the_file_and_line_and_write_nothing() {
    let scratch = Scratch::new("refusals");
    let corpus = build_corpus(&scratch.join("corpus"), true);
    let corpus_before = snapshot(&corpus.root);

    let good = scratch.join("good.toml");
    fs::write(&good, task_text(FIXTURE_LABEL, &corpus.base, &corpus.head)).expect("a tasks file");
    let out = scratch.join("out-good");
    let output = pilot_run(&corpus.root, &good, &out);
    let printed = envelope(&output, "the valid tasks file");
    assert_eq!(printed["label"], "pilot");
    assert_expected_recall(
        &printed["result"],
        "--pilot on a copy at the fixture's state",
    );
    assert!(
        out.join("claims")
            .join("pilot")
            .join("tasks.json")
            .is_file()
    );
    assert!(
        snapshot(&corpus.root) == corpus_before,
        "the run changed the corpus (its files or .git)"
    );

    let tree = git(&corpus.root, &["rev-parse", "head^{tree}"]);
    let blob = git(&corpus.root, &["rev-parse", "head:src/ledger.rs"]);
    let gone = "e".repeat(40);
    let first = task_text(FIXTURE_LABEL, &corpus.base, &corpus.head);
    let (base, head) = (&corpus.base, &corpus.head);
    // (case, the second task from line 7, the line named, whether the label must be named)
    let cases: [(&str, String, usize, bool); 11] = [
        (
            "a missing targets",
            format!("[[task]]\nlabel = \"second-task\"\nbase = \"{base}\"\nhead = \"{head}\"\n"),
            7,
            false,
        ),
        (
            "a missing head",
            format!(
                "[[task]]\nlabel = \"second-task\"\ntargets = [\"LAW-T\"]\nbase = \"{base}\"\n"
            ),
            7,
            false,
        ),
        (
            "targets of the wrong type",
            format!(
                "[[task]]\nlabel = \"second-task\"\ntargets = \"LAW-T\"\nbase = \"{base}\"\nhead = \"{head}\"\n"
            ),
            9,
            false,
        ),
        (
            "affected of the wrong type",
            format!(
                "[[task]]\nlabel = \"second-task\"\ntargets = [\"LAW-T\"]\naffected = \"LAW-V\"\nbase = \"{base}\"\nhead = \"{head}\"\n"
            ),
            10,
            false,
        ),
        (
            "a label of the wrong type",
            format!(
                "[[task]]\nlabel = 7\ntargets = [\"LAW-T\"]\nbase = \"{base}\"\nhead = \"{head}\"\n"
            ),
            8,
            false,
        ),
        (
            "an unknown key",
            format!(
                "[[task]]\nlabel = \"second-task\"\ntargets = [\"LAW-T\"]\nbudget = 2000\nbase = \"{base}\"\nhead = \"{head}\"\n"
            ),
            10,
            false,
        ),
        (
            "a TOML syntax error",
            format!(
                "[[task]]\nlabel = \"second-task\"\ntargets = [\"LAW-T\"]\nbase = \"{base}\"\nhead = head\n"
            ),
            11,
            false,
        ),
        (
            "a base that is a tree",
            format!(
                "[[task]]\nlabel = \"second-task\"\ntargets = [\"LAW-T\"]\nbase = \"{tree}\"\nhead = \"{head}\"\n"
            ),
            10,
            false,
        ),
        (
            "a head that is a blob",
            format!(
                "[[task]]\nlabel = \"second-task\"\ntargets = [\"LAW-T\"]\nbase = \"{base}\"\nhead = \"{blob}\"\n"
            ),
            11,
            false,
        ),
        (
            "a base gone from the corpus",
            format!(
                "[[task]]\nlabel = \"second-task\"\ntargets = [\"LAW-T\"]\nbase = \"{gone}\"\nhead = \"{head}\"\n"
            ),
            10,
            true,
        ),
        (
            "a head gone from the corpus",
            format!(
                "[[task]]\nlabel = \"second-task\"\ntargets = [\"LAW-T\"]\nbase = \"{base}\"\nhead = \"{gone}\"\n"
            ),
            11,
            true,
        ),
    ];
    for (index, (case, second, line, label)) in cases.iter().enumerate() {
        let tasks = scratch.join(&format!("tasks-{index}.toml"));
        let text = format!("{first}\n{second}");
        assert_eq!(
            text.lines().nth(6),
            Some("[[task]]"),
            "{case}: the second task starts on line 7"
        );
        fs::write(&tasks, text).expect("a tasks file");
        let out = scratch.join(&format!("out-{index}"));
        let output = pilot_run(&corpus.root, &tasks, &out);
        assert_refused(&output, &out, case);
        let at = format!("{}:{line}: ", tasks.display());
        assert!(
            stderr(&output).contains(&at),
            "{case}: no {at:?} on stderr:\n{}",
            stderr(&output)
        );
        if *label {
            assert!(
                stderr(&output).contains("second-task"),
                "{case}: the refusal names the task's label:\n{}",
                stderr(&output)
            );
        }
    }
    assert!(
        snapshot(&corpus.root) == corpus_before,
        "a refused run changed the corpus"
    );
}

/// The harness's contract, its exit codes:
/// `crates/specengine-eval/README.md` "CLI contract". `--out` under the
/// corpus is refused, exit 2, nothing written; the corpus's files and
/// `.git` unchanged.
#[test]
fn an_out_under_the_corpus_is_refused() {
    let scratch = Scratch::new("out-under");
    let corpus = build_corpus(&scratch.join("corpus"), true);
    let tasks = scratch.join("tasks.toml");
    fs::write(&tasks, task_text(FIXTURE_LABEL, &corpus.base, &corpus.head)).expect("a tasks file");
    let before = snapshot(&corpus.root);
    let out = corpus.root.join("scratch-out");
    let output = pilot_run(&corpus.root, &tasks, &out);
    assert_refused(&output, &out, "--out under the corpus");
    assert!(snapshot(&corpus.root) == before, "the corpus changed");
}

// ------------------------------------------- the real side, test-time tasks

/// A `real` block of a `result` budget: `[claims, file_level, before,
/// after, outside, pointer_only, mentions, refused]` and the three scopes'
/// `[claims, before, after]`.
fn real_block(
    claims: [u64; 8],
    same_item: [u64; 3],
    same_file: [u64; 3],
    elsewhere: [u64; 3],
) -> Value {
    let scope = |[claims, before, after]: [u64; 3]| serde_json::json!({"claims": claims, "before": before, "after": after});
    serde_json::json!({
        "claims": claims[0], "file_level": claims[1], "before": claims[2], "after": claims[3],
        "outside": claims[4], "pointer_only": claims[5], "mentions": claims[6],
        "refused": claims[7],
        "by_scope": {
            "same_item": scope(same_item),
            "same_file": scope(same_file),
            "elsewhere": scope(elsewhere),
        },
    })
}

/// `expected-recall.json` with both budgets' `real` replaced by `real`.
fn expected_with_real(real: &Value) -> Value {
    let mut expected = expected_recall();
    for budget in BUDGETS {
        expected["budgets"][budget.to_string()]["real"] = real.clone();
    }
    expected
}

/// The real side beyond the fixture's one task, on scratch copies by
/// `--pilot` and a test-written tasks file (the synthetic side and the
/// distributions stay the fixture's: the same markers and comments at
/// `head`); the rules: docs/features/claims-recall.md
/// "Description and interactions".
///
/// - **Every scope.** `head` also changes the bodies of `f` and `g`: the
///   claims on changed items are `f`'s `LAW-T`, `LAW-T-SUB`, `LAW-N`,
///   `LAW-Y`, `LAW-Z` (same item: the target and the node within it and
///   layer 7's `LAW-N` before; `LAW-Y`, `LAW-Z` from layer 11 after), `g`'s
///   `LAW-W` (same file, layer 11: after only), `h`'s `LAW-V` (elsewhere,
///   outside); `LAW-U` on the unchanged `k` file-level; the resolving IDs
///   in the changed items' comments, `LAW-M` and `LAW-M2`, two mentions.
///   claims 7, before 3, after 6, outside 1; the RT2 check agrees (the
///   base claims `LAW-Y`, `LAW-Z`, `LAW-W` are in context, not outside).
///   Mutations: leave layer 11 out of `after`, after 3, red; drop the base
///   claims from the recomputation's context, check missing 3, red.
/// - **Affected.** The fixture's edit with `affected = ["LAW-V"]`: after 1,
///   outside 0, before still 0 (the affected nodes are after's only).
#[test]
fn the_real_figures_follow_scope_and_affected() {
    let scratch = Scratch::new("real-side");

    let corpus = build_corpus(&scratch.join("wide"), true);
    let counter = corpus.root.join("src/counter.rs");
    let text = fs::read_to_string(&counter).expect("src/counter.rs");
    assert!(text.contains("pub fn f() {}\n") && text.contains("pub fn g() {}\n"));
    let edited = text
        .replace("pub fn f() {}\n", "pub fn f() { let _ = 1; }\n")
        .replace("pub fn g() {}\n", "pub fn g() { let _ = 2; }\n");
    fs::write(counter, edited).expect("the wider edit");
    git(&corpus.root, &["commit", "-q", "-a", "-m", "wider"]);
    let wide_head = git(&corpus.root, &["rev-parse", "HEAD"]);
    let tasks = scratch.join("wide.toml");
    fs::write(&tasks, task_text("wide-task", &corpus.base, &wide_head)).expect("a tasks file");
    let output = pilot_run(&corpus.root, &tasks, &scratch.join("out-wide"));
    let printed = envelope(&output, "every scope");
    let expected = expected_with_real(&real_block(
        [7, 1, 3, 6, 1, 0, 2, 0],
        [5, 3, 5],
        [1, 0, 1],
        [1, 0, 0],
    ));
    assert!(
        printed["result"] == expected,
        "every scope:\n{}",
        diff(&printed["result"], &expected)
    );

    let corpus = build_corpus(&scratch.join("affected"), true);
    let tasks = scratch.join("affected.toml");
    fs::write(
        &tasks,
        format!(
            "[[task]]\nlabel = \"affected-task\"\ntargets = [\"LAW-T\"]\naffected = [\"LAW-V\"]\n\
             disciplines = []\nbase = \"{}\"\nhead = \"{}\"\n",
            corpus.base, corpus.head
        ),
    )
    .expect("a tasks file");
    let output = pilot_run(&corpus.root, &tasks, &scratch.join("out-affected"));
    let printed = envelope(&output, "affected");
    let expected = expected_with_real(&real_block(
        [1, 1, 0, 1, 0, 0, 0, 0],
        [0, 0, 0],
        [0, 0, 0],
        [1, 0, 1],
    ));
    assert!(
        printed["result"] == expected,
        "affected:\n{}",
        diff(&printed["result"], &expected)
    );
}

// ------------------------------------------------ pilot-mode rules, iteration 2

/// The figures of a run with no real task: the fixture's synthetic side
/// and distributions, every real figure and check count 0.
fn expected_without_real_tasks() -> Value {
    let mut expected = expected_with_real(&real_block([0; 8], [0; 3], [0; 3], [0; 3]));
    expected["tasks"]["real"] = Value::from(0);
    expected["check"] = serde_json::json!({
        "compared": 0, "agreeing": 0, "not_compared": 0, "missing": 0, "extra": 0,
        "cut": 0, "agreeing_cut": 0, "counts_differ": 0,
    });
    expected
}

/// On a pilot the clone and worktrees never go inside the corpus's
/// repository, beside the corpus or around it: with the corpus a
/// subdirectory of its repository, `--out` beside it in the repository and
/// `--out` around the whole repository are refused, exit 2, nothing written
/// (`--out <out> and the corpus's repository <top> are nested; nothing
/// written`); `--out` outside both measures it, `expected-recall.json`
/// (the corpus's prefix in its repository read through). The repository's
/// bytes, `.git` included, are unchanged throughout.
#[test]
fn an_out_nested_with_the_corpus_repository_is_refused() {
    let scratch = Scratch::new("out-nested-top");
    let corpus = build_corpus_in(&scratch.join("wrap/repo"), "corpus", true);
    let top = corpus
        .root
        .parent()
        .expect("the repository top")
        .to_path_buf();
    let tasks = scratch.join("tasks.toml");
    fs::write(&tasks, task_text(FIXTURE_LABEL, &corpus.base, &corpus.head)).expect("a tasks file");
    let before = snapshot(&top);

    let beside = top.join("out");
    let output = pilot_run(&corpus.root, &tasks, &beside);
    assert_refused(
        &output,
        &beside,
        "--out beside the corpus in its repository",
    );
    assert!(
        stderr(&output).contains("are nested; nothing written"),
        "{}",
        stderr(&output)
    );

    let around = scratch.join("wrap");
    let output = pilot_run(&corpus.root, &tasks, &around);
    assert_eq!(
        output.status.code(),
        Some(2),
        "--out around the repository: {}",
        stderr(&output)
    );
    assert!(
        output.stdout.is_empty(),
        "--out around the repository: stdout"
    );
    assert!(
        stderr(&output).contains("are nested; nothing written"),
        "{}",
        stderr(&output)
    );
    assert_eq!(
        names_in(&around),
        ["repo"],
        "--out around the repository: nothing written there"
    );
    assert!(
        snapshot(&top) == before,
        "a refused run changed the repository"
    );

    let out = scratch.join("out");
    let printed = envelope(
        &pilot_run(&corpus.root, &tasks, &out),
        "--out outside the repository",
    );
    assert_expected_recall(
        &printed["result"],
        "a corpus in a subdirectory of its repository",
    );
    assert!(snapshot(&top) == before, "the run changed the repository");
}

/// On a pilot the tasks file comes only from `--tasks` or the label's
/// `SPECENGINE_CLAIMS_TASKS_<A|B>`, never from inside the corpus: an
/// unparsable `tasks.toml` at its root is not read, with `--pilot` and with
/// `--label pilot-a` alike; the run measures the synthetic tasks alone.
#[test]
fn a_tasks_file_at_a_pilot_root_is_never_read() {
    let scratch = Scratch::new("bogus-root-tasks");
    let corpus = build_corpus(&scratch.join("corpus"), true);
    fs::write(
        corpus.root.join("tasks.toml"),
        "this is [[[ no tasks file\n",
    )
    .expect("the bogus file");
    let expected = expected_without_real_tasks();

    let out = scratch.join("out-flag");
    let output = eval_command()
        .args([
            "claims",
            "--pilot",
            corpus.root.to_str().expect("UTF-8"),
            "--out",
            out.to_str().expect("UTF-8"),
        ])
        .output()
        .expect("specengine-eval runs");
    let printed = envelope(&output, "--pilot, no --tasks");
    assert!(
        printed["result"] == expected,
        "--pilot, no --tasks:\n{}",
        diff(&printed["result"], &expected)
    );

    let out = scratch.join("out-label");
    let output = eval_command()
        .env("SPECENGINE_PILOT_A", &corpus.root)
        .args([
            "claims",
            "--label",
            "pilot-a",
            "--out",
            out.to_str().expect("UTF-8"),
        ])
        .output()
        .expect("specengine-eval runs");
    let printed = envelope(&output, "--label pilot-a, no tasks variable");
    assert_eq!(printed["label"], "pilot-a");
    assert!(
        printed["result"] == expected,
        "--label pilot-a, no tasks variable:\n{}",
        diff(&printed["result"], &expected)
    );
}

/// The unmeasured rule on a pilot: a real task whose base `spec verify`
/// cannot judge (an unparsable `spec.lock` at the corpus root: a run
/// cause) is counted in `tasks.unmeasured` and none of its figures count;
/// the other task is measured as the fixture's (`expected-recall.json`
/// but `tasks.unmeasured` 1), and `tasks.json` names the unmeasured task
/// with its reason. The corpus's `HEAD` (the synthetic side) holds no lock.
#[test]
fn a_real_task_whose_base_spec_verify_cannot_judge_is_unmeasured() {
    let scratch = Scratch::new("unmeasured");
    let corpus = build_corpus(&scratch.join("corpus"), true);
    fs::write(corpus.root.join("spec.lock"), "this is no lock\n").expect("the broken lock");
    git(&corpus.root, &["add", "-A"]);
    git(&corpus.root, &["commit", "-q", "-m", "a broken lock"]);
    let locked = git(&corpus.root, &["rev-parse", "HEAD"]);
    fs::remove_file(corpus.root.join("spec.lock")).expect("the lock removed");
    let ledger = corpus.root.join("src/ledger.rs");
    let text = fs::read_to_string(&ledger).expect("src/ledger.rs");
    assert!(text.contains("    2 - 1\n"), "the overlay's body of h");
    fs::write(ledger, text.replace("    2 - 1\n", "    3 - 2\n")).expect("h edited again");
    git(&corpus.root, &["add", "-A"]);
    git(
        &corpus.root,
        &["commit", "-q", "-m", "the lock gone, h again"],
    );
    let after = git(&corpus.root, &["rev-parse", "HEAD"]);

    let tasks = scratch.join("tasks.toml");
    fs::write(
        &tasks,
        format!(
            "{}\n{}",
            task_text(FIXTURE_LABEL, &corpus.base, &corpus.head),
            task_text("locked-task", &locked, &after)
        ),
    )
    .expect("a tasks file");
    let out = scratch.join("out");
    let printed = envelope(&pilot_run(&corpus.root, &tasks, &out), "an unmeasured task");
    let mut expected = expected_recall();
    expected["tasks"]["unmeasured"] = Value::from(1);
    assert!(
        printed["result"] == expected,
        "an unmeasured task:\n{}",
        diff(&printed["result"], &expected)
    );
    let detail = fs::read_to_string(out.join("claims/pilot/tasks.json")).expect("tasks.json");
    let detail: Value = serde_json::from_str(&detail).expect("tasks.json is JSON");
    let unmeasured = detail["unmeasured"]
        .as_array()
        .unwrap_or_else(|| panic!("tasks.json lists the unmeasured tasks: {detail}"));
    assert_eq!(unmeasured.len(), 1, "{unmeasured:?}");
    assert_eq!(unmeasured[0]["label"], "locked-task");
    assert_eq!(unmeasured[0]["base"], Value::from(locked.as_str()));
    assert!(
        unmeasured[0]["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("spec.lock")),
        "the reason names the lock: {}",
        unmeasured[0]["reason"]
    );
}

/// Kills every process id listed in a file when dropped: a child the run
/// failed to kill never outlives the test.
struct Reaper(std::path::PathBuf);

impl Reaper {
    fn pids(&self) -> Vec<String> {
        fs::read_to_string(&self.0)
            .unwrap_or_default()
            .split_whitespace()
            .map(str::to_owned)
            .collect()
    }
}

impl Drop for Reaper {
    fn drop(&mut self) {
        for pid in self.pids() {
            let _ = std::process::Command::new("kill")
                .args(["-KILL", &pid])
                .stderr(std::process::Stdio::null())
                .status();
        }
    }
}

fn alive(pid: &str) -> bool {
    std::process::Command::new("kill")
        .args(["-0", pid])
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

/// A child's deadline: a `--spec-bin` that never answers (a shell that
/// starts a 120 s `sleep` of its own and waits) under `--timeout 5` ends
/// the run with the `"timeout"` result, exit 0, within a few seconds of
/// the timeout, and neither the shell nor its own child is left: the run
/// killed the child's whole process group. The run reached the binary
/// (the shell wrote its ids).
#[cfg(unix)]
#[test]
fn a_spec_bin_that_never_answers_ends_in_timeout_and_leaves_no_child() {
    use std::os::unix::fs::PermissionsExt as _;
    use std::time::{Duration, Instant};

    let scratch = Scratch::new("child-deadline");
    let pids = scratch.join("pids");
    let reaper = Reaper(pids.clone());
    let script = scratch.join("hanging-spec");
    fs::write(
        &script,
        format!(
            "#!/bin/sh\nsleep 120 &\necho $! >> '{0}'\necho $$ >> '{0}'\nwait\n",
            pids.display()
        ),
    )
    .expect("the hanging binary");
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("executable");
    let out = scratch.join("out");
    let started = Instant::now();
    let output = eval_command()
        .args([
            "claims",
            "--out",
            out.to_str().expect("UTF-8"),
            "--spec-bin",
            script.to_str().expect("UTF-8"),
            "--timeout",
            "5",
        ])
        .output()
        .expect("specengine-eval runs");
    let elapsed = started.elapsed();
    let printed = envelope(&output, "a hanging --spec-bin");
    assert_eq!(printed["result"], "timeout", "{printed}");
    assert!(
        elapsed < Duration::from_secs(15),
        "the run ended {elapsed:?} after it started, --timeout 5"
    );
    let started_pids = reaper.pids();
    assert!(
        !started_pids.is_empty(),
        "premise: the run reached --spec-bin before its timeout"
    );
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut left: Vec<&String> = started_pids.iter().filter(|pid| alive(pid)).collect();
    while !left.is_empty() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(100));
        left.retain(|pid| alive(pid));
    }
    assert!(
        left.is_empty(),
        "children left after the run: {left:?} (killed now by the test)"
    );
}

// ------------------------------------------------ iteration 3: head, linked, cut

/// The synthetic head is read first: a run cause at the corpus's `HEAD` (an
/// unparsable `spec.lock` committed there) ends the run, exit 1, before any
/// real task is read: no `tasks.json` or `synthetic.json`, and the clone
/// under `--out` holds a worktree branch of `HEAD`'s commit alone (none of
/// the task's `base` or `head`; a removed worktree keeps its branch).
#[test]
fn a_run_cause_at_the_synthetic_head_ends_the_run_before_any_real_task() {
    let scratch = Scratch::new("head-cause");
    let corpus = build_corpus(&scratch.join("corpus"), true);
    fs::write(corpus.root.join("spec.lock"), "this is no lock\n").expect("the broken lock");
    git(&corpus.root, &["add", "-A"]);
    git(
        &corpus.root,
        &["commit", "-q", "-m", "a broken lock at HEAD"],
    );
    let head_now = git(&corpus.root, &["rev-parse", "HEAD"]);
    let tasks = scratch.join("tasks.toml");
    fs::write(&tasks, task_text(FIXTURE_LABEL, &corpus.base, &corpus.head)).expect("a tasks file");
    let out = scratch.join("out");
    let output = pilot_run(&corpus.root, &tasks, &out);
    assert_eq!(
        output.status.code(),
        Some(1),
        "a run cause at the head: {}",
        stderr(&output)
    );
    assert!(output.stdout.is_empty(), "stdout on exit 1");
    assert!(
        stderr(&output).contains("head") && stderr(&output).contains("spec.lock"),
        "the reason names the head and the lock: {}",
        stderr(&output)
    );
    let detail = out.join("claims").join("pilot");
    for file in ["tasks.json", "synthetic.json"] {
        assert!(!detail.join(file).exists(), "{file} written before the end");
    }
    let clone = detail.join("clone");
    let branches = git(&clone, &["branch", "--list", "--format=%(refname:short)"]);
    let by_commit: Vec<&str> = branches
        .lines()
        .filter(|branch| {
            [&head_now, &corpus.base, &corpus.head]
                .iter()
                .any(|oid| branch.contains(oid.as_str()))
        })
        .collect();
    assert_eq!(
        by_commit,
        [format!("claims-recall/{head_now}").as_str()],
        "only HEAD's worktree was made: {branches}"
    );
}

/// A pilot in a linked worktree: `--out` inside its main working tree is
/// refused, exit 2, nothing written, naming the main tree; `--out` outside
/// both measures the linked worktree (`HEAD` the fixture's `head`):
/// `expected-recall.json`. The main tree's and the linked tree's bytes are
/// unchanged.
#[test]
fn an_out_inside_a_linked_worktrees_main_tree_is_refused() {
    let scratch = Scratch::new("linked-worktree");
    let main = build_corpus(&scratch.join("main"), true);
    let linked = scratch.join("linked");
    git(
        &main.root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            linked.to_str().expect("UTF-8"),
            "head",
        ],
    );
    let linked = fs::canonicalize(&linked).expect("the linked worktree");
    let tasks = scratch.join("tasks.toml");
    fs::write(&tasks, task_text(FIXTURE_LABEL, &main.base, &main.head)).expect("a tasks file");
    let (main_before, linked_before) = (snapshot(&main.root), snapshot(&linked));

    let inside = main.root.join("out");
    let output = pilot_run(&linked, &tasks, &inside);
    assert_refused(&output, &inside, "--out inside the main working tree");
    assert!(
        stderr(&output).contains("are nested; nothing written")
            && stderr(&output).contains(main.root.to_str().expect("UTF-8")),
        "the refusal names the main working tree: {}",
        stderr(&output)
    );

    let out = scratch.join("out");
    let printed = envelope(
        &pilot_run(&linked, &tasks, &out),
        "a linked worktree, --out outside",
    );
    assert_expected_recall(&printed["result"], "a linked worktree");
    assert!(snapshot(&main.root) == main_before, "the main tree changed");
    assert!(
        snapshot(&linked) == linked_before,
        "the linked tree changed"
    );
}

/// A cut outside list, end to end: a new item `big` (src/big.rs) assumes
/// 40 documents whose first paragraphs run to about 1 500 characters each,
/// so `spec impact --task`'s outside list passes the output cap and is
/// cut. The task edits `big`'s body alone: 40 claims, all outside, scope
/// elsewhere; the check counts it as cut and agreeing on its printed part
/// and sizes (`cut` 1, `agreeing_cut` 1, `agreeing` 0). `assumes` makes no
/// synthetic target and src/big.rs binds no target, so the synthetic side
/// and the distributions stay the fixture's. Mutation: tally a cut task as
/// uncut, `agreeing` 1 and `cut` 0, red.
#[test]
fn a_cut_outside_list_is_checked_as_cut() {
    let scratch = Scratch::new("cut");
    let corpus = build_corpus(&scratch.join("corpus"), true);
    let paragraph = "A bulk rule bounds one more step of the count. ".repeat(32);
    let mut big = String::from("//! The bulk item.\n\n");
    for n in 0..40 {
        let id = format!("LAW-B{n:02}");
        fs::create_dir_all(corpus.root.join("docs/bulk")).expect("docs/bulk");
        fs::write(
            corpus.root.join(format!("docs/bulk/b{n:02}.md")),
            format!(
                "---\nclass: canon\nid: {id}\nowner: owner\nreviewed: 2026-12-20\n---\n\n\
                 # Bulk {n:02}\n\n{}\n",
                paragraph.trim_end()
            ),
        )
        .expect("a bulk document");
        big.push_str(&format!("// @assumes {id}\n"));
    }
    big.push_str("pub fn big() -> u32 {\n    1\n}\n");
    fs::write(corpus.root.join("src/big.rs"), &big).expect("src/big.rs");
    let lib = fs::read_to_string(corpus.root.join("src/lib.rs")).expect("src/lib.rs");
    fs::write(
        corpus.root.join("src/lib.rs"),
        format!("{lib}pub mod big;\n"),
    )
    .expect("lib.rs");
    git(&corpus.root, &["add", "-A"]);
    git(&corpus.root, &["commit", "-q", "-m", "bulk"]);
    let bulk = git(&corpus.root, &["rev-parse", "HEAD"]);
    fs::write(
        corpus.root.join("src/big.rs"),
        big.replace("    1\n}", "    2\n}"),
    )
    .expect("big edited");
    git(&corpus.root, &["commit", "-q", "-a", "-m", "big edited"]);
    let edited = git(&corpus.root, &["rev-parse", "HEAD"]);

    let tasks = scratch.join("tasks.toml");
    fs::write(&tasks, task_text("cut-task", &bulk, &edited)).expect("a tasks file");
    let out = scratch.join("out");
    let printed = envelope(&pilot_run(&corpus.root, &tasks, &out), "a cut list");
    let mut expected = expected_with_real(&real_block(
        [40, 0, 0, 0, 40, 0, 0, 0],
        [0, 0, 0],
        [0, 0, 0],
        [40, 0, 0],
    ));
    expected["check"] = serde_json::json!({
        "compared": 1, "agreeing": 0, "not_compared": 0, "missing": 0, "extra": 0,
        "cut": 1, "agreeing_cut": 1, "counts_differ": 0,
    });
    assert!(
        printed["result"] == expected,
        "a cut list:\n{}",
        diff(&printed["result"], &expected)
    );
}
