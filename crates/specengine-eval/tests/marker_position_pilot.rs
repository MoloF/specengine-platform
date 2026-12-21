//! docs/features/marker-position.md "Acceptance criteria" MP6 (code-claims
//! S1, RM-0151): both pilots, manual, the owner's run, never CI
//! (`#[ignore]`). Every comment of the walked `.rs` and `.ron` files (the
//! `[code]` walk of `SPECENGINE_CODE_ROOTS_<A|B>`: regular files under the
//! roots, `.`-names and symlinks skipped, no exclude; a Rust file's comments
//! as `bind_file` hands them on, a RON file's as `comment_anchors` does) is
//! scanned by `markers_in` and by a copy of the 0.52.3 rule kept below
//! ([`rule_0_52_3`]); markers are keyed (file, line, relation, token).
//! Asserted: added 0; each removed key's keyword stands after other text on
//! its line (category `prose`), every other category (`line_start`: first
//! on its line after the opener; `chained`: right after a kept marker's
//! head) 0; `specengine-eval code-index`'s `markers.prose_keywords` equals
//! the removed count and its `markers.total` the markers kept (the scan
//! walks what the index stores). Read-only as `tests/pilot/mod.rs` proves it
//! (`git status` and the listing of the scheme's and the code roots, before
//! and after; the child given only `PATH`, an empty scratch `HOME`, the
//! label's corpus and scheme variables, the roots and a cargo stand-in).
//!
//! Printed, counts only: files, comments, markers by either rule, kept,
//! added, removed by category, the removed keys whose line opens with a
//! literal run the opener list does not take (`/***`, `///!`, `//!!`, a
//! `**` continuation: the code review's caveat), the eval's two counts. Nothing here names a
//! pilot; its paths come only from the variables (the scheme: `SPECENGINE_
//! SCHEME_<A|B>`, else the corpus root's `specengine.toml`, with `[paths]`):
//!
//! ```text
//! cargo nextest run -p specengine-eval --test marker_position_pilot --no-run
//! SPECENGINE_PILOT_A=… SPECENGINE_CODE_ROOTS_A=dir,dir \
//!   perl -e 'alarm 1800; exec @ARGV' cargo nextest run -p specengine-eval \
//!   --test marker_position_pilot mp6_pilot_a --run-ignored only --no-capture
//! ```
//!
//! (B alike.) It fails, never skips, naming an unset variable. Measured on
//! 2026-12-20 before the change: on the pilot with 288 markers, 20 prose,
//! all `dangling`; the 268 others are expected kept. The unignored tests
//! run the same helper over a scratch git copy of `fixtures/marker-position`
//! (removed 2, both `prose`; `expected.json` `eval`) and pin the copy of
//! the 0.52.3 rule and the categories on crafted comments.

#![cfg(unix)]

mod pilot;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;
use specengine_code::{RustParser, bind_file, comment_anchors, markers_in};

/// A copy of the marker grammar as 0.52.3 shipped it
/// (`crates/specengine-code/src/markers.rs` at the tag, `markers_in`): a
/// keyword anywhere in a comment, the note up to the next keyword. Only
/// what a key and a category need is kept: the relation, the `@`'s offset,
/// the token's range and where the marker's head ends (keyword, ID with its
/// rev, a level list closed or not).
mod rule_0_52_3 {
    use std::ops::Range;

    use specengine_code::Relation;

    pub struct OldMarker {
        pub relation: Relation,
        pub offset: usize,
        pub token: Range<usize>,
        pub head_end: usize,
    }

    pub fn markers_in(comment: &str) -> Vec<OldMarker> {
        let mut found = Vec::new();
        let mut at = 0;
        while let Some(relative) = comment[at..].find('@') {
            let start = at + relative;
            at = start + 1;
            let Some((relation, keyword_end)) = keyword_at(comment, at) else {
                continue;
            };
            let line_end = comment[keyword_end..]
                .find('\n')
                .map_or(comment.len(), |n| keyword_end + n);
            let line = &comment[keyword_end..line_end];
            let id_start = keyword_end + (line.len() - line.trim_start().len());
            let id_end = ends_at(comment, id_start, line_end, true);
            let token_end = ends_at(comment, id_start, line_end, false);
            let mut cursor = id_end;
            if token_end > cursor && comment[cursor..line_end].starts_with('@') {
                cursor = token_end;
            }
            // 0.52.3 went on from the head's end: after a closed list, after
            // `ID[@rev]`, or at the stop of an unclosed list.
            let head_end = match level_list(comment, cursor, line_end) {
                None => cursor,
                Some(Ok(after) | Err(after)) => after,
            };
            found.push(OldMarker {
                relation,
                offset: start,
                token: id_start..token_end,
                head_end,
            });
            at = head_end;
        }
        found
    }

