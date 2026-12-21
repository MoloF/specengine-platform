//! docs/features/bundle-claims.md (RM-0152) "Acceptance criteria" BC5 and
//! its test churn: a bundle this build prints, read back as the build
//! before printed it. Layer 11 (`## Claims`, `layers.claims`), the claims
//! line first under `## Not included`, the also line's tail entry (`- also |
//! claim counts | <t> tokens`, a `tail` entry of layer `claims`) and
//! `claims_summary` are taken out; when any of them held something, the
//! body's `bundle_hash`, `tokens`, `chars` and `bytes` are worked out again
//! from the body left (the hash by the BLAKE3 written in
//! [`super::bundle::blake3_hex`], the tokens by `specengine_core::tokens_est`,
//! which this slice leaves alone) and `not included` loses the line's IDs,
//! its `+<k>` and the also entry. Every other byte is kept, so a golden of
//! the build before compares equal only when the bundle differs from it by
//! layer 11 and the claims line alone ("its diff only layer 11 and the
//! claims line"). A stream holding no bundle passes as it is.

use serde_json::Value;

use super::bundle::blake3_hex;
use super::keys::without_keys;

/// The heading of layer 11 (docs/features/bundle-claims.md "Description and interactions").
pub const CLAIMS_HEADING: &str = "## Claims";

/// The claims line's opening (docs/features/bundle-claims.md "Data"): `-
/// claims <ID>, <ID>, …[ +<k>: spec symbols --file <path>]`.
pub const CLAIMS_LINE: &str = "- claims ";

/// The also line's tail entry (docs/features/bundle-claims.md "Data").
pub const ALSO_ENTRY: &str = "- also | claim counts | ";

/// What the claims line of a body names: its IDs, its `+<k>` and the
/// pointer after it (`spec symbols --file <path>`), `None` without a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimsLine {
    pub ids: Vec<String>,
    pub more: usize,
    pub pointer: Option<String>,
}

/// Whether `line` (its line end included or not) is the claims line, not a
/// tail entry of a node named `claims` (`- claims | <title> | …`).
fn is_claims_line(line: &str) -> bool {
    line.starts_with(CLAIMS_LINE) && !line.starts_with("- claims | ")
}

/// The body's split: the layers (ending with a line end) and the lines
/// under `## Not included` (each with its line end), `None` without one.
fn split_not_included(body: &str) -> (&str, Option<&str>) {
    match body.rfind("\n\n## Not included\n") {
        Some(at) => (
            &body[..at + 1],
            Some(&body[at + "\n\n## Not included\n".len()..]),
        ),
        None => (body, None),
    }
}

/// The claims line of a text body, parsed; `None` when it holds none.
pub fn claims_line(body: &str) -> Option<ClaimsLine> {
    let (_, lines) = split_not_included(body);
    let line = lines?
        .split_inclusive('\n')
        .find(|line| is_claims_line(line))?;
    let rest = line
        .trim_end_matches('\n')
        .strip_prefix(CLAIMS_LINE)
        .expect("the claims line");
    let (names, more, pointer) = match rest.split_once(" +") {
        Some((names, tail)) => {
            let (k, pointer) = tail
                .split_once(": ")
                .unwrap_or_else(|| panic!("`+<k>: <pointer>` in the claims line: {line:?}"));
            let k: usize = k
                .parse()
                .unwrap_or_else(|_| panic!("a count after `+`: {line:?}"));
            (names, k, Some(pointer.to_owned()))
        }
        None => (rest, 0, None),
    };
    let ids: Vec<String> = names
        .split(", ")
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect();
    Some(ClaimsLine { ids, more, pointer })
}

/// Layer 11's section of a text body (`## Claims` and its lines, with the
/// empty line before it taken as the layers' separator), `None` when the
/// body prints no layer 11. It is the last `## Claims` before `## Not
/// included` (an item's own text may hold such a line earlier).
pub fn claims_section(body: &str) -> Option<String> {
    let (layers, _) = split_not_included(body);
    let at = layers.rfind("\n\n## Claims\n")?;
    Some(layers[at + 2..].to_owned())
}

