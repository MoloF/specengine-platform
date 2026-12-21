//! docs/features/task-claims.md (RM-0153, code-claims S3) "Acceptance
//! criteria", the CLI half: `spec impact --task T [--depth N] [--json]`
//! through the `spec` binary over scratch git copies of
//! `fixtures/code-claims` committed as C0 (`LAW-T` bound on `f` in
//! `src/counter.rs` beside `LAW-Y`, `LAW-Z`, `LAW-N`, `LAW-T-SUB`, two
//! unresolved IDs and `@verifies LAW-V`; `g` there claims `LAW-W`;
//! `src/ledger.rs` holds `h` claiming `LAW-V` and `k` claiming `LAW-U`,
//! which `tests/ledger.rs`' `t_u` verifies). A task on `LAW-T` is made and
//! approved at C0 through the library (the owner's consent a callback) in
//! the copy's own `HOME`, so its snapshot's `HEAD`, the base, is C0.
//!
//! **The oracle is `--since <base>`** (rule 3): on one state the `--task`
//! text with the slice's lines taken out (the task line, the claims line,
//! each outside entry with its indented lines, each mention line) is
//! `spec impact --since <base>`'s text byte for byte, with the same exit
//! and stderr, and its JSON is `--since`'s once `claims` and `input` are
//! set aside ([`compared`]). An outside entry's `tests` are the `verifies`
//! rows `spec impact <ID>` gives that node on the same state
//! ([`verifies_rows`]). What the slice adds (the counts, the entries) is
//! worked out by hand from the fixture and rules 4-7, never copied from a
//! run; its text is built from its JSON by "Data"'s **Text** ([`header`],
//! [`claims_line`], [`outside_header`], [`mention_line`]), so the JSON holds
//! exactly what is printed.
//!
//! - TC1 [`tc1_an_edit_where_no_target_is_bound_lists_its_claim_outside`],
//!   [`tc1_a_claim_a_test_reaches_lists_its_row`]: `LAW-V` outside on `h`'s
//!   edit (`LAW-U` on the unchanged `k` only `file_level` 1); `LAW-U`
//!   outside on `k`'s edit with `t_u`'s row and its `sync`. M: file-level
//!   co-claims listed; the tests lookup dropped.
//! - TC2 [`tc2_context_comes_from_the_base`]: `f`'s body edited and
//!   `@implements LAW-U` added on it: `LAW-U` outside, `added` `true`. M:
//!   the base claims computed over the worktree.
//! - TC3 [`tc3_an_affected_node_reads_in_context`]: `LAW-V` in
//!   `affected_nodes`: in context, `in_context.affected` 1. M: the affected
//!   reason dropped.
//! - TC4 [`tc4_the_target_s_own_item_lists_nothing_outside`],
//!   [`tc4_comments_and_markers_alone_list_nothing`]: `f`'s body alone: no
//!   outside, `base_claims` 2; comments and markers alone: nothing. M: the
//!   base-claims reason dropped.
//! - TC5 [`compared`] in every state (the exits of `--since <base>`);
//!   [`tc5_exits_follow_the_task`] (a draft's note, an unknown task exit 1,
//!   a look-alike and another repository's task exit 2, the form);
//!   [`tc5_a_base_rewritten_away_exits_as_since`] ("Rules": the base not a
//!   commit here).
//! - TC6, the CLI half: the key order of the document, `claims` and its
//!   objects in every answered state ([`assert_claims_shape`]); `claims`
//!   `null` under REF, `--symbol`, `--since` ([`tc5_exits_follow_the_task`];
//!   `impact.rs`, `impact_since.rs`). The MCP half: `specengine-mcp`'s
//!   `mcp_impact.rs`.
//! - TC7 [`tc7_mentions_are_capped_and_the_json_holds_the_printed`],
//!   [`tc7_the_cut_keeps_whole_outside_entries_first`]: 20 generated
//!   outside claims and 30 mentions: 16 mentions listed, `mentions_more`
//!   14; with long summaries past the cap, outside entries cut whole, the
//!   tail naming them.
//! - "Rules and edge cases": a commit after approval is the task's
//!   ([`a_commit_after_approval_is_the_task_s`]; M: the base read as
//!   `HEAD`); deterministic across roots and `HOME`s
//!   ([`one_state_one_answer`]).
//! - Rule 5's bundle reason, iteration 2
//!   ([`the_bundle_reason_holds_the_sections_of_an_item_placed_whole`]): a
//!   claimed section of a criterion the task's bundle places as `text` is
//!   in context (`bundle`); a section of a neighbour placed as `summary`,
//!   and the criterion's section once a small `[budgets] bundle_task`
//!   leaves the criterion unplaced, stay outside. M: the within-text clause
//!   dropped.
//!
//! TC8 is `specengine-mcp`'s `plugin_skills.rs` and `plugin_files.rs`.
//! The fixture is only read; each copy has its own `HOME`.

#![cfg(unix)]

mod bindings_common;
mod code_index_common;
mod common;
mod lock_common;
mod verify_common;

use std::collections::BTreeSet;
use std::fs;

use bindings_common::{
    CAP, ROW_KEYS, Read, STATES, binding_of, first_object_keys, list, raw_order, read_with,
    row_line, run_with, text, vars_of,
};
use common::copy_dir;
use lock_common::LockRepo;
use serde_json::{Value, json};
use verify_common::{approve_task, new_task, new_task_in, plan_task};

/// The fixture of the slice ("Data", **Fixture**).
const FIXTURE: &str = "code-claims";

const COUNTER_RS: &str = "src/counter.rs";
const LEDGER_RS: &str = "src/ledger.rs";
const LIB_RS: &str = "src/lib.rs";
const MANY_RS: &str = "src/many.rs";

/// `TASK_CLAIMS_MENTIONS_MAX` ("Data", **Constant**; a placeholder until
/// RT6).
const TASK_CLAIMS_MENTIONS_MAX: usize = 16;

/// "Description and interactions": not exactly one input, exit 2.
const ONE_INPUT: &str = "spec: impact takes exactly one of REF, --symbol, --since and --task";

/// An outside entry whose node no `verifies` row reaches (rule 6, E4).
const NO_TEST: &str = "  no test reaches it";

/// The top-level keys, in order: `--since`'s and `claims` last ("Data",
/// **JSON**).
const TOP_KEYS: [&str; 17] = [
    "input",
    "reason",
    "revision",
    "depth",
    "seeds",
    "delta",
    "left_out",
    "nodes",
    "tested",
    "symbols",
    "tests",
    "tasks",
    "cards",
    "notes",
    "truncated",
    "code",
    "claims",
];

/// `input`'s keys: `task` joins them.
const INPUT_KEYS: [&str; 4] = ["ref", "symbol", "since", "task"];

/// `claims`' keys, in order.
const CLAIMS_KEYS: [&str; 7] = [
    "task",
    "status",
    "base",
    "counts",
    "outside",
    "mentions",
    "mentions_more",
];

/// `claims.counts`' keys, in order.
const COUNTS_KEYS: [&str; 7] = [
    "claims",
    "in_context",
    "outside",
    "unresolved",
    "verifies",
    "file_level",
    "mentions",
];

/// `claims.counts.in_context`'s keys: rule 5's reasons, in its order.
const IN_CONTEXT_KEYS: [&str; 4] = ["targets", "affected", "bundle", "base_claims"];

