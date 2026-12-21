//! AC-02–AC-05, AC-13 and AC-14 of docs/features/mcp-read.md: every read
//! tool answers what the CLI library answers for the same request and
//! `Env` (text = `stderr_lines` + `render_text`, exit 2 = the `CliError`
//! line(s); `structuredContent` = the parsed `render_json`, absent on exit
//! 2; `isError` on exit 1 and 2), in both protocol eras, on scratch copies
//! of `fixtures/spec-a` and `fixtures/spec-b`; schema-invalid arguments are
//! an error result with rmcp's `Parameters` message (no `structuredContent`,
//! no JSON-RPC error; AC-05 as amended) and the session goes on; input
//! schemas are flat (Data); every
//! `structuredContent` conforms to its tool's `outputSchema` (a test-local
//! walker: types, key sets, all required).
//!
//! AC-02's `lantern-keep/MEC-STAMINA` is not a valid REF (`slug/ID` names a
//! feature slug): it is checked for parity (the CLI's exit 1) and the
//! valid scoped form `stamina-tuning/AC-07` is used instead.
//!
//! M: links re-sorted, the warning dropped, a cut of MCP's own, the body
//! re-rendered, an MCP default budget, exit 1 as success, the session ended,
//! -32602 for a bad argument, a nested parameter struct, a CLI key missing
//! from a mirror type.
//!
//! RD-4 of docs/features/code-tools.md (6b-1): AC-13's flat rule holds for
//! the three code tools too (`find_symbols`' four forms four nullable
//! strings, `limit` an integer as `search`'s, `refs` requiring `id`,
//! `unmapped` requiring nothing). M: a nested or `oneOf` input.
//!
//! RD-7 of docs/features/show-bindings.md (7a-1):
//! `get_node_with_bindings_equals_show_bindings` over a git repository of
//! `fixtures/code-a` with the golden lock (drift edits) and over spec-a
//! (no `[code]`); AC-13 with `with`'s enum `["links", "bindings"]`; AC-14
//! with `bindings` non-null once, its keys and a row's 14. M7: `with:
//! ["bindings"]` ignored. Variant: a CLI key without its mirror.
//!
//! docs/features/doc-modal.md DM-2, `get_node` with links on
//! `fixtures/flow-aside`: each link's `title` and `end_kind`, the CLI
//! library's within the schema, which requires both, nullable.
//!
//! Non-Latin characters are Unicode escapes (ADR-0024).

#![cfg(unix)]

mod common;

#[path = "../../specengine-cli/tests/common/git.rs"]
mod git;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use common::blake3::blake3_hex;
use common::read::{
    CODE_TOOLS, ERAS, READ_TOOLS, Session, assert_bad_arguments, checked_call, cli_env, conforms,
    content_text, flat_input_problems, library, output_schemas,
};
use common::*;
use serde_json::{Value, json};
use specengine_cli::{Env, Globals};

/// A scratch copy of a fixture with its own `HOME`.
struct Project {
    _scratch: Scratch,
    home: PathBuf,
    root: PathBuf,
}

impl Project {
    /// A git repository of `fixtures/code-a` with the golden lock
    /// committed, then verify_node.rs' drift edits written (uncommitted):
    /// rows of every class.
    fn golden() -> Self {
        let scratch = Scratch::new("read-golden");
        let home = scratch.home("h");
        let root = scratch.copy("code-a", "copy");
        let _ = std::fs::remove_file(root.join("expected.json"));
        std::fs::copy(
            fixture("spec-lock").join("code-a.lock"),
            root.join("spec.lock"),
        )
        .expect("the golden lock");
        let sandbox = git::Sandbox::new(scratch.path());
        sandbox.init(&root);
        sandbox.add_all(&root);
        sandbox.commit(&root, "code-a and its lock");
        replace(
            &root,
            "crates/tally/src/counter.rs",
            "CAP: u32 = 10;",
            "CAP: u32 = 12;",
        );
        replace(&root, "data/limits.ron", "cap: 10,", "cap: 12,");
        replace(
            &root,
            "docs/spec/counter.md",
            "The count never exceeds the cap.",
            "The count never exceeds the cap, ever.",
        );
        Self {
            _scratch: scratch,
            home,
            root,
        }
    }

    /// A git repository of `fixtures/verify-tests` (the kiln) with the
    /// golden format-3 lock (`fixtures/spec-lock/verify-tests.tested.lock`:
    /// four blocks, each `verified` at the fixture's state), committed
    /// (docs/features/tested-reads.md "Acceptance criteria").
    fn kiln() -> Self {
        let scratch = Scratch::new("read-kiln");
        let home = scratch.home("h");
        let root = scratch.copy("verify-tests", "copy");
        let _ = std::fs::remove_file(root.join("expected.json"));
        std::fs::copy(
            fixture("spec-lock").join("verify-tests.tested.lock"),
            root.join("spec.lock"),
        )
        .expect("the golden lock");
        let sandbox = git::Sandbox::new(scratch.path());
        sandbox.init(&root);
        sandbox.add_all(&root);
        sandbox.commit(&root, "the kiln and its evidence");
        Self {
            _scratch: scratch,
            home,
            root,
        }
    }

    fn new(fixture: &str) -> Self {
        let scratch = Scratch::new(&format!("read-{fixture}"));
        let home = scratch.home("h");
        let root = scratch.copy(fixture, "copy");
        Self {
            _scratch: scratch,
            home,
            root,
        }
    }

    fn env(&self) -> Env {
        cli_env(&self.root, Some(&self.home))
    }

    fn open(&self, era: common::read::Era) -> (Session, BTreeMap<String, Value>) {
        let mut session = Session::open(era, &[], Some(&self.root), Home::At(&self.home));
        let schemas = output_schemas(&session.tools());
        (session, schemas)
    }

    /// Every call of `calls` in both eras, checked against the library;
    /// the results by era, in call order.
    fn parity(&self, calls: &[(&str, Value)]) -> Vec<Vec<Value>> {
        let env = self.env();
        let globals = Globals::default();
        let mut by_era = Vec::new();
        for era in ERAS {
            let (mut session, schemas) = self.open(era);
            let results = calls
                .iter()
                .map(|(tool, args)| {
                    checked_call(&mut session, &schemas, tool, args.clone(), &env, &globals)
                })
                .collect();
            let done = session.finish();
            assert!(done.status.success(), "{era:?}: {}", done.stderr);
            assert_eq!(done.stderr, "", "{era:?}: stderr");
            by_era.push(results);
        }
        by_era
    }
}

fn node(id: &str) -> (&'static str, Value) {
    ("get_node", json!({"id": id}))
}

fn links(id: &str, archive: Option<bool>) -> (&'static str, Value) {
    let mut args = json!({"id": id, "with": ["links"]});
    if let Some(archive) = archive {
        args["archive"] = json!(archive);
    }
    ("get_node", args)
}

// ------------------------------------------------------------------ AC-02

/// docs/canon/flow-links.md "MCP mirror": `get_node` with links carries a
/// labelled edge's `kind` and `when` and equals the CLI in both eras. The
/// mirror leaves those two keys undescribed (`require_all` cannot express an
/// optional key), so they alone stand outside `conforms`' exact keys: the
/// published schema forbids no extra key, and the document less those two
/// meets it exactly. A document of plain links meets it whole. M: a third
/// undescribed key on a link; `additionalProperties` on the schema.
#[test]
fn flow_labels_reach_get_node_within_its_schema() {
    let project = Project::new("flow-relay");
    let env = project.env();
    let globals = Globals::default();
    let args = json!({"id": "LEG-RUN", "with": ["links"]});
    let want = library("get_node", &args, &env, &globals);
    let document = want.document.clone().expect("exit 0 has a document");
    for era in ERAS {
        let (mut session, schemas) = project.open(era);
        let reply = session.call("get_node", args.clone());
        let done = result(&reply);
        assert_eq!(content_text(done), want.text, "{era:?}");
        assert_eq!(done["structuredContent"], document, "{era:?}");
        let shown = &done["structuredContent"]["nodes"][0]["links"];
        let outgoing = shown["outgoing"].as_array().expect("outgoing");
        assert_eq!(outgoing.len(), 3, "{shown}");
        assert!(outgoing[0].get("kind").is_none(), "{shown}");
        assert_eq!(outgoing[1]["kind"], json!("repeat"), "{shown}");
        assert_eq!(outgoing[1]["when"], json!("the torch is relit"), "{shown}");
        assert!(
            content_text(done).contains("| kind repeat | when the torch is relit"),
            "{}",
            content_text(done)
        );

        let schema = &schemas["get_node"];
        assert!(
            !schema.to_string().contains("additionalProperties"),
            "the published schema forbids no extra key: {schema}"
        );
        let mut less_the_two = document.clone();
        for side in ["outgoing", "incoming"] {
            let links = less_the_two["nodes"][0]["links"][side]
                .as_array_mut()
                .expect("links");
            for link in links {
                let link = link.as_object_mut().expect("a link");
                link.remove("kind");
                link.remove("when");
            }
        }
        assert_ne!(less_the_two, document, "the two keys were there");
        conforms(schema, &less_the_two, "$").expect("the rest is exactly the schema's");
        let refused = conforms(schema, &document, "$").expect_err("the exact rule is live here");
        assert!(refused.contains("\"kind\""), "{refused}");
        let done = session.finish();
        assert!(done.status.success(), "{era:?}: {}", done.stderr);
    }
    // Plain links only: the exact rule holds whole.
    project.parity(&[links("KIT-TORCH", None), node("LEG-RUN")]);
}

