//! Plumbing shared by `claims_cli.rs` and `claims_pilot.rs`
//! (docs/features/claims-recall.md "Acceptance criteria", CR1 to CR3): the
//! fixture `fixtures/code-claims` with its `overlay/`, `tasks.toml` and
//! `expected-recall.json`; scratch git copies of it in the shape fixture
//! mode builds (the tree without `overlay/`, `tasks.toml` and
//! `expected*.json` committed and tagged `base`, `overlay/` copied over,
//! committed and tagged `head`: docs/features/claims-recall.md
//! "Description and interactions"); the real `specengine-eval` binary with no
//! `SPECENGINE_*` variable inherited; the leaf diff of a `result`; the
//! counts-only check of stdout.
//!
//! Nothing here names a pilot.

// Each test file uses its own subset.
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;

pub const BIN: &str = env!("CARGO_BIN_EXE_specengine-eval");

/// The fixture under `fixtures/`.
pub const FIXTURE: &str = "code-claims";

/// The two budgets of every run (docs/features/claims-recall.md
/// "Description and interactions").
pub const BUDGETS: [u32; 2] = [2_000, 10_000];

/// The fixture task's label (`fixtures/code-claims/tasks.toml`): detail
/// files only, never stdout.
pub const FIXTURE_LABEL: &str = "tally-task";

pub fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .canonicalize()
        .expect("repository root exists")
}

pub fn fixture_dir() -> PathBuf {
    repository_root().join("fixtures").join(FIXTURE)
}

/// `fixtures/code-claims/expected-recall.json`: the `result` a run on the
/// fixture's state must print.
pub fn expected_recall() -> Value {
    let path = fixture_dir().join("expected-recall.json");
    serde_json::from_str(
        &fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display())),
    )
    .unwrap_or_else(|error| panic!("{}: not JSON: {error}", path.display()))
}

// ------------------------------------------------------------- scratch

/// A scratch directory under the system temp dir, canonical, removed on
/// drop; unique per process and call (`cargo test` runs tests as threads
/// of one process, nextest as processes).
pub struct Scratch(pub PathBuf);

static SCRATCHES: AtomicUsize = AtomicUsize::new(0);

impl Scratch {
    pub fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "specengine-eval-claims-{name}-{}-{}",
            std::process::id(),
            SCRATCHES.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("scratch directory");
        Self(fs::canonicalize(&path).expect("canonical scratch"))
    }

    pub fn join(&self, relative: &str) -> PathBuf {
        self.0.join(relative)
    }

    /// An empty directory `relative` under the scratch.
    pub fn empty_dir(&self, relative: &str) -> PathBuf {
        let path = self.join(relative);
        fs::create_dir_all(&path).expect("an empty scratch directory");
        assert!(is_empty(&path), "{} starts empty", path.display());
        path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn is_empty(dir: &Path) -> bool {
    fs::read_dir(dir).expect("readable").next().is_none()
}

/// The names directly under `dir`, sorted (for a failure message).
pub fn names_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("readable")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// Copies `from` into `to` by bytes (`fs::copy` clones on macOS, which a
/// sandbox refuses), leaving out every path `skip` takes (relative to
/// `from`, `/`-separated).
pub fn copy_tree(from: &Path, to: &Path, skip: &dyn Fn(&str) -> bool) {
    fn walk(root: &Path, dir: &Path, to: &Path, skip: &dyn Fn(&str) -> bool) {
        let mut entries: Vec<_> = fs::read_dir(dir)
            .expect("readable")
            .map(|entry| entry.expect("entry"))
            .collect();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let path = entry.path();
            let relative = path
                .strip_prefix(root)
                .expect("under the root")
                .to_string_lossy()
                .replace('\\', "/");
            if skip(&relative) {
                continue;
            }
            let target = to.join(&relative);
            if entry.file_type().expect("type").is_dir() {
                fs::create_dir_all(&target).expect("a directory");
                walk(root, &path, to, skip);
            } else {
                fs::create_dir_all(target.parent().expect("a parent")).expect("directories");
                let bytes = fs::read(entry.path()).expect("read");
                fs::write(target, bytes).expect("write");
            }
        }
    }
    fs::create_dir_all(to).expect("the target");
    walk(from, from, to, skip);
}

// ------------------------------------------------------------- git

/// `git args` in `dir` with no global or system config, the identity and
/// the quiet settings on the command line, no `GIT_DIR` inherited; it must
/// succeed. Returns stdout, trimmed.
pub fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .args([
            "-c",
            "user.name=Fixture Clerk",
            "-c",
            "user.email=clerk@fixture.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "tag.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
            "-c",
            "maintenance.auto=false",
            "-c",
            "gc.auto=0",
        ])
        .args(args)
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "git {args:?} in {}: {}",
        dir.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .expect("git prints UTF-8")
        .trim()
        .to_owned()
}

