//! One compact JSON document with some object members taken out, every other
//! byte kept: how a golden recorded before a slice that only adds keys is
//! compared after it (flow-scenario, RM-0094: the four keys of
//! [`FLOW_SCENARIO_KEYS`], its test churn; doc-modal, RM-0095: the three of
//! [`DOC_MODAL_KEYS`], each only in the object that gains it). The scan reads strings with their
//! escapes, so a key's name inside a value is never taken; a document that is
//! not compact JSON (whitespace between tokens) is refused with a panic, not
//! guessed at.

/// The keys flow-scenario (RM-0094) adds: `in_flow` on a flow node,
/// `not_in_flow` and `types` on a flow read, `ancestors` on a shown node.
pub const FLOW_SCENARIO_KEYS: [&str; 4] = ["in_flow", "not_in_flow", "types", "ancestors"];

/// The three a `spec flow` document gains. A `bundle` document has a layer
/// named `ancestors` of its own, so each command is stripped of its own
/// keys alone.
pub const FLOW_KEYS: [&str; 3] = ["in_flow", "not_in_flow", "types"];

/// The ones a `spec show` document gains: flow-scenario's `ancestors`
/// (RM-0094) and node-history's `history` (RM-0035, `null` unless asked),
/// each a shown node's, and usage-orphans' `usage` (RM-0111, UO6), a links
/// block's, the one object that holds it.
pub const SHOW_KEYS: [&str; 3] = ["ancestors", "history", "usage"];

/// A `spec show --links` text as the build before usage-orphans printed it
/// (docs/features/usage-orphans.md "Acceptance criteria", UO6, its test
/// churn): each links summary line (`  links <o> out, <i> in`) without the
/// `; used by <u>, mentioned by <m>` it gained, every other byte kept.
pub fn without_usage_counts(text: &[u8]) -> Vec<u8> {
    const SUMMARY: &[u8] = b"  links ";
    const USED: &[u8] = b"; used by ";
    const MENTIONED: &[u8] = b", mentioned by ";
    let digits = |bytes: &[u8], from: usize| {
        bytes[from..]
            .iter()
            .take_while(|byte| byte.is_ascii_digit())
            .count()
    };
    let mut out = Vec::with_capacity(text.len());
    for line in text.split_inclusive(|byte| *byte == b'\n') {
        let found = line.starts_with(SUMMARY).then(|| {
            line.windows(USED.len())
                .position(|window| window == USED)
                .and_then(|at| {
                    let used = digits(line, at + USED.len());
                    let after = at + USED.len() + used;
                    (used > 0 && line[after..].starts_with(MENTIONED)).then(|| {
                        let mentioned = digits(line, after + MENTIONED.len());
                        (at, after + MENTIONED.len() + mentioned, mentioned > 0)
                    })
                })
        });
        match found.flatten() {
            Some((at, end, true)) => {
                out.extend_from_slice(&line[..at]);
                out.extend_from_slice(&line[end..]);
            }
            _ => out.extend_from_slice(line),
        }
    }
    out
}

/// docs/features/doc-modal.md (RM-0095), its test churn: a shown link's
/// `title` and `end_kind` (D4) and a gap row's `titles` (D5, RM-0101).
pub const DOC_MODAL_KEYS: [&str; 3] = ["title", "end_kind", "titles"];

/// Whether a member is dropped: its key, and every key of its object.
type Dropped<'k> = &'k dyn Fn(&str, &[String]) -> bool;

/// `text` (one compact JSON document, then anything, e.g. its line end) with
/// every member named by `keys` removed, at any depth, with its one comma.
pub fn without_keys(text: &str, keys: &[&str]) -> String {
    without_where(text, &|key: &str, _: &[String]| keys.contains(&key))
}

/// `text` (one compact JSON document) with doc-modal's keys taken out
/// ([`DOC_MODAL_KEYS`]), every other byte kept: `title` and `end_kind` only
/// from an object that holds `end_kind` (a shown link; a node's own `title`
/// stays), `titles` only from one that holds `items` and `code` (a gap row).
pub fn without_doc_modal_keys(text: &str) -> String {
    without_where(text, &|key: &str, keys: &[String]| {
        let has = |name: &str| keys.iter().any(|key| key == name);
        match key {
            "title" | "end_kind" => has("end_kind"),
            "titles" => has("items") && has("code"),
            _ => false,
        }
    })
}

/// `text` (one compact `spec impact` document) as the build before
/// task-claims (RM-0153, docs/features/task-claims.md "Data", **JSON**)
/// printed it, every other byte kept: `claims` out of the document (the
/// object holding `truncated`, `code` and `claims`), `task` out of `input`
/// (the one holding `ref`, `symbol`, `since` and `task`), `outside` and
/// `mentions` out of `truncated` (the one holding `seeds`, `delta` and
/// them).
pub fn without_task_claims_keys(text: &str) -> String {
    without_where(text, &|key: &str, keys: &[String]| {
        let has = |names: &[&str]| names.iter().all(|name| keys.iter().any(|key| key == name));
        match key {
            "claims" => has(&["truncated", "code", "claims"]),
            "task" => has(&["ref", "symbol", "since", "task"]),
            "outside" | "mentions" => has(&["seeds", "delta", "outside", "mentions"]),
            _ => false,
        }
    })
}

fn without_where(text: &str, keys: Dropped<'_>) -> String {
    let bytes = text.as_bytes();
    let mut at = 0;
    let mut out = String::with_capacity(text.len());
    value(text, bytes, &mut at, keys, &mut out);
    out.push_str(&text[at..]);
    out
}