#[test]
fn ac02_get_node_matches_show_for_every_ref_form() {
    let project = Project::new("spec-a");
    let calls = [
        node("R-12"),
        node("MEC-STAMINA"),
        node("TERM-tired"),
        node("QST-031"),
        node("stamina-tuning/AC-07"),
        // Deviation 10: `slug/ID` is a feature slug; the CLI answers exit 1.
        node("lantern-keep/MEC-STAMINA"),
        node("MEC-STAMINA#RULE-STAM-REGEN"),
        node("MEC-STAMINA#RULE-STAM-REGEN@3"),
        node("docs/spec/movement/stamina.md"),
        node("DEC-0007"),
        links("MEC-STAMINA", None),
        links("MEC-STAMINA", Some(true)),
        links("MEC-STAMINA", Some(false)),
        links("R-12", Some(true)),
        links("DOM-MOVEMENT", None),
        ("get_node", json!({"id": "R-12", "with": []})),
    ];
    let results = project.parity(&calls);
    for era in &results {
        // The valid forms answer; the scoped form shows the section.
        for index in [0, 1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] {
            assert_eq!(era[index]["isError"], json!(false), "{:?}", calls[index]);
        }
        assert_eq!(era[4]["structuredContent"]["nodes"][0]["line"], json!(24));
        assert_eq!(era[5]["isError"], json!(true), "lantern-keep/MEC-STAMINA");
        assert!(
            content_text(&era[10]).contains("MEC-SPRINT"),
            "links listed: {}",
            content_text(&era[10])
        );
    }
    assert_eq!(
        without_result_type(&results[0]),
        without_result_type(&results[1]),
        "both eras give the same results"
    );

    let project = Project::new("spec-b");
    project.parity(&[
        node("REQ-001"),
        node("\u{0422}\u{0420}\u{0411}-001"),
        node("\u{0412}\u{041e}\u{041f}-07"),
        node("dry-run/CRIT-01"),
        node("MOD-CLI#CMD-SYNC"),
        node("docs/records/ADR/ADR-0002.md"),
        links("REQ-001", None),
        links("REQ-001", Some(true)),
    ]);
}

#[test]
fn ac02_several_holders_keep_their_warning() {
    let project = Project::new("spec-a");
    write(
        &project.root,
        "docs/features/lantern-fuel.md",
        "---\nclass: spec\nstatus: draft\n---\n\n# Lantern fuel\n\n## Acceptance criteria\n\n\
         ### Fuel lasts the night {#AC-07}\n\nMeasured.\n",
    );
    let results = project.parity(&[node("AC-07"), links("AC-07", None)]);
    for era in &results {
        for result in era {
            let text = content_text(result);
            let first = text.lines().next().unwrap_or_default();
            assert!(
                first.starts_with("warning: ")
                    && first.contains("lantern-fuel/AC-07")
                    && first.contains("stamina-tuning/AC-07"),
                "the several-holders warning leads the text: {}",
                clip(text)
            );
            assert_eq!(
                result["structuredContent"]["nodes"]
                    .as_array()
                    .map(Vec::len),
                Some(2),
                "both holders"
            );
        }
    }
}

// ------------------------------------------------------------------ AC-03

#[test]
fn ac03_search_and_tree_match_the_cli() {
    let project = Project::new("spec-a");
    let results = project.parity(&[
        ("search", json!({"query": "stamina"})),
        (
            "search",
            json!({"query": "stamina", "kinds": ["requirement"]}),
        ),
        (
            "search",
            json!({"query": "stamina regenerates", "kinds": ["requirement", "mechanic"]}),
        ),
        ("search", json!({"query": "stamina", "limit": 1})),
        ("search", json!({"query": "stamina", "limit": 20})),
        ("search", json!({"query": "stamina", "limit": 200})),
        ("search", json!({"query": "stamina", "archive": true})),
        ("search", json!({"query": "regeneration", "archive": false})),
        ("search", json!({"query": "zzyzxquux"})),
        (
            "search",
            json!({"query": "stamina", "limit": null, "kinds": null}),
        ),
        ("get_tree", json!({})),
        ("get_tree", json!({"root": "DOM-MOVEMENT"})),
        ("get_tree", json!({"root": "MEC-STAMINA"})),
        ("get_tree", json!({"depth": 0})),
        ("get_tree", json!({"depth": 1})),
        ("get_tree", json!({"kinds": ["mechanic"]})),
        (
            "get_tree",
            json!({"kinds": ["rule", "edge-case"], "depth": 2}),
        ),
        ("get_tree", json!({"archive": true})),
        ("get_tree", json!({"root": "DOM-NOPE"})),
        ("get_tree", json!({"root": null, "depth": null})),
    ]);
    for era in &results {
        assert_eq!(
            era[3]["structuredContent"]["hits"].as_array().map(Vec::len),
            Some(1),
            "limit 1"
        );
        assert_eq!(era[18]["isError"], json!(true), "a root naming nothing");
        for (index, result) in era.iter().enumerate() {
            if index != 18 {
                assert_eq!(result["isError"], json!(false), "call {index}");
            }
        }
    }
    let project = Project::new("spec-b");
    project.parity(&[
        ("search", json!({"query": "worktree"})),
        (
            "search",
            json!({"query": "worktree", "kinds": ["term"], "limit": 2}),
        ),
        ("get_tree", json!({})),
        ("get_tree", json!({"root": "MOD-CLI", "depth": 1})),
        ("get_tree", json!({"kinds": ["command", "flag"]})),
    ]);
}

/// A corpus whose tree and search answers pass the 40 000-character cap.
fn wide_corpus(root: &Path) {
    let title_tail = "lantern wick ".repeat(20);
    for n in 0..600 {
        write(
            root,
            &format!("docs/spec/wide/W-{n:04}.md"),
            format!(
                "---\nclass: canon\nparent: DOM-GAME\n---\n\n# Quillfeather {n} {title_tail}\n\n\
                 The quillfeather paragraph {n}.\n"
            ),
        );
    }
}

#[test]
fn ac03_search_and_tree_are_cut_as_the_cli_cuts() {
    let project = Project::new("spec-a");
    wide_corpus(&project.root);
    let results = project.parity(&[
        ("get_tree", json!({})),
        ("get_tree", json!({"root": "DOM-GAME", "depth": 1})),
        ("search", json!({"query": "quillfeather", "limit": 200})),
        ("search", json!({"query": "quillfeather"})),
    ]);
    for era in &results {
        for index in [0, 1, 2] {
            let result = &era[index];
            assert_eq!(
                result["structuredContent"]["truncated"],
                json!(true),
                "call {index} is cut"
            );
            let text = content_text(result);
            assert!(
                text.lines().any(|line| line.starts_with("[truncated: ")),
                "call {index}: the CLI's tail: {}",
                clip(text)
            );
        }
        assert_eq!(era[3]["structuredContent"]["truncated"], json!(false));
    }
}

// ------------------------------------------------------------------ AC-04

