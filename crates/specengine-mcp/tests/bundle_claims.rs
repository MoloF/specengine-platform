//! docs/features/bundle-claims.md (RM-0152) "Acceptance criteria" BC7,
//! the MCP half: the default build's stdio server over a scratch git
//! repository of `fixtures/code-claims` (its `expected.json` worked out by
//! hand from the spec) and a copy of `fixtures/spec-a` (no `[code]`), both
//! eras, each call against its library twin (`spec bundle …`: `content` its
//! `2>&1`, `structuredContent` its `--json`), walked against the tool's
//! `outputSchema` (every key mirrored and required).
//!
//! - `get_context_bundle {node_ids: ["LAW-T"], budget: 10000}`: layer 11
//!   `LAW-Y`, `LAW-Z`, `LAW-W`, its items and `claims_summary`
//!   `expected.json`'s; at `LAW-T`'s minimum the claims line's IDs in
//!   `claims_summary.unplaced`; at `LAW-T2`'s minimum (BC3's forty claims)
//!   `more` 8 and the pointer; over spec-a `layers.claims` `[]` and
//!   `claims_summary` `null`.
//! - The schema: `layers` holds the eleven keys, `claims` last; a claim
//!   item's keys are an item's and `claim`, `claim`'s the seven of "Data";
//!   `claims_summary` an object of the eight keys or `null`; the tail's
//!   `layer` enum holds `claims`.
//!
//! `SCHEMA_PINS`' entry at the new version, `read-spec`'s claims sentence
//! and the MINOR `PINS` entry are `plugin_files.rs`'.

#![cfg(all(unix, not(feature = "probes")))]

mod common;

#[path = "../../specengine-cli/tests/common/git.rs"]
mod git;

use std::fs;
use std::path::{Path, PathBuf};

use common::read::{ERAS, Session, assert_parity, cli_env, library, output_schemas};
use common::*;
use git::Sandbox;
use serde_json::{Value, json};
use specengine_cli::Globals;

/// The layer keys, in print order ("Data": `claims` eleventh, last).
const LAYERS: [&str; 11] = [
    "targets",
    "open_questions",
    "ancestors",
    "criteria",
    "bindings",
    "decisions",
    "neighbours",
    "terms",
    "tests",
    "practices",
    "claims",
];

/// A claim item's keys ("Data": the bundle item's, then `claim`).
const CLAIM_ITEM_KEYS: [&str; 12] = [
    "name",
    "kind",
    "title",
    "path",
    "line",
    "form",
    "status",
    "via",
    "working_answer",
    "tokens_est",
    "archived",
    "claim",
];

/// `claim`'s keys ("Data").
const CLAIM_KEYS: [&str; 7] = [
    "relation",
    "scope",
    "file",
    "symbol",
    "item_kind",
    "line",
    "sites",
];

/// `claims_summary`'s keys ("Data"; `also_placed` since iteration 2).
const SUMMARY_KEYS: [&str; 9] = [
    "unplaced",
    "more",
    "pointer",
    "mentions",
    "mentions_more",
    "file_mentions",
    "unresolved",
    "verifies",
    "also_placed",
];

/// `CLAIMS_NAMED_MAX` ("Data", a placeholder until RT6).
const CLAIMS_NAMED_MAX: usize = 32;

/// A scratch git repository of `fixtures/code-claims` (no
/// `expected.json`), BC3's forty claims beside `LAW-T2` added, committed
/// once; its `HOME`.
struct Repo {
    _scratch: Scratch,
    root: PathBuf,
    home: PathBuf,
}

fn claims_repo(label: &str) -> Repo {
    let scratch = Scratch::new(label);
    let root = scratch.copy("code-claims", "repo");
    fs::remove_file(root.join("expected.json")).expect("expected.json");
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
    write(&root, "docs/many.md", doc);
    write(&root, "src/many.rs", code);
    let sandbox = Sandbox::new(scratch.path());
    sandbox.init(&root);
    sandbox.add_all(&root);
    sandbox.commit(&root, "code-claims and forty claims");
    let home = scratch.home("h");
    Repo {
        _scratch: scratch,
        root,
        home,
    }
}

fn expected() -> Value {
    serde_json::from_str(
        &fs::read_to_string(fixture("code-claims").join("expected.json")).expect("expected.json"),
    )
    .expect("JSON")
}

/// The minimum the library's bundle of `target` at budget 1 names.
fn minimum(root: &Path, home: &Path, target: &str) -> u64 {
    let env = cli_env(root, Some(home));
    let want = library(
        "get_context_bundle",
        &json!({"node_ids": [target], "budget": 1}),
        &env,
        &Globals::default(),
    );
    assert!(want.is_error, "premise: budget 1 is below the minimum");
    want.text
        .split("minimum of ")
        .nth(1)
        .and_then(|tail| tail.split(' ').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("no minimum named: {}", want.text))
}