/// A scratch git copy of the fixture: its root (canonical) and the full
/// hashes of its `base` and `head` commits. Its HEAD is `head`, its tree
/// clean.
pub struct Corpus {
    pub root: PathBuf,
    pub base: String,
    pub head: String,
}

/// Whether a fixture path stays out of the base commit: `overlay/`,
/// `tasks.toml`, `expected*.json`, and `specengine.toml` unless `keep_config`.
fn left_out(relative: &str, keep_config: bool) -> bool {
    let top = relative.split('/').next().unwrap_or(relative);
    top == "overlay"
        || top == "tasks.toml"
        || (top.starts_with("expected") && top.ends_with(".json") && !relative.contains('/'))
        || (!keep_config && relative == "specengine.toml")
}

/// The fixture at `root` (a new directory) as fixture mode builds it:
/// committed and tagged `base`, `overlay/` copied over, committed and
/// tagged `head`. Without `keep_config` the corpus holds no
/// `specengine.toml` (a pilot's shape: its scheme lives outside it).
pub fn build_corpus(root: &Path, keep_config: bool) -> Corpus {
    assert!(!root.exists(), "{} must be new", root.display());
    build(root, root, keep_config)
}

/// [`build_corpus`] with the corpus in the subdirectory `sub` of a new
/// repository at `top`: a corpus that is not its repository's top.
pub fn build_corpus_in(top: &Path, sub: &str, keep_config: bool) -> Corpus {
    assert!(!top.exists(), "{} must be new", top.display());
    build(top, &top.join(sub), keep_config)
}

/// The fixture copied to `root`, committed in the repository at `top`
/// (`root` itself or a directory above it), tagged `base`; `overlay/`
/// copied over, committed, tagged `head`.
fn build(top: &Path, root: &Path, keep_config: bool) -> Corpus {
    let fixture = fixture_dir();
    copy_tree(&fixture, root, &|relative| left_out(relative, keep_config));
    git(top, &["init", "-q"]);
    git(top, &["add", "-A"]);
    git(top, &["commit", "-q", "-m", "base"]);
    git(top, &["tag", "base"]);
    copy_tree(&fixture.join("overlay"), root, &|_| false);
    git(top, &["add", "-A"]);
    git(top, &["commit", "-q", "-m", "head"]);
    git(top, &["tag", "head"]);
    let base = git(top, &["rev-parse", "base^{commit}"]);
    let head = git(top, &["rev-parse", "head^{commit}"]);
    assert_ne!(base, head, "the overlay changes the tree");
    assert_eq!(
        git(top, &["status", "--porcelain", "--untracked-files=all"]),
        "",
        "the copy is clean at head"
    );
    Corpus {
        root: fs::canonicalize(root).expect("canonical corpus"),
        base,
        head,
    }
}

/// The fixture's `specengine.toml` without its `[code]` table (a pilot's
/// scheme: the roots come from `SPECENGINE_CODE_ROOTS_<A|B>`), keeping
/// `[project]`, `[paths]` and `[ids]`.
pub fn scheme_without_code() -> String {
    let config =
        fs::read_to_string(fixture_dir().join("specengine.toml")).expect("the fixture's config");
    let at = config.find("\n[code]\n").expect("a [code] table");
    assert!(
        config[..at].contains("\n[paths]\n"),
        "the fixture's [paths]"
    );
    assert!(
        !config[at + 1..].contains("\n["),
        "[code] is the fixture config's last table"
    );
    config[..=at].to_owned()
}

/// The fixture's code roots, as `SPECENGINE_CODE_ROOTS_<A|B>` takes them.
pub const FIXTURE_CODE_ROOTS: &str = "src,tests";

// ------------------------------------------------------------- the binary

/// The binary from the repository root with no `SPECENGINE_*` variable and
/// no `GIT_DIR` / `GIT_WORK_TREE` / `GIT_INDEX_FILE` inherited; the rest of
/// the environment as the test's.
pub fn eval_command() -> Command {
    let mut command = Command::new(BIN);
    command.current_dir(repository_root());
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("SPECENGINE_") {
            command.env_remove(name);
        }
    }
    for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
        command.env_remove(name);
    }
    command
}

/// The binary with only `PATH` and `HOME` = `home` (also its working
/// directory): no git identity, no global config, no `TMPDIR`.
pub fn hermetic_command(home: &Path) -> Command {
    let mut command = Command::new(BIN);
    command.env_clear();
    if let Some(path) = std::env::var_os("PATH") {
        command.env("PATH", path);
    }
    command.env("HOME", home).current_dir(home);
    command
}

