//! docs/features/bundle-claims.md (RM-0152) "Acceptance criteria", the CLI
//! half: the bundle's layer 11 `claims` through the `spec` binary over
//! scratch git copies of `fixtures/code-claims` (`LAW-T` bound on `f` with
//! `@implements LAW-Y` and `@configures LAW-Z`, `g` in the same file with
//! `@implements LAW-W`; its `expected.json` worked out by hand from the
//! spec), and over `fixtures/spec-a`, `fixtures/spec-b` and `fixtures/code-a`
//! against [`BEFORE_FILE`], the bytes 0.52.3's `spec` printed. The fixtures
//! are only read; each copy has its own `HOME`.
//!
//! - BC1 [`bc1_same_item_then_same_file`]: `LAW-Y`, `LAW-Z`, `LAW-W` in
//!   that order, once each, `same_item`, `same_item`, `same_file`; each
//!   item's keys and values; `## Claims` the last layer, its lines as
//!   "Data" prints them. M: the same-file pass dropped.
//! - BC2 [`bc2_never_named`]: the target's section, the earlier layer's
//!   node, the dangling and queue IDs and the `verifies` co-claim in no
//!   claim item; `unresolved` 2, `verifies` 1. M: the earlier-layer
//!   exclusion dropped.
//! - BC3 [`bc3_every_claim_named_at_the_minimum`],
//!   [`bc3_the_line_names_at_most_claims_named_max`]: at the minimum each
//!   claim is placed, a tail name or in the claims line, first under `##
//!   Not included`; forty same-file claims name 32 and end `+8: spec
//!   symbols --file src/many.rs`. M: claims fitted with no line.
//! - BC4 [`bc4_one_state_one_bundle`]: copies written in opposite file
//!   orders, at different roots and `HOME`s: text, JSON, hash
//!   byte-identical.
//! - BC5 [`bc5_spec_a_reads_as_0_52_3`], [`bc5_spec_b_reads_as_0_52_3`],
//!   [`bc5_code_a_reads_as_0_52_3`]: no `[code]`, and a `code-a` target
//!   whose code claims nothing beside it, print 0.52.3's text and hash, the
//!   JSON 0.52.3's once `layers.claims` and `claims_summary` are out; a
//!   target with co-claims differs only by layer 11 and the claims line
//!   (its body without them is 0.52.3's body, its JSON the same once the
//!   body, hash and totals are set aside). M: an empty `## Claims` printed.
//!   [`record_the_bytes_before_bundle_claims`] wrote [`BEFORE_FILE`].
//! - BC6 [`bc6_mentions_apart`], [`bc6_mentions_are_capped`]: `mentions`
//!   `["LAW-M"]`, `file_mentions` 1, the also line as "Data" prints it; a
//!   dangling ID in a comment in neither; past `CLAIMS_MENTIONS_MAX` the
//!   rest counted. M: file mentions counted as named.
//! - BC11 [`bc11_card_and_package_carry_the_claims`]: `card show --context`
//!   for a card on `LAW-T` prints the same Claims; `task show`'s bundle
//!   reference hash is `spec bundle`'s at its budget.
//! - "Rules and edge cases": an archived claimed node named ` | archived`
//!   ([`an_archived_claim_is_still_named`]); no `[code]` and degrade (1)
//!   print no layer and no line, `claims_summary` `null`, the no-`[code]`
//!   body ([`no_code_and_a_code_error_print_no_claims`]); degrade (4)
//!   claims from the listed keys ([`without_git_the_claims_stand`]); no
//!   kind literal in the bundle sources
//!   ([`the_claims_sources_hold_no_kind_literal`]).
//! - The slice's iteration 2: `claims_summary.also_placed`
//!   ([`also_placed_says_whether_the_also_line_is_printed`]; M: always
//!   `true`) and an inline module's row binding the module alone
//!   ([`a_fn_beside_a_same_named_inline_mod_is_no_bound_item`]; M: the kind
//!   check dropped).
//! - docs/features/symbols-file-claims.md "Acceptance criteria" SF9
//!   ([`sf9_the_pointer_lists_the_first_unnamed_claim`]): the claims line's
//!   `spec symbols --file <path>` lists the first unnamed node's marker, a
//!   RON value's and a file module's. M: SF2 (or SF1) reverted.
//!
//! The MCP half (BC7) is `specengine-mcp`'s `tests/bundle_claims.rs` and
//! `plugin_files.rs`; BC8 the UI's; BC9 `bundle_bindings.rs`'
//! `bundle_bindings_cost`, BC10 `specengine-eval`'s `practices_soak.rs`, both
//! run by hand.

#![cfg(unix)]

mod bindings_common;
mod code_index_common;
mod common;
mod lock_common;
mod verify_common;

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use bindings_common::{
    ALL, Read, bundle_in, bundle_of, headings, read_program, run_program, run_with, section,
    vars_of, without_code, without_code_table,
};
use common::bundle::{
    CLAIM_ITEM_KEYS, CLAIM_KEYS, CLAIMS_SUMMARY_KEYS, LAYERS, literals, names, split_text,
    tail_names,
};
use common::claims::{
    body_without_claims, claims_line, claims_section, empty_summary, has_claims_text,
};
use common::git::Sandbox;
use common::keys::without_keys;
use common::{Scratch, fixture, repository_root};
use lock_common::LockRepo;
use serde_json::{Value, json};
use specengine_cli::{CardNewRequest, Exit, Globals, card_new};

/// The fixture of the slice ("Data", **Fixture**).
const FIXTURE: &str = "code-claims";

/// `CLAIMS_NAMED_MAX` ("Data", **Constants**; a placeholder until RT6 in
/// `claims-recall` fixes it).
const CLAIMS_NAMED_MAX: usize = 32;

/// `CLAIMS_MENTIONS_MAX` ("Data", **Constants**; a placeholder too).
const CLAIMS_MENTIONS_MAX: usize = 8;

/// The golden of 0.52.3's bundles, beside this file (BC5).
const BEFORE_FILE: &str = "bundle_claims_before.json";

/// The variable naming 0.52.3's `spec` when the golden is recorded.
const BEFORE_VAR: &str = "SPECENGINE_BEFORE_SPEC";

/// The build the golden is recorded with.
const RECORDED_WITH: &str = "spec 0.52.3, built at 8b96edc8 (release 0.52.3, before any src change \
                             of bundle-claims or marker-position)";

// ------------------------------------------------------------- the copies

/// `fixtures/code-claims` committed once in a scratch repository of its own
/// `HOME` (its `expected.json` left out).
fn claims_repo(label: &str) -> LockRepo {
    LockRepo::of(label, FIXTURE, "repo", &[])
}

/// The fixture's `expected.json`.
fn expected() -> Value {
    serde_json::from_str(
        &fs::read_to_string(fixture(FIXTURE).join("expected.json")).expect("expected.json"),
    )
    .expect("expected.json is JSON")
}

/// `spec bundle LAW-T --budget 10000`, text and JSON, answered.
fn law_t(repo: &LockRepo) -> Read {
    let read = bundle_of(repo, &["LAW-T"], "10000");
    read.answered();
    read
}

/// The minimum a `--budget 1` run names (exit 2, `… minimum of <n> tokens
/// …` on stderr, nothing on stdout) from `cwd` with `vars`.
fn minimum_in(cwd: &Path, refs: &[&str], vars: &[(OsString, OsString)]) -> u32 {
    let mut args = vec!["bundle"];
    args.extend_from_slice(refs);
    args.extend_from_slice(&["--budget", "1"]);
    let run = run_with(cwd, &args, vars);
    run.code(2);
    assert!(run.stdout.is_empty(), "{}", run.show());
    run.stderr
        .split("minimum of ")
        .nth(1)
        .and_then(|tail| tail.split(' ').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("no minimum named: {}", run.show()))
}

/// Every item name of every item layer (layers 5 and 9 hold rows, which
/// name no node), in print order, repeats kept.
fn placed(document: &Value) -> Vec<String> {
    LAYERS
        .iter()
        .filter(|layer| !["bindings", "tests"].contains(*layer))
        .flat_map(|layer| names(document, layer))
        .collect()
}