/// `schema` with a `$ref` into `root`'s `$defs` followed.
fn resolved<'a>(root: &'a Value, schema: &'a Value) -> &'a Value {
    match schema["$ref"].as_str() {
        Some(reference) => {
            let name = reference
                .strip_prefix("#/$defs/")
                .unwrap_or_else(|| panic!("a local $ref: {reference}"));
            resolved(root, &root["$defs"][name])
        }
        None => schema,
    }
}

/// The object schema under `schema` (through `$ref`, `anyOf`, `oneOf`).
fn object<'a>(root: &'a Value, schema: &'a Value) -> Option<&'a Value> {
    let schema = resolved(root, schema);
    if schema["properties"].is_object() {
        return Some(schema);
    }
    for key in ["anyOf", "oneOf"] {
        if let Some(variants) = schema[key].as_array() {
            for variant in variants {
                if let Some(found) = object(root, variant) {
                    return Some(found);
                }
            }
        }
    }
    None
}

/// The item schema of the array schema under `schema`.
fn items<'a>(root: &'a Value, schema: &'a Value) -> &'a Value {
    let schema = resolved(root, schema);
    if schema["items"].is_object() {
        return resolved(root, &schema["items"]);
    }
    for key in ["anyOf", "oneOf"] {
        for variant in schema[key].as_array().into_iter().flatten() {
            let variant = resolved(root, variant);
            if variant["items"].is_object() {
                return resolved(root, &variant["items"]);
            }
        }
    }
    panic!("no array schema: {schema}")
}