    fn ends_at(text: &str, from: usize, to: usize, at_ends: bool) -> usize {
        let rest = &text[from..to];
        for (index, c) in rest.char_indices() {
            let at_stops = c == '@' && (at_ends || keyword_at(text, from + index + 1).is_some());
            if c.is_whitespace() || at_stops || c == '[' {
                return from + index;
            }
            if c == '*' && rest[index + 1..].starts_with('/') {
                return from + index;
            }
        }
        to
    }

    /// `None` without a `[` after blanks; `Ok(after the ])`; `Err(stop)` at
    /// the line end, a `*/` or the next keyword.
    fn level_list(text: &str, from: usize, line_end: usize) -> Option<Result<usize, usize>> {
        let bytes = text.as_bytes();
        let mut open = from;
        while open < line_end && matches!(bytes[open], b' ' | b'\t') {
            open += 1;
        }
        if open >= line_end || bytes[open] != b'[' {
            return None;
        }
        let mut at = open + 1;
        while at < line_end {
            match bytes[at] {
                b']' => return Some(Ok(at + 1)),
                b'*' if bytes.get(at + 1) == Some(&b'/') => return Some(Err(at)),
                b'@' if keyword_at(text, at + 1).is_some() => return Some(Err(at)),
                _ => at += 1,
            }
        }
        Some(Err(line_end))
    }

    pub fn keyword_at(text: &str, at: usize) -> Option<(Relation, usize)> {
        let rest = text.get(at..)?;
        Relation::ALL.iter().copied().find_map(|relation| {
            let word = relation.as_str();
            let after = rest.strip_prefix(word)?;
            after
                .chars()
                .next()
                .is_none_or(char::is_whitespace)
                .then_some((relation, at + word.len()))
        })
    }
}

use rule_0_52_3::OldMarker;

/// The category of the keyword of `old[index]` (one comment's markers by
/// the 0.52.3 rule), by the spec's position rule restated here
/// (docs/features/marker-position.md "Acceptance criteria" MP6, its rule):
/// `line_start` (first non-blank text of its line after the opener: `//`
/// with any further `/` or one `!`, `/*`, `/**`, `/*!`; a later line of a
/// block after blanks and at most one `*`), `chained` (only blanks after
/// the head of the marker before it on its line, itself kept), else
/// `prose`. `kept[j]` says whether `old[j]` stands at a marker position.
fn category(comment: &str, old: &[OldMarker], index: usize, kept: &[bool]) -> &'static str {
    let offset = old[index].offset;
    let line_start = comment[..offset].rfind('\n').map_or(0, |n| n + 1);
    let lead = &comment[line_start..offset];
    let rest = if line_start == 0 {
        if let Some(after) = lead.strip_prefix("//") {
            after
                .strip_prefix('!')
                .unwrap_or_else(|| after.trim_start_matches('/'))
        } else if let Some(after) = lead.strip_prefix("/*") {
            after
                .strip_prefix('*')
                .or_else(|| after.strip_prefix('!'))
                .unwrap_or(after)
        } else {
            lead
        }
    } else {
        let after = lead.trim_start_matches([' ', '\t']);
        match after.strip_prefix('*') {
            Some(star) if !star.starts_with('/') => star,
            _ => after,
        }
    };
    if rest.trim_matches([' ', '\t']).is_empty() {
        return "line_start";
    }
    if index > 0 {
        let previous = &old[index - 1];
        if kept[index - 1]
            && previous.offset >= line_start
            && previous.head_end <= offset
            && comment[previous.head_end..offset]
                .chars()
                .all(|c| c == ' ' || c == '\t')
        {
            return "chained";
        }
    }
    "prose"
}