/// The `not included` count of a text bundle's totals line.
fn not_included(stdout: &str) -> usize {
    split_text(stdout)
        .totals
        .rsplit_once(", not included ")
        .and_then(|(_, n)| n.parse().ok())
        .unwrap_or_else(|| panic!("a totals line: {stdout}"))
}

/// The set of a list of strings.
fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// The keys of an object, sorted.
fn keys(value: &Value) -> BTreeSet<String> {
    value
        .as_object()
        .unwrap_or_else(|| panic!("an object: {value}"))
        .keys()
        .cloned()
        .collect()
}

/// The 1-based line of the first line of `path` (under `root`) equal to
/// `wanted` after trimming.
fn line_of(root: &Path, path: &str, wanted: &str) -> u64 {
    let text = fs::read_to_string(root.join(path)).expect("a fixture file");
    let at = text
        .lines()
        .position(|line| line.trim() == wanted)
        .unwrap_or_else(|| panic!("{path}: no line {wanted:?}"));
    u64::try_from(at + 1).expect("a small line")
}

// -------------------------------------------------------------------- BC1

/// BC1: `layers.claims` names `LAW-Y`, `LAW-Z`, `LAW-W` in that order, once
/// each, `claim.scope` `same_item`, `same_item`, `same_file`; every item key
/// present ("Data": the bundle item's, `via`, `working_answer` and `status`
/// `null`, then `claim` with its seven keys, `sites` 1 here), the values
/// `expected.json`'s; the item lines' places are the rows' (`f` at
/// src/counter.rs:10, `g` at :14, each node's heading where `docs/laws.md`
/// writes it); `## Claims` is the last layer heading, after Bindings and
/// Neighbours, and prints exactly "Data"'s lines. M: the same-file pass
/// dropped (`LAW-W` missing).
#[test]
fn bc1_same_item_then_same_file() {
    let repo = claims_repo("bc1");
    let read = law_t(&repo);
    let document = read.json();
    let want = &expected()["bundle"];

    assert_eq!(
        names(&document, "claims"),
        ["LAW-Y", "LAW-Z", "LAW-W"],
        "M: the same-file pass dropped\n{}",
        read.show()
    );
    let items = read.layer("claims");
    let wanted = want["claims"].as_array().expect("expected claims");
    let scopes: Vec<&str> = items
        .iter()
        .map(|item| item["claim"]["scope"].as_str().expect("a scope"))
        .collect();
    assert_eq!(scopes, ["same_item", "same_item", "same_file"]);
    for (item, want) in items.iter().zip(wanted) {
        let name = &item["name"];
        assert_eq!(keys(item), set(&CLAIM_ITEM_KEYS), "{name}: {item}");
        assert_eq!(keys(&item["claim"]), set(&CLAIM_KEYS), "{name}: {item}");
        for key in [
            "name", "kind", "title", "path", "line", "form", "archived", "claim",
        ] {
            assert_eq!(item[key], want[key], "{name}: `{key}`: {item}");
        }
        for key in ["status", "via", "working_answer"] {
            assert!(item[key].is_null(), "{name}: `{key}` null: {item}");
        }
        assert!(
            item["tokens_est"].as_u64().is_some_and(|tokens| tokens > 0),
            "{name}: an estimate: {item}"
        );
    }
    // The places, worked out from the files themselves.
    let root = &repo.root;
    assert_eq!(line_of(root, "src/counter.rs", "pub fn f() {}"), 10);
    assert_eq!(line_of(root, "src/counter.rs", "pub fn g() {}"), 14);
    assert_eq!(line_of(root, "docs/laws.md", "## Yield {#LAW-Y}"), 9);
    assert_eq!(line_of(root, "docs/laws.md", "## Zone {#LAW-Z}"), 13);
    assert_eq!(line_of(root, "docs/laws.md", "## Ward {#LAW-W}"), 17);
    // The item keys in print order: the bundle item's, then `claim`.
    assert_eq!(
        bindings_common::first_object_keys(&read.json_run.stdout, "claims"),
        Some(
            CLAIM_ITEM_KEYS
                .iter()
                .map(|key| (*key).to_owned())
                .collect()
        ),
        "a claim item's keys in order"
    );

    let body = read.body();
    let heads = headings(&body);
    let layer_heads: Vec<&String> = heads
        .iter()
        .filter(|heading| *heading != "Not included")
        .collect();
    assert_eq!(
        layer_heads.last().map(|heading| heading.as_str()),
        Some("Claims"),
        "Claims is the last layer: {heads:?}"
    );
    for earlier in ["Targets", "Bindings", "Neighbours"] {
        let at = heads.iter().position(|heading| heading == earlier);
        let claims = heads.iter().position(|heading| heading == "Claims");
        assert!(
            at.is_some() && at < claims,
            "{earlier} before Claims: {heads:?}"
        );
    }
    let lines: Vec<&str> = want["claims_section"]
        .as_array()
        .expect("the section's lines")
        .iter()
        .map(|line| line.as_str().expect("a line"))
        .collect();
    assert_eq!(
        claims_section(&body),
        Some(format!("{}\n", lines.join("\n"))),
        "the section as \"Data\" prints it\n{body}"
    );
    // Everything fits at 10 000: no claims line, no tail.
    assert!(claims_line(&body).is_none(), "{body}");
    assert_eq!(document["tail"], json!([]), "{document}");
    assert_eq!(document["more"], json!(0));
}

// -------------------------------------------------------------------- BC2

/// BC2: `LAW-T-SUB` (within the target), `LAW-N` (layer 7's, `constrains`
/// in, and nowhere else), `LAW-GONE` (dangling), `PR-0007` (a queue ID) and
/// `LAW-V` (a `verifies` co-claim) stand in no claim item and lead no line
/// of the Claims section; `claims_summary` counts `unresolved` 2 and
/// `verifies` 1, every key present. M: the earlier-layer exclusion dropped
/// (`LAW-N` twice).
#[test]
fn bc2_never_named() {
    let repo = claims_repo("bc2");
    let read = law_t(&repo);
    let document = read.json();
    let want = &expected()["bundle"];

    let claimed = names(&document, "claims");
    for never in want["never_claimed"].as_array().expect("never_claimed") {
        let never = never.as_str().expect("an ID");
        assert!(
            !claimed.iter().any(|name| name == never),
            "{never} claimed: {claimed:?}"
        );
    }
    assert_eq!(names(&document, "neighbours"), ["LAW-N"], "{document}");
    let all = placed(&document);
    assert_eq!(
        all.iter().filter(|name| *name == "LAW-N").count(),
        1,
        "M: the earlier-layer exclusion dropped: {all:?}"
    );
    assert_eq!(
        names(&document, "neighbours"),
        want["neighbours"]
            .as_array()
            .expect("neighbours")
            .iter()
            .map(|name| name.as_str().expect("a name").to_owned())
            .collect::<Vec<_>>()
    );
    let body = read.body();
    let section = claims_section(&body).expect("a Claims section");
    for never in [
        "LAW-T-SUB",
        "LAW-N",
        "LAW-GONE",
        "PR-0007",
        "LAW-V",
        "LAW-T",
    ] {
        assert!(
            !section
                .lines()
                .any(|line| line.starts_with(&format!("{never} |"))),
            "{never} leads a claim line:\n{section}"
        );
    }
    assert_eq!(
        body.lines()
            .filter(|line| line.starts_with("LAW-N | "))
            .count(),
        1,
        "LAW-N printed once\n{body}"
    );

    let summary = &document["claims_summary"];
    assert_eq!(
        bindings_common::raw_order(
            &read.json_run.stdout,
            read.json_run
                .stdout
                .find("\"claims_summary\":{")
                .expect("claims_summary")
                + "\"claims_summary\":".len()
        ),
        CLAIMS_SUMMARY_KEYS
            .iter()
            .map(|key| (*key).to_owned())
            .collect::<Vec<_>>(),
        "every key, in order"
    );
    assert_eq!(summary["unresolved"], json!(2), "{summary}");
    assert_eq!(summary["verifies"], json!(1), "{summary}");
    assert_eq!(summary, &want["claims_summary"], "{summary}");
    // `claims_summary` closes the document, after `more`.
    let top = bindings_common::raw_order(&read.json_run.stdout, 0);
    assert_eq!(
        top.iter().rev().take(2).collect::<Vec<_>>(),
        ["claims_summary", "more"],
        "{top:?}"
    );
}