/// The sorted property names of an object schema, and whether every one is
/// required.
fn property_names(schema: &Value) -> (Vec<String>, bool) {
    let mut names: Vec<String> = schema["properties"]
        .as_object()
        .unwrap_or_else(|| panic!("an object schema: {schema}"))
        .keys()
        .cloned()
        .collect();
    names.sort();
    let required: Vec<&str> = schema["required"]
        .as_array()
        .map(|list| list.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let all = names.iter().all(|name| required.contains(&name.as_str()));
    (names, all)
}

fn sorted(keys: &[&str]) -> Vec<String> {
    let mut keys: Vec<String> = keys.iter().map(|key| (*key).to_owned()).collect();
    keys.sort();
    keys
}

fn layer_names(document: &Value, layer: &str) -> Vec<String> {
    document["layers"][layer]
        .as_array()
        .unwrap_or_else(|| panic!("layer {layer}: {document}"))
        .iter()
        .map(|item| item["name"].as_str().expect("a name").to_owned())
        .collect()
}

/// Whether `schema` (an enum somewhere under it) admits the string `value`.
fn admits(root: &Value, schema: &Value, value: &str) -> bool {
    let schema = resolved(root, schema);
    if let Some(values) = schema["enum"].as_array() {
        return values.iter().any(|known| known == value);
    }
    ["anyOf", "oneOf"].iter().any(|key| {
        schema[*key]
            .as_array()
            .is_some_and(|variants| variants.iter().any(|variant| admits(root, variant, value)))
    })
}

/// BC7: every call equals the library's twin and conforms to the output
/// schema, both eras; layer 11 and `claims_summary` as `expected.json` and
/// the spec say, at 10 000, at `LAW-T`'s and `LAW-T2`'s minimum and over
/// spec-a.
#[test]
fn bc7_get_context_bundle_serves_layer_eleven() {
    let repo = claims_repo("mcp-bc7");
    let low = minimum(&repo.root, &repo.home, "LAW-T");
    let many = minimum(&repo.root, &repo.home, "LAW-T2");
    let calls = [
        json!({"node_ids": ["LAW-T"], "budget": 10000}),
        json!({"node_ids": ["LAW-T"]}),
        json!({"node_ids": ["LAW-T"], "budget": low}),
        json!({"node_ids": ["LAW-T2"], "budget": many}),
        json!({"node_ids": ["LAW-T2"], "budget": 10000}),
    ];
    let env = cli_env(&repo.root, Some(&repo.home));
    let want = expected();
    for era in ERAS {
        let mut session = Session::open(era, &[], Some(&repo.root), Home::At(&repo.home));
        let schemas = output_schemas(&session.tools());
        let mut served = Vec::new();
        for args in &calls {
            let reply = session.call("get_context_bundle", args.clone());
            let twin = library("get_context_bundle", args, &env, &Globals::default());
            assert_parity(
                &reply,
                &twin,
                &schemas["get_context_bundle"],
                &format!("{era:?} get_context_bundle {args}"),
            );
            served.push(result(&reply)["structuredContent"].clone());
        }
        let ten = &served[0];
        assert_eq!(
            layer_names(ten, "claims"),
            ["LAW-Y", "LAW-Z", "LAW-W"],
            "{era:?}"
        );
        for (item, wanted) in ten["layers"]["claims"]
            .as_array()
            .expect("claims")
            .iter()
            .zip(want["bundle"]["claims"].as_array().expect("expected"))
        {
            for key in [
                "name", "kind", "title", "path", "line", "form", "archived", "claim",
            ] {
                assert_eq!(item[key], wanted[key], "{era:?} `{key}`: {item}");
            }
        }
        assert_eq!(
            ten["claims_summary"], want["bundle"]["claims_summary"],
            "{era:?}"
        );
        let at_low = &served[2]["claims_summary"];
        assert!(
            at_low["unplaced"]
                .as_array()
                .is_some_and(|ids| !ids.is_empty()),
            "{era:?}: the claims line at the minimum: {at_low}"
        );
        assert_eq!(
            at_low["also_placed"],
            json!(false),
            "{era:?}: the also line left out at the minimum"
        );
        let at_many = &served[3]["claims_summary"];
        assert_eq!(
            at_many["unplaced"]
                .as_array()
                .map(Vec::len)
                .unwrap_or_default(),
            CLAIMS_NAMED_MAX,
            "{era:?}: {at_many}"
        );
        assert_eq!(at_many["more"], json!(40 - CLAIMS_NAMED_MAX), "{era:?}");
        assert_eq!(
            at_many["pointer"],
            json!("spec symbols --file src/many.rs"),
            "{era:?}"
        );
        assert_eq!(layer_names(&served[4], "claims").len(), 40, "{era:?}");
        let done = session.finish();
        assert!(done.status.success(), "{era:?}: {}", done.stderr);
    }

    // No `[code]`: an empty layer 11 and a `null` summary, still valid.
    let scratch = Scratch::new("mcp-bc7-spec-a");
    let root = scratch.copy("spec-a", "copy");
    let home = scratch.home("h");
    let env = cli_env(&root, Some(&home));
    let mut session = Session::open(ERAS[1], &[], Some(&root), Home::At(&home));
    let schemas = output_schemas(&session.tools());
    let args = json!({"node_ids": ["MEC-STAMINA"], "budget": 10000});
    let reply = session.call("get_context_bundle", args.clone());
    let twin = library("get_context_bundle", &args, &env, &Globals::default());
    assert_parity(&reply, &twin, &schemas["get_context_bundle"], "spec-a");
    let document = &result(&reply)["structuredContent"];
    assert_eq!(document["layers"]["claims"], json!([]), "{document}");
    assert_eq!(document["claims_summary"], Value::Null, "{document}");
    let done = session.finish();
    assert!(done.status.success(), "{}", done.stderr);
}

/// BC7, the schema: `layers` the eleven keys, every one required; a claim
/// item's keys and `claim`'s; `claims_summary` the eight keys, required,
/// nullable; the tail's `layer` admits `claims`. M: `claims` dropped from
/// the mirror (the walker in the test above meets an unknown key).
#[test]
fn bc7_the_schema_mirrors_layer_eleven() {
    let mut session = Session::open(ERAS[1], &[], None, Home::Fresh);
    let list = session.tools();
    let root = &tool(&list, "get_context_bundle")["outputSchema"];
    let top = object(root, root).expect("the bundle's object schema");
    let (top_keys, all) = property_names(top);
    assert!(all, "every top-level key required: {top}");
    assert!(
        top_keys.contains(&"claims_summary".to_owned()),
        "{top_keys:?}"
    );
    let layers = object(root, &top["properties"]["layers"]).expect("the layers' schema");
    let (layer_keys, all) = property_names(layers);
    assert_eq!(layer_keys, sorted(&LAYERS), "eleven layers");
    assert!(all, "every layer required: {layers}");

    let item = items(root, &layers["properties"]["claims"]);
    let item = object(root, item).expect("a claim item's schema");
    let (keys, all) = property_names(item);
    assert_eq!(keys, sorted(&CLAIM_ITEM_KEYS), "a claim item");
    assert!(all, "{item}");
    let claim = object(root, &item["properties"]["claim"]).expect("claim's schema");
    let (keys, all) = property_names(claim);
    assert_eq!(keys, sorted(&CLAIM_KEYS), "claim");
    assert!(all, "{claim}");
    assert!(
        admits(root, &claim["properties"]["scope"], "same_item")
            || claim["properties"]["scope"]["type"] == "string",
        "scope: {claim}"
    );

    let summary_schema = &top["properties"]["claims_summary"];
    let summary = object(root, summary_schema).expect("claims_summary's schema");
    let (keys, all) = property_names(summary);
    assert_eq!(keys, sorted(&SUMMARY_KEYS), "claims_summary");
    assert!(all, "{summary}");
    let text = summary_schema.to_string();
    assert!(
        text.contains("\"null\""),
        "claims_summary admits null: {summary_schema}"
    );

    let entry = items(root, &top["properties"]["tail"]);
    let entry = object(root, entry).expect("a tail entry's schema");
    let layer = &entry["properties"]["layer"];
    assert!(
        admits(root, layer, "claims") || resolved(root, layer)["type"] == "string",
        "a tail entry's layer admits claims: {layer}"
    );
    if resolved(root, layer)["enum"].is_array() {
        assert!(admits(root, layer, "claims"), "{layer}");
        assert!(admits(root, layer, "practices"), "{layer}");
    }
    let done = session.finish();
    assert!(done.status.success(), "{}", done.stderr);
}
