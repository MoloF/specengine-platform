//! docs/features/marker-position.md "Acceptance criteria" MP1, MP2, MP3
//! (code-claims S1, RM-0151): a marker keyword counts only at a marker
//! position, the first non-blank text of a comment line after its opener
//! (`//` with any further `/` or one `!`, `/*`, `/**`, `/*!`; on a later
//! line of a block comment, after blanks and at most one `*`), or right
//! after the previous marker's head (keyword, ID with its rev, optional
//! levels) with only blanks between. Anywhere else the keyword is prose: no
//! marker. A note runs to the line end.
//!
//! Every case runs under `\n` and `\r\n` line ends through `markers_in`;
//! the forms the spec names in a language also run through the walkers'
//! own comment texts (`bind_tree` for Rust, `ron::analyze` for RON). The
//! expected markers are what the 0.52.3 grammar gives for the kept forms,
//! derived by hand from its rules (`code-identity.md` "Marker grammar").
//!
//! Named mutations: MP1, restore the anywhere scan (a `verifies` marker in
//! prose: `mp1_prose_is_no_marker` red); MP2, require the line's very first
//! byte after the opener (no blanks: `mp2_positions_are_kept` red on the tab
//! case); MP3, end a note at the next keyword
//! (`mp3_a_keyword_in_a_note_is_note_text` red).

use specengine_code::ron;
use specengine_code::{
    Level, LevelError, Levels, Marker, Relation, RustParser, bind_tree, markers_in,
};

/// `(relation, id, rev, levels, note)` of one marker.
type Seen = (Relation, String, Option<u32>, Levels, Option<String>);

fn m(relation: Relation, id: &str, rev: Option<u32>, levels: Levels, note: Option<&str>) -> Seen {
    (
        relation,
        id.to_owned(),
        rev,
        levels,
        note.map(str::to_owned),
    )
}

fn declared(levels: &[Level]) -> Levels {
    Levels::Declared(levels.to_vec())
}

const I: Relation = Relation::Implements;
const V: Relation = Relation::Verifies;
const C: Relation = Relation::Configures;
const D: Levels = Levels::Default;

