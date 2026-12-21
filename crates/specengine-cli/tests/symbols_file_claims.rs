//! docs/features/symbols-file-claims.md "Acceptance criteria" (code-claims
//! S7, RM-0162): `spec symbols --file F` lists every claim in F.
//!
//! - SF1-SF3, SF5: `fixtures/file-claims` (a harbour game's buoy yard:
//!   ECS-style systems and RON data) against its `expected.json` `reads`,
//!   text byte for byte, the JSON derived from the text; code-index's new
//!   cases sit in the same file's `code_index` (code-index's own
//!   `expected.json` is hashed into commits other goldens pin).
//!   Beside the goldens, each target is checked against the store: a
//!   module target holds exactly the markers binding F's module, a RON
//!   target exactly the markers anchored to its value path, the `file`
//!   target exactly those bound to nothing. M: no module target in the
//!   file form; zero rows for a RON file; RON targets by qpath alone (or
//!   by column, or rowid); `Place::Nothing` skipped in the file form.
//! - SF4: the coverage oracle. For every walked code file of every fixture
//!   with `[code]` (the ten the spec names and `file-claims`), the
//!   multiset (relation, written ID, line, column) over the bindings of
//!   the library's uncut `symbols --file F` equals F's stored markers read
//!   from the store (`SqliteIndex::code_refs`), never through `symbols.rs`.
//!   M: any one place (module, RON, nothing) dropped from the file form.
//! - SF5: `--at` on a RON file at line 1, at its last marker's line and
//!   past its end is `--file`'s answer, `form` `at`, `line` as given; a
//!   Rust `--at` never lists the module or the `file` target. M: a module
//!   target in Rust `--at`; zero rows for RON `--at`.
//! - SF6: the cap on a test-built file of 400 items marked on its module
//!   and its last item: both marked targets kept, the rest filled in
//!   `ord` order, printed in the form's order, every cut target unmarked;
//!   the same file with no marker is today's prefix cut byte for byte.
//!   M: the in-order cut.
//!
//! Readings (Phase A, the analysis of the fixtures): R1 code-index's
//! `twins.rs` holds no marker on its file's module (its `//!` line 1 is a
//! mention; its `//!` marker at 44:9 binds the inline `mod probe`, an item
//! today), so its `--file` answer stays as 0.53.1 printed it and SF1's
//! module case is code-index's `lib.rs` (`//! @implements SLAB-SHEET@1`)
//! and file-claims' `lib.rs` and `lamps.rs`. R2 the A2 byte identity is
//! pinned by the unchanged goldens: code-index `twins.rs`, verify-ecs
//! `stamina.rs`, file-claims `tides.rs`.
//!
//! Over scratch copies; the fixtures are only read. Non-Latin characters
//! are Unicode escapes (ADR-0024).

#![cfg(unix)]

mod common;
mod symbol_reads_common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use specengine_cli::{
    Env, Globals, OUTPUT_CAP_CHARS, SymbolTarget, SymbolsForm, SymbolsRequest, symbols,
};
use specengine_store::{SqliteIndex, StoredMarker};

use common::{Scratch, data_dir, fixture, read_text, repository_root, spec, write};
use symbol_reads_common::{
    TARGETS, args_of, as_strs, both, copy, lines_of, percents_as_f64, stdout_of, symbols_json,
};

/// The fixture of the slice and its slug.
const FIXTURE: &str = "file-claims";
const SLUG: &str = "buoy-yard";

/// code-index (6a-2's corpus) and its slug.
const CODE_INDEX: &str = "code-index";
const CODE_INDEX_SLUG: &str = "inkwell";

/// The fixtures with `[code]` the spec names for the oracle (SF4).
const NAMED: [&str; 10] = [
    "anchor-states",
    "code-a",
    "code-bevy",
    "code-claims",
    "code-index",
    "impact",
    "marker-position",
    "promote-mini",
    "verify-ecs",
    "verify-tests",
];

/// The code-file summary of file-claims as it stands.
const CODE: &str = "code files 5 (.rs 3, .ron 2), skipped 0";

/// The fixture's lamps file: a marked module, items, two markers bound to
/// nothing (in a body, on a broken item).
const LAMPS: &str = "crates/yard/src/lamps.rs";

/// The fixture's RON file: the root, a merged ambiguous path, two values
/// on one line, a marker before the closer.
const YARD_RON: &str = "data/yard.ron";

// ------------------------------------------------------------- helpers

/// `fixtures/<name>/expected.json`.
fn expected_of(name: &str) -> Value {
    serde_json::from_str(&read_text(&fixture(name), "expected.json"))
        .unwrap_or_else(|error| panic!("fixtures/{name}/expected.json: {error}"))
}

/// The golden of `reads.symbols` named `case` in `all`.
fn case(all: &Value, case: &str) -> Value {
    all["reads"]["symbols"]
        .as_array()
        .expect("reads.symbols")
        .iter()
        .find(|entry| entry["case"] == case)
        .cloned()
        .unwrap_or_else(|| panic!("no reads.symbols case {case}"))
}

/// An item's `name` (its last qpath segment) and `discriminator` (none in
/// file-claims), for the JSON derived from a golden's text.
fn stored_name(_path: &str, qpath: &str) -> Value {
    let name = qpath.rsplit("::").next().expect("a segment");
    json!({"name": name, "discriminator": null})
}