/// An outside entry's keys, in order.
const OUTSIDE_KEYS: [&str; 13] = [
    "id",
    "kind",
    "title",
    "path",
    "line",
    "summary",
    "relation",
    "file",
    "symbol",
    "item_kind",
    "item_line",
    "added",
    "tests",
];

/// A mention's keys, in order.
const MENTION_KEYS: [&str; 5] = ["id", "file", "line", "symbol", "item_kind"];

// ------------------------------------------------------------- the edits

/// One edit of the worktree: `from` replaced by `to` in `file`, once.
type Edit = (&'static str, &'static str, &'static str);

/// `h`'s body (`LAW-V`'s item), changed.
const H_BODY: Edit = (
    LEDGER_RS,
    "pub fn h() -> u32 {\n    1\n}",
    "pub fn h() -> u32 {\n    1 + 0\n}",
);

/// `k`'s body (`LAW-U`'s item), changed.
const K_BODY: Edit = (
    LEDGER_RS,
    "pub fn k() -> u32 {\n    2\n}",
    "pub fn k() -> u32 {\n    2 + 0\n}",
);

/// `f`'s body (`LAW-T`'s bound item), changed; `f` stays at its line.
const F_BODY: Edit = (
    COUNTER_RS,
    "pub fn f() {}",
    "pub fn f() {\n    let _step = 1;\n}",
);

/// `@implements LAW-U` added on `f` after its last marker: `f` moves to
/// line 11, its doc comment to line 10.
const U_ON_F: Edit = (
    COUNTER_RS,
    "// @verifies LAW-V\n",
    "// @verifies LAW-V\n// @implements LAW-U\n",
);

/// A comment edited on `f` (a new ID in it), a comment inside `h`'s body
/// and a marker added on `k`: no item changes ("Rules": comments, markers
/// and formatting change no item).
const COMMENTS_ALONE: [Edit; 3] = [
    (
        COUNTER_RS,
        "/// Keeps LAW-M in step.\n",
        "/// Keeps LAW-M in step, as LAW-W asks.\n",
    ),
    (
        LEDGER_RS,
        "pub fn h() -> u32 {\n    1\n}",
        "pub fn h() -> u32 {\n    // One entry per step.\n    1\n}",
    ),
    (
        LEDGER_RS,
        "// @implements LAW-U\npub fn k",
        "// @implements LAW-U\n// @implements LAW-Y\npub fn k",
    ),
];

// ------------------------------------------------------------- the copies

/// A copy whose task on `LAW-T` is approved: the repository, the task's ID
/// and its base (the snapshot's `HEAD`).
struct Claimed {
    repo: LockRepo,
    task: String,
    base: String,
}

impl Claimed {
    fn apply(&self, edits: &[Edit]) {
        for (file, from, to) in edits {
            self.repo.replace(file, from, to);
        }
    }

    fn vars(&self) -> Vec<(std::ffi::OsString, std::ffi::OsString)> {
        vars_of(&self.repo)
    }

    /// `spec <args>` text and `--json` from the root.
    fn read(&self, args: &[&str]) -> Read {
        read_with(&self.repo.root, args, &self.vars())
    }
}

/// `fixtures/code-claims` committed as C0 in its own `HOME`, a task on
/// `LAW-T` made there (planned with `affected` when given) and approved.
fn approved(label: &str, affected: &[&str]) -> Claimed {
    let repo = LockRepo::of(label, FIXTURE, "repo", &[]);
    approve_on(repo, affected)
}

/// The task of [`approved`] on `repo` as it stands (its `HEAD` the base).
fn approve_on(repo: LockRepo, affected: &[&str]) -> Claimed {
    let task = new_task(&repo, &["LAW-T"]);
    assert_eq!(task, "T-0001", "premise: the first task of its HOME");
    if !affected.is_empty() {
        plan_task(
            &repo,
            &task,
            &["The counter steps once per call."],
            affected,
        );
    }
    approve_task(&repo, &task);
    let base = repo.head();
    Claimed { repo, task, base }
}

/// TC7's corpus: C0, then 20 documents `LAW-G00`..`LAW-G19` (each with a
/// summary, long ones past the cap when `long`), a document of 30 sections
/// `LAW-H00`..`LAW-H29`, and `src/many.rs`' one item `many` claiming every
/// `LAW-G` and naming every `LAW-H` in its doc comment, one per line;
/// committed, then the task approved there.
fn generated(label: &str, long: bool) -> Claimed {
    let repo = LockRepo::of(label, FIXTURE, "repo", &[]);
    for n in 0..20 {
        repo.write(
            &format!("docs/gen/g{n:02}.md"),
            format!(
                "---\nclass: canon\nid: LAW-G{n:02}\nowner: owner\nreviewed: 2026-12-20\n---\n\n\
                 # Generated law {n:02}\n\n{}\n",
                summary_of(n, long)
            ),
        );
    }
    let mut marks =
        String::from("---\nclass: canon\nowner: owner\nreviewed: 2026-12-20\n---\n\n# Marks\n");
    for n in 0..30 {
        marks.push_str(&format!("\n## Mark {n:02} {{#LAW-H{n:02}}}\n\nA mark.\n"));
    }
    repo.write("docs/gen/marks.md", marks);
    repo.write(MANY_RS, many_rs());
    repo.append(LIB_RS, "pub mod many;\n");
    repo.commit_all("the generated claims");
    approve_on(repo, &[])
}

/// `LAW-G<n>`'s summary: one line; ~2 500 characters when `long`.
fn summary_of(n: usize, long: bool) -> String {
    let tail = if long {
        " and holds it still".repeat(130)
    } else {
        String::new()
    };
    format!("Generated law {n:02} holds its line{tail}.")
}

/// `src/many.rs`: its module doc on line 1, 20 markers on lines 3-22, 30
/// doc-comment lines naming `LAW-H00`.. on lines 23-52, `many` on line 53.
fn many_rs() -> String {
    let mut many = String::from("//! Many claims on one item.\n\n");
    for n in 0..20 {
        many.push_str(&format!("// @implements LAW-G{n:02}\n"));
    }
    for n in 0..30 {
        many.push_str(&format!("/// See LAW-H{n:02}.\n"));
    }
    many.push_str("pub fn many() -> u32 {\n    1\n}\n");
    many
}

/// `many`'s body, changed.
const MANY_BODY: Edit = (MANY_RS, "    1\n}\n", "    1 + 0\n}\n");

// ------------------------------------------------------------ the oracle

/// The text with the slice's lines taken out: the first line when it is
/// the task line (`task <T> | base …`; impact's own task lines are
/// `task <T> | <status> | …`), the claims line, each `outside` line with
/// the indented lines under it, each `mention` line.
fn without_claims_text(stdout: &str) -> String {
    let mut out = String::new();
    let mut in_outside = false;
    for (at, line) in stdout.split_inclusive('\n').enumerate() {
        let bare = line.trim_end_matches('\n');
        if at == 0 && bare.starts_with("task ") && bare.contains(" | base ") {
            continue;
        }
        if in_outside && bare.starts_with("  ") {
            continue;
        }
        in_outside = false;
        if bare.starts_with("outside ") {
            in_outside = true;
            continue;
        }
        if bare.starts_with("claims: ") || bare.starts_with("mention ") {
            continue;
        }
        out.push_str(line);
    }
    out
}

/// A document without `claims`, `input`, and `truncated`'s two new counts.
fn without_claims_json(document: &Value) -> Value {
    let mut document = document.clone();
    let object = document.as_object_mut().expect("a JSON object");
    object.remove("claims");
    object.remove("input");
    if let Some(truncated) = object.get_mut("truncated").and_then(Value::as_object_mut) {
        truncated.remove("outside");
        truncated.remove("mentions");
    }
    document
}

/// The task line: `task <T> | base <7 hex> | <status>`.
fn header(task: &str, base: &str, status: &str) -> String {
    format!("task {task} | base {} | {status}", &base[..7])
}

/// The claims line from `counts`: `claims: <n> on changed items: <i> in
/// context, <o> outside`, then the nonzero of `; unresolved <u>`, `;
/// verifies <v>`, `; file-level <l>`, `; mentions <m>`.
fn claims_line(counts: &Value) -> String {
    let n = |key: &str| {
        counts[key]
            .as_u64()
            .unwrap_or_else(|| panic!("counts.{key} a count: {counts}"))
    };
    let in_context: u64 = IN_CONTEXT_KEYS
        .iter()
        .map(|key| {
            counts["in_context"][*key]
                .as_u64()
                .unwrap_or_else(|| panic!("in_context.{key} a count: {counts}"))
        })
        .sum();
    let mut line = format!(
        "claims: {} on changed items: {in_context} in context, {} outside",
        n("claims"),
        n("outside")
    );
    for (key, word) in [
        ("unresolved", "unresolved"),
        ("verifies", "verifies"),
        ("file_level", "file-level"),
        ("mentions", "mentions"),
    ] {
        if n(key) > 0 {
            line.push_str(&format!("; {word} {}", n(key)));
        }
    }
    line
}

/// An outside entry's first line: `outside <ID> | <kind or -> | <title or
/// -> | <path>:<line> | <relation> <file>:<item_line> <symbol>
/// <item_kind>[ | added by this task]`.
fn outside_header(entry: &Value) -> String {
    let or_dash = |value: &Value| value.as_str().unwrap_or("-").to_owned();
    let mut line = format!(
        "outside {} | {} | {} | {}:{} | {} {}:{} {} {}",
        text(&entry["id"]),
        or_dash(&entry["kind"]),
        or_dash(&entry["title"]),
        text(&entry["path"]),
        entry["line"],
        text(&entry["relation"]),
        text(&entry["file"]),
        entry["item_line"],
        text(&entry["symbol"]),
        text(&entry["item_kind"]),
    );
    if entry["added"] == json!(true) {
        line.push_str(" | added by this task");
    }
    line
}

/// A mention's line: `mention <ID> | <file>:<line> | <symbol> <item_kind>`.
fn mention_line(mention: &Value) -> String {
    format!(
        "mention {} | {}:{} | {} {}",
        text(&mention["id"]),
        text(&mention["file"]),
        mention["line"],
        text(&mention["symbol"]),
        text(&mention["item_kind"]),
    )
}

/// The key order of `claims` and its objects in the raw `--json` stdout.
#[track_caller]
fn assert_claims_shape(raw: &str, what: &str) {
    let needle = ",\"claims\":{";
    let open = raw
        .rfind(needle)
        .unwrap_or_else(|| panic!("{what}: a top-level claims object\n{raw}"))
        + needle.len()
        - 1;
    assert_eq!(raw_order(raw, open), CLAIMS_KEYS, "{what}: claims' keys");
    let claims = &raw[open..];
    let at = |key: &str| {
        let needle = format!("\"{key}\":{{");
        claims
            .find(&needle)
            .unwrap_or_else(|| panic!("{what}: {key}\n{claims}"))
            + needle.len()
            - 1
    };
    assert_eq!(
        raw_order(claims, at("counts")),
        COUNTS_KEYS,
        "{what}: counts' keys"
    );
    assert_eq!(
        raw_order(claims, at("in_context")),
        IN_CONTEXT_KEYS,
        "{what}: in_context's keys"
    );
    if let Some(keys) = first_object_keys(claims, "outside") {
        assert_eq!(keys, OUTSIDE_KEYS, "{what}: an outside entry's keys");
    }
    if let Some(keys) = first_object_keys(claims, "tests") {
        assert_eq!(keys, ROW_KEYS, "{what}: an outside entry's test row");
    }
    if let Some(keys) = first_object_keys(claims, "mentions") {
        assert_eq!(keys, MENTION_KEYS, "{what}: a mention's keys");
    }
}

/// "Data", **Text**, against the JSON: the task line, `--since`'s header,
/// the claims line and `impact:` summary first; then each outside entry
/// (its header, its summary line when it has one, one `  test <row line>`
/// per `tests` row or `  no test reaches it`), then each mention line, in
/// the JSON's order; nothing of the slice after them. The JSON's lists
/// hold exactly the printed entries.
#[track_caller]
fn assert_claims_text(read: &Read, claims: &Value, task: &str, base: &str, what: &str) {
    let lines: Vec<&str> = read.text.stdout.lines().collect();
    let show = || read.show();
    assert_eq!(
        lines.first().copied(),
        Some(header(task, base, text(&claims["status"])).as_str()),
        "{what}: the task line first\n{}",
        show()
    );
    assert!(
        lines
            .get(1)
            .is_some_and(|line| line.starts_with(&format!("since {}: ", &base[..7]))),
        "{what}: --since's header second\n{}",
        show()
    );
    assert_eq!(
        lines.get(2).copied(),
        Some(claims_line(&claims["counts"]).as_str()),
        "{what}: the claims line third\n{}",
        show()
    );
    assert!(
        lines
            .get(3)
            .is_some_and(|line| line.starts_with("impact: nodes ")),
        "{what}: impact's summary fourth\n{}",
        show()
    );
    let mut at = 4;
    for entry in list(&claims["outside"]) {
        assert_eq!(
            lines.get(at).copied(),
            Some(outside_header(&entry).as_str()),
            "{what}: an outside entry's header\n{}",
            show()
        );
        at += 1;
        let end = lines[at..]
            .iter()
            .position(|line| !line.starts_with("  "))
            .map_or(lines.len(), |offset| at + offset);
        let mut block = &lines[at..end];
        if let Some(summary) = entry["summary"].as_str() {
            assert_eq!(
                block.first().copied(),
                Some(format!("  {summary}").as_str()),
                "{what}: {}'s summary under its header\n{}",
                text(&entry["id"]),
                show()
            );
            block = &block[1..];
        }
        let rows = list(&entry["tests"]);
        let tests: Vec<&str> = block
            .iter()
            .copied()
            .filter(|line| line.starts_with("  test "))
            .collect();
        let want: Vec<String> = rows
            .iter()
            .map(|row| format!("  test {}", row_line(row, &binding_of(row))))
            .collect();
        assert_eq!(
            tests,
            want,
            "{what}: {}'s test rows\n{}",
            text(&entry["id"]),
            show()
        );
        assert_eq!(
            block.iter().filter(|line| **line == NO_TEST).count(),
            usize::from(rows.is_empty()),
            "{what}: {}: `no test reaches it` exactly when no row\n{}",
            text(&entry["id"]),
            show()
        );
        at = end;
    }
    for mention in list(&claims["mentions"]) {
        assert_eq!(
            lines.get(at).copied(),
            Some(mention_line(&mention).as_str()),
            "{what}: a mention line\n{}",
            show()
        );
        at += 1;
    }
    if let Some(next) = lines.get(at) {
        assert!(
            !next.starts_with("outside ")
                && !next.starts_with("mention ")
                && !next.starts_with("  "),
            "{what}: nothing of the slice after its entries: {next:?}\n{}",
            show()
        );
    }
    let printed = |prefix: &str| lines.iter().filter(|line| line.starts_with(prefix)).count();
    assert_eq!(
        printed("outside "),
        list(&claims["outside"]).len(),
        "{what}: the JSON holds exactly the printed outside entries"
    );
    assert_eq!(
        printed("mention "),
        list(&claims["mentions"]).len(),
        "{what}: the JSON holds exactly the printed mentions"
    );
}

/// Rule 3 and TC5 on the state as it stands: `spec impact --task T
/// <extra>` against `spec impact --since <base> <extra>`, text and JSON:
/// the same exit and stderr; answered, the `--task` text without the
/// slice's lines is `--since`'s byte for byte and its JSON `--since`'s
/// once `claims` and `input` are set aside, `claims` checked against the
/// text and its own counts; at exit 1, `claims` `null`. The `--task` read
/// and its `claims`.
#[track_caller]
fn compared(c: &Claimed, extra: &[&str], what: &str) -> (Read, Value) {
    let mut task_args = vec!["impact", "--task", c.task.as_str()];
    task_args.extend_from_slice(extra);
    let mut since_args = vec!["impact", "--since", c.base.as_str()];
    since_args.extend_from_slice(extra);
    let task = c.read(&task_args);
    let since = c.read(&since_args);
    assert_eq!(
        task.code(),
        since.code(),
        "{what}: --task exits as --since <base> (TC5)\n{}\n{}",
        task.show(),
        since.show()
    );
    assert_eq!(
        task.text.stderr, since.text.stderr,
        "{what}: the notes of --since <base>"
    );
    let raw = &task.json_run.stdout;
    assert_eq!(raw_order(raw, 0), TOP_KEYS, "{what}: the top keys\n{raw}");
    let input = raw.find("\"input\":{").expect("input") + "\"input\":".len();
    assert_eq!(raw_order(raw, input), INPUT_KEYS, "{what}: input's keys");
    let document = task.json();
    let other = since.json();
    assert_eq!(
        document["input"],
        json!({"ref": null, "symbol": null, "since": null, "task": c.task}),
        "{what}: input as given"
    );
    assert_eq!(
        other["input"],
        json!({"ref": null, "symbol": null, "since": c.base, "task": null}),
        "{what}: --since's input"
    );
    assert_eq!(other["claims"], Value::Null, "{what}: --since: claims null");
    assert_eq!(
        without_claims_json(&document),
        without_claims_json(&other),
        "{what}: the document is --since <base>'s but claims and input"
    );
    let claims = document["claims"].clone();
    if task.code() != 0 {
        assert_eq!(
            task.text.stdout,
            "",
            "{what}: stdout empty at exit {}",
            task.code()
        );
        assert_eq!(claims, Value::Null, "{what}: exit 1: claims null");
        return (task, claims);
    }
    assert_eq!(
        without_claims_text(&task.text.stdout),
        since.text.stdout,
        "{what}: the rest is --since <base>'s, byte for byte\n{}",
        task.show()
    );
    assert_claims_shape(raw, what);
    assert_eq!(claims["task"], json!(c.task), "{what}: claims.task");
    assert_eq!(claims["base"], json!(c.base), "{what}: the snapshot's HEAD");
    assert_eq!(document["revision"], json!(c.base), "{what}: revision");
    assert_claims_text(&task, &claims, &c.task, &c.base, what);
    let counts = &claims["counts"];
    let in_context: u64 = IN_CONTEXT_KEYS
        .iter()
        .map(|key| counts["in_context"][*key].as_u64().expect("a count"))
        .sum();
    assert_eq!(
        counts["claims"].as_u64(),
        Some(in_context + counts["outside"].as_u64().expect("a count")),
        "{what}: each claim in context or outside: {counts}"
    );
    (task, claims)
}

/// The counts object, `in_context` as `[targets, affected, bundle,
/// base_claims]`.
fn counts(
    claims: u64,
    in_context: [u64; 4],
    outside: u64,
    unresolved: u64,
    verifies: u64,
    file_level: u64,
    mentions: u64,
) -> Value {
    let [targets, affected, bundle, base_claims] = in_context;
    json!({
        "claims": claims,
        "in_context": {
            "targets": targets,
            "affected": affected,
            "bundle": bundle,
            "base_claims": base_claims
        },
        "outside": outside,
        "unresolved": unresolved,
        "verifies": verifies,
        "file_level": file_level,
        "mentions": mentions
    })
}

/// The `verifies` rows `spec impact <id>` gives `id` on the state as it
/// stands (rule 6's "its `verifies` rows with `sync`").
fn verifies_rows(c: &Claimed, id: &str) -> Vec<Value> {
    let run = run_with(&c.repo.root, &["impact", id, "--json"], &c.vars());
    run.code(0);
    list(&run.json()["tests"])
        .into_iter()
        .filter(|row| row["node"] == id)
        .collect()
}

/// The IDs of a list of entries, in order.
fn ids(entries: &Value) -> Vec<String> {
    list(entries)
        .iter()
        .map(|entry| text(&entry["id"]).to_owned())
        .collect()
}

// ------------------------------------------------------------------- TC1

/// TC1: `h`'s body alone: `LAW-V` (claimed on `h`, in none of C) is
/// outside with its header (`law`, `Vale`, `docs/laws.md:21`), no summary
/// (a section has none: `spec-cli-bundle.md` "Summary"), its claim site
/// (`implements` on `h`, line 4) and its `verifies` rows; `LAW-U`, on the
/// unchanged `k` of the changed file, is only `file_level` 1; exit 0, as
/// `--since <base>`'s, `--depth 0` too. M: file-level co-claims listed
/// (`LAW-U` listed); the tests lookup dropped (LAW-V's row unprinted: the
/// fixture's `@verifies LAW-V` on `f`).
#[test]
fn tc1_an_edit_where_no_target_is_bound_lists_its_claim_outside() {
    let c = approved("tc1-h", &[]);
    c.apply(&[H_BODY]);
    let (read, claims) = compared(&c, &[], "h's body");
    assert_eq!(read.code(), 0);
    assert_eq!(claims["status"], json!("ready"), "approved, unclaimed");
    assert_eq!(
        claims["counts"],
        counts(1, [0, 0, 0, 0], 1, 0, 0, 1, 0),
        "one claim on h, outside; k's LAW-U file-level"
    );
    assert_eq!(
        claims["outside"],
        json!([{
            "id": "LAW-V",
            "kind": "law",
            "title": "Vale",
            "path": "docs/laws.md",
            "line": 21,
            "summary": null,
            "relation": "implements",
            "file": LEDGER_RS,
            "symbol": ".::ledger::h",
            "item_kind": "function_item",
            "item_line": 4,
            "added": false,
            "tests": verifies_rows(&c, "LAW-V")
        }]),
        "LAW-V outside, never LAW-U\n{}",
        read.show()
    );
    assert_eq!(claims["mentions"], json!([]), "h's comments name no ID");
    assert_eq!(claims["mentions_more"], json!(0));
    let lines: Vec<&str> = read.text.stdout.lines().collect();
    assert_eq!(
        lines[2],
        "claims: 1 on changed items: 0 in context, 1 outside; file-level 1"
    );
    assert_eq!(
        lines[4],
        "outside LAW-V | law | Vale | docs/laws.md:21 | implements src/ledger.rs:4 .::ledger::h function_item",
        "\n{}",
        read.show()
    );
    assert!(
        !read.text.stdout.contains("LAW-U |"),
        "LAW-U is counted, never listed\n{}",
        read.show()
    );
    // `--depth` is `--since`'s.
    let (_, at_depth) = compared(&c, &["--depth", "0"], "h's body, --depth 0");
    assert_eq!(
        at_depth["outside"], claims["outside"],
        "--depth leaves the claims"
    );
}

/// TC1: `k`'s body alone: `LAW-U` outside with `t_u`'s row (the one
/// `verifies` row of `LAW-U`, `tests/ledger.rs`) and its `sync`, printed
/// `  test <row line>`; `LAW-V` on the unchanged `h` `file_level` 1. M:
/// the tests lookup dropped.
#[test]
fn tc1_a_claim_a_test_reaches_lists_its_row() {
    let c = approved("tc1-k", &[]);
    c.apply(&[K_BODY]);
    let rows = verifies_rows(&c, "LAW-U");
    assert_eq!(rows.len(), 1, "premise: t_u verifies LAW-U: {rows:?}");
    assert_eq!(
        rows[0]["file"],
        json!("tests/ledger.rs"),
        "premise: {rows:?}"
    );
    assert!(
        text(&rows[0]["symbol"]).ends_with("t_u"),
        "premise: t_u's row: {rows:?}"
    );
    assert!(
        STATES.contains(&text(&rows[0]["sync"])),
        "premise: a sync word: {rows:?}"
    );
    let (read, claims) = compared(&c, &[], "k's body");
    assert_eq!(
        claims["counts"],
        counts(1, [0, 0, 0, 0], 1, 0, 0, 1, 0),
        "one claim on k, outside; h's LAW-V file-level"
    );
    assert_eq!(
        claims["outside"],
        json!([{
            "id": "LAW-U",
            "kind": "law",
            "title": "Use",
            "path": "docs/laws.md",
            "line": 25,
            "summary": null,
            "relation": "implements",
            "file": LEDGER_RS,
            "symbol": ".::ledger::k",
            "item_kind": "function_item",
            "item_line": 9,
            "added": false,
            "tests": rows
        }]),
        "LAW-U outside with t_u's row\n{}",
        read.show()
    );
    let want = format!("  test {}", row_line(&rows[0], &binding_of(&rows[0])));
    assert!(
        read.text.stdout.lines().any(|line| line == want),
        "t_u's row printed under LAW-U: {want:?}\n{}",
        read.show()
    );
    assert!(
        !read.text.stdout.lines().any(|line| line == NO_TEST),
        "a test reaches LAW-U\n{}",
        read.show()
    );
}

// ------------------------------------------------------------------- TC2

/// TC2: `f`'s body edited and `@implements LAW-U` added on `f`. `LAW-U` is
/// claimed at C0 only in `src/ledger.rs`, so the base claims (`LAW-T`'s
/// bound file at C0: `LAW-Y`, `LAW-Z`, `LAW-W`) never hold it: outside,
/// `added` `true`, its site `f` at line 11, ` | added by this task`. The
/// rest of `f`'s claims are in context: `LAW-T`, `LAW-T-SUB` targets,
/// `LAW-N` the bundle's (layer 7), `LAW-Y`, `LAW-Z` base claims;
/// `LAW-GONE`, `PR-0007` unresolved, `LAW-V` the `verifies` one, `g`'s
/// `LAW-W` file-level, `LAW-M` in `f`'s doc comment (line 10 now) the one
/// mention. M: the base claims computed over the worktree (`LAW-U` in
/// context, `base_claims` 3).
#[test]
fn tc2_context_comes_from_the_base() {
    let c = approved("tc2-base", &[]);
    c.apply(&[F_BODY, U_ON_F]);
    let (read, claims) = compared(&c, &[], "f's body and a marker the task adds");
    assert_eq!(
        claims["counts"],
        counts(6, [2, 0, 1, 2], 1, 2, 1, 1, 1),
        "\n{}",
        read.show()
    );
    assert_eq!(
        claims["outside"],
        json!([{
            "id": "LAW-U",
            "kind": "law",
            "title": "Use",
            "path": "docs/laws.md",
            "line": 25,
            "summary": null,
            "relation": "implements",
            "file": COUNTER_RS,
            "symbol": ".::counter::f",
            "item_kind": "function_item",
            "item_line": 11,
            "added": true,
            "tests": verifies_rows(&c, "LAW-U")
        }]),
        "LAW-U outside, added by this task\n{}",
        read.show()
    );
    assert!(
        read.text.stdout.lines().any(|line| line
            == "outside LAW-U | law | Use | docs/laws.md:25 | implements src/counter.rs:11 .::counter::f function_item | added by this task"),
        "\n{}",
        read.show()
    );
    assert_eq!(
        claims["mentions"],
        json!([{
            "id": "LAW-M",
            "file": COUNTER_RS,
            "line": 10,
            "symbol": ".::counter::f",
            "item_kind": "function_item"
        }]),
        "LAW-M in f's doc comment"
    );
}

// ------------------------------------------------------------------- TC3

/// TC3: `LAW-V` in T's `affected_nodes` (planned before approval), the
/// edit of TC1: `LAW-V` in context, counted `affected`; no outside line.
/// M: the affected reason dropped (`LAW-V` outside).
#[test]
fn tc3_an_affected_node_reads_in_context() {
    let c = approved("tc3-affected", &["LAW-V"]);
    c.apply(&[H_BODY]);
    let (read, claims) = compared(&c, &[], "h's body, LAW-V affected");
    assert_eq!(
        claims["counts"],
        counts(1, [0, 1, 0, 0], 0, 0, 0, 1, 0),
        "\n{}",
        read.show()
    );
    assert_eq!(claims["outside"], json!([]));
    assert!(
        !read
            .text
            .stdout
            .lines()
            .any(|line| line.starts_with("outside ")),
        "no outside line\n{}",
        read.show()
    );
}

// ------------------------------------------------------------------- TC4

/// TC4: `f`'s body alone: its claims are `LAW-T`, `LAW-T-SUB` (targets),
/// `LAW-N` (the bundle's), `LAW-Y`, `LAW-Z` (base claims): `outside` 0,
/// `base_claims` 2, no outside line; the unresolved, `verifies`,
/// file-level and mention counts as TC2's. M: the base-claims reason
/// dropped (`LAW-Y`, `LAW-Z` outside).
#[test]
fn tc4_the_target_s_own_item_lists_nothing_outside() {
    let c = approved("tc4-f", &[]);
    c.apply(&[F_BODY]);
    let (read, claims) = compared(&c, &[], "f's body");
    assert_eq!(
        claims["counts"],
        counts(5, [2, 0, 1, 2], 0, 2, 1, 1, 1),
        "\n{}",
        read.show()
    );
    assert_eq!(claims["outside"], json!([]), "\n{}", read.show());
    assert_eq!(
        read.text.stdout.lines().nth(2),
        Some(
            "claims: 5 on changed items: 5 in context, 0 outside; unresolved 2; verifies 1; file-level 1; mentions 1"
        )
    );
    assert_eq!(
        claims["mentions"],
        json!([{
            "id": "LAW-M",
            "file": COUNTER_RS,
            "line": 9,
            "symbol": ".::counter::f",
            "item_kind": "function_item"
        }]),
        "\"Data\"'s `mention LAW-M | src/counter.rs:9 | …`"
    );
    assert!(
        read.text
            .stdout
            .lines()
            .any(|line| line == "mention LAW-M | src/counter.rs:9 | .::counter::f function_item"),
        "\n{}",
        read.show()
    );
}

/// TC4: comments and markers alone, in both files (a new ID in `f`'s doc
/// comment, a comment inside `h`'s body, a marker added on `k`): no item
/// changes, so no claim, no outside line and no mention.
#[test]
fn tc4_comments_and_markers_alone_list_nothing() {
    let c = approved("tc4-comments", &[]);
    c.apply(&COMMENTS_ALONE);
    let (read, claims) = compared(&c, &[], "comments and markers alone");
    let document = read.json();
    for state in ["changed", "added", "removed"] {
        assert_eq!(
            document["delta"][state],
            json!([]),
            "premise: no item {state}"
        );
    }
    let counts = &claims["counts"];
    for key in ["claims", "outside", "unresolved", "verifies", "mentions"] {
        assert_eq!(counts[key], json!(0), "counts.{key}: {counts}");
    }
    assert_eq!(claims["outside"], json!([]));
    assert_eq!(claims["mentions"], json!([]));
    assert_eq!(claims["mentions_more"], json!(0));
    assert!(
        !read
            .text
            .stdout
            .lines()
            .any(|line| line.starts_with("outside ") || line.starts_with("mention ")),
        "nothing listed\n{}",
        read.show()
    );
}

// ------------------------------------------------------------------- TC5

/// TC5: a never-approved task exits 0 with the note `task T has no
/// snapshot: compare after approval` (stderr and `notes`), `claims.base`
/// `null`, its status, no list; an unknown task exits 1 (stdout empty, the
/// reason naming it last, `claims` `null`); a look-alike ID exits 2 naming
/// its Latin form (`spec task show`'s exits: `tasks.md` "Exits"); another
/// repository's task exits 2 naming it and `run the command there`;
/// `--task` beside REF, `--symbol` or `--since` is the form, exit 2; REF,
/// `--symbol` and `--since` answer with `input.task` and `claims` `null`.
#[test]
fn tc5_exits_follow_the_task() {
    let c = approved("tc5-exits", &[]);
    c.apply(&[H_BODY]);

    // Never approved.
    let draft = new_task(&c.repo, &["LAW-T"]);
    let read = c.read(&["impact", "--task", draft.as_str()]);
    read.answered();
    let note = format!("task {draft} has no snapshot: compare after approval");
    assert!(
        read.text.stderr.contains(&note),
        "the note on stderr\n{}",
        read.show()
    );
    let document = read.json();
    assert!(
        document["notes"]
            .as_array()
            .is_some_and(|notes| notes.iter().any(|one| text(one).contains(&note))),
        "the note in notes: {}",
        document["notes"]
    );
    assert_eq!(
        raw_order(&read.json_run.stdout, 0),
        TOP_KEYS,
        "the top keys"
    );
    assert_eq!(document["input"]["task"], json!(draft));
    let claims = &document["claims"];
    assert_eq!(claims["task"], json!(draft), "{claims}");
    assert_eq!(claims["status"], json!("draft"), "{claims}");
    assert_eq!(claims["base"], Value::Null, "no snapshot: base null");
    for key in ["outside", "mentions"] {
        assert!(
            claims[key].as_array().is_none_or(Vec::is_empty),
            "no list: {key} {claims}"
        );
    }
    assert!(
        !read
            .text
            .stdout
            .lines()
            .any(|line| line.starts_with("outside ") || line.starts_with("mention ")),
        "no list\n{}",
        read.show()
    );

    // No such task: exit 1.
    let read = c.read(&["impact", "--task", "T-0099"]);
    assert_eq!(read.code(), 1, "{}", read.show());
    assert_eq!(read.text.stdout, "", "exit 1: stdout empty");
    let document = read.json();
    let reason = text(&document["reason"]).to_owned();
    assert!(reason.contains("T-0099"), "the reason names it: {reason:?}");
    assert_eq!(
        read.text.stderr.lines().last(),
        Some(format!("spec: {reason}").as_str()),
        "the reason last"
    );
    assert_eq!(document["claims"], Value::Null, "exit 1: claims null");

    // A look-alike (a Cyrillic Te): exit 2, its Latin form named.
    let read = c.read(&["impact", "--task", "\u{0422}-0001"]);
    assert_eq!(read.code(), 2, "{}", read.show());
    assert_eq!(
        (read.text.stdout.as_str(), read.json_run.stdout.as_str()),
        ("", ""),
        "exit 2: stdout empty"
    );
    assert!(read.text.stderr.contains("T-0001"), "{}", read.show());

    // Another repository's task (a copy: another git directory, the same
    // `HOME` and slug): exit 2 naming it.
    let other = c.repo.scratch.join("other");
    copy_dir(&c.repo.root, &other);
    let other = fs::canonicalize(&other).expect("the other repository");
    let theirs = new_task_in(&c.repo, &other, &["LAW-T"]);
    let read = c.read(&["impact", "--task", theirs.as_str()]);
    assert_eq!(read.code(), 2, "{}", read.show());
    assert_eq!(
        (read.text.stdout.as_str(), read.json_run.stdout.as_str()),
        ("", ""),
        "exit 2: stdout empty"
    );
    assert!(
        read.text.stderr.contains(&theirs) && read.text.stderr.contains("run the command there"),
        "{}",
        read.show()
    );

    // The form.
    let task = c.task.as_str();
    let base = c.base.as_str();
    let forms: [&[&str]; 4] = [
        &["impact", "--task", task, "--since", base],
        &["impact", "LAW-T", "--task", task],
        &["impact", "--symbol", "f", "--task", task],
        &["impact", "--task", task, "--json", "--since", "HEAD"],
    ];
    for args in forms {
        let run = run_with(&c.repo.root, args, &c.vars());
        run.code(2);
        assert_eq!(run.stdout, "", "{args:?}: stdout empty");
        assert!(run.stderr.contains(ONE_INPUT), "{args:?}: {}", run.show());
    }

    // The other inputs: `claims` null.
    let others: [&[&str]; 3] = [
        &["impact", "LAW-T"],
        &["impact", "--symbol", "f"],
        &["impact", "--since", base],
    ];
    for args in others {
        let read = c.read(args);
        read.answered();
        assert_eq!(raw_order(&read.json_run.stdout, 0), TOP_KEYS, "{args:?}");
        let document = read.json();
        assert_eq!(document["input"]["task"], Value::Null, "{args:?}");
        assert_eq!(document["claims"], Value::Null, "{args:?}");
        assert!(
            !read.text.stdout.starts_with("task ")
                && !read
                    .text
                    .stdout
                    .lines()
                    .any(|line| line.starts_with("claims: ")),
            "{args:?}: no claims text\n{}",
            read.show()
        );
    }
}

/// "Rules and edge cases": the base no commit here (C0 amended away, the
/// reflog expired, the objects pruned): `--task` exits 1 as `--since
/// <base>` does, its reason naming the base, `claims` `null`.
#[test]
fn tc5_a_base_rewritten_away_exits_as_since() {
    let c = approved("tc5-rewritten", &[]);
    c.apply(&[H_BODY]);
    let git = |args: &[&str]| {
        c.repo.git.git(&c.repo.root, args);
    };
    git(&[
        "commit",
        "-q",
        "--no-verify",
        "--amend",
        "-m",
        "the fixture, rewritten",
    ]);
    assert_ne!(c.repo.head(), c.base, "premise: HEAD rewritten");
    git(&["reflog", "expire", "--expire=now", "--all"]);
    git(&["gc", "-q", "--prune=now"]);
    let (read, claims) = compared(&c, &[], "the base pruned");
    assert_eq!(read.code(), 1, "--since's exit 1\n{}", read.show());
    assert_eq!(claims, Value::Null);
    let reason = text(&read.json()["reason"]).to_owned();
    assert!(
        reason.contains(&c.base[..7]),
        "the reason names the base: {reason:?}"
    );
}

// ------------------------------------------------------------------- TC7

/// TC7: 20 outside claims (`many`'s `LAW-G00`..`LAW-G19`, each a document
/// with a summary, no test) and 30 mentions in its doc comment: within
/// the cap, uncut; every outside entry with its summary line and `no test
/// reaches it`; the first `TASK_CLAIMS_MENTIONS_MAX` mentions listed in
/// line order (`LAW-H00`..`LAW-H15`, lines 23-38), `mentions_more` 14,
/// `counts.mentions` 30; the JSON holds exactly the printed items. M: the
/// mentions cap not applied.
#[test]
fn tc7_mentions_are_capped_and_the_json_holds_the_printed() {
    let c = generated("tc7-caps", false);
    c.apply(&[MANY_BODY]);
    let (read, claims) = compared(&c, &[], "20 outside, 30 mentions");
    let document = read.json();
    assert_eq!(document["truncated"], Value::Null, "within the cap: uncut");
    let shown = read.text.stdout.chars().count();
    assert!(shown <= CAP, "{shown} characters");
    assert_eq!(
        claims["counts"],
        counts(20, [0, 0, 0, 0], 20, 0, 0, 0, 30),
        "\n{}",
        read.show()
    );
    let outside: BTreeSet<String> = ids(&claims["outside"]).into_iter().collect();
    let want: BTreeSet<String> = (0..20).map(|n| format!("LAW-G{n:02}")).collect();
    assert_eq!(outside, want, "every generated claim outside");
    for entry in list(&claims["outside"]) {
        let n: usize = text(&entry["id"])["LAW-G".len()..]
            .parse()
            .expect("a generated ID");
        assert_eq!(entry["summary"], json!(summary_of(n, false)), "{entry}");
        assert_eq!(entry["title"], json!(format!("Generated law {n:02}")));
        assert_eq!(entry["path"], json!(format!("docs/gen/g{n:02}.md")));
        assert_eq!(entry["kind"], json!("law"));
        assert_eq!(entry["relation"], json!("implements"));
        assert_eq!(entry["file"], json!(MANY_RS));
        assert_eq!(entry["symbol"], json!(".::many::many"));
        assert_eq!(entry["item_kind"], json!("function_item"));
        assert_eq!(entry["item_line"], json!(53));
        assert_eq!(entry["added"], json!(false));
        assert_eq!(entry["tests"], json!([]), "no test reaches it");
    }
    let mentions = list(&claims["mentions"]);
    assert_eq!(mentions.len(), TASK_CLAIMS_MENTIONS_MAX, "the cap");
    for (n, mention) in mentions.iter().enumerate() {
        assert_eq!(
            mention,
            &json!({
                "id": format!("LAW-H{n:02}"),
                "file": MANY_RS,
                "line": 23 + n,
                "symbol": ".::many::many",
                "item_kind": "function_item"
            }),
            "the first mentions by line"
        );
    }
    assert_eq!(
        claims["mentions_more"],
        json!(30 - TASK_CLAIMS_MENTIONS_MAX)
    );
}

/// TC7, the cut ("Rules and edge cases"): the same 20 claims with
/// summaries of ~2 500 characters put the text past `OUTPUT_CAP_CHARS`:
/// the task line, header, claims line and summary print (the totals
/// before the cut); outside entries print whole, first, while they fit;
/// the first that does not fit and every later item (the mentions,
/// `--since`'s parts) are cut; the tail names `<o> outside claims` and
/// `<m> mentions`; the text before the tail stays within the cap; the JSON
/// holds exactly the printed entries and `truncated` counts the rest. M:
/// the JSON holding an unprinted entry; mentions printed before outside
/// entries.
#[test]
fn tc7_the_cut_keeps_whole_outside_entries_first() {
    let c = generated("tc7-cut", true);
    c.apply(&[MANY_BODY]);
    let task = c.read(&["impact", "--task", c.task.as_str()]);
    let since = c.read(&["impact", "--since", c.base.as_str()]);
    assert_eq!(task.code(), since.code(), "TC5\n{}", task.show());
    task.answered();
    let raw = &task.json_run.stdout;
    assert_eq!(raw_order(raw, 0), TOP_KEYS);
    assert_claims_shape(raw, "the cut");
    let document = task.json();
    let claims = &document["claims"];
    assert_claims_text(&task, claims, &c.task, &c.base, "the cut");
    let lines: Vec<&str> = task.text.stdout.lines().collect();
    let shown: usize = task
        .text
        .stdout
        .split_inclusive('\n')
        .filter(|line| !line.starts_with("[truncated: "))
        .map(|line| line.chars().count())
        .sum();
    assert!(shown <= CAP, "{shown} characters before the tail");
    assert_eq!(
        claims["counts"]["outside"],
        json!(20),
        "the totals before the cut"
    );
    assert_eq!(claims["counts"]["mentions"], json!(30));
    let printed = list(&claims["outside"]).len();
    assert!(
        (1..20).contains(&printed),
        "some outside entries print, not all: {printed}\n{}",
        task.show()
    );
    let truncated = &document["truncated"];
    assert_eq!(
        truncated["outside"],
        json!(20 - printed),
        "truncated.outside: {truncated}"
    );
    assert_eq!(
        claims["mentions"],
        json!([]),
        "after the first cut entry every later item is cut"
    );
    assert_eq!(
        truncated["mentions"].as_u64().expect("a count")
            + claims["mentions_more"].as_u64().expect("a count"),
        30,
        "the mentions: listed, cut or counted past the cap: {truncated}"
    );
    assert_eq!(document["nodes"], json!([]), "--since's parts after them");
    assert!(
        !lines.iter().any(|line| line.starts_with("node ")),
        "no node line\n{}",
        task.show()
    );
    assert_eq!(
        truncated["nodes"],
        json!(list(&since.json()["nodes"]).len()),
        "every node cut: {truncated}"
    );
    let tail = lines.last().copied().unwrap_or_default();
    assert!(
        tail.starts_with("[truncated: ")
            && tail.contains(&format!("{} outside claims", 20 - printed))
            && tail.contains(&format!("{} mentions", truncated["mentions"])),
        "the tail names the outside claims and mentions cut: {tail:?}"
    );
}

// ------------------------------------------------- rules and edge cases

/// "Rules and edge cases": a commit after approval is attributed to the
/// task: `h`'s edit committed, `HEAD` moved past the base, `--task` still
/// compares with the snapshot's `HEAD` (`LAW-V` outside), while `--since
/// HEAD` sees no change. M: the base read as `HEAD`.
#[test]
fn a_commit_after_approval_is_the_task_s() {
    let c = approved("tc-committed", &[]);
    c.apply(&[H_BODY]);
    c.repo.commit_all("the task's work");
    assert_ne!(c.repo.head(), c.base, "premise: HEAD moved");
    let at_head = c.read(&["impact", "--since", "HEAD"]);
    at_head.answered();
    assert_eq!(
        at_head.json()["delta"]["changed"],
        json!([]),
        "premise: nothing changed since HEAD"
    );
    let (_, claims) = compared(&c, &[], "h's body committed");
    assert_eq!(ids(&claims["outside"]), ["LAW-V"]);
}

/// "Rules and edge cases": deterministic, no root, `HOME` or date: two
/// copies at other roots with their own `HOME`s, the same edits, print the
/// same text, JSON and stderr, and a repeat run the same bytes.
#[test]
fn one_state_one_answer() {
    let one = approved("tc-one", &[]);
    let two = approved("tc-two", &[]);
    assert_eq!(one.base, two.base, "premise: the sandbox commits alike");
    for c in [&one, &two] {
        c.apply(&[H_BODY, F_BODY, U_ON_F]);
    }
    let first = one.read(&["impact", "--task", one.task.as_str()]);
    first.answered();
    let again = one.read(&["impact", "--task", one.task.as_str()]);
    let other = two.read(&["impact", "--task", two.task.as_str()]);
    assert_eq!(first.bytes(), again.bytes(), "a repeat run");
    assert_eq!(first.bytes(), other.bytes(), "another root and HOME");
}

// ------------------------------------------- rule 5: items placed whole

/// The criterion of [`placed_whole`]: `LAW-CHECK` verifies `LAW-T` (the
/// bundle's layer 4, placed as `text` when it fits), its section
/// `LAW-CHECK-STEP` long enough (~1 000 tokens) to leave the criterion
/// unplaced under a budget of [`SMALL_TASK_BUDGET`].
fn checks_md() -> String {
    format!(
        "---\nclass: canon\nid: LAW-CHECK\nowner: owner\nreviewed: 2026-12-20\nlinks:\n  \
         verifies: [LAW-T]\n---\n\n# Check\n\nThe check counts the steps.\n\n\
         ## Step {{#LAW-CHECK-STEP}}\n\n{}\n",
        "A step is counted once and only once, whatever the caller does. ".repeat(60)
    )
}

/// The neighbour of [`placed_whole`]: `LAW-LIMIT` constrains `LAW-T` (layer
/// 7, header and summary, never `text`), its section `LAW-LIMIT-EDGE`.
const LIMITS_MD: &str = "---\nclass: canon\nid: LAW-LIMIT\nowner: owner\nreviewed: 2026-12-20\n\
                         links:\n  constrains: [LAW-T]\n---\n\n# Limit\n\nThe limit caps the \
                         count.\n\n## Edge {#LAW-LIMIT-EDGE}\n\nThe edge is where the count \
                         stops.\n";

/// A `[budgets] bundle_task` that fits the target's frame and text but not
/// the criterion's text.
const SMALL_TASK_BUDGET: &str = "600";

/// C0, then `docs/checks.md`, `docs/limits.md` and `h` claiming
/// `LAW-CHECK-STEP` and `LAW-LIMIT-EDGE` beside `LAW-V`, committed; the
/// task on `LAW-T` approved there; `h`'s body edited.
fn placed_whole(label: &str) -> Claimed {
    let repo = LockRepo::of(label, FIXTURE, "repo", &[]);
    repo.write("docs/checks.md", checks_md());
    repo.write("docs/limits.md", LIMITS_MD);
    repo.replace(
        LEDGER_RS,
        "// @implements LAW-V\n",
        "// @implements LAW-V\n// @implements LAW-CHECK-STEP\n// @implements LAW-LIMIT-EDGE\n",
    );
    repo.commit_all("a criterion and a neighbour, claimed on h");
    let c = approve_on(repo, &[]);
    c.apply(&[H_BODY]);
    c
}

/// The item named `name` in a bundle layer, if placed there.
fn placed(document: &Value, layer: &str, name: &str) -> Option<Value> {
    list(&document["layers"][layer])
        .into_iter()
        .find(|item| item["name"] == name)
}

/// Rule 5's bundle reason (iteration 2): a claimed node is in context under
/// `bundle` when it lies within an item the task's bundle places whole
/// (form `text`), the item itself included; an item placed as `outline`,
/// `header` or `summary` adds only itself. On `h`'s edit, with the default
/// `bundle_task` (10 000): `LAW-CHECK-STEP`, within the criterion placed as
/// `text`, is in context (`bundle` 1); `LAW-LIMIT-EDGE`, within the
/// neighbour placed as `summary`, and `LAW-V` are outside. With
/// `[budgets] bundle_task = 600` the criterion is no longer placed (a tail
/// name at most): `LAW-CHECK-STEP` is outside too. The forms are premises
/// read from `spec bundle LAW-T --budget <n>` (the package's request: its
/// targets, that budget, no discipline). M: the within-text clause dropped
/// (`LAW-CHECK-STEP` outside at 10 000).
#[test]
fn the_bundle_reason_holds_the_sections_of_an_item_placed_whole() {
    let c = placed_whole("tc-whole");
    let at = |budget: &str| {
        let read = c.read(&["bundle", "LAW-T", "--budget", budget]);
        read.answered();
        read.json()
    };
    let wide = at("10000");
    assert_eq!(
        placed(&wide, "criteria", "LAW-CHECK").map(|item| item["form"].clone()),
        Some(json!("text")),
        "premise: the criterion placed whole at 10 000: {}",
        wide["layers"]["criteria"]
    );
    let limit = placed(&wide, "neighbours", "LAW-LIMIT")
        .unwrap_or_else(|| panic!("premise: the neighbour placed: {}", wide["layers"]));
    assert_ne!(
        limit["form"],
        json!("text"),
        "premise: a neighbour is never text"
    );
    let narrow = at(SMALL_TASK_BUDGET);
    assert!(
        placed(&narrow, "criteria", "LAW-CHECK").is_none(),
        "premise: the criterion unplaced at {SMALL_TASK_BUDGET}: {}",
        narrow["layers"]["criteria"]
    );

    let (read, claims) = compared(&c, &[], "the criterion placed whole");
    assert_eq!(
        claims["counts"],
        counts(3, [0, 0, 1, 0], 2, 0, 0, 1, 0),
        "LAW-CHECK-STEP in context under bundle\n{}",
        read.show()
    );
    assert_eq!(
        ids(&claims["outside"]),
        ["LAW-V", "LAW-LIMIT-EDGE"],
        "\n{}",
        read.show()
    );

    c.repo.append(
        "specengine.toml",
        &format!("\n[budgets]\nbundle_task = {SMALL_TASK_BUDGET}\n"),
    );
    let (read, claims) = compared(&c, &[], "the criterion unplaced");
    assert_eq!(
        claims["counts"],
        counts(3, [0, 0, 0, 0], 3, 0, 0, 1, 0),
        "LAW-CHECK-STEP outside once its criterion is unplaced\n{}",
        read.show()
    );
    let outside: BTreeSet<String> = ids(&claims["outside"]).into_iter().collect();
    assert_eq!(
        outside,
        ["LAW-V", "LAW-CHECK-STEP", "LAW-LIMIT-EDGE"]
            .map(str::to_owned)
            .into_iter()
            .collect::<BTreeSet<_>>(),
        "\n{}",
        read.show()
    );
}