// -------------------------------------------------------------------- BC3

/// BC3: at the budget the minimum's exit-2 message names, `LAW-Y`, `LAW-Z`
/// and `LAW-W` (and `LAW-N`, a layer-7 candidate also claimed) are each
/// placed, a tail name or in the claims line, the line first under `## Not
/// included`, its IDs `claims_summary.unplaced`, none of them placed or a
/// tail name, Y before Z before W when the line holds them; `not included`
/// counts the tail lines, `- <k> more`, the line's IDs and its `+<k>`. M:
/// claims fitted like other candidates with no line (they fall in `more`).
#[test]
fn bc3_every_claim_named_at_the_minimum() {
    let repo = claims_repo("bc3");
    let vars = vars_of(&repo);
    let minimum = minimum_in(&repo.root, &["LAW-T"], &vars);
    let read = bundle_in(&repo.root, &["LAW-T"], &minimum.to_string(), &vars);
    read.answered();
    let document = read.json();
    let body = read.body();

    let line = claims_line(&body).unwrap_or_else(|| {
        panic!(
            "M: claims fitted with no line: no claims line at the minimum {minimum}\n{}",
            read.show()
        )
    });
    let under = section(&body, "Not included").expect("## Not included");
    assert!(
        under.starts_with("- claims "),
        "the claims line first under Not included:\n{under}"
    );
    let summary = &document["claims_summary"];
    assert_eq!(summary["unplaced"], json!(line.ids), "{summary}");
    assert_eq!(summary["more"], json!(line.more), "{summary}");
    assert_eq!(line.more, 0, "four claims, far below the cap");
    assert!(summary["pointer"].is_null(), "{summary}");
    let all = placed(&document);
    let tail = tail_names(&document);
    for id in ["LAW-Y", "LAW-Z", "LAW-W", "LAW-N"] {
        assert!(
            all.contains(&id.to_owned())
                || tail.contains(&id.to_owned())
                || line.ids.contains(&id.to_owned()),
            "{id} named nowhere at the minimum {minimum}: placed {all:?}, tail {tail:?}, line {:?}",
            line.ids
        );
    }
    for id in &line.ids {
        assert!(
            !all.contains(id) && !tail.contains(id),
            "{id} in the line and elsewhere"
        );
    }
    let rank = |id: &str| ["LAW-Y", "LAW-Z", "LAW-W"].iter().position(|w| *w == id);
    let order: Vec<usize> = line.ids.iter().filter_map(|id| rank(id)).collect();
    let mut sorted = order.clone();
    sorted.sort_unstable();
    assert_eq!(order, sorted, "the line in claim order: {:?}", line.ids);
    let more = document["more"].as_u64().expect("more") as usize;
    assert_eq!(
        not_included(&read.text.stdout),
        tail.len() + more + line.ids.len() + line.more,
        "`not included` adds the line's IDs\n{}",
        read.show()
    );
    // One below the minimum still exits 2 naming it.
    let below = run_with(
        &repo.root,
        &["bundle", "LAW-T", "--budget", &(minimum - 1).to_string()],
        &vars,
    );
    below.code(2);
    assert!(
        below.stderr.contains(&format!("minimum of {minimum} ")),
        "{}",
        below.show()
    );
}

/// `docs/many.md` (`LAW-T2`, then `LAW-C01` to `LAW-C40`) and
/// `src/many.rs` (`m0` bound to `LAW-T2`, `m1`…`m40` each `@configures` its
/// own node), BC3's addition to its copy.
fn many(repo: &LockRepo) {
    let mut doc = String::from(
        "---\nclass: canon\nowner: owner\nreviewed: 2026-12-20\n---\n\n# Many\n\n## Second tally {#LAW-T2}\n\nBound on the first of many.\n",
    );
    let mut code = String::from("// @implements LAW-T2\npub fn m0() {}\n");
    for at in 1..=40 {
        doc.push_str(&format!(
            "\n## Claim {at:02} {{#LAW-C{at:02}}}\n\nClaimed by m{at}.\n"
        ));
        code.push_str(&format!(
            "\n// @configures LAW-C{at:02}\npub fn m{at}() {{}}\n"
        ));
    }
    repo.write("docs/many.md", doc);
    repo.write("src/many.rs", code);
    repo.commit_all("forty claims beside LAW-T2");
}

/// BC3, the cap: target `LAW-T2` on `m0`, forty same-file `@configures`
/// claims: at the minimum the line names `CLAIMS_NAMED_MAX` IDs (the first
/// by (path, position): `LAW-C01` to `LAW-C32`) and ends `+8: spec symbols
/// --file src/many.rs`; `claims_summary.more` 8, `pointer` the line's;
/// `not included` counts all forty. Past the minimum, at 10 000, all forty
/// placed in order and no line.
#[test]
fn bc3_the_line_names_at_most_claims_named_max() {
    let repo = claims_repo("bc3-many");
    many(&repo);
    let vars = vars_of(&repo);
    let minimum = minimum_in(&repo.root, &["LAW-T2"], &vars);
    let read = bundle_in(&repo.root, &["LAW-T2"], &minimum.to_string(), &vars);
    read.answered();
    let document = read.json();
    let body = read.body();
    let line = claims_line(&body)
        .unwrap_or_else(|| panic!("M: claims fitted with no line\n{}", read.show()));
    let first: Vec<String> = (1..=CLAIMS_NAMED_MAX)
        .map(|at| format!("LAW-C{at:02}"))
        .collect();
    assert_eq!(line.ids, first, "the first {CLAIMS_NAMED_MAX} by position");
    assert_eq!(line.more, 40 - CLAIMS_NAMED_MAX, "`+8` at 32");
    assert_eq!(
        line.pointer.as_deref(),
        Some("spec symbols --file src/many.rs")
    );
    let summary = &document["claims_summary"];
    assert_eq!(summary["unplaced"], json!(first));
    assert_eq!(summary["more"], json!(40 - CLAIMS_NAMED_MAX));
    assert_eq!(summary["pointer"], json!("spec symbols --file src/many.rs"));
    assert_eq!(document["layers"]["claims"], json!([]), "nothing placed");
    let more = document["more"].as_u64().expect("more") as usize;
    assert_eq!(
        not_included(&read.text.stdout),
        tail_names(&document).len() + more + 40,
        "every claim counted once\n{}",
        read.show()
    );
    assert!(
        section(&body, "Not included")
            .expect("Not included")
            .starts_with("- claims LAW-C01, LAW-C02, "),
        "{body}"
    );

    let whole = bundle_in(&repo.root, &["LAW-T2"], "10000", &vars);
    whole.answered();
    let all: Vec<String> = (1..=40).map(|at| format!("LAW-C{at:02}")).collect();
    assert_eq!(names(&whole.json(), "claims"), all);
    assert!(claims_line(&whole.body()).is_none());
    for item in whole.layer("claims") {
        assert_eq!(item["claim"]["relation"], json!("configures"), "{item}");
        assert_eq!(item["claim"]["scope"], json!("same_file"), "{item}");
        assert_eq!(item["claim"]["file"], json!("src/many.rs"), "{item}");
    }
}

// ----------------------------------------------- symbols-file-claims SF9