fn value(text: &str, bytes: &[u8], at: &mut usize, keys: Dropped<'_>, out: &mut String) {
    match bytes.get(*at) {
        Some(b'{') => object(text, bytes, at, keys, out),
        Some(b'[') => array(text, bytes, at, keys, out),
        Some(b'"') => {
            let start = *at;
            string_end(bytes, at);
            out.push_str(&text[start..*at]);
        }
        Some(_) => {
            let start = *at;
            while let Some(&byte) = bytes.get(*at) {
                if matches!(byte, b',' | b'}' | b']') || byte.is_ascii_whitespace() {
                    break;
                }
                *at += 1;
            }
            assert!(*at > start, "a JSON value at byte {start}");
            out.push_str(&text[start..*at]);
        }
        None => panic!("the JSON document ends early"),
    }
}

/// Moves `at` past the string opening at it.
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

fn expect(bytes: &[u8], at: usize, byte: u8) {
    assert_eq!(
        bytes.get(at).copied(),
        Some(byte),
        "compact JSON expected `{}` at byte {at}",
        byte as char
    );
}

fn object(text: &str, bytes: &[u8], at: &mut usize, keys: Dropped<'_>, out: &mut String) {
    expect(bytes, *at, b'{');
    *at += 1;
    out.push('{');
    if bytes.get(*at) == Some(&b'}') {
        *at += 1;
        out.push('}');
        return;
    }
    // Every member first, so a drop can see its object's other keys.
    let mut members: Vec<(String, String)> = Vec::new();
    loop {
        let key_start = *at;
        string_end(bytes, at);
        let key = text[key_start + 1..*at - 1].to_owned();
        expect(bytes, *at, b':');
        *at += 1;
        let mut member = String::new();
        member.push_str(&text[key_start..*at]);
        value(text, bytes, at, keys, &mut member);
        members.push((key, member));
        match bytes.get(*at) {
            Some(b',') => *at += 1,
            Some(b'}') => {
                *at += 1;
                break;
            }
            _ => panic!("compact JSON expected `,` or `}}` at byte {at}"),
        }
    }
    let names: Vec<String> = members.iter().map(|(key, _)| key.clone()).collect();
    let mut first = true;
    for (key, member) in &members {
        if keys(key, &names) {
            continue;
        }
        if !first {
            out.push(',');
        }
        out.push_str(member);
        first = false;
    }
    out.push('}');
}

fn array(text: &str, bytes: &[u8], at: &mut usize, keys: Dropped<'_>, out: &mut String) {
    expect(bytes, *at, b'[');
    *at += 1;
    out.push('[');
    if bytes.get(*at) == Some(&b']') {
        *at += 1;
        out.push(']');
        return;
    }
    loop {
        value(text, bytes, at, keys, out);
        match bytes.get(*at) {
            Some(b',') => {
                *at += 1;
                out.push(',');
            }
            Some(b']') => {
                *at += 1;
                out.push(']');
                return;
            }
            _ => panic!("compact JSON expected `,` or `]` at byte {at}"),
        }
    }
}

/// docs/features/department-practices.md DP6: a bundle that names no
/// discipline is the build before's JSON but for `layers.practices: []`,
/// the one `,"practices":[]` closing `layers` this build adds: taken out
/// (and required exactly once) before a golden of the build before is
/// compared. A stream holding no bundle document passes as it is.
///
/// docs/features/bundle-claims.md BC5, its test churn: layer 11 and
/// `claims_summary` are taken out first, the bundle read back as the build
/// before printed it ([`super::claims::json_as_before`]: only layer 11 and
/// the claims line may differ).
pub fn without_empty_layer_ten(text: &str) -> String {
    // An exit-1 bundle (`layers` null) loses its `claims_summary: null` too.
    let text = &super::claims::json_as_before(text);
    if !text.starts_with('{') || !text.contains("\"layers\":{") {
        return text.to_owned();
    }
    assert_eq!(
        text.matches(",\"practices\":[]}").count(),
        1,
        "one empty layer 10 closing `layers`: {text}"
    );
    text.replacen(",\"practices\":[]}", "}", 1)
}

/// docs/features/department-practices.md "The task package: `practices`": a
/// task no card lists is the build before's package but for its empty
/// `bundle.disciplines` and `practices` (`"disciplines":[],` after the
/// bundle's `budget`, `,"practices":[]` after the bundle) and, since
/// docs/features/comments.md, its empty `comments` after them, and since
/// docs/features/work-references.md its empty `references` after those
/// (docs/canon/task-package.md "Package"): all taken
/// out, each required exactly once, before a golden of the build before is
/// compared. A stream holding no package passes as it is.
pub fn without_empty_task_practices(text: &str) -> String {
    if !text.starts_with("{\"schema_version\":") {
        return text.to_owned();
    }
    let at = text.find("\"bundle\":{").expect("a package's bundle");
    let disciplines = text[at..]
        .find(",\"disciplines\":[],")
        .map(|offset| at + offset)
        .expect("the bundle's empty disciplines");
    let without = format!(
        "{}{}",
        &text[..disciplines],
        &text[disciplines + ",\"disciplines\":[]".len()..]
    );
    // docs/features/comments.md "The card context and the task package":
    // the empty `comments` after `practices` of a task no card lists, taken
    // out with it; docs/features/work-references.md (RF15): its empty
    // `references` after `comments`, likewise; and docs/features/
    // reference-promotion.md (PR6): its empty `spec_references` after them.
    let empty = "},\"practices\":[],\"comments\":{\"total\":0,\"listed\":[]},\
                 \"references\":{\"total\":0,\"listed\":[]},\
                 \"spec_references\":{\"total\":0,\"listed\":[]},\"roadmap\":";
    assert_eq!(
        without.matches(empty).count(),
        1,
        "one empty `practices`, `comments` and `references` after the bundle: {text}"
    );
    without.replacen(empty, "},\"roadmap\":", 1)
}