#[test]
fn ac04_bundle_body_and_hash_are_the_clis() {
    let project = Project::new("spec-a");
    let results = project.parity(&[
        (
            "get_context_bundle",
            json!({"node_ids": ["MEC-STAMINA"], "budget": 10000}),
        ),
        ("get_context_bundle", json!({"node_ids": ["MEC-STAMINA"]})),
        (
            "get_context_bundle",
            json!({"node_ids": ["MEC-STAMINA", "QST-031", "stamina-tuning/AC-07"], "budget": 6000}),
        ),
    ]);
    for era in &results {
        let document = &era[0]["structuredContent"];
        let body = document["body"].as_str().expect("body");
        let hash = document["bundle_hash"].as_str().expect("bundle_hash");
        assert_eq!(hash, format!("b3:{}", blake3_hex(body.as_bytes())));
        let text = content_text(&era[0]);
        assert!(
            text.starts_with(body),
            "the text starts with the body byte for byte"
        );
        assert!(
            text.contains(&format!("\nbundle_hash {hash}\n")),
            "the text names the same hash"
        );
        assert_eq!(document["budget"], json!(10000));
        assert_eq!(
            era[1]["structuredContent"]["budget"],
            json!(2000),
            "default"
        );
    }

    // `[budgets] bundle_node` of the project's config, no MCP default.
    let config = read_text(&project.root, "specengine.toml");
    write(
        &project.root,
        "specengine.toml",
        format!("{config}\n[budgets]\nbundle_node = 4321\n"),
    );
    let results = project.parity(&[("get_context_bundle", json!({"node_ids": ["MEC-STAMINA"]}))]);
    for era in &results {
        assert_eq!(era[0]["structuredContent"]["budget"], json!(4321));
    }
}

// ------------------------------------------------------------------ AC-05

#[test]
fn ac05_errors_are_the_clis_and_the_session_goes_on() {
    let project = Project::new("spec-a");
    let env = project.env();
    let globals = Globals::default();
    let cannot_run = [
        // A Cyrillic look-alike letter: refused naming the Latin fix.
        (node("M\u{0415}C-STAMINA"), "MEC-STAMINA"),
        (node("\u{0410}-101"), "A-101"),
        (node("other:R-12"), "project:"),
        (("get_tree", json!({"depth": -1})), "depth"),
        (("search", json!({"query": "ab cd"})), "spec: "),
        (("search", json!({"query": "stamina", "limit": 0})), "limit"),
        (
            ("search", json!({"query": "stamina", "limit": 201})),
            "limit",
        ),
        (
            (
                "get_context_bundle",
                json!({"node_ids": ["MEC-STAMINA"], "budget": 0}),
            ),
            "spec: ",
        ),
        (
            (
                "get_context_bundle",
                json!({"node_ids": ["MEC-STAMINA"], "budget": 10}),
            ),
            "minimum",
        ),
        (("get_context_bundle", json!({"node_ids": []})), "spec: "),
        (
            ("get_node", json!({"id": "R-12", "archive": true})),
            "--links",
        ),
        // docs/features/show-bindings.md: `archive` still with "links"
        // only.
        (
            (
                "get_node",
                json!({"id": "R-12", "with": ["bindings"], "archive": true}),
            ),
            "--links",
        ),
    ];
    // Schema-invalid arguments and what rmcp's message names.
    let invalid = [
        (("get_tree", json!({"depth": "x"})), "invalid type"),
        (
            ("get_node", json!({"id": "R-12", "bogus": 1})),
            "unknown field `bogus`",
        ),
        (
            ("get_node", json!({"id": "R-12", "with": ["tasks"]})),
            "unknown variant `tasks`",
        ),
        (("get_node", json!({})), "missing field `id`"),
        (("search", json!({"query": 7})), "invalid type"),
        (
            ("get_context_bundle", json!({"node_ids": "MEC-STAMINA"})),
            "invalid type",
        ),
        (("get_tree", json!({"kinds": "mechanic"})), "invalid type"),
    ];
    for era in ERAS {
        let (mut session, schemas) = project.open(era);
        // Exit 1: an error result with the reason and the exit-1 document.
        let result = checked_call(
            &mut session,
            &schemas,
            "get_node",
            json!({"id": "MEC-NOPE"}),
            &env,
            &globals,
        );
        assert_eq!(result["isError"], json!(true), "{era:?} MEC-NOPE");
        assert!(
            content_text(&result).starts_with("spec: ")
                && content_text(&result).contains("MEC-NOPE"),
            "{era:?}: {result}"
        );
        assert_eq!(result["structuredContent"]["nodes"], json!([]));
        assert!(
            result["structuredContent"]["reason"]
                .as_str()
                .is_some_and(|reason| reason.contains("MEC-NOPE"))
        );
        checked_call(
            &mut session,
            &schemas,
            "get_context_bundle",
            json!({"node_ids": ["MEC-NOPE"]}),
            &env,
            &globals,
        );
        // Exit 2: an error result with the CLI's line, no structuredContent.
        for ((tool, args), needle) in &cannot_run {
            let result = checked_call(&mut session, &schemas, tool, args.clone(), &env, &globals);
            assert_eq!(result["isError"], json!(true), "{era:?} {tool} {args}");
            assert!(
                result.get("structuredContent").is_none(),
                "{era:?} {tool} {args}"
            );
            let text = content_text(&result);
            assert!(
                text.contains(needle) && text.ends_with('\n'),
                "{era:?} {tool} {args}: want {needle:?} in {text:?}"
            );
            // The next call answers.
            let next = checked_call(
                &mut session,
                &schemas,
                "get_node",
                json!({"id": "R-12"}),
                &env,
                &globals,
            );
            assert_eq!(next["isError"], json!(false));
        }
        // Schema-invalid or unknown arguments (AC-05 as amended): an error
        // result with rmcp's `Parameters` message, no structuredContent, no
        // JSON-RPC error; then the next call answers.
        for ((tool, args), needle) in &invalid {
            let reply = session.call(tool, args.clone());
            assert_bad_arguments(&reply, needle, &format!("{era:?} {tool} {args}"));
            // (`ping` is no 2026-07-28 method: rmcp answers -32601.)
            let next = session.request("tools/list", json!({}));
            common::result(&next);
            let next = checked_call(
                &mut session,
                &schemas,
                "search",
                json!({"query": "stamina", "limit": 1}),
                &env,
                &globals,
            );
            assert_eq!(next["isError"], json!(false));
        }
        // An unknown tool is no read tool.
        let reply = session.call("get_nodes", json!({"id": "R-12"}));
        assert!(
            reply.get("error").is_some() || reply["result"]["isError"] == json!(true),
            "{era:?}: an unknown tool answered: {reply}"
        );
        let done = session.finish();
        assert!(done.status.success(), "{era:?}: {}", done.stderr);
        assert_eq!(done.stderr, "", "{era:?}: stderr");
        assert!(done.messages.is_empty(), "{era:?}: {:?}", done.messages);
    }
}

/// Results without the stateless `resultType`, to compare the eras.
fn without_result_type(results: &[Value]) -> Vec<Value> {
    results
        .iter()
        .map(|result| {
            let mut result = result.clone();
            if let Some(object) = result.as_object_mut() {
                object.remove("resultType");
            }
            result
        })
        .collect()
}

// ------------------------------------------------------------------ AC-13

#[test]
fn ac13_every_input_schema_is_flat() {
    for era in ERAS {
        let mut session = Session::open(era, &[], None, Home::Fresh);
        let list = session.tools();
        // docs/features/code-tools.md RD-4: the code tools alike.
        for name in READ_TOOLS.iter().chain(&CODE_TOOLS) {
            let schema = &tool(&list, name)["inputSchema"];
            let problems = flat_input_problems(name, schema);
            assert!(problems.is_empty(), "{era:?}: {problems:?}\n{schema}");
        }
        code_input_schemas_are_the_flags(&list, era);
        let required = |name: &str| tool(&list, name)["inputSchema"]["required"].clone();
        assert_eq!(required("get_node"), json!(["id"]));
        assert_eq!(required("search"), json!(["query"]));
        assert_eq!(required("get_context_bundle"), json!(["node_ids"]));
        assert!(
            required("get_tree").is_null() || required("get_tree") == json!([]),
            "get_tree requires nothing"
        );
        let properties = |name: &str| -> Vec<String> {
            tool(&list, name)["inputSchema"]["properties"]
                .as_object()
                .expect("properties")
                .keys()
                .cloned()
                .collect()
        };
        assert_eq!(
            properties("get_tree"),
            ["archive", "depth", "kinds", "root"]
        );
        assert_eq!(properties("get_node"), ["archive", "id", "with"]);
        assert_eq!(properties("search"), ["archive", "kinds", "limit", "query"]);
        // docs/features/department-practices.md "The bundle: layer 10, `--discipline`":
        // `disciplines`, `--discipline`'s, optional.
        assert_eq!(
            properties("get_context_bundle"),
            ["budget", "disciplines", "node_ids"]
        );
        // docs/features/show-bindings.md "MCP get_node": the enum in that
        // order; docs/features/node-history.md NH6: `history` third.
        assert_eq!(
            tool(&list, "get_node")["inputSchema"]["properties"]["with"]["items"],
            json!({"type": "string", "enum": ["links", "bindings", "history"]})
        );
    }
}