/// SF9's addition to its copy: `docs/pointer.md` (`LAW-T2`, `LAW-C01` to
/// `LAW-C32`, then `last`), `src/many.rs` (`m0` bound to `LAW-T2`, `m1` to
/// `m32` each claiming its own node with `relation`) and `tail_path`
/// holding `tail` (where `LAW-T2` is bound too and `last` is claimed, the
/// only place it is).
fn pointer_corpus(repo: &LockRepo, relation: &str, last: &str, tail_path: &str, tail: &str) {
    let mut doc = String::from(
        "---\nclass: canon\nowner: owner\nreviewed: 2026-12-20\n---\n\n# Pointer\n\n## Second tally {#LAW-T2}\n\nBound on the first of many.\n",
    );
    let mut code = String::from("// @implements LAW-T2\npub fn m0() {}\n");
    for at in 1..=CLAIMS_NAMED_MAX {
        doc.push_str(&format!(
            "\n## Claim {at:02} {{#LAW-C{at:02}}}\n\nClaimed by m{at}.\n"
        ));
        code.push_str(&format!(
            "\n// @{relation} LAW-C{at:02}\npub fn m{at}() {{}}\n"
        ));
    }
    doc.push_str(&format!("\n## Last {{#{last}}}\n\nClaimed in one place.\n"));
    repo.write("docs/pointer.md", doc);
    repo.write("src/many.rs", code);
    repo.write(tail_path, tail);
    repo.commit_all("thirty-three claims beside LAW-T2");
}

/// docs/features/symbols-file-claims.md "Acceptance criteria" SF9: past
/// `CLAIMS_NAMED_MAX` unplaced claims at the minimum budget, the claims
/// line ends `+1: spec symbols --file <path>`, `<path>` the first unnamed
/// node's first claim file, and that listing holds the node's marker:
/// twice, the node claimed only by a RON value marker (`src/tail.ron`,
/// `@configures LAW-DATUM` on `root.datum`, the 32 others `@configures`
/// too, so it sorts after them by path), then only by a marker on a file's
/// module (`src/tail.rs`, `//! @implements LAW-WHOLE`, the 32 others
/// `@implements`). M: SF2 (or SF1) reverted, the pointer's listing lacks
/// the claim.
#[test]
fn sf9_the_pointer_lists_the_first_unnamed_claim() {
    for (relation, last, tail_path, tail, target_kind) in [
        (
            "configures",
            "LAW-DATUM",
            "src/tail.ron",
            "// @implements LAW-T2\nTail(\n    // @configures LAW-DATUM\n    datum: 1,\n)\n",
            "ron",
        ),
        (
            "implements",
            "LAW-WHOLE",
            "src/tail.rs",
            "//! @implements LAW-WHOLE\n\n// @implements LAW-T2\npub fn t() {}\n",
            "module",
        ),
    ] {
        let repo = claims_repo(&format!("sf9-{target_kind}"));
        pointer_corpus(&repo, relation, last, tail_path, tail);
        let vars = vars_of(&repo);
        let minimum = minimum_in(&repo.root, &["LAW-T2"], &vars);
        let read = bundle_in(&repo.root, &["LAW-T2"], &minimum.to_string(), &vars);
        read.answered();
        let line = claims_line(&read.body())
            .unwrap_or_else(|| panic!("{tail_path}: a claims line\n{}", read.show()));
        let named: Vec<String> = (1..=CLAIMS_NAMED_MAX)
            .map(|at| format!("LAW-C{at:02}"))
            .collect();
        assert_eq!(line.ids, named, "{tail_path}: the first {CLAIMS_NAMED_MAX}");
        assert_eq!(line.more, 1, "{tail_path}: `+1`, {last} unnamed");
        let pointer = format!("spec symbols --file {tail_path}");
        assert_eq!(line.pointer.as_deref(), Some(pointer.as_str()));
        assert_eq!(read.json()["claims_summary"]["pointer"], json!(pointer));

        let listing = run_with(
            &repo.root,
            &["--json", "symbols", "--file", tail_path],
            &vars,
        );
        listing.code(0);
        let document = listing.json();
        let holding: Vec<&Value> = document["symbols"]
            .as_array()
            .expect("symbols")
            .iter()
            .filter(|target| {
                target["bindings"]
                    .as_array()
                    .is_some_and(|rows| rows.iter().any(|row| row["id"] == json!(last)))
            })
            .collect();
        assert_eq!(
            holding.len(),
            1,
            "M: SF2/SF1 reverted. `{pointer}` lists {last}'s marker once: {document}"
        );
        assert_eq!(holding[0]["target"], json!(target_kind), "{document}");
        let text = run_with(&repo.root, &["symbols", "--file", tail_path], &vars);
        text.code(0);
        assert!(
            text.stdout
                .lines()
                .any(|row| row.starts_with(&format!("  {relation} | "))
                    && row.contains(&format!(" | {last} | "))),
            "the text names it too:\n{}",
            text.stdout
        );
    }
}

// -------------------------------------------------------------------- BC4

/// Every file under `dir` (relative, `/`-joined), sorted.
fn files_under(dir: &Path) -> Vec<String> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) {
        for entry in fs::read_dir(dir).expect("a directory") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                let relative = path.strip_prefix(root).expect("under the root");
                out.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

/// `fixtures/code-claims` (no `expected.json`) and BC3's `many` written
/// file by file in reverse path order at `<scratch>/deeper/b/repo`,
/// committed once: the second copy of BC4.
fn reversed_repo(label: &str) -> LockRepo {
    let scratch = Scratch::new(label);
    let git = Sandbox::new(scratch.path());
    let root = scratch.path().join("deeper").join("b").join("repo");
    let from = fixture(FIXTURE);
    for relative in files_under(&from).iter().rev() {
        if relative == "expected.json" {
            continue;
        }
        let to = root.join(relative);
        fs::create_dir_all(to.parent().expect("a parent")).expect("the directories");
        fs::write(&to, fs::read(from.join(relative)).expect("a fixture file")).expect("a copy");
    }
    git.init(&root);
    git.add_all(&root);
    git.commit(&root, "the fixture");
    let home = scratch.home("other-home");
    LockRepo {
        scratch,
        git,
        root,
        home,
    }
}

/// BC4: one copy as `LockRepo` writes it, one written in reverse file
/// order at another depth and `HOME`, both with BC3's `many`: `LAW-T` at
/// 10 000 and at its minimum, `LAW-T2` at its minimum (the line with its
/// `+8`) and at 10 000 print byte-identical text, JSON (with its
/// `bundle_hash`) and stderr, each twice.
#[test]
fn bc4_one_state_one_bundle() {
    let first = claims_repo("bc4-a");
    many(&first);
    let second = reversed_repo("bc4-b");
    many(&second);
    assert_ne!(first.root, second.root);
    assert_ne!(first.home, second.home);
    let (one, two) = (vars_of(&first), vars_of(&second));
    for target in ["LAW-T", "LAW-T2"] {
        let minimum = minimum_in(&first.root, &[target], &one);
        assert_eq!(
            minimum_in(&second.root, &[target], &two),
            minimum,
            "{target}: one minimum"
        );
        for budget in [minimum.to_string(), "10000".to_owned()] {
            let reference = bundle_in(&first.root, &[target], &budget, &one);
            reference.answered();
            assert!(
                has_claims_text(&reference.body()),
                "premise: {target} at {budget} prints claims\n{}",
                reference.show()
            );
            for (context, run) in [
                ("a repeat", bundle_in(&first.root, &[target], &budget, &one)),
                (
                    "the reversed copy",
                    bundle_in(&second.root, &[target], &budget, &two),
                ),
                (
                    "the reversed copy again",
                    bundle_in(&second.root, &[target], &budget, &two),
                ),
            ] {
                assert_eq!(
                    run.bytes(),
                    reference.bytes(),
                    "{target} at {budget}: {context}\n{}\n{}",
                    run.show(),
                    reference.show()
                );
                assert_eq!(
                    run.json()["bundle_hash"],
                    json!(split_text(&run.text.stdout).hash),
                    "one hash in text and JSON"
                );
            }
        }
    }
}

// -------------------------------------------------------------------- BC5

/// How a BC5 case compares with 0.52.3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// No `[code]`: text byte-identical, JSON once the two keys are out.
    NoCode,
    /// `[code]`, nothing claimed beside the target: as `NoCode`, its
    /// `claims_summary` the empty one.
    Quiet,
    /// Co-claims: only layer 11 and the claims line differ.
    Claimed,
}

/// One BC5 case.
struct Case {
    name: String,
    cwd: PathBuf,
    vars: Vec<(OsString, OsString)>,
    args: Vec<String>,
    kind: Kind,
}