/// `body` without layer 11, the claims line and the also entry; `## Not
/// included` dropped too when nothing else stands under it.
pub fn body_without_claims(body: &str) -> String {
    let (layers, lines) = split_not_included(body);
    let layers = match layers.rfind("\n\n## Claims\n") {
        Some(at) => &layers[..at + 1],
        None => layers,
    };
    let mut out = layers.to_owned();
    if let Some(lines) = lines {
        let kept: Vec<&str> = lines
            .split_inclusive('\n')
            .filter(|line| !is_claims_line(line) && !line.starts_with(ALSO_ENTRY))
            .collect();
        if !kept.is_empty() {
            out.push_str("\n## Not included\n");
            out.extend(kept);
        }
    }
    out
}

/// Whether a text body prints anything of this slice.
pub fn has_claims_text(body: &str) -> bool {
    let (_, lines) = split_not_included(body);
    claims_section(body).is_some()
        || lines.is_some_and(|lines| {
            lines
                .split_inclusive('\n')
                .any(|line| is_claims_line(line) || line.starts_with(ALSO_ENTRY))
        })
}

/// How many `not included` the slice's parts add: the claims line's IDs,
/// its `+<k>`, the also entry.
fn not_included_added(body: &str) -> usize {
    let (_, lines) = split_not_included(body);
    let also = lines.is_some_and(|lines| {
        lines
            .split_inclusive('\n')
            .any(|line| line.starts_with(ALSO_ENTRY))
    });
    let line = claims_line(body).map_or(0, |line| line.ids.len() + line.more);
    line + usize::from(also)
}

/// `b3:<hex>` of `body`'s bytes: `bundle_hash`.
pub fn bundle_hash_of(body: &str) -> String {
    format!("b3:{}", blake3_hex(body.as_bytes()))
}

/// A text bundle's stdout as the build before printed it (module docs);
/// a stdout that is no answered bundle, or prints nothing of the slice,
/// as it is.
pub fn text_as_before(stdout: &str) -> String {
    let Some(without_end) = stdout.strip_suffix('\n') else {
        return stdout.to_owned();
    };
    let Some((rest, totals)) = without_end.rsplit_once('\n') else {
        return stdout.to_owned();
    };
    let Some((body, hash_line)) = rest.rsplit_once('\n') else {
        return stdout.to_owned();
    };
    if !hash_line.starts_with("bundle_hash b3:") || !totals.starts_with("tokens ") {
        return stdout.to_owned();
    }
    let body = format!("{body}\n");
    if !has_claims_text(&body) {
        return stdout.to_owned();
    }
    let before = body_without_claims(&body);
    let budget = totals
        .split_once(" of ")
        .and_then(|(_, rest)| rest.split_once(", chars "))
        .map(|(budget, _)| budget)
        .unwrap_or_else(|| panic!("a totals line: {totals:?}"));
    let not_included: usize = totals
        .rsplit_once(", not included ")
        .and_then(|(_, n)| n.parse().ok())
        .unwrap_or_else(|| panic!("a totals line: {totals:?}"));
    let added = not_included_added(&body);
    assert!(
        added <= not_included,
        "`not included {not_included}` counts the claims line's {added}: {totals:?}"
    );
    format!(
        "{before}bundle_hash {}\ntokens {} of {budget}, chars {}, bytes {}, not included {}\n",
        bundle_hash_of(&before),
        specengine_core::tokens_est(&before),
        before.chars().count(),
        before.len(),
        not_included - added
    )
}

/// Moves `at` past the JSON string opening at it.
fn string_end(bytes: &[u8], at: &mut usize) {
    assert_eq!(bytes.get(*at), Some(&b'"'), "a string at byte {at}");
    *at += 1;
    loop {
        match bytes.get(*at) {
            Some(b'\\') => *at += 2,
            Some(b'"') => {
                *at += 1;
                return;
            }
            Some(_) => *at += 1,
            None => panic!("a string never closes"),
        }
    }
}