/// The JSON Schema `type` of `property` as a set (`"string"` or
/// `["string", "null"]`).
fn type_set(property: &Value) -> std::collections::BTreeSet<String> {
    match &property["type"] {
        Value::String(name) => [name.clone()].into(),
        Value::Array(names) => names
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        other => panic!("no type: {other} in {property}"),
    }
}

/// docs/features/code-tools.md "Tools": every argument name is the CLI
/// flag's (`refs`' positional REF `id`); `find_symbols`' four forms are
/// four nullable strings, `limit` an integer typed as `search`'s;
/// `unmapped`'s `path` a nullable string; only `refs` requires anything.
fn code_input_schemas_are_the_flags(list: &Value, era: common::read::Era) {
    let input = |name: &str| tool(list, name)["inputSchema"].clone();
    let keys = |name: &str| -> Vec<String> {
        input(name)["properties"]
            .as_object()
            .expect("properties")
            .keys()
            .cloned()
            .collect()
    };
    assert_eq!(
        keys("find_symbols"),
        ["at", "file", "limit", "node", "query"],
        "{era:?}"
    );
    assert_eq!(keys("refs"), ["id"], "{era:?}");
    assert_eq!(keys("unmapped"), ["path"], "{era:?}");
    // docs/features/check-binding.md: `node` as written, `symbol` absent
    // or `null` = every row.
    assert_eq!(keys("check_binding"), ["node", "symbol"], "{era:?}");
    let nullable_string: std::collections::BTreeSet<String> =
        ["null".to_owned(), "string".to_owned()].into();
    let symbols = input("find_symbols");
    for form in ["query", "node", "file", "at"] {
        assert_eq!(
            type_set(&symbols["properties"][form]),
            nullable_string,
            "{era:?}: find_symbols.{form}"
        );
    }
    assert_eq!(
        type_set(&symbols["properties"]["limit"]),
        type_set(&input("search")["properties"]["limit"]),
        "{era:?}: find_symbols.limit is typed as search's"
    );
    assert!(
        type_set(&symbols["properties"]["limit"]).contains("integer"),
        "{era:?}: {symbols}"
    );
    assert_eq!(
        type_set(&input("unmapped")["properties"]["path"]),
        nullable_string,
        "{era:?}: unmapped.path"
    );
    assert_eq!(
        type_set(&input("refs")["properties"]["id"]),
        ["string".to_owned()].into(),
        "{era:?}: refs.id"
    );
    assert_eq!(input("refs")["required"], json!(["id"]), "{era:?}");
    assert_eq!(
        type_set(&input("check_binding")["properties"]["node"]),
        ["string".to_owned()].into(),
        "{era:?}: check_binding.node"
    );
    assert_eq!(
        type_set(&input("check_binding")["properties"]["symbol"]),
        nullable_string,
        "{era:?}: check_binding.symbol"
    );
    assert_eq!(
        input("check_binding")["required"],
        json!(["node"]),
        "{era:?}"
    );
    for name in ["find_symbols", "unmapped"] {
        let required = input(name)["required"].clone();
        assert!(
            required.is_null() || required == json!([]),
            "{era:?}: {name} requires nothing: {required}"
        );
    }
}

// ------------------------------------------------------------------ AC-14

/// The walker itself discriminates: a missing key, an extra key, a wrong
/// type and a value outside an enum are refused.
#[test]
fn ac14_the_schema_walker_refuses_what_breaks_a_schema() {
    let project = Project::new("spec-a");
    let (mut session, schemas) = project.open(common::read::Era::Legacy);
    let reply = session.call("get_node", json!({"id": "MEC-STAMINA", "with": ["links"]}));
    let document = result(&reply)["structuredContent"].clone();
    let schema = &schemas["get_node"];
    conforms(schema, &document, "$").expect("the real document conforms");
    let mut missing = document.clone();
    missing.as_object_mut().unwrap().remove("notes");
    assert!(conforms(schema, &missing, "$").is_err(), "a missing key");
    let mut extra = document.clone();
    extra["extra"] = json!(1);
    assert!(conforms(schema, &extra, "$").is_err(), "an extra key");
    let mut wrong = document.clone();
    wrong["nodes"][0]["line"] = json!("one");
    assert!(conforms(schema, &wrong, "$").is_err(), "a wrong type");
    let mut nested = document.clone();
    nested["nodes"][0]
        .as_object_mut()
        .unwrap()
        .remove("tokens_est");
    assert!(
        conforms(schema, &nested, "$").is_err(),
        "a nested missing key"
    );
    for name in READ_TOOLS {
        assert!(
            !schemas[name].to_string().contains("\"$ref\""),
            "{name}: outputSchema with a $ref"
        );
    }
}

/// The key set of a JSON object.
fn key_set(value: &Value, context: &str) -> std::collections::BTreeSet<String> {
    value
        .as_object()
        .unwrap_or_else(|| panic!("{context}: not an object: {value}"))
        .keys()
        .cloned()
        .collect()
}

fn set_of(keys: &[&str]) -> std::collections::BTreeSet<String> {
    keys.iter().map(|key| (*key).to_owned()).collect()
}

/// AC-14: each key that is mostly `null` (`omitted`, `links`,
/// `working_answer`, `tail`) is non-null at least once here, in both eras,
/// each answer checked for parity and against its `outputSchema` (the
/// walker refuses a missing or an extra key), and its key set is exactly
/// the CLI's (named here, so a key dropped from both the mirror and the
/// CLI still fails). M: a CLI key missing from a mirror type.
#[test]
fn ac14_every_mostly_null_key_is_non_null_once_with_its_exact_keys() {
    // spec-a: a document cut at the cap (`omitted`), `links`, a bundle over
    // its budget (`tail`).
    let a = Project::new("spec-a");
    let mut huge = String::from("---\nclass: canon\n---\n\n# Huge\n\n");
    for n in 1..=200 {
        huge.push_str(&format!("## Part {n} {{#RULE-HUGE-{n}}}\n\n"));
        for k in 0..12 {
            huge.push_str(&format!(
                "Plain filler words for a long text, line {n}.{k}\n"
            ));
        }
        huge.push('\n');
    }
    write(&a.root, "docs/spec/huge.md", &huge);
    let results = a.parity(&[
        node("docs/spec/huge.md"),
        links("MEC-STAMINA", None),
        (
            "get_context_bundle",
            json!({"node_ids": ["MEC-STAMINA"], "budget": 300}),
        ),
    ]);
    for era in &results {
        let cut = &era[0]["structuredContent"]["nodes"][0];
        assert_eq!(cut["truncated"], json!(true), "{cut}");
        assert_eq!(
            key_set(&cut["omitted"], "omitted"),
            set_of(&[
                "lines",
                "sections",
                "sections_more",
                "holders",
                "holders_more"
            ])
        );
        assert!(cut["omitted"]["sections_more"].as_u64().unwrap() > 0);
        let linked = &era[1]["structuredContent"]["nodes"][0]["links"];
        // docs/features/usage-orphans.md UO6: the block's `usage`.
        assert_eq!(
            key_set(linked, "links"),
            set_of(&["outgoing", "incoming", "usage", "left_out", "omitted"])
        );
        assert_eq!(
            key_set(&linked["usage"], "usage"),
            set_of(&["used_by", "mentioned_by"])
        );
        assert_eq!(
            key_set(&linked["left_out"], "left_out"),
            set_of(&["generated", "tier3"])
        );
        let all: Vec<&Value> = linked["outgoing"]
            .as_array()
            .unwrap()
            .iter()
            .chain(linked["incoming"].as_array().unwrap())
            .collect();
        assert!(!all.is_empty());
        // docs/features/doc-modal.md DM-2: the other end's `title` and
        // `end_kind` too.
        for link in all {
            assert_eq!(
                key_set(link, "link"),
                set_of(&[
                    "type", "origin", "at", "name", "title", "end_kind", "written", "path", "line",
                    "state", "reason"
                ])
            );
        }
        let tail = era[2]["structuredContent"]["tail"]
            .as_array()
            .expect("a non-null tail");
        assert!(!tail.is_empty(), "the budget leaves items out");
        for item in tail {
            assert_eq!(
                key_set(item, "tail item"),
                set_of(&["name", "title", "path", "line", "tokens_est", "layer"])
            );
        }
    }
    // spec-b: an open question with its working answer.
    let b = Project::new("spec-b");
    let results = b.parity(&[(
        "get_context_bundle",
        json!({"node_ids": ["REQ-001"], "budget": 10000}),
    )]);
    for era in &results {
        let questions = era[0]["structuredContent"]["layers"]["open_questions"]
            .as_array()
            .expect("open_questions");
        let answer = &questions
            .iter()
            .find(|item| item["name"] == "QN-07")
            .expect("QN-07 in the bundle")["working_answer"];
        assert_eq!(
            key_set(answer, "working_answer"),
            set_of(&["name", "written", "path", "line", "state"])
        );
        assert_eq!(answer["name"], json!("ASM-01"));
    }
    // docs/features/show-bindings.md RD-7: code-a's golden, `bindings`
    // `{rows, omitted, tested}` (docs/features/tested-reads.md
    // "Per read"), a row's 14 keys, an `anchor` object's three.
    let golden = Project::golden();
    let results = golden.parity(&[bindings("LAW-BOUND", &["bindings"])]);
    for era in &results {
        let shown = &era[0]["structuredContent"]["nodes"][0]["bindings"];
        assert_eq!(
            key_set(shown, "bindings"),
            set_of(&["rows", "omitted", "tested"])
        );
        assert_eq!(shown["tested"], json!([]), "the golden holds no block");
        let rows = shown["rows"].as_array().expect("rows");
        assert!(!rows.is_empty(), "LAW-BOUND's rows");
        for row in rows {
            assert_eq!(key_set(row, "a binding row"), set_of(&BINDING_ROW_KEYS));
        }
        let anchored = rows
            .iter()
            .find(|row| row["anchor"].is_object())
            .expect("a row with its anchor");
        assert_eq!(
            key_set(&anchored["anchor"], "anchor"),
            set_of(&["state", "from", "candidates"])
        );
    }
}