/// The `code-a` nodes whose bound code claims other nodes beside them (by
/// hand from the fixture: each is bound in `crates/tally/src/counter.rs`,
/// which binds a dozen nodes, or beside `GOAL-01`'s file-level marker in
/// `tools/loose.rs`). Every other node binds no code but by `verifies`
/// (`cap-check/PASS-01`, its document) or none at all (`PIECE-LIMITS`,
/// `LAW-SOURCE`, `LAW-DEFAULT`).
const CODE_A_CLAIMED: [&str; 6] = [
    "GOAL-01",
    "LAW-BOUND",
    "LAW-ODD",
    "LAW-STEP",
    "PIECE-COUNTER",
    "PREM-001",
];

/// How many `code-a` nodes claim nothing beside them (BC5's premise).
const CODE_A_QUIET: usize = 5;

/// The scratch states of BC5, made alike for the record and the check:
/// fresh copies of spec-a and spec-b with their own `HOME`s, code-a with
/// its golden lock committed (`verify_common::golden`); the cases over
/// them, by `program`'s `spec map --json` (the cases name every node, at
/// the default budget, 2 000 and 10 000; code-a's at the ceiling's too).
struct States {
    _scratch: Scratch,
    _repo: Option<LockRepo>,
    cases: Vec<Case>,
}

fn map_names(program: &Path, cwd: &Path, vars: &[(OsString, OsString)]) -> Vec<String> {
    let run = run_program(program, cwd, &["--json", "map"], vars);
    run.code(0);
    run.json()["nodes"]
        .as_array()
        .expect("nodes")
        .iter()
        .map(|node| node["name"].as_str().expect("a name").to_owned())
        .collect()
}

fn states(program: &Path, label: &str, only: &str) -> States {
    let scratch = Scratch::new(label);
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut cases = Vec::new();
    for corpus in ["spec-a", "spec-b"] {
        if corpus != only {
            continue;
        }
        let root = scratch.copy(corpus, corpus);
        let vars: Vec<(OsString, OsString)> = vec![
            ("HOME".into(), scratch.home(&format!("h-{corpus}")).into()),
            ("PATH".into(), path.clone()),
        ];
        for name in map_names(program, &root, &vars) {
            for budget in [None, Some("2000"), Some("10000")] {
                let mut args = vec!["bundle".to_owned(), name.clone()];
                if let Some(budget) = budget {
                    args.extend(["--budget".to_owned(), budget.to_owned()]);
                }
                cases.push(Case {
                    name: format!("{corpus}: {}", args.join(" ")),
                    cwd: root.clone(),
                    vars: vars.clone(),
                    args,
                    kind: Kind::NoCode,
                });
            }
        }
    }
    let repo = (only == "code-a").then(|| verify_common::golden(&format!("{label}-code-a")));
    if let Some(repo) = &repo {
        let vars = vars_of(repo);
        let all = map_names(program, &repo.root, &vars);
        let quiet = all
            .iter()
            .filter(|name| !CODE_A_CLAIMED.contains(&name.as_str()))
            .count();
        assert_eq!(
            quiet, CODE_A_QUIET,
            "premise: code-a's nodes are the claimed six and five quiet ones: {all:?}"
        );
        for wanted in CODE_A_CLAIMED {
            assert!(
                all.iter().any(|name| name == wanted),
                "premise: {wanted} in code-a: {all:?}"
            );
        }
        for name in all {
            let kind = if CODE_A_CLAIMED.contains(&name.as_str()) {
                Kind::Claimed
            } else {
                Kind::Quiet
            };
            for budget in [None, Some("2000"), Some("10000"), Some(ALL)] {
                let mut args = vec!["bundle".to_owned(), name.clone()];
                if let Some(budget) = budget {
                    args.extend(["--budget".to_owned(), budget.to_owned()]);
                }
                cases.push(Case {
                    name: format!("code-a: {}", args.join(" ")),
                    cwd: repo.root.clone(),
                    vars: vars.clone(),
                    args,
                    kind,
                });
            }
        }
    }
    States {
        _scratch: scratch,
        _repo: repo,
        cases,
    }
}

/// `text` with the case's root and `HOME` written as placeholders.
fn placeheld(text: &str, case: &Case) -> String {
    let mut out = text.replace(case.cwd.to_str().expect("a UTF-8 root"), "<root>");
    for (name, value) in &case.vars {
        if name == "HOME" {
            out = out.replace(value.to_str().expect("a UTF-8 HOME"), "<home>");
        }
    }
    out
}

fn b3(text: &str) -> String {
    specengine_store::b3_hash(text.as_bytes())
}

/// A bundle document with the parts a body moves set aside (`body`,
/// `bundle_hash`, `tokens`, `chars`, `bytes`) and this slice's out
/// (`layers.claims`, `claims_summary`, the tail's `claims` entries), as
/// sorted-key JSON.
fn json_core(document: &Value) -> String {
    let mut document = document.clone();
    let object = document.as_object_mut().expect("a document");
    for key in [
        "body",
        "bundle_hash",
        "tokens",
        "chars",
        "bytes",
        "claims_summary",
    ] {
        object.remove(key);
    }
    if let Some(layers) = document["layers"].as_object_mut() {
        layers.remove("claims");
    }
    if let Some(tail) = document["tail"].as_array_mut() {
        tail.retain(|entry| entry["layer"] != "claims");
    }
    serde_json::to_string(&document).expect("JSON")
}

/// One case's record: the exit, the b3 of stderr, the text stdout, its
/// body, the JSON stdout and its core ([`json_core`]), and `not included`.
fn record_of(read: &Read, case: &Case) -> Value {
    let text = placeheld(&read.text.stdout, case);
    let json_text = placeheld(&read.json_run.stdout, case);
    let answered = read.code() == 0;
    let body = answered.then(|| split_text(&text).body);
    json!({
        "case": case.name,
        "exit": read.code(),
        "stderr": b3(&placeheld(&read.text.stderr, case)),
        "text": b3(&text),
        "body": body.as_deref().map(b3),
        "not_included": answered.then(|| not_included(&text)),
        "json": b3(&json_text),
        "json_core": answered.then(|| {
            let document: Value = serde_json::from_str(&json_text).expect("a JSON document");
            b3(&json_core(&document))
        }),
    })
}

fn read_case(program: &Path, case: &Case) -> Read {
    let args: Vec<&str> = case.args.iter().map(String::as_str).collect();
    read_program(program, &case.cwd, &args, &case.vars)
}

fn before_path() -> PathBuf {
    repository_root()
        .join("crates/specengine-cli/tests")
        .join(BEFORE_FILE)
}

/// Records [`BEFORE_FILE`] with [`BEFORE_VAR`] naming 0.52.3's `spec`
/// (built at 8b96edc8); every case twice, from two scratch states, which
/// must agree. Never re-recorded from a later binary.
///
/// `SPECENGINE_BEFORE_SPEC=<spec 0.52.3> cargo nextest run -p specengine-cli
/// --test bundle_claims record_the_bytes_before_bundle_claims --run-ignored
/// only`
#[test]
#[ignore = "records 0.52.3's bundles: SPECENGINE_BEFORE_SPEC names that binary"]
fn record_the_bytes_before_bundle_claims() {
    let program = PathBuf::from(
        std::env::var_os(BEFORE_VAR).unwrap_or_else(|| panic!("{BEFORE_VAR}: 0.52.3's spec")),
    );
    let mut rows = Vec::new();
    for corpus in ["spec-a", "spec-b", "code-a"] {
        let one = states(&program, &format!("bc5-rec-{corpus}"), corpus);
        let two = states(&program, &format!("bc5-rec2-{corpus}"), corpus);
        assert_eq!(one.cases.len(), two.cases.len(), "{corpus}: the cases");
        for (case, again) in one.cases.iter().zip(&two.cases) {
            let row = record_of(&read_case(&program, case), case);
            assert_eq!(
                row,
                record_of(&read_case(&program, again), again),
                "a stable answer from another root"
            );
            rows.push(row);
        }
    }
    let lines: Vec<String> = rows.iter().map(Value::to_string).collect();
    fs::write(
        before_path(),
        format!(
            "{{\"recorded_with\":{},\"procedure\":{},\"cases\":[\n{}\n]}}\n",
            json!(RECORDED_WITH),
            json!(
                "bundle_claims.rs `states`: fresh copies of fixtures/spec-a and fixtures/spec-b \
                 (each its HOME), fixtures/code-a with fixtures/spec-lock/code-a.lock committed; \
                 every `spec map --json` name bundled at the default budget, 2000 and 10000 \
                 (code-a also 4294967295), text then --json; b3 of stderr, the text, its body, \
                 the JSON and its core (body, hash and totals out, sorted keys); the root and \
                 HOME as <root>, <home>"
            ),
            lines.join(",\n")
        ),
    )
    .expect("the record");
}