/// Moves `at` past the compact JSON value starting at it.
fn value_end(bytes: &[u8], at: &mut usize) {
    match bytes.get(*at) {
        Some(b'"') => string_end(bytes, at),
        Some(b'{' | b'[') => {
            let mut depth = 0usize;
            loop {
                match bytes.get(*at) {
                    Some(b'"') => {
                        string_end(bytes, at);
                        continue;
                    }
                    Some(b'{' | b'[') => depth += 1,
                    Some(b'}' | b']') => {
                        depth -= 1;
                        if depth == 0 {
                            *at += 1;
                            return;
                        }
                    }
                    Some(_) => {}
                    None => panic!("a JSON value never closes"),
                }
                *at += 1;
            }
        }
        Some(_) => {
            while let Some(&byte) = bytes.get(*at) {
                if matches!(byte, b',' | b'}' | b']') {
                    return;
                }
                *at += 1;
            }
        }
        None => panic!("the JSON document ends early"),
    }
}

/// A compact bundle document with the `tail` entries of layer `claims`
/// taken out, every other byte kept.
fn without_claims_tail(text: &str) -> String {
    let key = "\"tail\":[";
    let Some(open) = text.find(key) else {
        return text.to_owned();
    };
    let bytes = text.as_bytes();
    let mut at = open + key.len();
    let mut kept: Vec<&str> = Vec::new();
    if bytes.get(at) != Some(&b']') {
        loop {
            let start = at;
            value_end(bytes, &mut at);
            let entry = &text[start..at];
            if !entry.ends_with(",\"layer\":\"claims\"}") {
                kept.push(entry);
            }
            match bytes.get(at) {
                Some(b',') => at += 1,
                Some(b']') => break,
                _ => panic!("compact JSON expected `,` or `]` at byte {at}"),
            }
        }
    }
    assert_eq!(bytes.get(at), Some(&b']'), "the tail closes");
    format!(
        "{}{}{}",
        &text[..open + key.len()],
        kept.join(","),
        &text[at..]
    )
}

/// A bundle's `--json` stdout as the build before printed it (module
/// docs): `layers.claims` and `claims_summary` out; when the slice placed
/// or named anything, the tail's `claims` entries out too and `tokens`,
/// `chars`, `bytes`, `bundle_hash` and `body` those of the body left. A
/// stream holding no bundle document as it is.
pub fn json_as_before(text: &str) -> String {
    if !text.starts_with('{') || !text.contains("\"layers\":") || !text.contains("\"bundle_hash\":")
    {
        return text.to_owned();
    }
    let document: Value = serde_json::Deserializer::from_str(text)
        .into_iter::<Value>()
        .next()
        .and_then(Result::ok)
        .unwrap_or_else(|| panic!("a JSON document: {text}"));
    let stripped = without_keys(text, &["claims", "claims_summary"]);
    let Some(body) = document["body"].as_str() else {
        return stripped;
    };
    let placed = document["layers"]["claims"]
        .as_array()
        .is_some_and(|items| !items.is_empty());
    let tailed = document["tail"]
        .as_array()
        .is_some_and(|tail| tail.iter().any(|entry| entry["layer"] == "claims"));
    if !placed && !tailed && !has_claims_text(body) {
        return stripped;
    }
    let stripped = without_claims_tail(&stripped);
    let before = body_without_claims(body);
    let start = stripped
        .find("\"tokens\":")
        .unwrap_or_else(|| panic!("`tokens` in a bundle document: {text}"));
    let end = stripped[start..]
        .find(",\"layers\":")
        .map(|offset| start + offset)
        .unwrap_or_else(|| panic!("`layers` after `body`: {text}"));
    let segment = format!(
        "\"tokens\":{},\"chars\":{},\"bytes\":{},\"bundle_hash\":{},\"body\":{}",
        specengine_core::tokens_est(&before),
        before.chars().count(),
        before.len(),
        serde_json::to_string(&bundle_hash_of(&before)).expect("a string"),
        serde_json::to_string(&before).expect("a string"),
    );
    format!("{}{}{}", &stripped[..start], segment, &stripped[end..])
}

/// The empty `claims_summary` of a bundle whose code was read and whose
/// targets' code claims nothing beside them (docs/features/bundle-claims.md
/// "Data": zeros and `[]`, `pointer` `null`, `also_placed` `false`: no also
/// line).
pub fn empty_summary() -> Value {
    serde_json::json!({
        "unplaced": [],
        "more": 0,
        "pointer": null,
        "mentions": [],
        "mentions_more": 0,
        "file_mentions": 0,
        "unresolved": 0,
        "verifies": 0,
        "also_placed": false
    })
}
