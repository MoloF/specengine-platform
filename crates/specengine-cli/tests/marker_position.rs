//! docs/features/marker-position.md "Acceptance criteria" MP4 (code-claims
//! S1, RM-0151): the reads follow the marker position with no code of
//! their own. Over copies of `fixtures/marker-position` (a library whose
//! `src/lib.rs` holds one marker at a marker position and two keywords in
//! prose: `criterion 2 (nothing to bind @verifies to)` and `TODO:
//! @implements LAW-A`), against its `expected.json`, derived by hand:
//!
//! - `spec refs LAW-A` (text and `--json`) lists one marker (line 1) and
//!   the two prose lines as mentions of `prose`'s item, byte for byte, the
//!   same on a repeat run and with CRLF line ends;
//! - `spec verify --json` over a git repository of the fixture lists exactly
//!   one row (`LAW-A`, line 1, `unlocked`) and no `bad_marker`;
//! - `spec index` stores one marker and two mentions.
//!
//! Named mutation: skip the mention scan for prose lines (mentions 0:
//! `mp4_refs_lists_one_marker_and_the_prose_as_mentions` red). On 0.52.3
//! the same files gave three markers and three verify rows (a `bad_marker
//! dangling` among them): `expected.json` `_comment`.

#![cfg(unix)]

mod code_index_common;
mod common;
mod lock_common;
mod verify_common;

use std::path::Path;

use serde_json::Value;

use code_index_common::{copy, counts_of, to_crlf};
use common::{Run, Scratch, fixture, read_text, spec};
use lock_common::LockRepo;
use verify_common::verify;

/// The fixture of this slice.
const FIXTURE: &str = "marker-position";

fn expected() -> Value {
    serde_json::from_str(&read_text(&fixture(FIXTURE), "expected.json"))
        .expect("fixtures/marker-position/expected.json is JSON")
}

/// `expected.json` `refs.text`: the lines, each ended.
fn expected_refs_text(expected: &Value) -> String {
    expected["refs"]["text"]
        .as_array()
        .expect("refs.text")
        .iter()
        .map(|line| format!("{}\n", line.as_str().expect("a line")))
        .collect()
}

/// `spec refs LAW-A` and `spec --json refs LAW-A` in `root`, both exit 0.
fn refs(home: &Path, root: &Path) -> (Run, Run) {
    let text = spec(home, root, &["refs", "LAW-A"]);
    text.code(0);
    let json = spec(home, root, &["--json", "refs", "LAW-A"]);
    json.code(0);
    (text, json)
}

/// MP4. M: skip the mention scan for prose lines (the two mention rows
/// gone, `mentions 0`). The marker of line 1 and nothing of lines 4-5 but
/// their mentions; the JSON every key of `docs/canon/spec-cli-refs.md`.
#[test]
fn mp4_refs_lists_one_marker_and_the_prose_as_mentions() {
    let expected = expected();
    let scratch = Scratch::new("mp4-refs");
    let root = copy(&scratch, FIXTURE, "marker-position");
    let home = scratch.home("h");
    let (text, json) = refs(&home, &root);
    assert_eq!(
        text.stdout,
        expected_refs_text(&expected),
        "{}",
        text.show()
    );
    assert_eq!(json.json(), expected["refs"]["json"], "{}", json.show());
    assert!(
        !text.stdout.contains("to)."),
        "the prose keyword's word is no marker token: {}",
        text.show()
    );

    // A repeat run in the same HOME, then a fresh HOME: the same bytes.
    let (again, again_json) = refs(&home, &root);
    assert_eq!(again.stdout, text.stdout, "a repeat run");
    assert_eq!(again_json.stdout, json.stdout, "a repeat run");
    let (fresh, fresh_json) = refs(&scratch.home("fresh"), &root);
    assert_eq!(fresh.stdout, text.stdout, "a fresh HOME");
    assert_eq!(fresh_json.stdout, json.stdout, "a fresh HOME");
}

/// MP4 with CRLF line ends: the same rows (lines and byte columns), the
/// position rule reading a line from its `\n`.
#[test]
fn mp4_refs_are_the_same_with_crlf_line_ends() {
    let expected = expected();
    let scratch = Scratch::new("mp4-crlf");
    let root = copy(&scratch, FIXTURE, "marker-position");
    to_crlf(&root, "src/lib.rs");
    assert!(read_text(&root, "src/lib.rs").contains("\r\n"), "premise");
    let (text, json) = refs(&scratch.home("h"), &root);
    assert_eq!(
        text.stdout,
        expected_refs_text(&expected),
        "{}",
        text.show()
    );
    assert_eq!(json.json(), expected["refs"]["json"], "{}", json.show());
}

/// MP4: `spec verify --json` over the fixture committed once lists exactly
/// the one row of `expected.json` (every key), and no row or line names
/// `bad_marker` (0.52.3's `verifies to).` was `bad_marker dangling`).
#[test]
fn mp4_verify_lists_one_row_and_no_bad_marker() {
    let expected = expected();
    let repo = LockRepo::of("mp4-verify", FIXTURE, "repo", &[]);
    let run = verify(&repo, &[]);
    let rows: Vec<Value> = run.rows().into_iter().cloned().collect();
    assert_eq!(
        Value::Array(rows),
        expected["verify"]["rows"],
        "{}",
        run.json_run.show()
    );
    assert!(
        run.rows_where(|row| row["state"] == "bad_marker")
            .is_empty(),
        "{}",
        run.json_run.show()
    );
    assert!(
        !run.text.stdout.contains("bad_marker") && !run.json_run.stdout.contains("bad_marker"),
        "{}\n{}",
        run.text.show(),
        run.json_run.show()
    );
}

/// MP4: the code index stores what the reads show, one marker and two
/// mentions (`spec index`'s code line).
#[test]
fn mp4_index_stores_one_marker_and_two_mentions() {
    let expected = expected();
    let scratch = Scratch::new("mp4-index");
    let root = copy(&scratch, FIXTURE, "marker-position");
    let run = spec(&scratch.home("h"), &root, &["index"]);
    run.code(0);
    let counts = counts_of(&run);
    for key in ["markers", "mentions"] {
        assert_eq!(
            counts[key],
            expected["index"][key].as_u64().expect("a count"),
            "{key}: {}",
            run.show()
        );
    }
    assert_eq!(counts["walked"], 1, "{}", run.show());
}