/// The BC5 check of one corpus against the record.
fn check_against_0_52_3(corpus: &str) {
    let record: Value = serde_json::from_str(
        &fs::read_to_string(before_path())
            .unwrap_or_else(|_| panic!("{BEFORE_FILE}: record it first (its ignored test)")),
    )
    .expect("the record parses");
    assert_eq!(record["recorded_with"], json!(RECORDED_WITH));
    let prefix = format!("{corpus}: ");
    let rows: Vec<&Value> = record["cases"]
        .as_array()
        .expect("cases")
        .iter()
        .filter(|row| {
            row["case"]
                .as_str()
                .is_some_and(|case| case.starts_with(&prefix))
        })
        .collect();
    let program = PathBuf::from(common::SPEC);
    let states = states(&program, &format!("bc5-{corpus}"), corpus);
    assert_eq!(
        states
            .cases
            .iter()
            .map(|case| case.name.as_str())
            .collect::<Vec<_>>(),
        rows.iter()
            .map(|row| row["case"].as_str().expect("a case"))
            .collect::<Vec<_>>(),
        "{corpus}: the cases are the record's"
    );
    let mut failed = Vec::new();
    let mut claimed = 0;
    for (case, want) in states.cases.iter().zip(rows) {
        let read = read_case(&program, case);
        let got = record_of(&read, case);
        let mut problems = Vec::new();
        for key in ["exit", "stderr"] {
            if got[key] != want[key] {
                problems.push(format!("{key} {} not {}", got[key], want[key]));
            }
        }
        if read.code() != 0 || !problems.is_empty() {
            if got != *want {
                problems.push("the run differs".to_owned());
            }
            if !problems.is_empty() {
                failed.push(format!("{}: {}", case.name, problems.join("; ")));
            }
            continue;
        }
        let document = read.json();
        let json_text = placeheld(&read.json_run.stdout, case);
        let body = read.body();
        match case.kind {
            Kind::NoCode | Kind::Quiet => {
                let summary = if case.kind == Kind::NoCode {
                    Value::Null
                } else {
                    empty_summary()
                };
                if document["layers"]["claims"] != json!([]) {
                    problems.push(format!("layers.claims {}", document["layers"]["claims"]));
                }
                if document["claims_summary"] != summary {
                    problems.push(format!("claims_summary {}", document["claims_summary"]));
                }
                if has_claims_text(&body) {
                    problems.push("M: the body prints claims".to_owned());
                }
                if got["text"] != want["text"] {
                    problems.push("the text is not 0.52.3's".to_owned());
                }
                let stripped = without_keys(&json_text, &["claims", "claims_summary"]);
                if b3(&stripped) != want["json"] {
                    problems.push(
                        "the JSON without `claims` and `claims_summary` is not 0.52.3's".to_owned(),
                    );
                }
            }
            Kind::Claimed => {
                let has = has_claims_text(&body)
                    || document["layers"]["claims"]
                        .as_array()
                        .is_some_and(|items| !items.is_empty());
                if has {
                    claimed += 1;
                } else {
                    problems.push("premise: co-claims printed".to_owned());
                }
                if json!(b3(&placeheld(&body_without_claims(&body), case))) != want["body"] {
                    problems.push(
                        "the body without layer 11 and the claims line is not 0.52.3's".to_owned(),
                    );
                }
                if got["json_core"] != want["json_core"] {
                    problems.push(
                        "the JSON (body, hash, totals set aside) without layer 11, the \
                         summary and the also entry is not 0.52.3's"
                            .to_owned(),
                    );
                }
            }
        }
        if !problems.is_empty() {
            failed.push(format!("{}: {}", case.name, problems.join("; ")));
        }
    }
    if corpus == "code-a" {
        assert!(claimed > 0, "premise: some code-a bundle prints claims");
    }
    assert!(
        failed.is_empty(),
        "{corpus}: {} cases differ from 0.52.3:\n{}",
        failed.len(),
        failed.join("\n")
    );
}

/// BC5 over spec-a (no `[code]`): every node at three budgets prints
/// 0.52.3's text, exit and stderr byte for byte, and its JSON once
/// `"claims":[]` and `"claims_summary":null` are out. M: an empty `##
/// Claims` printed.
#[test]
fn bc5_spec_a_reads_as_0_52_3() {
    check_against_0_52_3("spec-a");
}

/// BC5 over spec-b (no `[code]`), as spec-a.
#[test]
fn bc5_spec_b_reads_as_0_52_3() {
    check_against_0_52_3("spec-b");
}

/// BC5 over code-a with its golden lock: the five nodes whose code claims
/// nothing beside them read as spec-a's (their `claims_summary` the empty
/// one); the six with co-claims print layer 11 or the claims line and
/// otherwise 0.52.3's body and JSON (its `bundle_hash` and totals move with
/// the body: the re-pin). M: an empty `## Claims` printed.
#[test]
fn bc5_code_a_reads_as_0_52_3() {
    check_against_0_52_3("code-a");
}

// -------------------------------------------------------------------- BC6

/// BC6: `claims_summary.mentions` `["LAW-M"]` (on `f`, the bound item),
/// `file_mentions` 1 (`LAW-M2` on `g`), `mentions_more` 0; the also line
/// "Data"'s. A dangling ID in `f`'s doc comment and one in a file-level
/// comment change neither, nor the claims. M: file mentions counted as
/// named (`LAW-M2` in `mentions`).
#[test]
fn bc6_mentions_apart() {
    let repo = claims_repo("bc6");
    let read = law_t(&repo);
    let document = read.json();
    let summary = &document["claims_summary"];
    assert_eq!(
        summary["mentions"],
        json!(["LAW-M"]),
        "M: file mentions named: {summary}"
    );
    assert_eq!(summary["file_mentions"], json!(1), "{summary}");
    assert_eq!(summary["mentions_more"], json!(0), "{summary}");
    let section = claims_section(&read.body()).expect("a Claims section");
    assert_eq!(
        section.lines().last(),
        Some("also: mentions LAW-M; same-file mentions 1; unresolved 2; verifies 1"),
        "{section}"
    );
    let claims = names(&document, "claims");

    repo.replace(
        "src/counter.rs",
        "/// Keeps LAW-M in step.\n",
        "/// Keeps LAW-M in step, never LAW-NOPE.\n",
    );
    let text = repo.read("src/counter.rs");
    repo.write(
        "src/counter.rs",
        format!("{text}\n// LAW-NADA was struck from the book.\n"),
    );
    repo.commit_all("two dangling mentions");
    let again = law_t(&repo);
    let document = again.json();
    let summary = &document["claims_summary"];
    assert_eq!(summary["mentions"], json!(["LAW-M"]), "{summary}");
    assert_eq!(summary["file_mentions"], json!(1), "{summary}");
    assert_eq!(names(&document, "claims"), claims);
    let section = claims_section(&again.body()).expect("a Claims section");
    assert!(
        !section.contains("LAW-NOPE") && !section.contains("LAW-NADA"),
        "a dangling mention named:\n{section}"
    );
}