pub fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// The one JSON line on stdout of a run that exited 0.
pub fn envelope(output: &Output, context: &str) -> Value {
    assert_eq!(
        output.status.code(),
        Some(0),
        "{context}: exit {:?}, stderr:\n{}",
        output.status.code(),
        stderr(output)
    );
    let stdout = String::from_utf8(output.stdout.clone()).expect("stdout is UTF-8");
    let mut lines = stdout.lines();
    let line = lines.next().expect("one JSON line on stdout");
    assert!(
        lines.next().is_none(),
        "{context}: stdout must hold exactly one line:\n{stdout}"
    );
    serde_json::from_str(line)
        .unwrap_or_else(|error| panic!("{context}: stdout is not JSON: {error}\n{line}"))
}

/// Exit 2, nothing on stdout, `out` not created, no panic.
pub fn assert_refused(output: &Output, out: &Path, context: &str) {
    assert_eq!(
        output.status.code(),
        Some(2),
        "{context}: exit {:?}, stderr:\n{}",
        output.status.code(),
        stderr(output)
    );
    assert!(
        output.stdout.is_empty(),
        "{context}: stdout: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(!out.exists(), "{context}: --out was created");
    assert!(!stderr(output).contains("panicked"), "{context}: a panic");
}

/// stdout with the envelope's `wall_ms` value replaced by `0`: the one
/// value two runs of one state may differ in.
pub fn masked_wall_ms(stdout: &[u8]) -> String {
    let text = String::from_utf8(stdout.to_vec()).expect("stdout is UTF-8");
    let key = "\"wall_ms\":";
    let at = text.find(key).expect("a wall_ms key") + key.len();
    let digits = text[at..]
        .find(|c: char| !c.is_ascii_digit())
        .expect("wall_ms is followed by more JSON");
    format!("{}0{}", &text[..at], &text[at + digits..])
}

// ------------------------------------------------------------- results

/// Every leaf of `value` by its `/`-joined key path.
pub fn leaves(value: &Value, prefix: &str, out: &mut BTreeMap<String, Value>) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                let path = if prefix.is_empty() {
                    key.clone()
                } else {
                    format!("{prefix}/{key}")
                };
                leaves(child, &path, out);
            }
        }
        other => {
            out.insert(prefix.to_owned(), other.clone());
        }
    }
}

/// The leaves `actual` and `expected` differ in, one per line, or empty.
pub fn diff(actual: &Value, expected: &Value) -> String {
    let (mut got, mut want) = (BTreeMap::new(), BTreeMap::new());
    leaves(actual, "", &mut got);
    leaves(expected, "", &mut want);
    let keys: BTreeSet<&String> = got.keys().chain(want.keys()).collect();
    keys.into_iter()
        .filter(|key| got.get(*key) != want.get(*key))
        .map(|key| {
            let show = |value: Option<&Value>| {
                value.map_or_else(|| "(absent)".to_owned(), Value::to_string)
            };
            format!(
                "{key}: printed {}, expected {}",
                show(got.get(key)),
                show(want.get(key))
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `result` equals `fixtures/code-claims/expected-recall.json`, else fails
/// listing every differing leaf.
pub fn assert_expected_recall(result: &Value, context: &str) {
    let expected = expected_recall();
    assert!(
        *result == expected,
        "{context}: result differs from fixtures/code-claims/expected-recall.json:\n{}",
        diff(result, &expected)
    );
}

/// Counts only: every leaf of `value` an unsigned integer, every inner
/// value an object (no string, array, float, boolean or null).
pub fn assert_counts_only(value: &Value, at: &str) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                assert_counts_only(child, &format!("{at}/{key}"));
            }
        }
        Value::Number(number) if number.is_u64() => {}
        other => panic!("{at}: {other} is not a count"),
    }
}

/// None of `needles` stands in `stdout`.
pub fn assert_absent(stdout: &str, needles: &[String], context: &str) {
    let found: Vec<&String> = needles
        .iter()
        .filter(|needle| !needle.is_empty() && stdout.contains(needle.as_str()))
        .collect();
    assert!(
        found.is_empty(),
        "{context}: stdout carries {found:?} (counts only: docs/features/claims-recall.md \
         \"Rules and edge cases\"):\n{stdout}"
    );
}

/// The `p`-th percentile of `values` by nearest rank (`p` in 1..=100).
pub fn nearest_rank(values: &[usize], p: usize) -> usize {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let rank = (p * sorted.len()).div_ceil(100).max(1);
    sorted[rank - 1]
}