/// docs/features/show-bindings.md "MCP get_node", **Description**: the
/// spec's line, the twin `spec show REF [--links] [--bindings] [--archive]`,
/// ASCII, in both eras. M: the line missing or reworded.
/// docs/features/tested-reads.md "MCP": the line names `tested` (1 527 ->
/// 1 670 bytes). docs/features/node-history.md NH11: the head gains
/// `[--history]` and the history line follows the bindings line, before
/// archive's (1 670 -> 1 909 bytes).
const BINDINGS_LINE: &str = "with: [\"bindings\"] lists each node's code bindings, its sections' too, each with its sync (the state spec verify --node gives), after its links, with tested: the owner's test evidence for the node and its sections, as plain spec verify judges it now ([] when none, null when not judged); without a [code] table they are null, and a code layer that cannot be read gives a note, never an error.\n";

/// docs/features/node-history.md NH11: the history line, as the spec gives
/// it (NH11).
const HISTORY_LINE: &str = "with: [\"history\"] lists the commits that changed each node's text, then the cards accepted on it and the items decided on it, newest first, at most 64, trailers as written; no git history gives a note and null, never an error.\n";

#[test]
fn get_node_description_names_bindings() {
    for era in ERAS {
        let mut session = Session::open(era, &[], None, Home::Fresh);
        let list = session.tools();
        let description = tool(&list, "get_node")["description"]
            .as_str()
            .expect("a description")
            .to_owned();
        assert_eq!(
            description.matches(BINDINGS_LINE).count(),
            1,
            "{era:?}: {description}"
        );
        assert!(
            description.contains(&format!(
                "lists each node's links, outgoing and incoming, before its text.\n{BINDINGS_LINE}{HISTORY_LINE}archive: "
            )),
            "{era:?}: after the links line, before archive's: {description}"
        );
        assert!(
            description.contains("`spec show REF [--links] [--bindings] [--history] [--archive]`"),
            "{era:?}: {description}"
        );
        assert!(description.is_ascii());
        assert_eq!(description.len(), 1909, "{era:?}: the spec's figure");
        let done = session.finish();
        assert!(done.status.success(), "{era:?}: {}", done.stderr);
    }
}

/// docs/features/show-bindings.md TE-4, the MCP half: `fixtures/spec-c`
/// (a Python service, no `[code]`): `get_node` with `with: ["bindings"]` is
/// the CLI's in both eras; every node's `bindings` `null`; the content is
/// `get_node`'s without it after the one `[code]` note, the document the
/// same but that note, last in `notes`.
#[test]
fn get_node_with_bindings_on_spec_c_is_get_node_and_the_note() {
    let project = Project::new("spec-c");
    let note = "bindings: specengine.toml has no [code] table: the code layer is off (add [code] with roots)";
    let ids = ["AREA-HIRE", "JRN-UNLOCK", "FEE-DAY-CAP", "OPEN-01"];
    let mut calls = Vec::new();
    for id in ids {
        calls.push(bindings(id, &["bindings"]));
        calls.push(node(id));
    }
    for era in project.parity(&calls) {
        for pair in era.chunks(2) {
            let (read, plain) = (&pair[0], &pair[1]);
            assert_eq!(read["isError"], json!(false), "{read}");
            assert_eq!(
                content_text(read),
                format!("note: {note}\n{}", content_text(plain)),
                "the content is get_node's after the note"
            );
            let mut document = read["structuredContent"].clone();
            for node in document["nodes"].as_array().expect("nodes") {
                assert_eq!(node["bindings"], Value::Null, "{node}");
            }
            let notes = document["notes"].as_array_mut().expect("notes");
            assert_eq!(notes.pop(), Some(json!(note)), "the note last");
            assert_eq!(document, plain["structuredContent"], "the same document");
        }
    }
}

/// The 14 keys of a binding row: docs/features/show-bindings.md
/// "The binding row".
const BINDING_ROW_KEYS: [&str; 14] = [
    "node",
    "relation",
    "file",
    "kind",
    "symbol",
    "item_kind",
    "line",
    "end_line",
    "signature",
    "layer",
    "sync",
    "category",
    "detail",
    "anchor",
];

/// `get_node` with `with` as given.
fn bindings(id: &str, with: &[&str]) -> (&'static str, Value) {
    ("get_node", json!({"id": id, "with": with}))
}