/// BC6, the cap ("Description and interactions", **Mentions**): ten more resolving
/// mentions on `f` (`LAW-MK01` to `LAW-MK10` in `docs/marks.md`): the first
/// `CLAIMS_MENTIONS_MAX` by (path, position) named (`LAW-M`, then
/// `LAW-MK01` to `LAW-MK07`), `mentions_more` 3, the also line naming them.
#[test]
fn bc6_mentions_are_capped() {
    let repo = claims_repo("bc6-cap");
    let mut doc =
        String::from("---\nclass: canon\nowner: owner\nreviewed: 2026-12-20\n---\n\n# Marks\n");
    let mut cited = Vec::new();
    for at in 1..=10 {
        doc.push_str(&format!(
            "\n## Mark {at:02} {{#LAW-MK{at:02}}}\n\nA mark.\n"
        ));
        cited.push(format!("LAW-MK{at:02}"));
    }
    repo.write("docs/marks.md", doc);
    repo.replace(
        "src/counter.rs",
        "/// Keeps LAW-M in step.\n",
        &format!(
            "/// Keeps LAW-M in step.\n/// Marks {}.\n",
            cited.join(", ")
        ),
    );
    repo.commit_all("ten more mentions");
    let read = law_t(&repo);
    let document = read.json();
    let summary = &document["claims_summary"];
    let mut named = vec!["LAW-M".to_owned()];
    named.extend(cited.iter().take(CLAIMS_MENTIONS_MAX - 1).cloned());
    assert_eq!(summary["mentions"], json!(named), "{summary}");
    assert_eq!(
        summary["mentions_more"],
        json!(11 - CLAIMS_MENTIONS_MAX),
        "{summary}"
    );
    assert_eq!(summary["file_mentions"], json!(1), "{summary}");
    let section = claims_section(&read.body()).expect("a Claims section");
    let also = section
        .lines()
        .find(|line| line.starts_with("also: "))
        .unwrap_or_else(|| panic!("an also line:\n{section}"));
    assert!(
        also.starts_with(&format!("also: mentions {}", named.join(", "))),
        "{also}"
    );
    assert!(!also.contains("LAW-MK08"), "{also}");
    assert_eq!(
        names(&document, "claims"),
        ["LAW-Y", "LAW-Z", "LAW-W"],
        "mentions are no claims"
    );
}

// ------------------------------------------------------------------- BC11

/// BC11: a card on `LAW-T` (through the library): `card show --context
/// --json`'s `context.bundle` is `spec bundle LAW-T --budget 10000 --json`'s
/// document, its layer 11 among it, and the text prints that body with its
/// Claims; a task on `LAW-T`: `task show --json`'s `bundle.bundle_hash` is
/// `spec bundle LAW-T --budget <its budget>`'s, whose body prints claims.
#[test]
fn bc11_card_and_package_carry_the_claims() {
    let repo = claims_repo("bc11");
    let vars = vars_of(&repo);
    let outcome = card_new(
        &repo.env(&repo.root),
        &Globals::default(),
        &CardNewRequest {
            title: "Keep the tally".to_owned(),
            goal: Some("The counter and its neighbours.".to_owned()),
            discipline: None,
            targets: vec!["LAW-T".to_owned()],
            criteria: Vec::new(),
            assignee: None,
            reviewer: None,
            mandate: None,
            estimate: None,
            due: None,
            parent: None,
            corrects: None,
            actor: None,
            now: "2026-12-20T09:00:00Z".to_owned(),
        },
    )
    .unwrap_or_else(|error| panic!("card new: {error}"));
    assert_eq!(outcome.exit(), Exit::Answered, "card new: {outcome:?}");
    let card = outcome.id.expect("a card's ID");

    let bundle = law_t(&repo);
    let json = run_with(
        &repo.root,
        &["--json", "card", "show", &card, "--context"],
        &vars,
    );
    json.code(0);
    let shown = json.json();
    assert_eq!(
        shown["context"]["bundle"],
        bundle.json(),
        "the card's bundle is spec bundle's"
    );
    assert_eq!(
        names(&shown["context"]["bundle"], "claims"),
        ["LAW-Y", "LAW-Z", "LAW-W"]
    );
    let text = run_with(&repo.root, &["card", "show", &card, "--context"], &vars);
    text.code(0);
    let body = bundle.body();
    assert!(
        text.stdout.contains(&body),
        "the card's text holds the bundle's body\n{}",
        text.show()
    );
    assert!(
        text.stdout
            .contains(&claims_section(&body).expect("a Claims section")),
        "{}",
        text.show()
    );

    let task = verify_common::new_task(&repo, &["LAW-T"]);
    let package = run_with(&repo.root, &["--json", "task", "show", &task], &vars);
    package.code(0);
    let package = package.json();
    let budget = package["bundle"]["budget"]
        .as_u64()
        .unwrap_or_else(|| panic!("the package's bundle budget: {package}"));
    let at = bundle_of(&repo, &["LAW-T"], &budget.to_string());
    at.answered();
    assert!(
        has_claims_text(&at.body()),
        "premise: the task's bundle prints claims"
    );
    assert_eq!(
        package["bundle"]["bundle_hash"],
        at.json()["bundle_hash"],
        "the package's reference is spec bundle's at {budget}"
    );
}

// ---------------------------------------------------------- the edge cases

/// "Rules and edge cases": an archived claimed node is still named. A
/// shipped spec `docs/old.md` holds `LAW-OLD`, claimed on `f`: it stands
/// after `LAW-Y` (implements, same item, `docs/laws.md` before
/// `docs/old.md`) and before `LAW-Z`, `archived: true`, its line `LAW-OLD |
/// law | Withdrawn | docs/old.md:<l> | archived | claimed implements same
/// item .::counter::f`.
#[test]
fn an_archived_claim_is_still_named() {
    let repo = claims_repo("bc-archived");
    repo.write(
        "docs/old.md",
        "---\nclass: spec\nstatus: shipped\n---\n\n# Old\n\n## Withdrawn {#LAW-OLD}\n\nA rule no longer kept.\n",
    );
    repo.replace(
        "src/counter.rs",
        "// @implements LAW-Y\n",
        "// @implements LAW-Y\n// @implements LAW-OLD\n",
    );
    repo.commit_all("a withdrawn rule still claimed");
    let read = law_t(&repo);
    let document = read.json();
    assert_eq!(
        names(&document, "claims"),
        ["LAW-Y", "LAW-OLD", "LAW-Z", "LAW-W"],
        "{}",
        read.show()
    );
    let old = read
        .layer("claims")
        .into_iter()
        .find(|item| item["name"] == "LAW-OLD")
        .expect("LAW-OLD");
    assert_eq!(old["archived"], json!(true), "{old}");
    let line = line_of(&repo.root, "docs/old.md", "## Withdrawn {#LAW-OLD}");
    let section = claims_section(&read.body()).expect("a Claims section");
    let printed = format!(
        "LAW-OLD | law | Withdrawn | docs/old.md:{line} | archived | claimed implements same item .::counter::f"
    );
    assert!(
        section.lines().any(|candidate| candidate == printed),
        "{printed:?} in\n{section}"
    );
}

/// "Rules and edge cases", degrade: without `[code]` and under cause (1)
/// (an unknown `frameworks` name) no layer 11 is printed, no claims line,
/// `layers.claims` `[]`, `claims_summary` `null`; the text stdout (body,
/// hash, totals) is the no-`[code]` bundle's under (1) too.
#[test]
fn no_code_and_a_code_error_print_no_claims() {
    let repo = claims_repo("bc-degrade");
    let vars = vars_of(&repo);
    let plain = without_code(&repo.root, || bundle_of(&repo, &["LAW-T"], "10000"));
    plain.answered();
    let document = plain.json();
    assert_eq!(document["layers"]["claims"], json!([]));
    assert_eq!(document["claims_summary"], Value::Null);
    assert!(!has_claims_text(&plain.body()), "{}", plain.show());

    let config = repo.read("specengine.toml");
    assert!(config.contains("[code]\nroots = [\"src\", \"tests\"]\n"));
    repo.write(
        "specengine.toml",
        config.replace(
            "[code]\nroots = [\"src\", \"tests\"]\n",
            "[code]\nroots = [\"src\", \"tests\"]\nframeworks = [\"no-such-framework\"]\n",
        ),
    );
    let broken = bundle_in(&repo.root, &["LAW-T"], "10000", &vars);
    broken.answered();
    assert!(
        !broken.binding_notes().is_empty(),
        "premise: cause (1) noted\n{}",
        broken.show()
    );
    let document = broken.json();
    assert_eq!(document["layers"]["claims"], json!([]), "{document}");
    assert_eq!(document["claims_summary"], Value::Null, "{document}");
    assert_eq!(
        broken.text.stdout, plain.text.stdout,
        "(1): the no-[code] bundle's body, hash and totals"
    );
    assert!(without_code_table(&config).len() < config.len());
}

