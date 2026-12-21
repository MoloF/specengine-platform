//! docs/features/symbols-file-claims.md "Acceptance criteria" SF4, the
//! pilot leg: the coverage oracle over pilot A's walked code files,
//! manual, the owner's run, never CI (`#[ignore]`). For every file the
//! code index stores, the multiset (relation, written ID, line, column)
//! over the bindings of the library's uncut `spec symbols --file F`
//! (`specengine_cli::symbols`, its outcome's `symbols`, before the text's
//! cap) equals F's stored markers read from the store
//! (`SqliteIndex::code_refs`), never through `symbols.rs`: 0 missing, 0
//! extra. A file the library refuses (one the walk does not read) must
//! store no marker.
//!
//! The corpus is only read: its config is copied into a scratch directory
//! (`SPECENGINE_SCHEME_A`, else the corpus root's `specengine.toml`), any
//! `[code]` table dropped and `[code] roots` set from
//! `SPECENGINE_CODE_ROOTS_A`; the index lives in a scratch `HOME`; the
//! read-only proof (`tests/pilot/mod.rs`: `git status` and the listing of
//! the roots) is equal before and after. Printed, counts only: files,
//! markers, missing, extra, the module, RON and `file` targets, the files
//! the text's cap cuts. Nothing here names a pilot; its paths come only
//! from the variables:
//!
//! ```text
//! cargo nextest run -p specengine-eval --test symbols_file_pilot --no-run
//! SPECENGINE_PILOT_A=… SPECENGINE_CODE_ROOTS_A=dir,dir \
//!   perl -e 'alarm 1800; exec @ARGV' cargo nextest run -p specengine-eval \
//!   --test symbols_file_pilot sf4_pilot_a --run-ignored only --no-capture
//! ```
//!
//! (B alike.) It fails, never skips, naming an unset variable. The
//! unignored test runs the same helper over a scratch git copy of
//! `fixtures/file-claims` (its config outside, without `[code]`).

#![cfg(unix)]

mod pilot;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;
use specengine_cli::{
    Env, Globals, SymbolsForm, SymbolsRequest, UnmappedRequest, symbols, unmapped,
};
use specengine_store::SqliteIndex;

/// A scratch directory, removed on drop.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "specengine-symbols-file-pilot-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("scratch");
        Self(fs::canonicalize(&path).expect("canonical scratch"))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The oracle's counts over one corpus.
#[derive(Debug, Default, PartialEq, Eq)]
struct Counts {
    files: usize,
    refused: usize,
    markers: usize,
    missing: usize,
    extra: usize,
    module_targets: usize,
    ron_targets: usize,
    file_targets: usize,
    cut_files: usize,
}

/// The directory the host rule puts the index databases in, under `home`.
fn data_dir(home: &Path) -> PathBuf {
    if cfg!(target_os = "macos") {
        home.join("Library")
            .join("Application Support")
            .join("specengine")
    } else {
        home.join(".local").join("share").join("specengine")
    }
}

/// `text` without its `[code]` table (and any `[code.…]` sub-table).
fn without_code(text: &str) -> String {
    let mut out = String::new();
    let mut skipping = false;
    for line in text.split_inclusive('\n') {
        let head = line.trim();
        if head.starts_with('[') {
            skipping = head == "[code]" || head.starts_with("[code.");
        }
        if !skipping {
            out.push_str(line);
        }
    }
    out
}

/// A marker's key: (relation, written ID, line, column).
type Key = (String, String, u64, u64);