/// The library's environment over `root` with `home`.
fn env(root: &Path, home: &Path) -> (Env, Globals) {
    (
        Env {
            cwd: root.to_path_buf(),
            home: Some(home.as_os_str().to_owned()),
            xdg_data_home: None,
        },
        Globals {
            root: Some(root.to_path_buf()),
            config: None,
        },
    )
}

/// `spec symbols --file path` in process: the outcome, uncut.
fn library_file(root: &Path, home: &Path, path: &str) -> Vec<SymbolTarget> {
    let (env, globals) = env(root, home);
    let outcome = symbols(
        &env,
        &globals,
        &SymbolsRequest {
            form: SymbolsForm::File(path.to_owned()),
        },
    )
    .unwrap_or_else(|error| panic!("symbols --file {path}: {error:?}"));
    assert_eq!(outcome.total, outcome.symbols.len(), "{path}: total");
    outcome.symbols
}

/// Every golden of `entries` in `root`: text byte for byte, stderr empty,
/// exit 0; the JSON derived from the text; every `also` vector's text the
/// same. Failures are collected.
fn check_goldens(root: &Path, home: &Path, entries: &[Value]) -> Vec<String> {
    let mut failures = Vec::new();
    for entry in entries {
        let name = entry["case"].as_str().expect("a case");
        let args = args_of(&entry["args"]);
        let (text, json_run) = both(home, root, &as_strs(&args));
        let want = stdout_of(entry);
        if (text.code, text.stdout.as_str(), text.stderr.as_str()) != (0, want.as_str(), "") {
            failures.push(format!(
                "{name}: spec {args:?}\n{}--- want\n{want}",
                text.show()
            ));
            continue;
        }
        let wanted = symbols_json(&lines_of(entry), &entry["json"], &stored_name);
        json_run.code(0);
        let got = json_run.json();
        if percents_as_f64(&got) != percents_as_f64(&wanted) {
            failures.push(format!(
                "{name}: spec --json {args:?}\n--- got\n{}\n--- want\n{}",
                serde_json::to_string_pretty(&got).expect("JSON"),
                serde_json::to_string_pretty(&wanted).expect("JSON")
            ));
        }
        for target in got["symbols"].as_array().into_iter().flatten() {
            assert!(
                TARGETS.contains(&target["target"].as_str().unwrap_or("")),
                "{name}: target {}",
                target["target"]
            );
        }
        for also in entry["also"].as_array().into_iter().flatten() {
            let other = args_of(also);
            let run = spec(home, root, &as_strs(&other));
            if run.code != 0 || run.stdout != want {
                failures.push(format!(
                    "{name}: spec {other:?} prints otherwise than {args:?}\n{}",
                    run.show()
                ));
            }
        }
    }
    failures
}

/// `spec --json <args>` in `root`, answered.
fn json_of(home: &Path, root: &Path, args: &[&str]) -> Value {
    let mut json_args = vec!["--json"];
    json_args.extend(args);
    let run = spec(home, root, &json_args);
    run.code(0);
    assert_eq!(run.stderr, "", "{}", run.show());
    run.json()
}

/// The store of `root` indexed under `home`, opened.
fn store(home: &Path, root: &Path, slug: &str) -> SqliteIndex {
    SqliteIndex::open(data_dir(home).join(format!("{slug}.db")), slug, root)
        .unwrap_or_else(|error| panic!("open the index of {slug}: {error}"))
}

/// Every stored marker of `root`'s index, from the store alone.
fn stored_markers(home: &Path, root: &Path, slug: &str) -> Vec<StoredMarker> {
    store(home, root, slug)
        .code_refs()
        .expect("code_refs")
        .expect("code is indexed")
        .markers
}

/// A marker's key in the oracle: (relation, written ID, line, column).
type Key = (String, String, u64, u64);

fn stored_key(marker: &StoredMarker) -> Key {
    (
        marker.relation.clone(),
        marker.id.clone(),
        u64::from(marker.line),
        u64::from(marker.column),
    )
}

/// A JSON binding's key.
fn json_key(binding: &Value) -> Key {
    (
        binding["relation"].as_str().expect("relation").to_owned(),
        binding["id"].as_str().expect("id").to_owned(),
        binding["line"].as_u64().expect("line"),
        binding["column"].as_u64().expect("column"),
    )
}

/// The keys of `markers`, in their order.
fn keys_of<'a>(markers: impl IntoIterator<Item = &'a StoredMarker>) -> Vec<Key> {
    markers.into_iter().map(stored_key).collect()
}

/// The keys of a JSON target's bindings, in their order.
fn binding_keys(target: &Value) -> Vec<Key> {
    target["bindings"]
        .as_array()
        .expect("bindings")
        .iter()
        .map(json_key)
        .collect()
}

/// The markers of `path` among `markers`, by (line, column).
fn markers_in<'a>(markers: &'a [StoredMarker], path: &str) -> Vec<&'a StoredMarker> {
    let mut found: Vec<&StoredMarker> = markers.iter().filter(|m| m.path == path).collect();
    found.sort_by_key(|marker| (marker.line, marker.column));
    found
}

/// Whether a stored marker binds its file's module (`module`, no item).
fn on_file_module(marker: &StoredMarker) -> bool {
    marker.binding.binding == "module" && marker.binding.symbol.is_none()
}