/// The categories of every 0.52.3 marker of one comment, in order.
fn categories(comment: &str, old: &[OldMarker]) -> Vec<&'static str> {
    let mut kept = Vec::with_capacity(old.len());
    let mut out = Vec::with_capacity(old.len());
    for index in 0..old.len() {
        let found = category(comment, old, index, &kept);
        kept.push(found != "prose");
        out.push(found);
    }
    out
}

/// Whether the line of `old`'s keyword opens with a literal run the
/// opener list of [`category`] does not take (`/***`, `///!`, `//!!` on a
/// comment's first line; `**` on a later line of a block): the code
/// review's caveat, so a real marker written that way is counted apart
/// instead of passing as prose unseen.
fn odd_opener(comment: &str, old: &OldMarker) -> bool {
    let line_start = comment[..old.offset].rfind('\n').map_or(0, |n| n + 1);
    let lead = comment[line_start..old.offset].trim_start_matches([' ', '\t']);
    if line_start == 0 {
        ["/***", "///!", "//!!"]
            .iter()
            .any(|run| lead.starts_with(run))
    } else {
        lead.starts_with("**")
    }
}

/// (file, line, relation, token).
type Key = (String, usize, &'static str, String);

/// What one scan counts; no path or ID leaves it.
#[derive(Debug, Default)]
struct Scan {
    rs_files: usize,
    ron_files: usize,
    /// Not UTF-8 (the walk's `skipped`) or no tree from the parser.
    skipped: usize,
    comments: usize,
    old: usize,
    new: usize,
    kept: usize,
    added: usize,
    removed: usize,
    removed_by_category: BTreeMap<&'static str, usize>,
    /// Removed keys whose line opens with a run [`odd_opener`] names.
    removed_odd_opener: usize,
}

/// Every regular `.rs` and `.ron` file under `roots` of `corpus` (a root
/// may be such a file), as the `[code]` walk lists them: `.`-names and
/// symlinks below a root skipped, root-relative `/` paths, byte-sorted,
/// repeats dropped.
fn walked(corpus: &Path, roots: &[String]) -> Vec<String> {
    fn code_file(name: &str) -> bool {
        name.ends_with(".rs") || name.ends_with(".ron")
    }
    fn walk(corpus: &Path, relative: &str, out: &mut Vec<String>) {
        let Ok(entries) = fs::read_dir(corpus.join(relative)) else {
            return;
        };
        for entry in entries.flatten() {
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if name.starts_with('.') {
                continue;
            }
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = format!("{relative}/{name}");
            if kind.is_dir() {
                walk(corpus, &path, out);
            } else if kind.is_file() && code_file(&name) {
                out.push(path);
            }
        }
    }
    let mut out = Vec::new();
    for root in roots {
        let root = root.trim().trim_end_matches('/');
        let Ok(metadata) = fs::symlink_metadata(corpus.join(root)) else {
            continue;
        };
        if metadata.is_dir() {
            walk(corpus, root, &mut out);
        } else if metadata.is_file() && code_file(root) {
            out.push(root.to_owned());
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The 1-based line of byte `at` of `text`.
fn line_of(text: &str, at: usize) -> usize {
    text.as_bytes()[..at]
        .iter()
        .filter(|&&b| b == b'\n')
        .count()
        + 1
}

/// Every comment of every walked file through both rules: the keys, the
/// counts and the categories of the removed keys.
fn scan(corpus: &Path, roots: &[String]) -> Scan {
    let mut scan = Scan::default();
    let mut parser = RustParser::new().expect("the Rust grammar loads");
    let mut old_keys: BTreeMap<Key, Vec<(&'static str, bool)>> = BTreeMap::new();
    let mut new_keys: BTreeMap<Key, usize> = BTreeMap::new();
    for file in walked(corpus, roots) {
        let Ok(text) = String::from_utf8(fs::read(corpus.join(&file)).expect("readable")) else {
            scan.skipped += 1;
            continue;
        };
        let ranges: Vec<std::ops::Range<usize>> = if file.ends_with(".rs") {
            let Some(binding) = bind_file(&mut parser, &text) else {
                scan.skipped += 1;
                continue;
            };
            scan.rs_files += 1;
            binding
                .comments
                .iter()
                .map(|comment| comment.range.clone())
                .collect()
        } else {
            scan.ron_files += 1;
            comment_anchors(&text)
                .into_iter()
                .map(|anchor| anchor.comment)
                .collect()
        };
        for range in ranges {
            let Some(comment) = text.get(range.clone()) else {
                continue;
            };
            scan.comments += 1;
            let old = rule_0_52_3::markers_in(comment);
            for (marker, category) in old.iter().zip(categories(comment, &old)) {
                let key = (
                    file.clone(),
                    line_of(&text, range.start + marker.offset),
                    marker.relation.as_str(),
                    comment[marker.token.clone()].to_owned(),
                );
                old_keys
                    .entry(key)
                    .or_default()
                    .push((category, odd_opener(comment, marker)));
            }
            scan.old += old.len();
            for marker in markers_in(comment) {
                let key = (
                    file.clone(),
                    line_of(&text, range.start + marker.offset),
                    marker.relation.as_str(),
                    marker.token(comment).to_owned(),
                );
                *new_keys.entry(key).or_default() += 1;
                scan.new += 1;
            }
        }
    }
    for (key, mut categories) in old_keys {
        let now = new_keys.get(&key).copied().unwrap_or(0);
        if now >= categories.len() {
            scan.kept += categories.len();
            continue;
        }
        scan.kept += now;
        // The removed ones of a key are its prose ones first: a non-prose
        // category counted here is a keyword the new rule lost.
        categories.sort_by_key(|(category, _)| *category != "prose");
        for (category, odd) in &categories[..categories.len() - now] {
            *scan.removed_by_category.entry(*category).or_default() += 1;
            scan.removed += 1;
            scan.removed_odd_opener += usize::from(*odd);
        }
    }
    scan.added = scan.new - scan.kept;
    scan
}

/// A scratch directory, removed on drop; unique per process and call.
struct Scratch(PathBuf);

static SCRATCHES: AtomicUsize = AtomicUsize::new(0);

impl Scratch {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "specengine-eval-marker-position-{name}-{}-{}",
            std::process::id(),
            SCRATCHES.fetch_add(1, Ordering::SeqCst)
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

/// One MP6 run's inputs.
struct Inputs {
    corpus: PathBuf,
    scheme: PathBuf,
    roots: Vec<String>,
}

/// A `SPECENGINE_CARGO` stand-in that never answers: `roles` is not
/// measured here, and the child must not reach rustup under the empty
/// `HOME`.
fn silent_cargo(dir: &Path) -> PathBuf {
    let path = dir.join("cargo-silent.sh");
    fs::write(&path, "#!/bin/sh\necho 'no cargo here' >&2\nexit 1\n").expect("the stand-in");
    use std::os::unix::fs::PermissionsExt as _;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("executable");
    path
}

/// The scan, then `specengine-eval code-index` read-only over the same
/// roots; the counts printed; the assertions of MP6. Returns the scan and
/// the eval's `markers`.
fn run(label: &str, suffix: &str, inputs: &Inputs) -> (Scan, Value) {
    let variables = pilot::variables(label);
    let scratch = Scratch::new(label);
    assert!(
        !scratch.0.starts_with(&inputs.corpus) && !inputs.corpus.starts_with(&scratch.0),
        "{label}: the scratch directory and the corpus must not nest"
    );
    let mut proof_roots = pilot::scheme_roots(&inputs.scheme, variables.scheme);
    proof_roots.extend(inputs.roots.iter().cloned());

    let before = pilot::proof(&inputs.corpus, &proof_roots);
    let scan = scan(&inputs.corpus, &inputs.roots);
    let after = pilot::proof(&inputs.corpus, &proof_roots);
    assert!(before == after, "{label}: the scan changed the corpus");

    let roots_value = PathBuf::from(inputs.roots.join(","));
    let roots_variable = format!("SPECENGINE_CODE_ROOTS_{suffix}");
    let cargo = silent_cargo(&scratch.0);
    let run_dir = scratch.0.join("run");
    fs::create_dir_all(&run_dir).expect("the run's scratch");
    let output = pilot::run_read_only_over(
        "code-index",
        label,
        &run_dir,
        &inputs.corpus,
        &proof_roots,
        &[
            (variables.corpus, inputs.corpus.as_path()),
            (variables.scheme, inputs.scheme.as_path()),
            (roots_variable.as_str(), roots_value.as_path()),
            ("SPECENGINE_CARGO", cargo.as_path()),
        ],
    );
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 stdout");
    let envelope: Value = serde_json::from_str(stdout.trim()).expect("one JSON envelope");
    let markers = envelope["result"]["markers"].clone();

    let categories: Vec<String> = scan
        .removed_by_category
        .iter()
        .map(|(category, count)| format!("{category} {count}"))
        .collect();
    println!(
        "[{label}] files: rs {}, ron {}, skipped {}; comments {}",
        scan.rs_files, scan.ron_files, scan.skipped, scan.comments
    );
    println!(
        "[{label}] markers: 0.52.3 {}, now {}; kept {}, added {}, removed {} ({})",
        scan.old,
        scan.new,
        scan.kept,
        scan.added,
        scan.removed,
        if categories.is_empty() {
            "none".to_owned()
        } else {
            categories.join(", ")
        }
    );
    println!(
        "[{label}] removed keys on a line opening with /***, ///!, //!! or a ** continuation: {}",
        scan.removed_odd_opener
    );
    println!(
        "[{label}] code-index markers: total {}, prose_keywords {}",
        markers["total"], markers["prose_keywords"]
    );

    assert_eq!(
        scan.added, 0,
        "{label}: a marker the 0.52.3 rule did not give"
    );
    let lost: usize = scan
        .removed_by_category
        .iter()
        .filter(|(category, _)| **category != "prose")
        .map(|(_, count)| count)
        .sum();
    assert_eq!(
        lost, 0,
        "{label}: removed keywords that stand at a marker position: {categories:?}"
    );
    assert_eq!(
        markers["prose_keywords"].as_u64(),
        Some(u64::try_from(scan.removed).expect("a count")),
        "{label}: code-index's prose_keywords is the removed count"
    );
    assert_eq!(
        markers["total"].as_u64(),
        Some(u64::try_from(scan.new).expect("a count")),
        "{label}: premise: the scan walks what the code index stores"
    );
    (scan, markers)
}

fn pilot_inputs(label: &str, suffix: &str) -> Inputs {
    let variables = pilot::variables(label);
    let corpus = pilot::required(variables.corpus, "the pilot's worktree");
    let corpus =
        fs::canonicalize(&corpus).unwrap_or_else(|error| panic!("{}: {error}", variables.corpus));
    let roots_variable = format!("SPECENGINE_CODE_ROOTS_{suffix}");
    let roots: Vec<String> = std::env::var(&roots_variable)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| panic!("set {roots_variable} to the code roots, comma-separated"))
        .split(',')
        .map(|root| root.trim().to_owned())
        .filter(|root| !root.is_empty())
        .collect();
    let scheme = pilot::optional(variables.scheme)
        .or_else(|| {
            let own = corpus.join("specengine.toml");
            own.is_file().then_some(own)
        })
        .unwrap_or_else(|| {
            panic!(
                "set {} to the pilot's scheme with [paths] (the corpus root holds no \
                 specengine.toml)",
                variables.scheme
            )
        });
    Inputs {
        corpus,
        scheme,
        roots,
    }
}

#[test]
#[ignore = "manual pilot run: SPECENGINE_PILOT_A, SPECENGINE_CODE_ROOTS_A (SPECENGINE_SCHEME_A or the corpus's specengine.toml)"]
fn mp6_pilot_a_markers_lose_only_prose() {
    run("pilot-a", "A", &pilot_inputs("pilot-a", "A"));
}

#[test]
#[ignore = "manual pilot run: SPECENGINE_PILOT_B, SPECENGINE_CODE_ROOTS_B (SPECENGINE_SCHEME_B or the corpus's specengine.toml)"]
fn mp6_pilot_b_markers_lose_only_prose() {
    run("pilot-b", "B", &pilot_inputs("pilot-b", "B"));
}

// ------------------------------------------------- the helper's own proof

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

/// MP6's helper over a scratch git copy of `fixtures/marker-position` (its
/// scheme copied outside it with its `[paths]`, `[code]` left out: the
/// roots come from the variable): the 0.52.3 rule gives three markers, the
/// rule now one; removed 2, both `prose`; code-index's `markers` is
/// `expected.json` `eval.markers`; the corpus only read.
#[test]
fn the_pilot_run_works_on_the_marker_position_copy() {
    let scratch = Scratch::new("fixture-corpus");
    let corpus = scratch.0.join("corpus");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/marker-position");
    copy(&fixture, &corpus);
    pilot::git_init(&corpus);
    let config = fs::read_to_string(corpus.join("specengine.toml")).expect("config");
    let at = config.find("\n[code]\n").expect("a [code] table");
    let scheme = scratch.0.join("scheme.toml");
    assert!(
        config[..at].contains("\n[paths]\n"),
        "the fixture's [paths]"
    );
    fs::write(&scheme, &config[..=at]).expect("the scheme copy");
    let inputs = Inputs {
        corpus: fs::canonicalize(&corpus).expect("the copy"),
        scheme,
        roots: vec!["src".to_owned()],
    };
    let (scan, markers) = run("pilot-a", "A", &inputs);
    assert_eq!((scan.rs_files, scan.ron_files, scan.skipped), (1, 0, 0));
    assert_eq!((scan.old, scan.new, scan.kept), (3, 1, 1), "{scan:?}");
    assert_eq!(scan.removed, 2, "{scan:?}");
    assert_eq!(scan.removed_odd_opener, 0, "{scan:?}");
    assert_eq!(
        scan.removed_by_category,
        BTreeMap::from([("prose", 2)]),
        "{scan:?}"
    );
    let expected: Value = serde_json::from_str(
        &fs::read_to_string(fixture.join("expected.json")).expect("expected.json"),
    )
    .expect("fixtures/marker-position/expected.json");
    assert_eq!(markers, expected["eval"]["markers"]);
    assert_eq!(
        markers["prose_keywords"], expected["prose_keywords"],
        "the fixture's prose keywords"
    );
}

/// The copy of the 0.52.3 rule takes a keyword anywhere (as 0.52.3 did:
/// `code_refs.rs`, `marker_tokens.rs` on that tag), its token and its head;
/// the categories follow the spec's position rule on crafted comments.
#[test]
fn the_old_rule_and_the_categories_are_the_specs() {
    let cases: [(&str, &[(&str, &str)]); 14] = [
        ("// @implements X", &[("X", "line_start")]),
        ("/// @implements X", &[("X", "line_start")]),
        ("//! @implements X", &[("X", "line_start")]),
        ("//// @implements X", &[("X", "line_start")]),
        ("/*! @implements X */", &[("X", "line_start")]),
        ("/**\n * @verifies X\n */", &[("X", "line_start")]),
        ("//\t@implements X", &[("X", "line_start")]),
        (
            "// @implements X [sig] @verifies Y",
            &[("X", "line_start"), ("Y", "chained")],
        ),
        (
            "// @implements X@@verifies Y",
            &[("X@", "line_start"), ("Y", "chained")],
        ),
        (
            "// @implements X@2 [sig @verifies Y",
            &[("X@2", "line_start"), ("Y", "chained")],
        ),
        (
            "// @implements X see @verifies Y",
            &[("X", "line_start"), ("Y", "prose")],
        ),
        (
            "// see @implements X @verifies Y",
            &[("X", "prose"), ("Y", "prose")],
        ),
        (
            "// C-1, criterion 2 (nothing to bind @verifies to).",
            &[("to).", "prose")],
        ),
        ("/**\n ** @implements X\n */", &[("X", "prose")]),
    ];
    for (comment, want) in cases {
        let old = rule_0_52_3::markers_in(comment);
        let got: Vec<(&str, &str)> = old
            .iter()
            .map(|marker| &comment[marker.token.clone()])
            .zip(categories(comment, &old))
            .collect();
        assert_eq!(got, want, "{comment:?}");
    }
    // 0.52.3's own outcome on the review's case: the keyword glued after an
    // `@` is a marker of its own (`marker_tokens.rs`).
    assert!(rule_0_52_3::keyword_at("@verifies X", 1).is_some());
    // The literal runs counted apart, and the ordinary openers not.
    for (comment, odd) in [
        ("/*** @implements X */", true),
        ("///! @implements X", true),
        ("//!! @implements X", true),
        ("/**\n ** @implements X\n */", true),
        ("/** @implements X */", false),
        ("//// @implements X", false),
        ("/**\n * @implements X\n */", false),
        ("// see @implements X", false),
    ] {
        let old = rule_0_52_3::markers_in(comment);
        assert_eq!(old.len(), 1, "{comment:?}");
        assert_eq!(odd_opener(comment, &old[0]), odd, "{comment:?}");
    }
}