/// The oracle over `corpus` read with `config` and `home`.
fn oracle(corpus: &Path, config: &Path, home: &Path, slug: &str) -> Counts {
    let env = Env {
        cwd: corpus.to_path_buf(),
        home: Some(home.as_os_str().to_owned()),
        xdg_data_home: None,
    };
    let globals = Globals {
        root: Some(corpus.to_path_buf()),
        config: Some(config.to_path_buf()),
    };
    let file = |path: &str| {
        symbols(
            &env,
            &globals,
            &SymbolsRequest {
                form: SymbolsForm::File(path.to_owned()),
            },
        )
    };
    // `spec unmapped` refreshes both indexes: the store is read after it.
    unmapped(&env, &globals, &UnmappedRequest { path: None })
        .unwrap_or_else(|error| panic!("spec unmapped: {error:?}"));
    let index = SqliteIndex::open(data_dir(home).join(format!("{slug}.db")), slug, corpus)
        .expect("open the index");
    let refs = index
        .code_refs()
        .expect("code_refs")
        .expect("code is indexed");
    let mut by_path: BTreeMap<String, BTreeMap<Key, usize>> = BTreeMap::new();
    for marker in &refs.markers {
        *by_path
            .entry(marker.path.clone())
            .or_default()
            .entry((
                marker.relation.clone(),
                marker.id.clone(),
                u64::from(marker.line),
                u64::from(marker.column),
            ))
            .or_default() += 1;
    }
    let mut counts = Counts {
        markers: refs.markers.len(),
        ..Counts::default()
    };
    for stored in &refs.files {
        let want = by_path.remove(&stored.path).unwrap_or_default();
        let Ok(outcome) = file(&stored.path) else {
            counts.refused += 1;
            counts.missing += want.values().sum::<usize>();
            continue;
        };
        counts.files += 1;
        let document = serde_json::to_value(&outcome).expect("the outcome serializes");
        if document["omitted"]["symbols"] != json!(0) {
            counts.cut_files += 1;
        }
        let mut got: BTreeMap<Key, usize> = BTreeMap::new();
        for target in &outcome.symbols {
            match target.target {
                "module" => counts.module_targets += 1,
                "ron" => counts.ron_targets += 1,
                "file" => counts.file_targets += 1,
                _ => {}
            }
            for binding in &target.bindings {
                *got.entry((
                    binding.relation.to_owned(),
                    binding.id.clone(),
                    binding.line as u64,
                    binding.column as u64,
                ))
                .or_default() += 1;
            }
        }
        for (key, count) in &want {
            counts.missing += count.saturating_sub(got.get(key).copied().unwrap_or(0));
        }
        for (key, count) in &got {
            counts.extra += count.saturating_sub(want.get(key).copied().unwrap_or(0));
        }
    }
    counts.missing += by_path.values().flat_map(BTreeMap::values).sum::<usize>();
    counts
}

fn print(label: &str, counts: &Counts) {
    println!(
        "[{label}] files {}, refused {}, markers {}, missing {}, extra {}; targets: module {}, \
         ron {}, file {}; files cut by the text's cap {}",
        counts.files,
        counts.refused,
        counts.markers,
        counts.missing,
        counts.extra,
        counts.module_targets,
        counts.ron_targets,
        counts.file_targets,
        counts.cut_files
    );
}

/// The oracle over `corpus` with `scheme` (its `[code]` dropped) and
/// `roots`, proven read-only; the counts.
fn run_over(label: &str, corpus: &Path, scheme: &Path, roots: &[String]) -> Counts {
    let scratch = Scratch::new(label);
    assert!(
        !scratch.0.starts_with(corpus) && !corpus.starts_with(&scratch.0),
        "{label}: the scratch directory and the corpus must not nest"
    );
    let text = fs::read_to_string(scheme).expect("the scheme");
    let table: toml::Table = text.parse().expect("the scheme is TOML");
    let slug = table
        .get("project")
        .and_then(|project| project.get("slug"))
        .and_then(toml::Value::as_str)
        .expect("the scheme names its slug")
        .to_owned();
    let list = roots
        .iter()
        .map(|root| format!("{root:?}"))
        .collect::<Vec<_>>()
        .join(", ");
    let config = scratch.0.join("specengine.toml");
    fs::write(
        &config,
        format!("{}\n[code]\nroots = [{list}]\n", without_code(&text)),
    )
    .expect("the config copy");
    let home = scratch.0.join("home");
    fs::create_dir_all(&home).expect("home");
    let mut proof_roots = roots.to_vec();
    if table.contains_key("paths") {
        proof_roots.extend(pilot::scheme_roots(scheme, "the scheme"));
    }
    let before = pilot::proof(corpus, &proof_roots);
    let counts = oracle(corpus, &config, &home, &slug);
    let after = pilot::proof(corpus, &proof_roots);
    assert!(before == after, "{label}: the corpus changed");
    print(label, &counts);
    counts
}