/// docs/features/show-bindings.md RD-7 ("MCP get_node"): `get_node` with
/// `with: ["bindings"]` (alone, beside `"links"` in either order, with
/// `archive`) answers what `spec show REF --bindings [--links]` answers
/// through the library (content = the text, `structuredContent` = the JSON
/// document, walked against the `outputSchema`), both eras, over code-a's
/// golden with drift: a document holding its sections' rows, a section, a
/// path, a node without bindings (`rows` `[]`), two holders, REF naming
/// nothing (exit 1); over spec-a (no `[code]`): `bindings` `null` and the
/// note. Without `"bindings"` every node's `bindings` is `null`. M7: `with:
/// ["bindings"]` ignored (its `bindings` `null`, no block). Variant: a CLI
/// key without its mirror (the walker).
#[test]
fn get_node_with_bindings_equals_show_bindings() {
    let project = Project::golden();
    // A second holder of PREM-001, uncommitted.
    let premise = read_text(&project.root, "docs/records/PREM-001.md");
    write(&project.root, "docs/records/PREM-001-twin.md", &premise);
    let calls = [
        bindings("PIECE-COUNTER", &["bindings"]),
        bindings("LAW-BOUND", &["bindings"]),
        bindings("docs/spec/counter.md", &["links", "bindings"]),
        bindings("PIECE-COUNTER#LAW-BOUND", &["bindings", "links"]),
        bindings("PIECE-LIMITS", &["bindings"]),
        bindings("PREM-001", &["bindings"]),
        bindings("cap-check/PASS-01", &["bindings"]),
        bindings("LAW-NOPE", &["bindings"]),
        (
            "get_node",
            json!({"id": "LAW-STEP", "with": ["links", "bindings"], "archive": true}),
        ),
        bindings("LAW-BOUND", &[]),
        node("LAW-BOUND"),
    ];
    let results = project.parity(&calls);
    for era in &results {
        for (at, call) in calls.iter().enumerate() {
            let asked = call.1["with"]
                .as_array()
                .is_some_and(|with| with.contains(&json!("bindings")));
            let nodes = era[at]["structuredContent"]["nodes"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            for node in &nodes {
                assert_eq!(
                    node["bindings"].is_object(),
                    asked,
                    "{call:?}: bindings an object exactly when asked: {node}"
                );
            }
            let text = content_text(&era[at]);
            assert_eq!(
                text.lines().any(|line| line.starts_with("  bindings ")),
                asked && !nodes.is_empty(),
                "{call:?}: the block's closing line exactly when asked: {}",
                clip(text)
            );
        }
        let document = &era[0]["structuredContent"]["nodes"][0];
        let nodes: std::collections::BTreeSet<&str> = document["bindings"]["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .filter_map(|row| row["node"].as_str())
            .collect();
        assert!(
            nodes.contains("PIECE-COUNTER") && nodes.contains("LAW-BOUND"),
            "the document holds its sections' rows: {nodes:?}"
        );
        assert!(
            document["bindings"]["rows"]
                .as_array()
                .expect("rows")
                .iter()
                .all(|row| row["sync"].is_string()),
            "every row judged (the server's git found): {document}"
        );
        assert_eq!(
            era[4]["structuredContent"]["nodes"][0]["bindings"],
            json!({"rows": [], "omitted": 0, "tested": []}),
            "no binding: rows [], no block: tested []"
        );
        assert_eq!(
            era[5]["structuredContent"]["nodes"]
                .as_array()
                .map(Vec::len),
            Some(2),
            "two holders"
        );
        assert_eq!(era[7]["isError"], json!(true), "REF naming nothing");
    }
    assert_eq!(
        without_result_type(&results[0]),
        without_result_type(&results[1]),
        "both eras give the same results"
    );

    // No `[code]`: `bindings` null, the note in the text and the document.
    let a = Project::new("spec-a");
    let results = a.parity(&[bindings("MEC-STAMINA", &["bindings"])]);
    let note = "bindings: specengine.toml has no [code] table: the code layer is off (add [code] with roots)";
    for era in &results {
        let document = &era[0]["structuredContent"];
        assert_eq!(document["nodes"][0]["bindings"], Value::Null);
        assert_eq!(
            document["notes"].as_array().and_then(|notes| notes.last()),
            Some(&json!(note)),
            "{document}"
        );
        assert!(
            content_text(&era[0]).contains(&format!("note: {note}\n")),
            "{}",
            clip(content_text(&era[0]))
        );
    }
}

// ------------------------------------------------- norm-hash TE-8

/// docs/features/norm-hash.md TE-8 ("spec show and mirrors"): `get_node`
/// answers what `spec show` answers, its node carrying `norm_hash` (a
/// hashed section, a null document of a broken front-matter, the whole
/// file of one that is not UTF-8), in both eras, each answer checked for
/// parity with the CLI library and against the `outputSchema`; the schema
/// declares `norm_hash` on the node, required, a string or `null`, and
/// not at the document's top level; the walker refuses a node without it,
/// a number in it, a top-level copy. M: the key at the document's
/// (`NodeView`'s) top level; missing from the mirror.
#[test]
fn te8_get_node_norm_hash_parity_and_schema() {
    let project = Project::new("spec-a");
    write(
        &project.root,
        "docs/spec/broken.md",
        b"---\nid: MEC-BROKEN\n---\n\n# Broken\n\nbad \xff byte\n".as_slice(),
    );
    let results = project.parity(&[
        node("RULE-SPRINT-COST"),
        node("MEC-STAMINA"),
        node("docs/features/stamina-tuning.md"),
        node("docs/spec/broken.md"),
    ]);
    for era in &results {
        let first = |index: usize| era[index]["structuredContent"]["nodes"][0].clone();
        assert_eq!(
            first(0)["norm_hash"],
            "b3:bb97b1d5b795143baa4c6e9b3cfc3d7f7c798239339680cf8ed0f3af1623ca4d"
        );
        assert_eq!(
            first(1)["norm_hash"],
            "b3:d28068144ffb79d558aa83cb5da6756bf2e5284b685d7df96671f2091218ce06"
        );
        assert!(first(2)["norm_hash"].is_null(), "{}", first(2));
        assert!(first(3)["norm_hash"].is_null(), "{}", first(3));
        assert_eq!(first(3)["utf8"], json!(false));
        for reply in era {
            assert_eq!(
                key_set(&reply["structuredContent"], "document"),
                set_of(&["ref", "reason", "notes", "nodes"]),
                "no norm key at the top level"
            );
        }
        // The text content carries the header's ` | norm` before ` | span`.
        let header = content_text(&era[0]).lines().next().unwrap().to_owned();
        assert!(
            header.ends_with(&format!(
                " | rev 3 | norm b3:bb97b1d5b795143baa4c6e9b3cfc3d7f7c798239339680cf8ed0f3af1623ca4d | span {}",
                first(0)["span_hash"].as_str().unwrap()
            )),
            "{header}"
        );
        assert!(
            !content_text(&era[2])
                .lines()
                .next()
                .unwrap()
                .contains(" | norm ")
        );
    }

    let (mut session, schemas) = project.open(common::read::Era::Legacy);
    let schema = &schemas["get_node"];
    let node_schema = &schema["properties"]["nodes"]["items"];
    let declared: Vec<&String> = node_schema["properties"]
        .as_object()
        .unwrap_or_else(|| panic!("node properties: {node_schema}"))
        .keys()
        .collect();
    assert!(
        declared.iter().any(|key| *key == "norm_hash"),
        "{declared:?}"
    );
    assert!(
        node_schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("norm_hash")),
        "{node_schema}"
    );
    assert!(
        schema["properties"].get("norm_hash").is_none(),
        "not at the top level: {schema}"
    );
    let norm_schema = &node_schema["properties"]["norm_hash"];
    assert!(
        conforms(norm_schema, &json!(null), "$").is_ok(),
        "{norm_schema}"
    );
    assert!(
        conforms(norm_schema, &json!("b3:00"), "$").is_ok(),
        "{norm_schema}"
    );
    assert!(
        conforms(norm_schema, &json!(7), "$").is_err(),
        "{norm_schema}"
    );

    let reply = session.call("get_node", json!({"id": "RULE-SPRINT-COST"}));
    let document = result(&reply)["structuredContent"].clone();
    conforms(schema, &document, "$").expect("the real document conforms");
    let mut without = document.clone();
    without["nodes"][0]
        .as_object_mut()
        .unwrap()
        .remove("norm_hash");
    assert!(
        conforms(schema, &without, "$").is_err(),
        "norm_hash missing"
    );
    let mut number = document.clone();
    number["nodes"][0]["norm_hash"] = json!(1);
    assert!(conforms(schema, &number, "$").is_err(), "a number");
    let mut top = document.clone();
    top["norm_hash"] = document["nodes"][0]["norm_hash"].clone();
    assert!(conforms(schema, &top, "$").is_err(), "a top-level copy");
    let done = session.finish();
    assert!(done.status.success(), "{}", done.stderr);
}

// ------------------------------------------- bundle-bindings RD-8, TE-4

/// docs/features/bundle-bindings.md "Descriptions and plugin 0.14.0":
/// `BUNDLE_DESCRIPTION`'s list and its paragraph before the errors'.
/// docs/features/department-practices.md "MCP and the plugin": the list ends
/// with the practices' rules; docs/features/bundle-claims.md (BC7): then the
/// other rules their code claims (layer 11).
const BUNDLE_LIST: &str = "Markdown body: the targets, their open questions, ancestors, criteria, code bindings (each with its sync: the state spec verify --node gives), decisions, neighbours, terms, the tests bound to them or their criteria, then the practices' rules, then the other rules their code claims, in that order; what did not fit is named by ID (a binding by its symbol, else its file) with its cost.";
/// docs/features/tested-reads.md "MCP": the paragraph names the tested
/// lines (1 305 -> 1 433 bytes); bundle-claims' review (RM-0152, fixed in
/// task-claims' iteration): it names the claimed rules too.
const BUNDLE_CODE_LINE: &str = "Code bindings, tests, the claimed rules and the tested lines under a placed target's or criterion's header (the owner's test evidence, as plain spec verify judges it now) need a [code] table; a code layer that cannot be read gives a note, never an error.\n";

/// docs/features/bundle-bindings.md "Descriptions and plugin 0.14.0":
/// `get_context_bundle`'s description holds the spec's list and its
/// paragraph (before the errors'), 1 305 bytes, ASCII, in both eras. M: a
/// line missing or reworded.
#[test]
fn get_context_bundle_description_names_the_code() {
    for era in ERAS {
        let mut session = Session::open(era, &[], None, Home::Fresh);
        let list = session.tools();
        let description = tool(&list, "get_context_bundle")["description"]
            .as_str()
            .expect("a description")
            .to_owned();
        assert_eq!(
            description.matches(BUNDLE_LIST).count(),
            1,
            "{era:?}: {description}"
        );
        assert!(
            description.contains(&format!("\n\n{BUNDLE_CODE_LINE}\nA REF naming nothing")),
            "{era:?}: the code paragraph before the errors': {description}"
        );
        assert!(description.is_ascii());
        // 1 639 since docs/features/department-practices.md (the list's
        // practices, `--discipline` and the `disciplines` line); 1 679 since
        // docs/features/bundle-claims.md (the list's claims, 40 bytes); 1 709
        // since its review (the code paragraph's claimed rules, the
        // disciplines line's "come after the tests").
        assert_eq!(description.len(), 1709, "{era:?}: the spec's figure");
        let done = session.finish();
        assert!(done.status.success(), "{era:?}: {}", done.stderr);
    }
}

/// docs/features/bundle-bindings.md RD-8 (the walker over
/// `get_context_bundle`): over code-a's golden with drift, every call
/// answers what `spec bundle` answers through the library (content the
/// text, `structuredContent` the JSON, walked against the `outputSchema`:
/// every key mirrored, every key required), both eras: a document's
/// bundle, a section's, a record's, two REFs, a budget that leaves rows
/// out, a REF naming nothing. Its layers 5 and 9 hold rows of the 14 keys
/// and `tokens_est`, the `anchor` object's three; a left-out row is a tail
/// entry of layer `bindings` or `tests`. Over spec-a (no `[code]`) both
/// layers `[]`, no note. Not counted: a key without its mirror (7a-1's M7
/// proved the walker).
#[test]
fn get_context_bundle_with_rows_equals_bundle() {
    let project = Project::golden();
    // Twelve long-signature functions bound to GOAL-01: some budget leaves
    // one out as a tail entry (the least such budget, found through the
    // library).
    let mut wide = String::new();
    for at in 0..12 {
        wide.push_str(&format!(
            "// @implements GOAL-01\npub fn widened_step_{at:02}(count: u32, cap: u32, step: u32, floor: u32, ceiling: u32) -> u32 {{\n    count.saturating_add(step).clamp(floor, ceiling.min(cap))\n}}\n\n"
        ));
    }
    write(&project.root, "crates/tally/src/wide.rs", wide);
    let env = project.env();
    let tailed = (100..3_000u64)
        .step_by(10)
        .find(|budget| {
            let args = json!({"node_ids": ["GOAL-01"], "budget": budget});
            let want =
                common::read::library("get_context_bundle", &args, &env, &Globals::default());
            want.document.is_some_and(|document| {
                document["tail"]
                    .as_array()
                    .is_some_and(|tail| tail.iter().any(|entry| entry["layer"] == "bindings"))
            })
        })
        .expect("a budget that names a left-out row");
    let calls = [
        (
            "get_context_bundle",
            json!({"node_ids": ["PIECE-COUNTER"], "budget": 10000}),
        ),
        (
            "get_context_bundle",
            json!({"node_ids": ["LAW-BOUND"], "budget": 4294967295u64}),
        ),
        ("get_context_bundle", json!({"node_ids": ["GOAL-01"]})),
        (
            "get_context_bundle",
            json!({"node_ids": ["GOAL-01", "LAW-STEP"], "budget": 10000}),
        ),
        ("get_context_bundle", json!({"node_ids": ["LAW-NOPE"]})),
        (
            "get_context_bundle",
            json!({"node_ids": ["PIECE-COUNTER"], "budget": 300}),
        ),
        (
            "get_context_bundle",
            json!({"node_ids": ["PIECE-COUNTER"], "budget": 450}),
        ),
        (
            "get_context_bundle",
            json!({"node_ids": ["PIECE-COUNTER"], "budget": 700}),
        ),
        (
            "get_context_bundle",
            json!({"node_ids": ["LAW-BOUND"], "budget": 200}),
        ),
        (
            "get_context_bundle",
            json!({"node_ids": ["LAW-BOUND"], "budget": 300}),
        ),
        (
            "get_context_bundle",
            json!({"node_ids": ["GOAL-01"], "budget": tailed}),
        ),
    ];
    let results = project.parity(&calls);
    for era in &results {
        let mut rows = 0;
        let mut entries = 0;
        for (at, call) in calls.iter().enumerate() {
            let document = &era[at]["structuredContent"];
            if at == 4 {
                assert_eq!(era[at]["isError"], json!(true), "REF naming nothing");
                continue;
            }
            for layer in ["bindings", "tests"] {
                for row in document["layers"][layer].as_array().expect("a layer") {
                    let mut keys: Vec<&str> = BINDING_ROW_KEYS.to_vec();
                    keys.push("tokens_est");
                    assert_eq!(key_set(row, "a placed row"), set_of(&keys), "{call:?}");
                    rows += 1;
                }
            }
            for entry in document["tail"]
                .as_array()
                .expect("tail")
                .iter()
                .filter(|entry| entry["layer"] == "bindings" || entry["layer"] == "tests")
            {
                assert_eq!(
                    key_set(entry, "a tail entry"),
                    set_of(&["name", "title", "path", "line", "tokens_est", "layer"])
                );
                entries += 1;
            }
        }
        assert!(rows > 20, "rows placed: {rows}");
        assert!(entries > 0, "a left-out row named in a tail");
        let anchored = era[0]["structuredContent"]["layers"]["bindings"]
            .as_array()
            .expect("rows")
            .iter()
            .find(|row| row["anchor"].is_object())
            .expect("a row with its anchor")
            .clone();
        assert_eq!(
            key_set(&anchored["anchor"], "anchor"),
            set_of(&["state", "from", "candidates"])
        );
    }
    assert_eq!(
        without_result_type(&results[0]),
        without_result_type(&results[1]),
        "both eras give the same results"
    );

    let a = Project::new("spec-a");
    let results = a.parity(&[(
        "get_context_bundle",
        json!({"node_ids": ["MEC-STAMINA"], "budget": 10000}),
    )]);
    for era in &results {
        let document = &era[0]["structuredContent"];
        assert_eq!(document["layers"]["bindings"], json!([]));
        assert_eq!(document["layers"]["tests"], json!([]));
        assert!(
            !content_text(&era[0]).contains("bindings"),
            "no [code]: no note, no heading"
        );
    }
}

/// docs/features/bundle-bindings.md TE-4, the MCP half: `fixtures/spec-c`
/// (a Python service, no `[code]`): every bundle of its IDs is the CLI's
/// in both eras, layers 5 and 9 `[]`, no bindings note or heading.
#[test]
fn get_context_bundle_on_spec_c_has_no_code_layer() {
    let project = Project::new("spec-c");
    let calls: Vec<(&str, Value)> = [
        "AREA-HIRE",
        "JRN-UNLOCK",
        "JRN-RETURN",
        "FEE-RIDE",
        "FEE-LATE-RETURN",
        "FEE-DAY-CAP",
    ]
    .iter()
    .map(|id| {
        (
            "get_context_bundle",
            json!({"node_ids": [id], "budget": 10000}),
        )
    })
    .collect();
    let results = project.parity(&calls);
    for era in &results {
        for result in era {
            let document = &result["structuredContent"];
            assert_eq!(document["layers"]["bindings"], json!([]));
            assert_eq!(document["layers"]["tests"], json!([]));
            let text = content_text(result);
            assert!(
                !text.contains("## Bindings")
                    && !text.contains("## Tests")
                    && !text.contains("bindings:"),
                "{}",
                clip(text)
            );
        }
    }
}

// ------------------------------------------------- docs/features/tested-reads.md

/// The seven keys of a `tested` entry (docs/features/tested-reads.md
/// "The entry: model `TestedRow`").
const TESTED_KEYS: [&str; 7] = [
    "node",
    "state",
    "category",
    "rev",
    "node_rev",
    "commit",
    "verified_at",
];

/// docs/features/tested-reads.md RD-8 **M8** (a mirror without `tested`)
/// and TE-1's MCP half: over the kiln with its golden format-3 lock,
/// `get_node` with `with: ["bindings"]` (the document KILN-FIRING, the
/// feature document, the criterion `glaze-check/GLZ-01`, the alias
/// PYRO-01) and `get_context_bundle` (KILN-HOLD, GLZ-01 its criterion)
/// answer what `spec show --bindings` and `spec bundle` answer through
/// the library, both eras, each walked against its `outputSchema` (a key
/// the mirror lacks is refused); each shown node's `tested` holds its own
/// and its sections' entries (`verified`, the seven keys), the text a `
/// tested | verified | <node>` line per entry; the bundle's body the
/// target's line once, its JSON no `tested` key.
#[test]
fn get_node_and_bundle_carry_tested() {
    let project = Project::kiln();
    let calls = [
        bindings("KILN-FIRING", &["bindings"]),
        bindings("docs/features/glaze-check.md", &["links", "bindings"]),
        bindings("glaze-check/GLZ-01", &["bindings"]),
        bindings("PYRO-01", &["bindings"]),
        (
            "get_context_bundle",
            json!({"node_ids": ["KILN-HOLD"], "budget": 10000}),
        ),
    ];
    let results = project.parity(&calls);
    let wanted: [&[&str]; 4] = [
        &["KILN-HOLD", "KILN-RAMP"],
        &["glaze-check/GLZ-01"],
        &["glaze-check/GLZ-01"],
        &["CONE-01"],
    ];
    for era in &results {
        for (at, nodes) in wanted.iter().enumerate() {
            let shown = &era[at]["structuredContent"]["nodes"][0]["bindings"];
            assert_eq!(
                key_set(shown, "bindings"),
                set_of(&["rows", "omitted", "tested"])
            );
            let tested = shown["tested"].as_array().expect("tested, a list");
            let names: Vec<&str> = tested
                .iter()
                .filter_map(|entry| entry["node"].as_str())
                .collect();
            assert_eq!(&names, nodes, "{:?}", calls[at]);
            for entry in tested {
                assert_eq!(key_set(entry, "an entry"), set_of(&TESTED_KEYS));
                assert_eq!(entry["state"], json!("verified"), "{entry}");
            }
            let text = content_text(&era[at]);
            let lines: Vec<String> = text
                .lines()
                .filter(|line| line.starts_with("  tested | "))
                .map(str::to_owned)
                .collect();
            let want: Vec<String> = nodes
                .iter()
                .map(|node| format!("  tested | verified | {node}"))
                .collect();
            assert_eq!(lines, want, "{:?}: the lines\n{}", calls[at], clip(text));
        }
        let bundle = &era[4];
        let body = bundle["structuredContent"]["body"]
            .as_str()
            .expect("a body");
        assert_eq!(
            body.lines()
                .filter(|line| *line == "tested | verified | KILN-HOLD")
                .count(),
            1,
            "the bundle's line for its target: {}",
            clip(body)
        );
        assert!(
            body.lines()
                .filter(|line| line.starts_with("tested | "))
                .all(|line| line.starts_with("tested | verified | ")),
            "every line the evidence's: {}",
            clip(body)
        );
        assert!(
            !bundle["structuredContent"]
                .to_string()
                .contains("\"tested\":"),
            "no `tested` key in the bundle's document"
        );
    }
    assert_eq!(
        without_result_type(&results[0]),
        without_result_type(&results[1]),
        "both eras give the same results"
    );
}

// ------------------------------------------------------------------ flow-scenario FS-10

/// The served path of `fixtures/flow-aside` ("Data", "`spec show` JSON").
fn aside_entry(id: &str, kind: &str, title: &str, path: &str) -> Value {
    json!({"id": id, "kind": kind, "title": title, "path": path})
}

/// docs/features/flow-scenario.md FS-10, `get_node`: on a scratch copy of
/// `fixtures/flow-aside`, `{id: "HUNCH-0007"}` is the CLI library's `spec
/// show HUNCH-0007` (text and document, both eras, within the schema) and
/// its `ancestors` are the served path, top first, each `{id, kind, title,
/// path}`; a section's holds three, a root's none, `with: ["links"]` the
/// same; the text names no ancestor. The schema's `ancestors` items hold
/// exactly the four keys. M: `ancestors` missing from `ShowNode` (the schema
/// walker refuses the key); `ShowAncestor` without `path`.
#[test]
fn fs10_get_node_serves_the_ancestors() {
    let project = Project::new("flow-aside");
    let atelier = aside_entry(
        "ATL-POTTERY",
        "atelier",
        "The pottery",
        "docs/workshop/atelier.md",
    );
    let kiln = aside_entry(
        "WBAY-KILN",
        "workbay",
        "Kiln bay",
        "docs/workshop/bays/kiln.md",
    );
    let glost = aside_entry(
        "CONE-GLOST",
        "conerule",
        "Glost cone",
        "docs/workshop/cones/glost.md",
    );
    let results = project.parity(&[
        node("HUNCH-0007"),
        node("CONE-GLOST-SHELF"),
        node("ATL-POTTERY"),
        links("HUNCH-0007", None),
    ]);
    for era in &results {
        let shown = |at: usize| era[at]["structuredContent"]["nodes"][0].clone();
        assert_eq!(
            shown(0)["ancestors"],
            json!([atelier.clone(), kiln.clone()]),
            "{}",
            shown(0)
        );
        assert_eq!(
            shown(1)["ancestors"],
            json!([atelier.clone(), kiln.clone(), glost.clone()]),
            "{}",
            shown(1)
        );
        assert_eq!(shown(2)["ancestors"], json!([]), "{}", shown(2));
        assert_eq!(shown(3)["ancestors"], shown(0)["ancestors"]);
        assert!(
            !content_text(&era[1]).contains("The pottery"),
            "the text names no ancestor: {}",
            content_text(&era[1])
        );
    }
    let (session, schemas) = project.open(ERAS[0]);
    let ancestors = schemas["get_node"]
        .pointer("/properties/nodes/items/properties/ancestors")
        .unwrap_or_else(|| panic!("no `ancestors` in ShowNode: {}", schemas["get_node"]));
    let mut keys: Vec<&String> = ancestors["items"]["properties"]
        .as_object()
        .unwrap_or_else(|| panic!("ShowAncestor is no object: {ancestors}"))
        .keys()
        .collect();
    keys.sort();
    assert_eq!(keys, ["id", "kind", "path", "title"], "{ancestors}");
    let done = session.finish();
    assert!(done.status.success(), "{}", done.stderr);
}

// ------------------------------------------------------------------ doc-modal DM-2

/// docs/features/doc-modal.md DM-2, `get_node`: on a scratch copy of
/// `fixtures/flow-aside`, `{id: "POT-BISQUE", with: ["links"]}` is the CLI
/// library's `spec show POT-BISQUE --links` (text and document, both eras,
/// within the schema), its first outgoing and first incoming link DM-1's;
/// the schema's link object requires `title` and `end_kind`, each a string
/// or `null`. On `fixtures/spec-b` the dangling mention of `MOD-CLI` serves
/// both `null` within the same schema. M: the mirror without `end_kind` (the
/// strict walker refuses the key).
#[test]
fn dm2_get_node_serves_link_titles_within_its_schema() {
    let project = Project::new("flow-aside");
    let results = project.parity(&[links("POT-BISQUE", None)]);
    for era in &results {
        let shown = &era[0]["structuredContent"]["nodes"][0]["links"];
        assert_eq!(
            shown["outgoing"][0],
            json!({"type": "follows", "origin": "frontmatter", "at": null, "name": "POT-DRY",
                "title": "Drying on the racks", "end_kind": "potstep", "written": "POT-DRY",
                "path": "docs/workshop/run/bisque.md", "line": 10, "state": "resolved",
                "reason": null}),
            "{shown}"
        );
        assert_eq!(
            shown["incoming"][0],
            json!({"type": "depends_on", "origin": "frontmatter", "at": null,
                "name": "PUZZLE-0003", "title": "A puzzle of a cone that bends late, the first",
                "end_kind": "puzzle", "written": "POT-BISQUE",
                "path": "docs/puzzles/PUZZLE-0003.md", "line": 9, "state": "resolved",
                "reason": null}),
            "{shown}"
        );
    }
    let (session, schemas) = project.open(ERAS[0]);
    let link = schemas["get_node"]
        .pointer("/properties/nodes/items/properties/links")
        .unwrap_or_else(|| panic!("no `links` in ShowNode: {}", schemas["get_node"]));
    let object = link
        .pointer("/properties/outgoing/items")
        .or_else(|| {
            link["anyOf"]
                .as_array()?
                .iter()
                .find_map(|branch| branch.pointer("/properties/outgoing/items"))
        })
        .unwrap_or_else(|| panic!("no link object: {link}"));
    for key in ["title", "end_kind"] {
        assert!(
            object["required"]
                .as_array()
                .is_some_and(|required| required.contains(&json!(key))),
            "`{key}` required: {object}"
        );
        let property = &object["properties"][key];
        for value in [json!("Drying on the racks"), Value::Null] {
            assert_eq!(
                conforms(property, &value, key),
                Ok(()),
                "`{key}`: {value} meets {property}"
            );
        }
        assert!(conforms(property, &json!(1), key).is_err(), "{property}");
    }
    let done = session.finish();
    assert!(done.status.success(), "{}", done.stderr);

    let b = Project::new("spec-b");
    let results = b.parity(&[links("MOD-CLI", None)]);
    for era in &results {
        let shown = &era[0]["structuredContent"]["nodes"][0]["links"];
        let dangling: Vec<&Value> = shown["outgoing"]
            .as_array()
            .expect("outgoing")
            .iter()
            .filter(|link| link["state"] != "resolved")
            .collect();
        assert_eq!(dangling.len(), 1, "{shown}");
        assert_eq!(dangling[0]["path"], json!("docs/spec/cli.md"));
        assert_eq!(dangling[0]["line"], json!(25));
        assert_eq!(dangling[0]["title"], Value::Null, "{}", dangling[0]);
        assert_eq!(dangling[0]["end_kind"], Value::Null, "{}", dangling[0]);
    }
}