/// `text` as written and with every `\n` turned into `\r\n`.
fn endings(text: &str) -> [(String, &'static str); 2] {
    [
        (text.to_owned(), "LF"),
        (text.replace('\n', "\r\n"), "CRLF"),
    ]
}

/// The [`Seen`] of every marker of `text`; each marker's `offset` is checked
/// to stand at its `@keyword`.
fn seen(text: &str) -> Vec<Seen> {
    markers_in(text)
        .into_iter()
        .map(|marker: Marker| {
            let at = &text[marker.offset..];
            assert!(
                at.strip_prefix('@')
                    .is_some_and(|rest| rest.starts_with(marker.relation.as_str())),
                "{text:?}: the offset {} is not at `@{}`",
                marker.offset,
                marker.relation.as_str()
            );
            (
                marker.relation,
                marker.id,
                marker.rev,
                marker.levels,
                marker.note,
            )
        })
        .collect()
}

/// Every case under both line ends, each with a trailing line end too; all
/// mismatches reported at once.
fn check(cases: &[(&str, Vec<Seen>)]) {
    let mut failures = Vec::new();
    for (text, want) in cases {
        for lf in [(*text).to_owned(), format!("{text}\n")] {
            for (variant, ending) in endings(&lf) {
                let got = seen(&variant);
                if got != *want {
                    failures.push(format!(
                        "{variant:?} [{ending}]: want {want:?}, got {got:?}"
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The comment texts of a Rust source as tree-sitter delimits them and the
/// binder hands them on (`bind_tree`'s comments, in source order).
fn rust_comments(source: &str) -> Vec<String> {
    let tree = RustParser::new()
        .expect("grammar loads")
        .parse(source)
        .expect("parse completes");
    bind_tree(&tree, source)
        .comments
        .iter()
        .map(|comment| source[comment.range.clone()].to_owned())
        .collect()
}

/// `(relation, id)` of every marker of every Rust comment of `source`,
/// under both line ends (the same under each).
fn rust_markers(source: &str) -> Vec<(Relation, String)> {
    let mut previous: Option<Vec<(Relation, String)>> = None;
    for (text, ending) in endings(source) {
        let got: Vec<(Relation, String)> = rust_comments(&text)
            .iter()
            .flat_map(|comment| markers_in(comment))
            .map(|marker| (marker.relation, marker.id))
            .collect();
        if let Some(previous) = &previous {
            assert_eq!(&got, previous, "{source:?}: LF and CRLF differ [{ending}]");
        }
        previous = Some(got);
    }
    previous.expect("two endings")
}

/// `(relation, id)` of every marker `ron::analyze` gives, under both line
/// ends (the same under each).
fn ron_markers(source: &str) -> Vec<(Relation, String)> {
    let mut previous: Option<Vec<(Relation, String)>> = None;
    for (text, ending) in endings(source) {
        let analysis = ron::analyze(&text);
        assert!(!analysis.has_error, "{source:?} [{ending}]: {analysis:?}");
        let got: Vec<(Relation, String)> = analysis
            .markers
            .iter()
            .map(|found| (found.marker.relation, found.marker.id.clone()))
            .collect();
        if let Some(previous) = &previous {
            assert_eq!(&got, previous, "{source:?}: LF and CRLF differ [{ending}]");
        }
        previous = Some(got);
    }
    previous.expect("two endings")
}

fn pairs(list: &[(Relation, &str)]) -> Vec<(Relation, String)> {
    list.iter()
        .map(|(relation, id)| (*relation, (*id).to_owned()))
        .collect()
}

// ------------------------------------------------------------------ MP1

/// MP1. M: restore the anywhere scan, one `verifies` marker (ID `to).`).
#[test]
fn mp1_prose_is_no_marker() {
    let text = "// C-1, criterion 2 (nothing to bind @verifies to).";
    let found = markers_in(text);
    assert!(found.is_empty(), "{text:?}: {found:?}");
    check(&[(text, vec![])]);
    // Through the binder's comment texts: the comment above an item.
    let walked = rust_markers(&format!("{text}\npub fn prose() {{}}\n"));
    assert!(walked.is_empty(), "the Rust walker's comment: {walked:?}");
}

// ------------------------------------------------------------------ MP2

/// MP2: every opener and position the spec names keeps the marker it gave
/// on 0.52.3, relation, ID, rev, levels, note and offset. M: require the
/// line's very first byte after the opener (no blanks): the tab case (and
/// every spaced one) red.
#[test]
fn mp2_positions_are_kept() {
    check(&[
        ("// @implements X", vec![m(I, "X", None, D, None)]),
        ("/// @implements X", vec![m(I, "X", None, D, None)]),
        ("//! @implements X", vec![m(I, "X", None, D, None)]),
        ("//// @implements X", vec![m(I, "X", None, D, None)]),
        ("/* @implements X */", vec![m(I, "X", None, D, None)]),
        ("/** @implements X */", vec![m(I, "X", None, D, None)]),
        ("/*! @implements X */", vec![m(I, "X", None, D, None)]),
        ("/*\n * @verifies X\n */", vec![m(V, "X", None, D, None)]),
        ("/*@implements X*/", vec![m(I, "X", None, D, None)]),
        ("//\t@implements X", vec![m(I, "X", None, D, None)]),
        // `X@`: a malformed revision, no rev and no note (0.52.3).
        (
            "// @implements X@@verifies Y",
            vec![m(I, "X", None, D, None), m(V, "Y", None, D, None)],
        ),
        (
            "// @implements X @verifies Y",
            vec![m(I, "X", None, D, None), m(V, "Y", None, D, None)],
        ),
        (
            "// @implements X [sig] @verifies Y",
            vec![
                m(I, "X", None, declared(&[Level::Sig]), None),
                m(V, "Y", None, D, None),
            ],
        ),
        // The empty ID stays counted apart.
        ("// @implements", vec![m(I, "", None, D, None)]),
    ]);
}

/// MP2 with a rev, a level list and a note on every opener: the same
/// marker on each, the block's `*/` no note text.
#[test]
fn mp2_every_opener_keeps_rev_levels_and_note() {
    let want = || vec![m(I, "X-1", Some(2), declared(&[Level::Body]), Some("keep"))];
    let texts = [
        "// @implements X-1@2 [body] keep",
        "/// @implements X-1@2 [body] keep",
        "//! @implements X-1@2 [body] keep",
        "//// @implements X-1@2 [body] keep",
        "//\t@implements X-1@2 [body] keep",
        "/* @implements X-1@2 [body] keep */",
        "/** @implements X-1@2 [body] keep */",
        "/*! @implements X-1@2 [body] keep */",
        "/*@implements X-1@2 [body] keep*/",
        "/**\n * @implements X-1@2 [body] keep\n */",
        "/*\n\t* @implements X-1@2 [body] keep\n*/",
        "/* first line\n   @implements X-1@2 [body] keep */",
    ];
    let cases: Vec<(&str, Vec<Seen>)> = texts.iter().map(|text| (*text, want())).collect();
    check(&cases);
}

/// MP2, rule 2: only blanks between a head and the next keyword (spaces,
/// a tab, after levels and a rev), each marker with its own list and note.
#[test]
fn mp2_a_keyword_right_after_a_head_is_a_marker() {
    check(&[
        (
            "// @implements X   @verifies Y",
            vec![m(I, "X", None, D, None), m(V, "Y", None, D, None)],
        ),
        (
            "// @implements X\t@verifies Y",
            vec![m(I, "X", None, D, None), m(V, "Y", None, D, None)],
        ),
        (
            "// @implements X@2 [sig, body]  @verifies Y@3 [deps] why",
            vec![
                m(I, "X", Some(2), declared(&[Level::Sig, Level::Body]), None),
                m(V, "Y", Some(3), declared(&[Level::Deps]), Some("why")),
            ],
        ),
        (
            "/* @implements A [sig]\n   @verifies B@4 [deps] why\n*/",
            vec![
                m(I, "A", None, declared(&[Level::Sig]), None),
                m(V, "B", Some(4), declared(&[Level::Deps]), Some("why")),
            ],
        ),
    ]);
}

/// MP2 through the Rust walker's comment texts: every opener above an
/// item (`//!`, `/*!` at the file's top), a doc line comment's text ending
/// with its line end; the same under CRLF.
#[test]
fn mp2_rust_comment_texts_keep_their_markers() {
    let source = "//! @implements A-0\n/*! @implements A-9 */\n\n// @implements A-1\nfn a() {}\n/// @implements A-2\nfn b() {}\n//// @implements A-3\nfn c() {}\n/* @implements A-4 */\nfn d() {}\n/** @implements A-5 */\nfn e() {}\n/*@implements A-6*/\nfn f() {}\n//\t@implements A-7\nfn g() {}\n/*\n * @verifies A-8\n */\nfn h() {}\n";
    assert_eq!(
        rust_markers(source),
        pairs(&[
            (I, "A-0"),
            (I, "A-9"),
            (I, "A-1"),
            (I, "A-2"),
            (I, "A-3"),
            (I, "A-4"),
            (I, "A-5"),
            (I, "A-6"),
            (I, "A-7"),
            (V, "A-8"),
        ])
    );
}

/// MP2, RON: a position is the comment's, never the value's
/// (`pos: (/* @configures X */ 10)`, `speed: 1, // @configures X`); the
/// root's anchoring comment as `fixtures/hash-levels/expected.json`'s
/// `root-anchor-comment-text` pair now writes it (`// @implements CFG-1@1
/// root`, the marker first) keeps binding.
#[test]
fn mp2_ron_comments_keep_their_markers() {
    assert_eq!(
        ron_markers(
            "Config(\n    pos: (/* @configures X-1 */ 10, 20),\n    speed: 1, // @configures X-2\n)\n"
        ),
        pairs(&[(C, "X-1"), (C, "X-2")])
    );
    assert_eq!(
        ron_markers("// @implements CFG-1@1 root\nConfig(\n    speed: 1,\n)\n"),
        pairs(&[(I, "CFG-1")])
    );
}

// ------------------------------------------------------------------ MP3

/// MP3: a keyword after prose, after a list's `-`, `TODO:`, a backtick or
/// a glued word is no marker; a chain cannot start from prose.
#[test]
fn mp3_a_keyword_after_other_text_is_no_marker() {
    let none: Vec<Seen> = Vec::new();
    check(&[
        ("// see @implements X", none.clone()),
        ("// TODO: @verifies X", none.clone()),
        ("/// - @implements X", none.clone()),
        ("// `@implements X` is how", none.clone()),
        ("// user@implements X", none.clone()),
        ("/* see @implements X */", none.clone()),
        ("/*\n * see @implements X\n */", none.clone()),
        ("// see @implements X @verifies Y", none.clone()),
        // A later line of a block: prose on that line, the first line's
        // marker kept.
        (
            "/* @implements A\n   see @verifies B */",
            vec![m(I, "A", None, D, None)],
        ),
    ]);
}

/// MP3: a keyword in a note is note text, the note runs to the line end
/// (`*/` stripped). M: end a note at the next keyword (the note `see`, and a
/// second marker where the head's end is taken from the note's).
#[test]
fn mp3_a_keyword_in_a_note_is_note_text() {
    check(&[
        (
            "// @implements X see @verifies Y",
            vec![m(I, "X", None, D, Some("see @verifies Y"))],
        ),
        (
            "// @implements X [sig] see @verifies Y [body]",
            vec![m(
                I,
                "X",
                None,
                declared(&[Level::Sig]),
                Some("see @verifies Y [body]"),
            )],
        ),
        (
            "/* @implements X see @verifies Y */",
            vec![m(I, "X", None, D, Some("see @verifies Y"))],
        ),
        (
            "// @implements X see @verifies Y @assumes Z",
            vec![m(I, "X", None, D, Some("see @verifies Y @assumes Z"))],
        ),
    ]);
}

/// The code review's pins: an unclosed level list belongs to the head, so
/// a keyword where it stops starts the next marker (the list `unclosed`, no
/// note); a list stopped by `*/` in a line comment leaves the head there,
/// and the keyword after it is prose.
#[test]
fn mp3_an_unclosed_list_ends_the_head_where_it_stops() {
    check(&[
        (
            "// @implements X [sig see @verifies Y",
            vec![
                m(I, "X", None, Levels::Invalid(LevelError::Unclosed), None),
                m(V, "Y", None, D, None),
            ],
        ),
        (
            "// @implements X [sig */ @verifies Y",
            vec![m(I, "X", None, Levels::Invalid(LevelError::Unclosed), None)],
        ),
    ]);
}

/// "Rules and edge cases": at most one `*` on a later line of a block; a
/// second one is text.
#[test]
fn mp3_two_stars_on_a_later_line_are_text() {
    check(&[("/**\n ** @implements X\n */", vec![])]);
}

/// MP3 through the walkers: the Rust binder's prose comment and a doc
/// attribute (never scanned) give nothing; two block comments on one line
/// are two comments, each keyword first in its own; RON's
/// `// root @implements CFG-1@1` is prose, a trailing `// tuned
/// @configures X` too.
#[test]
fn mp3_walkers_follow_the_position_rule() {
    let walked = rust_markers(
        "// see @implements X\npub fn f() {}\n#[doc = \" @implements Y\"]\npub fn g() {}\n",
    );
    assert!(walked.is_empty(), "{walked:?}");
    assert_eq!(
        rust_markers("/* @implements X */ /* @verifies Y */\npub fn f() {}\n"),
        pairs(&[(I, "X"), (V, "Y")])
    );
    assert_eq!(
        ron_markers(
            "// root @implements CFG-1@1\nConfig(\n    speed: 1, // tuned @configures X\n    // @configures Y\n    hp: 2,\n)\n"
        ),
        pairs(&[(C, "Y")])
    );
}