fn run(label: &str, suffix: &str) {
    let corpus = pilot::required(
        &format!("SPECENGINE_PILOT_{suffix}"),
        "the pilot's worktree",
    );
    let roots_variable = format!("SPECENGINE_CODE_ROOTS_{suffix}");
    let roots: Vec<String> = std::env::var(&roots_variable)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| panic!("set {roots_variable} to the code roots, comma-separated"))
        .split(',')
        .map(|root| root.trim().to_owned())
        .collect();
    let scheme = pilot::optional(&format!("SPECENGINE_SCHEME_{suffix}"))
        .unwrap_or_else(|| corpus.join("specengine.toml"));
    assert!(
        scheme.is_file(),
        "set SPECENGINE_SCHEME_{suffix}, or keep a specengine.toml at the corpus root"
    );
    let counts = run_over(label, &corpus, &scheme, &roots);
    assert!(counts.files > 0, "{label}: no code file read");
    assert_eq!(
        (counts.missing, counts.extra),
        (0, 0),
        "{label}: every stored marker in exactly one target"
    );
}

#[test]
#[ignore = "manual pilot run: SPECENGINE_PILOT_A, SPECENGINE_CODE_ROOTS_A (SPECENGINE_SCHEME_A or the corpus's specengine.toml)"]
fn sf4_pilot_a_every_marker_in_one_file_target() {
    run("pilot-a", "A");
}

#[test]
#[ignore = "manual pilot run: SPECENGINE_PILOT_B, SPECENGINE_CODE_ROOTS_B (SPECENGINE_SCHEME_B or the corpus's specengine.toml)"]
fn sf4_pilot_b_every_marker_in_one_file_target() {
    run("pilot-b", "B");
}

/// Copies `from` to `to`, `expected.json` left out.
fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("target");
    for entry in fs::read_dir(from).expect("fixture").flatten() {
        let target = to.join(entry.file_name());
        if entry.file_type().expect("type").is_dir() {
            copy(&entry.path(), &target);
        } else if entry.file_name() != "expected.json" {
            fs::write(&target, fs::read(entry.path()).expect("read")).expect("write");
        }
    }
}

/// The helper itself over a scratch git copy of `fixtures/file-claims`,
/// its config outside the copy without `[code]`, the roots given: every
/// file read, 15 markers, none missing or extra, each place met (a module
/// target in `lamps.rs` and `lib.rs`, six RON targets, two `file`
/// targets), the copy unchanged.
#[test]
fn the_oracle_runs_read_only_on_a_fixture_copy() {
    let scratch = Scratch::new("fixture-copy");
    let corpus = scratch.0.join("corpus");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/file-claims");
    copy(&fixture, &corpus);
    pilot::git_init(&corpus);
    let scheme = scratch.0.join("scheme.toml");
    let text = fs::read_to_string(corpus.join("specengine.toml")).expect("config");
    assert!(text.contains("\n[code]\n"), "the fixture has [code]");
    fs::write(&scheme, without_code(&text)).expect("the scheme copy");
    assert!(
        !fs::read_to_string(&scheme)
            .expect("scheme")
            .contains("[code]"),
        "[code] dropped"
    );
    let roots = vec!["crates".to_owned(), "data".to_owned()];
    let counts = run_over("fixture", &corpus, &scheme, &roots);
    assert_eq!(
        counts,
        Counts {
            files: 5,
            refused: 0,
            markers: 15,
            missing: 0,
            extra: 0,
            module_targets: 2,
            ron_targets: 6,
            file_targets: 2,
            cut_files: 0,
        }
    );
}