/// Whether a stored marker is bound to nothing.
fn bound_to_nothing(marker: &StoredMarker) -> bool {
    ["unanchored", "cannot_verify", "file"].contains(&marker.binding.binding.as_str())
}

/// The value path a stored RON marker is anchored to.
fn ron_path(marker: &StoredMarker) -> Option<&str> {
    ["ron", "ron_ambiguous"]
        .contains(&marker.binding.binding.as_str())
        .then(|| marker.binding.anchor.as_deref().unwrap_or_default())
}

/// The null keys of a module, RON or `file` target ("Data", Targets).
const NULL_KEYS: [&str; 12] = [
    "name",
    "discriminator",
    "item_kind",
    "end_line",
    "signature",
    "ambiguity",
    "layer",
    "tier",
    "mentions",
    "c_state",
    "moniker",
    "agrees",
];

fn assert_bare(target: &Value, context: &str) {
    for key in NULL_KEYS {
        assert_eq!(
            target.get(key),
            Some(&Value::Null),
            "{context}: `{key}` null on a {} target: {target}",
            target["target"]
        );
    }
}

// ---------------------------------------------------------- goldens

/// SF1-SF3, SF5 over file-claims: every `reads.symbols` golden of its
/// `expected.json` (the file form with every place, a marked module, items
/// only, a RON file, RON `--at` at line 1, a middle line, the last marker's
/// line and past the end, an unmarked RON file, Rust `--at` in a body, on
/// the module marker's line and on the broken item, `--node` reaching a
/// `file` target, a RON `file` target, a module beside a merged RON path).
/// M: no module target; zero rows for a RON file; RON targets by qpath
/// alone or by column; `Place::Nothing` skipped; a module target in Rust
/// `--at`.
#[test]
fn file_claims_goldens() {
    let scratch = Scratch::new("sf-goldens");
    let root = copy(&scratch, FIXTURE, "file-claims");
    let home = scratch.home("h");
    let all = expected_of(FIXTURE);
    let entries = all["reads"]["symbols"]
        .as_array()
        .expect("reads.symbols")
        .clone();
    assert!(entries.len() >= 13, "every place and form is pinned");
    let failures = check_goldens(&root, &home, &entries);
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

/// SF1-SF3, SF5 over a code-index copy: file-claims' `code_index`
/// goldens (`lib.rs` with its module marked, `broken.rs` with a
/// `cannot_verify` marker, `data/inks.ron`, RON `--at` at lines 1, 4, 7
/// and past the end, `--node QUILL-02`). M: as [`file_claims_goldens`].
#[test]
fn code_index_goldens() {
    let scratch = Scratch::new("sf-code-index");
    let root = copy(&scratch, CODE_INDEX, "code-index");
    let home = scratch.home("h");
    let all = expected_of(FIXTURE);
    let entries = all["code_index"]["symbols"]
        .as_array()
        .expect("code_index.symbols")
        .clone();
    assert_eq!(entries.len(), 5, "the five code-index cases");
    let failures = check_goldens(&root, &home, &entries);
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

/// SF1: the module target comes first, holds exactly the markers binding
/// the file's module (from the store), its unprinted keys `null`; the
/// items that follow are what `--file` printed before, each the same
/// object `--at <its first line>` lists (one item reader, unchanged).
/// Over file-claims' `lib.rs` and `lamps.rs` and code-index's `lib.rs`
/// (R1). A file with no marked module and nothing bound to nothing has no
/// module or `file` target (file-claims `tides.rs`, code-index
/// `twins.rs`). M: no module target in the file form.
#[test]
fn sf1_the_module_target_is_first_and_holds_the_module_markers() {
    let scratch = Scratch::new("sf1-module");
    for (fixture_name, slug, marked, unmarked) in [
        (
            FIXTURE,
            SLUG,
            &["crates/yard/src/lib.rs", LAMPS][..],
            "crates/yard/src/tides.rs",
        ),
        (
            CODE_INDEX,
            CODE_INDEX_SLUG,
            &["crates/inkwell/src/lib.rs"][..],
            "crates/inkwell/src/twins.rs",
        ),
    ] {
        let root = copy(&scratch, fixture_name, fixture_name);
        let home = scratch.home(fixture_name);
        spec(&home, &root, &["index"]).code(0);
        let markers = stored_markers(&home, &root, slug);
        for path in marked {
            let context = format!("{fixture_name} {path}");
            let document = json_of(&home, &root, &["symbols", "--file", path]);
            let targets = document["symbols"].as_array().expect("symbols");
            let first = &targets[0];
            assert_eq!(first["target"], json!("module"), "{context}: {first}");
            assert_eq!(first["path"], json!(path), "{context}");
            assert!(first["start_line"].is_null(), "{context}: {first}");
            assert_bare(first, &context);
            let want = keys_of(
                markers_in(&markers, path)
                    .into_iter()
                    .filter(|marker| on_file_module(marker)),
            );
            assert!(!want.is_empty(), "{context}: the fixture marks the module");
            assert_eq!(binding_keys(first), want, "{context}: the module's markers");
            assert_eq!(
                targets
                    .iter()
                    .filter(|target| target["target"] == json!("module"))
                    .count(),
                1,
                "{context}: one module target"
            );
            for item in targets.iter().filter(|target| target["target"] == "item") {
                let line = item["start_line"].as_u64().expect("an item's line");
                let at = json_of(
                    &home,
                    &root,
                    &["symbols", "--at", &format!("{path}:{line}")],
                );
                assert!(
                    at["symbols"]
                        .as_array()
                        .expect("symbols")
                        .iter()
                        .any(|listed| listed == item),
                    "{context}: {} as `--at` lists it",
                    item["qpath"]
                );
            }
        }
        let document = json_of(&home, &root, &["symbols", "--file", unmarked]);
        for target in document["symbols"].as_array().expect("symbols") {
            assert_eq!(
                target["target"],
                json!("item"),
                "{fixture_name} {unmarked}: items only: {target}"
            );
        }
    }
}

/// SF2: a RON file's targets, one per marked value path, each holding
/// every marker anchored there (the store's), `start_line` its first
/// marker's line, by (first marker line, qpath bytes), then the `file`
/// target; the fixture's order differs from qpath order and from column
/// order (so either mutation turns it red); the merged ambiguous path is
/// one target. M: zero rows for a RON file; order by qpath alone.
#[test]
fn sf2_ron_targets_by_first_marker_line_then_qpath() {
    let scratch = Scratch::new("sf2-ron");
    let root = copy(&scratch, FIXTURE, "file-claims");
    let home = scratch.home("h");
    spec(&home, &root, &["index"]).code(0);
    let markers = stored_markers(&home, &root, SLUG);
    let mine = markers_in(&markers, YARD_RON);
    let document = json_of(&home, &root, &["symbols", "--file", YARD_RON]);
    let targets = document["symbols"].as_array().expect("symbols");
    let ron: Vec<&Value> = targets
        .iter()
        .filter(|target| target["target"] == json!("ron"))
        .collect();
    let paths: BTreeSet<&str> = mine.iter().filter_map(|marker| ron_path(marker)).collect();
    assert_eq!(ron.len(), paths.len(), "M: zero rows. One target per path");
    assert!(
        mine.iter()
            .any(|marker| marker.binding.binding == "ron_ambiguous"),
        "the fixture holds a merged ambiguous path"
    );
    assert!(
        paths.contains("root"),
        "the fixture holds a root marker: {paths:?}"
    );
    for target in &ron {
        let qpath = target["qpath"].as_str().expect("qpath");
        let field = qpath
            .strip_prefix(&format!("{YARD_RON}#"))
            .unwrap_or_else(|| panic!("`<path>#<field path>`: {qpath}"));
        let anchored: Vec<&StoredMarker> = mine
            .iter()
            .copied()
            .filter(|marker| ron_path(marker) == Some(field))
            .collect();
        assert_eq!(
            binding_keys(target),
            keys_of(anchored.iter().copied()),
            "{qpath}"
        );
        assert_eq!(
            target["start_line"].as_u64(),
            anchored.iter().map(|marker| u64::from(marker.line)).min(),
            "{qpath}: its first marker's line"
        );
        assert_bare(target, qpath);
    }
    let order: Vec<(u64, &str)> = ron
        .iter()
        .map(|target| {
            (
                target["start_line"].as_u64().expect("a line"),
                target["qpath"].as_str().expect("qpath"),
            )
        })
        .collect();
    let mut sorted = order.clone();
    sorted.sort_by(|a, b| (a.0, a.1.as_bytes()).cmp(&(b.0, b.1.as_bytes())));
    assert_eq!(order, sorted, "by first marker line, then qpath bytes");
    let mut by_qpath = order.clone();
    by_qpath.sort_by(|a, b| a.1.as_bytes().cmp(b.1.as_bytes()));
    assert_ne!(order, by_qpath, "the fixture tells qpath order apart");
    let first_column = |target: &&Value| {
        target["bindings"][0]["column"]
            .as_u64()
            .expect("a first binding")
    };
    let mut by_column = ron.clone();
    by_column.sort_by_key(|target| (target["start_line"].as_u64(), first_column(target)));
    assert_ne!(
        by_column
            .iter()
            .map(|target| target["qpath"].clone())
            .collect::<Vec<_>>(),
        ron.iter()
            .map(|target| target["qpath"].clone())
            .collect::<Vec<_>>(),
        "the fixture tells column order apart (two paths on one line)"
    );
    let last = targets.last().expect("a last target");
    assert_eq!(last["target"], json!("file"), "the `file` target last");
    let calm = json_of(&home, &root, &["symbols", "--file", "data/calm.ron"]);
    assert_eq!(calm["symbols"], json!([]), "no marker, no row");
    assert_eq!(calm["total"], json!(0));
}

/// SF3: the `file` target holds every marker of the file bound to
/// nothing (the store's `unanchored` and `cannot_verify`), by line, last;
/// `--node` on the in-body marker's ID lists that same target, last among
/// its path's targets and before a later path's; a RON file's unanchored
/// marker lands on its own `file` target. M: `Place::Nothing` skipped in
/// the file form.
#[test]
fn sf3_markers_bound_to_nothing_are_one_file_target() {
    let scratch = Scratch::new("sf3-nothing");
    let root = copy(&scratch, FIXTURE, "file-claims");
    let home = scratch.home("h");
    spec(&home, &root, &["index"]).code(0);
    let markers = stored_markers(&home, &root, SLUG);
    for path in [LAMPS, YARD_RON] {
        let nothing: Vec<&StoredMarker> = markers_in(&markers, path)
            .into_iter()
            .filter(|marker| bound_to_nothing(marker))
            .collect();
        assert!(
            !nothing.is_empty(),
            "{path}: the fixture binds one to nothing"
        );
        let document = json_of(&home, &root, &["symbols", "--file", path]);
        let targets = document["symbols"].as_array().expect("symbols");
        let last = targets.last().expect("a target");
        assert_eq!(last["target"], json!("file"), "{path}: last: {last}");
        assert_eq!(last["qpath"], json!(path), "{path}");
        assert_eq!(last["path"], json!(path), "{path}");
        assert!(last["start_line"].is_null(), "{path}: {last}");
        assert_bare(last, path);
        assert_eq!(binding_keys(last), keys_of(nothing), "{path}: by line");
        assert_eq!(
            targets
                .iter()
                .filter(|target| target["target"] == json!("file"))
                .count(),
            1,
            "{path}: one `file` target"
        );
    }
    let words: BTreeSet<&str> = markers_in(&markers, LAMPS)
        .into_iter()
        .filter(|marker| bound_to_nothing(marker))
        .map(|marker| marker.binding.binding.as_str())
        .collect();
    assert_eq!(words, BTreeSet::from(["cannot_verify", "unanchored"]));

    let file = json_of(&home, &root, &["symbols", "--file", LAMPS]);
    let file_target = file["symbols"]
        .as_array()
        .expect("symbols")
        .last()
        .expect("a target")
        .clone();
    let node = json_of(&home, &root, &["symbols", "--node", "LAW-BEAM"]);
    let listed = node["symbols"].as_array().expect("symbols");
    let at = listed
        .iter()
        .position(|target| target == &file_target)
        .unwrap_or_else(|| panic!("--node LAW-BEAM lists the file target: {node}"));
    let in_path: Vec<usize> = listed
        .iter()
        .enumerate()
        .filter(|(_, target)| target["path"] == json!(LAMPS))
        .map(|(index, _)| index)
        .collect();
    assert_eq!(in_path.last(), Some(&at), "last among its path's: {node}");
    assert!(
        listed[at + 1..]
            .iter()
            .all(|target| target["path"].as_str() > Some(LAMPS)),
        "a later path's targets follow: {node}"
    );
    let drift = json_of(&home, &root, &["symbols", "--node", "LAW-DRIFT"]);
    let ron_file = json_of(&home, &root, &["symbols", "--file", YARD_RON]);
    assert_eq!(
        drift["symbols"],
        json!([ron_file["symbols"].as_array().expect("symbols").last()]),
        "a RON file's unanchored marker on its own `file` target"
    );
}

// ------------------------------------------------------------- SF4

/// Every fixture with a root `specengine.toml` holding `[code]`, with its
/// slug.
fn code_fixtures() -> Vec<(String, String)> {
    let mut found = Vec::new();
    for entry in fs::read_dir(repository_root().join("fixtures")).expect("fixtures/") {
        let dir = entry.expect("an entry").path();
        let Ok(text) = fs::read_to_string(dir.join("specengine.toml")) else {
            continue;
        };
        let table: toml::Table = text.parse().expect("a fixture config");
        if !table.contains_key("code") {
            continue;
        }
        let slug = table["project"]["slug"]
            .as_str()
            .expect("a slug")
            .to_owned();
        let name = dir
            .file_name()
            .expect("a name")
            .to_string_lossy()
            .into_owned();
        found.push((name, slug));
    }
    found.sort();
    found
}

/// The oracle over one indexed corpus: for every stored file, the
/// multiset of the library's uncut `--file` bindings equals the store's
/// markers of that file; a file the walk does not read (`--file` refuses
/// it) holds none. Returns (files, markers, missing, extra) and the
/// failures.
fn oracle(root: &Path, home: &Path, slug: &str) -> ((usize, usize, usize, usize), Vec<String>) {
    let refs = store(home, root, slug)
        .code_refs()
        .expect("code_refs")
        .expect("code is indexed");
    let mut by_path: BTreeMap<&str, BTreeMap<Key, usize>> = BTreeMap::new();
    for marker in &refs.markers {
        *by_path
            .entry(marker.path.as_str())
            .or_default()
            .entry(stored_key(marker))
            .or_default() += 1;
    }
    let (env, globals) = env(root, home);
    let mut failures = Vec::new();
    let (mut missing, mut extra, mut files) = (0, 0, 0);
    for file in &refs.files {
        let path = file.path.as_str();
        let want = by_path.remove(path).unwrap_or_default();
        let outcome = symbols(
            &env,
            &globals,
            &SymbolsRequest {
                form: SymbolsForm::File(path.to_owned()),
            },
        );
        let Ok(outcome) = outcome else {
            if !want.is_empty() {
                failures.push(format!(
                    "{path}: refused, yet stores {} markers",
                    want.len()
                ));
            }
            continue;
        };
        files += 1;
        let document = serde_json::to_value(&outcome).expect("the outcome serializes");
        if document["omitted"]["symbols"] != json!(0) {
            failures.push(format!(
                "{path}: a fixture file is cut: {}",
                document["omitted"]
            ));
        }
        let mut got: BTreeMap<Key, usize> = BTreeMap::new();
        for target in &outcome.symbols {
            for binding in &target.bindings {
                let key = (
                    binding.relation.to_owned(),
                    binding.id.clone(),
                    binding.line as u64,
                    binding.column as u64,
                );
                *got.entry(key).or_default() += 1;
            }
        }
        for (key, count) in &want {
            let have = got.get(key).copied().unwrap_or(0);
            if have < *count {
                missing += count - have;
                failures.push(format!("{path}: missing {key:?} ({have} of {count})"));
            }
        }
        for (key, count) in &got {
            let stored = want.get(key).copied().unwrap_or(0);
            if *count > stored {
                extra += count - stored;
                failures.push(format!("{path}: extra {key:?} ({count}, stored {stored})"));
            }
        }
    }
    for (path, keys) in by_path {
        failures.push(format!("{path}: markers of no stored file: {keys:?}"));
    }
    let markers = refs.markers.len();
    ((files, markers, missing, extra), failures)
}

/// SF4, the coverage oracle over every fixture with `[code]` (the ten the
/// spec names, file-claims, and any added later), counts printed. Not
/// vacuous: together they store markers on items, on files' modules, on
/// RON values (`ron`, `ron_ambiguous`) and bound to nothing (`unanchored`,
/// `cannot_verify`). M: any one place (module, RON, nothing) dropped from
/// the file form.
#[test]
fn sf4_every_stored_marker_sits_in_exactly_one_file_target() {
    let fixtures = code_fixtures();
    let names: BTreeSet<&str> = fixtures.iter().map(|(name, _)| name.as_str()).collect();
    for name in NAMED.iter().chain([&FIXTURE]) {
        assert!(names.contains(name), "{name} has [code]: {names:?}");
    }
    let mut failures = Vec::new();
    let mut words: BTreeSet<String> = BTreeSet::new();
    let mut total = (0, 0, 0, 0);
    for (name, slug) in &fixtures {
        let scratch = Scratch::new(&format!("sf4-{name}"));
        let root = copy(&scratch, name, name);
        let home = scratch.home("h");
        spec(&home, &root, &["index"]).code(0);
        for marker in stored_markers(&home, &root, slug) {
            let word = if on_file_module(&marker) {
                "module (file)".to_owned()
            } else {
                marker.binding.binding.clone()
            };
            words.insert(word);
        }
        let ((files, markers, missing, extra), found) = oracle(&root, &home, slug);
        println!(
            "[sf4] {name}: files {files}, markers {markers}, missing {missing}, extra {extra}"
        );
        total = (
            total.0 + files,
            total.1 + markers,
            total.2 + missing,
            total.3 + extra,
        );
        failures.extend(found.into_iter().map(|line| format!("{name}: {line}")));
    }
    println!(
        "[sf4] total: files {}, markers {}, missing {}, extra {}",
        total.0, total.1, total.2, total.3
    );
    for word in [
        "item",
        "module (file)",
        "ron",
        "ron_ambiguous",
        "unanchored",
        "cannot_verify",
    ] {
        assert!(
            words.contains(word),
            "no fixture stores a `{word}` marker: {words:?}"
        );
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ------------------------------------------------------------- SF5

/// SF5: `--at` on a RON file at line 1, at its last marker's line and past
/// its end each answers `--file`'s targets and total, `form` `at`, `line`
/// the given L; line 0 stays exit 2. A Rust `--at` lists no module and no
/// `file` target on any line of a file that has both. M: zero rows for
/// RON `--at`; a module target in Rust `--at`.
#[test]
fn sf5_at_on_a_ron_file_is_the_file_form() {
    let scratch = Scratch::new("sf5-at");
    let root = copy(&scratch, FIXTURE, "file-claims");
    let home = scratch.home("h");
    let file = json_of(&home, &root, &["symbols", "--file", YARD_RON]);
    assert_eq!(
        file["symbols"]
            .as_array()
            .expect("symbols")
            .iter()
            .filter(|target| target["target"] == json!("ron"))
            .count(),
        6,
        "M: zero rows for a RON file. Its six marked value paths: {file}"
    );
    let text = read_text(&root, YARD_RON);
    let lines = text.lines().count();
    let last_marker = text
        .lines()
        .enumerate()
        .filter(|(_, line)| line.contains("@configures"))
        .map(|(at, _)| at + 1)
        .last()
        .expect("a marker line");
    for line in [1, last_marker, lines + 20] {
        let at = json_of(
            &home,
            &root,
            &["symbols", "--at", &format!("{YARD_RON}:{line}")],
        );
        assert_eq!(at["form"], json!("at"), "{line}");
        assert_eq!(at["line"], json!(line), "{line}");
        assert_eq!(at["path"], json!(YARD_RON), "{line}");
        assert_eq!(at["symbols"], file["symbols"], "{line}: --file's targets");
        assert_eq!(at["total"], file["total"], "{line}");
        assert_eq!(at["omitted"], file["omitted"], "{line}");
    }
    let zero = spec(&home, &root, &["symbols", "--at", &format!("{YARD_RON}:0")]);
    zero.code(2);
    assert_eq!(zero.stdout, "", "{}", zero.show());

    let rust_lines = read_text(&root, LAMPS).lines().count();
    for line in 1..=rust_lines + 1 {
        let at = json_of(
            &home,
            &root,
            &["symbols", "--at", &format!("{LAMPS}:{line}")],
        );
        for target in at["symbols"].as_array().expect("symbols") {
            assert_eq!(
                target["target"],
                json!("item"),
                "{LAMPS}:{line}: Rust `--at` lists items only: {target}"
            );
        }
    }
}

// ------------------------------------------------------------- SF6

/// The number of items of the test-built file.
const MANY: usize = 400;

/// The test-built file's path and its module's qpath.
const MANY_PATH: &str = "crates/yard/src/many.rs";
const MANY_MODULE: &str = "crates/yard::many";

/// The `n`th item's name.
fn many_name(n: usize) -> String {
    format!("buoy_system_with_a_rather_long_name_number_{n:04}")
}

/// The test-built file: two module doc lines (the second `//! @implements
/// LAW-YARD@1` when `marked`), a blank line, [`MANY`] one-line items, the
/// last one after a comment line (`// @implements LAW-BEAM@1` when
/// `marked`). Line numbers are the same either way.
fn many_text(marked: bool) -> String {
    let mut text = String::from("//! Many buoys, one system each.\n");
    text.push_str(if marked {
        "//! @implements LAW-YARD@1\n"
    } else {
        "//! No claim on the module.\n"
    });
    text.push('\n');
    for n in 0..MANY {
        if n + 1 == MANY {
            text.push_str(if marked {
                "// @implements LAW-BEAM@1\n"
            } else {
                "// The last buoy.\n"
            });
        }
        text.push_str(&format!("pub fn {}() -> u32 {{ {n} }}\n", many_name(n)));
    }
    text
}

/// The `n`th item's line in [`many_text`].
fn many_line(n: usize) -> usize {
    if n + 1 == MANY { 4 + n + 1 } else { 4 + n }
}

/// The text lines of each target of `--file` [`MANY_PATH`], in the form's
/// order, and whether it is marked, derived from the file as written.
fn many_targets(marked: bool) -> Vec<(Vec<String>, bool)> {
    let mut targets = Vec::new();
    if marked {
        targets.push((
            vec![
                format!("{MANY_MODULE} | module | {MANY_PATH}"),
                "  implements | 2:5 | LAW-YARD@1 | resolved | current | default | LAW-YARD"
                    .to_owned(),
            ],
            true,
        ));
    }
    for n in 0..MANY {
        let line = many_line(n);
        let mut lines = vec![
            format!(
                "{MANY_MODULE}::{} | function_item | {MANY_PATH}:{line}-{line} | layer a | mentions 0",
                many_name(n)
            ),
            format!("  sig pub fn {}() -> u32", many_name(n)),
        ];
        let last = n + 1 == MANY;
        if marked && last {
            lines.push(format!(
                "  implements | {}:4 | LAW-BEAM@1 | resolved | current | default | LAW-BEAM",
                line - 1
            ));
        }
        targets.push((lines, marked && last));
    }
    targets
}

/// The characters a target takes in the text, its line ends counted.
fn size(lines: &[String]) -> usize {
    lines.iter().map(|line| line.chars().count() + 1).sum()
}

/// "Data", Cap, computed here from the targets: (1) the marked targets in
/// the form's order, each kept when it fits in what is left, the first
/// always; (2) the unmarked by `ord` while they fit (the first always when
/// nothing is kept yet). The kept indexes, in the form's order.
fn cap_rule(targets: &[(Vec<String>, bool)]) -> Vec<usize> {
    let mut kept = BTreeSet::new();
    let mut used = 0usize;
    for (index, (lines, marked)) in targets.iter().enumerate() {
        if !marked {
            continue;
        }
        let size = size(lines);
        if kept.is_empty() || used + size <= OUTPUT_CAP_CHARS {
            kept.insert(index);
            used += size;
        }
    }
    for (index, (lines, marked)) in targets.iter().enumerate() {
        if *marked {
            continue;
        }
        let size = size(lines);
        if !kept.is_empty() && used + size > OUTPUT_CAP_CHARS {
            break;
        }
        kept.insert(index);
        used += size;
    }
    kept.into_iter().collect()
}

/// 0.53.1's cut: whole targets in order while they fit, the first always.
fn prefix_rule(targets: &[(Vec<String>, bool)]) -> Vec<usize> {
    let mut used = 0usize;
    let mut kept = Vec::new();
    for (index, (lines, _)) in targets.iter().enumerate() {
        let size = size(lines);
        if index > 0 && used + size > OUTPUT_CAP_CHARS {
            break;
        }
        kept.push(index);
        used += size;
    }
    kept
}

/// The text `--file` prints for `kept` of `targets`.
fn capped_text(targets: &[(Vec<String>, bool)], kept: &[usize], code: &str) -> String {
    let mut text = String::new();
    for &index in kept {
        for line in &targets[index].0 {
            text.push_str(line);
            text.push('\n');
        }
    }
    let omitted = targets.len() - kept.len();
    if omitted > 0 {
        text.push_str(&format!("[truncated: {omitted} symbols not shown]\n"));
    }
    text.push_str(&format!(
        "symbols: {} of {}; {code}\n",
        kept.len(),
        targets.len()
    ));
    text
}

/// SF6: a test-built file of 400 items, its text far over
/// `OUTPUT_CAP_CHARS`, marked on its module and its last item: the text is
/// "Data"'s Cap computed here byte for byte (both marked targets kept, the
/// unmarked items filled by `ord`, printed in the form's order: the module
/// first, the last item last), the tail's k and `omitted.symbols` total
/// minus shown, the JSON's targets the printed ones, every cut target
/// unmarked (from the library's uncut outcome). The same file with no
/// marker prints 0.53.1's prefix cut byte for byte. M: the in-order cut.
#[test]
fn sf6_marked_targets_are_kept_first_under_the_cap() {
    let scratch = Scratch::new("sf6-cap");
    let root = copy(&scratch, FIXTURE, "file-claims");
    let lib = read_text(&root, "crates/yard/src/lib.rs");
    write(
        &root,
        "crates/yard/src/lib.rs",
        format!("{lib}\npub mod many;\n"),
    );
    let code = "code files 6 (.rs 4, .ron 2), skipped 0";
    for marked in [true, false] {
        write(&root, MANY_PATH, many_text(marked));
        let home = scratch.home(if marked { "marked" } else { "plain" });
        let targets = many_targets(marked);
        let whole: usize = targets.iter().map(|(lines, _)| size(lines)).sum();
        assert!(whole > 2 * OUTPUT_CAP_CHARS, "{whole}: far over the cap");
        let kept = if marked {
            cap_rule(&targets)
        } else {
            prefix_rule(&targets)
        };
        let want = capped_text(&targets, &kept, code);
        let (text, json_run) = both(&home, &root, &["symbols", "--file", MANY_PATH]);
        text.code(0);
        assert_eq!(text.stderr, "", "{}", text.show());
        if text.stdout != want {
            let have: Vec<&str> = text.stdout.lines().collect();
            let wanted: Vec<&str> = want.lines().collect();
            let first = have
                .iter()
                .zip(&wanted)
                .position(|(a, b)| a != b)
                .unwrap_or(have.len().min(wanted.len()));
            panic!(
                "marked {marked}: the text differs from line {} ({} lines, want {}):\n\
                 have {:?}\nwant {:?}\nhave tail {:?}\nwant tail {:?}",
                first + 1,
                have.len(),
                wanted.len(),
                have.get(first),
                wanted.get(first),
                &have[have.len().saturating_sub(3)..],
                &wanted[wanted.len().saturating_sub(3)..],
            );
        }
        json_run.code(0);
        let document = json_run.json();
        let listed: Vec<&str> = document["symbols"]
            .as_array()
            .expect("symbols")
            .iter()
            .map(|target| target["qpath"].as_str().expect("qpath"))
            .collect();
        let printed: Vec<String> = kept
            .iter()
            .map(|&index| {
                targets[index].0[0]
                    .split(" | ")
                    .next()
                    .expect("a qpath")
                    .to_owned()
            })
            .collect();
        assert_eq!(
            listed, printed,
            "marked {marked}: the JSON holds the printed ones"
        );
        assert_eq!(document["total"], json!(targets.len()), "marked {marked}");
        assert_eq!(
            document["omitted"],
            json!({"symbols": targets.len() - kept.len()}),
            "marked {marked}"
        );
        assert!(
            kept.len() < targets.len(),
            "marked {marked}: something is cut"
        );
        if marked {
            assert_eq!(listed.first(), Some(&MANY_MODULE), "the module first");
            let last = format!("{MANY_MODULE}::{}", many_name(MANY - 1));
            assert_eq!(
                listed.last().copied(),
                Some(last.as_str()),
                "M: the in-order cut. The marked last item printed last"
            );
            let outcome = library_file(&root, &home, MANY_PATH);
            assert_eq!(
                outcome.len(),
                targets.len(),
                "the library's outcome is uncut"
            );
            let shown: BTreeSet<&str> = listed.iter().copied().collect();
            for target in &outcome {
                if !shown.contains(target.qpath.as_str()) {
                    assert!(
                        target.bindings.is_empty(),
                        "a cut target is unmarked: {}",
                        target.qpath
                    );
                }
            }
        } else {
            assert_eq!(kept, (0..kept.len()).collect::<Vec<_>>(), "a prefix");
        }
    }
}

/// The fixture file list the goldens' summary counts: 3 `.rs`, 2 `.ron`.
#[test]
fn the_fixture_holds_the_counted_code_files() {
    let root = fixture(FIXTURE);
    let mut found: Vec<PathBuf> = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).expect("a directory").flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path
                .extension()
                .is_some_and(|ext| ext == "rs" || ext == "ron")
            {
                out.push(path);
            }
        }
    }
    for code_root in ["crates", "data"] {
        walk(&root.join(code_root), &mut found);
    }
    let rs = found
        .iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .count();
    assert_eq!((found.len(), rs, found.len() - rs), (5, 3, 2), "{CODE}");
    let all = expected_of(FIXTURE);
    for entry in all["reads"]["symbols"].as_array().expect("symbols") {
        let last = lines_of(entry).pop().expect("a summary");
        assert!(last.ends_with(CODE), "{}: {last}", entry["case"]);
    }
    let _ = case(&all, "file_every_place");
}