/// "Rules and edge cases", degrade (4): a copy that is no git worktree
/// still names its claims from the listed keys, as the repository does.
#[test]
fn without_git_the_claims_stand() {
    let repo = claims_repo("bc-nogit");
    let committed = law_t(&repo);
    let scratch = Scratch::new("bc-nogit-copy");
    let root = scratch.copy(FIXTURE, "loose");
    let _ = fs::remove_file(root.join("expected.json"));
    let path = std::env::var_os("PATH").unwrap_or_default();
    let vars: Vec<(OsString, OsString)> = vec![
        ("HOME".into(), scratch.home("h").into()),
        ("PATH".into(), path),
    ];
    let loose = bundle_in(&root, &["LAW-T"], "10000", &vars);
    loose.answered();
    assert!(
        !loose.binding_notes().is_empty(),
        "premise: cause (4) noted\n{}",
        loose.show()
    );
    let document = loose.json();
    assert_eq!(names(&document, "claims"), ["LAW-Y", "LAW-Z", "LAW-W"]);
    assert_eq!(
        document["claims_summary"],
        committed.json()["claims_summary"]
    );
    assert_eq!(
        claims_section(&loose.body()),
        claims_section(&committed.body()),
        "the same layer 11"
    );
}

/// "Rules and edge cases": no kind literal in the bundle sources (claims
/// are selected by relation only, ADR-0008): no string literal of core's
/// `check/bundle.rs`, the CLI's `bundle*.rs` and `bindings.rs` equals a
/// kind of spec-a, spec-b, code-a or code-claims (whole literal).
#[test]
fn the_claims_sources_hold_no_kind_literal() {
    let repository = repository_root();
    let mut kinds = BTreeSet::new();
    for corpus in ["spec-a", "spec-b", "code-a", FIXTURE] {
        let text = fs::read_to_string(fixture(corpus).join("specengine.toml")).expect("a config");
        let table: toml::Table = text.parse().expect("a config");
        for (_, spec) in table["ids"].as_table().expect("[ids]") {
            if let Some(kind) = spec.get("kind").and_then(toml::Value::as_str) {
                kinds.insert(kind.to_owned());
            }
        }
    }
    assert!(
        kinds.contains("law") && kinds.contains("mechanic"),
        "{kinds:?}"
    );
    let mut sources = vec![
        "crates/specengine-core/src/check/bundle.rs".to_owned(),
        "crates/specengine-cli/src/bindings.rs".to_owned(),
    ];
    for entry in fs::read_dir(repository.join("crates/specengine-cli/src")).expect("src") {
        let name = entry.expect("an entry").file_name();
        let name = name.to_string_lossy();
        if name.starts_with("bundle") && name.ends_with(".rs") {
            sources.push(format!("crates/specengine-cli/src/{name}"));
        }
    }
    let mut offenders = Vec::new();
    for source in &sources {
        let text = fs::read_to_string(repository.join(source)).expect("a source");
        for (line, literal) in literals(&text) {
            if kinds.contains(&literal) {
                offenders.push(format!("{source}:{line}: {literal:?}"));
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "kind literals:\n{}",
        offenders.join("\n")
    );
}

// ------------------------------------------------------- iteration 2

/// `claims_summary.also_placed` (the slice's iteration 2, "Data": the also
/// line printed in layer 11): `LAW-T` at 10 000 prints the also line, `true`;
/// at its minimum nothing of layer 11 is placed, the also line is a tail
/// entry or only counted, `false`; `LAW-T2` (forty claims, no mention, no
/// unresolved or `verifies` co-claim) has no also line at all, `false` at
/// every budget. M: `also_placed` always `true`.
#[test]
fn also_placed_says_whether_the_also_line_is_printed() {
    let repo = claims_repo("bc-also");
    many(&repo);
    let vars = vars_of(&repo);
    let also_printed = |body: &str| {
        claims_section(body)
            .is_some_and(|section| section.lines().any(|line| line.starts_with("also: ")))
    };

    let placed = law_t(&repo);
    assert!(
        also_printed(&placed.body()),
        "premise: the also line printed\n{}",
        placed.show()
    );
    assert_eq!(
        placed.json()["claims_summary"]["also_placed"],
        json!(true),
        "printed: true"
    );

    let minimum = minimum_in(&repo.root, &["LAW-T"], &vars);
    let low = bundle_in(&repo.root, &["LAW-T"], &minimum.to_string(), &vars);
    low.answered();
    assert!(!also_printed(&low.body()), "premise: {}", low.show());
    let document = low.json();
    assert_eq!(
        document["claims_summary"]["also_placed"],
        json!(false),
        "M: also_placed always true: left out at the minimum {minimum}\n{}",
        low.show()
    );
    // Left out, the also line is a tail entry or counted, never lost.
    let tailed = tail_names(&document).iter().any(|name| name == "also");
    assert!(
        tailed || document["more"].as_u64().is_some_and(|more| more > 0),
        "the also line named or counted: {document}"
    );

    for budget in [
        minimum_in(&repo.root, &["LAW-T2"], &vars).to_string(),
        "10000".to_owned(),
    ] {
        let read = bundle_in(&repo.root, &["LAW-T2"], &budget, &vars);
        read.answered();
        assert!(!also_printed(&read.body()), "{}", read.show());
        assert_eq!(
            read.json()["claims_summary"]["also_placed"],
            json!(false),
            "no also line at {budget}"
        );
    }
}

/// The slice's iteration 2: an inline module's row binds that module, never
/// its namesake of another kind. `src/counter.rs` gains `mod inner` (its
/// inner doc `//! @implements LAW-T`, its `deep` claiming `@configures
/// LAW-W`) and beside it `fn inner` claiming `@implements LAW-U`: the two
/// are in-file twins (`.::counter::inner #1` the module, `#2` the
/// function). `LAW-W` is claimed `same item` on `deep` (within the bound
/// module), its site on `g` the other (`+1`); `LAW-U` `same file` on the
/// function. M: the module row's kind check dropped (the function taken as
/// a bound item).
#[test]
fn a_fn_beside_a_same_named_inline_mod_is_no_bound_item() {
    let repo = claims_repo("bc-mod-twin");
    let text = repo.read("src/counter.rs");
    repo.write(
        "src/counter.rs",
        format!(
            "{text}\npub mod inner {{\n    //! @implements LAW-T\n    // @configures LAW-W\n    pub fn deep() {{}}\n}}\n\n// @implements LAW-U\npub fn inner() {{}}\n"
        ),
    );
    repo.commit_all("an inline module and its namesake");
    let read = law_t(&repo);
    let bound: Vec<String> = read
        .layer("bindings")
        .iter()
        .filter(|row| row["node"] == "LAW-T")
        .map(|row| row["symbol"].as_str().unwrap_or_default().to_owned())
        .collect();
    assert!(
        bound.iter().any(|symbol| symbol == ".::counter::inner #1"),
        "premise: LAW-T binds the inline module: {bound:?}"
    );
    let document = read.json();
    assert_eq!(
        names(&document, "claims"),
        ["LAW-Y", "LAW-Z", "LAW-W", "LAW-U"],
        "{}",
        read.show()
    );
    let claim = |name: &str| {
        read.layer("claims")
            .into_iter()
            .find(|item| item["name"] == name)
            .unwrap_or_else(|| panic!("{name} claimed"))["claim"]
            .clone()
    };
    let ward = claim("LAW-W");
    assert_eq!(ward["scope"], json!("same_item"), "{ward}");
    assert_eq!(ward["symbol"], json!(".::counter::inner::deep"), "{ward}");
    assert_eq!(ward["sites"], json!(2), "{ward}");
    let used = claim("LAW-U");
    assert_eq!(
        used["scope"],
        json!("same_file"),
        "M: the module row's kind check dropped: {used}"
    );
    assert_eq!(used["symbol"], json!(".::counter::inner #2"), "{used}");
    assert_eq!(used["item_kind"], json!("function_item"), "{used}");
}
