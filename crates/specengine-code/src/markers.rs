//! Marker syntax shared by `.rs` and `.ron` comments (`docs/canon/code-identity.md`;
//! canon form `docs/canon/architecture.md#markers`, ADR-0010, ADR-0018):
//! `@implements|@verifies|@configures|@assumes ID[@rev] [levels] note`, any
//! number per comment.
//!
//! - **position**: a keyword starts a marker only as the first non-blank
//!   text of a comment line after its opener (`//` with any further `/` or
//!   one `!`, `/*`, `/**`, `/*!`; on a later line of a block comment, after
//!   blanks and at most one `*` that does not start `*/`), or right after
//!   the previous marker's head (keyword, ID with its rev, levels) with
//!   only blanks or nothing between (`X@@verifies Y`). Anywhere else it is
//!   prose: no marker
//!   (`docs/features/marker-position.md` "Acceptance criteria" MP1-MP3).
//! - **ID**: the first non-blank after the keyword on its line, up to
//!   whitespace, `@`, `[` or `*/`; Latin = ASCII letters, digits, `-_.:/#`
//!   (ADR-0009, ADR-0026 `<slug>/ID`, `ID#SECTION`). An empty ID (the
//!   keyword ends the line) is its own case, never "not Latin".
//! - **token**: the ID's first byte to the first whitespace, `[`, `*/`, the
//!   next `@keyword` or line end (`R-12@3`, `slug/AC-07`;
//!   `docs/canon/code-identity.md` "Marker grammar").
//! - **rev**: `@` right after the ID and 1 to 9 ASCII digits ending the
//!   token; anything else after the `@` (`X@`, `X@3a`, ten digits) is a
//!   malformed revision: no rev, and never note text.
//! - **levels**: optional spaces/tabs, then `[`…`]` on the marker's line,
//!   before a `*/` and the next `@keyword`; items `path|sig|body|deps`,
//!   lowercase, `,`-separated, spaces/tabs around, one trailing `,`
//!   tolerated; kept in canonical order. No list → [`Levels::Default`]
//!   (`[sig, body]`), told apart from a declared one. A malformed list is
//!   [`Levels::Invalid`] with a fixed [`LevelError`] — never the default,
//!   never fatal, never text from the file.
//! - **note**: the text after `]` (or after `ID[@rev]`), trimmed, `*/`
//!   stripped, to the line end, a keyword in it included (prose); none
//!   when only blanks stand before the next marker. A later `[` is note
//!   text. An `unclosed` list leaves no note.
//!
//! Cost: one pass over the comment; the level scan never leaves the
//! marker's line, and each line end is looked for once.
//!
//! Only the syntax lives here; what a marker attaches to is the business of
//! the language walker (`bind` for Rust, `ron` for RON).

use std::ops::Range;

/// The relation a marker declares between code and a spec node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Relation {
    Implements,
    Verifies,
    Configures,
    Assumes,
}

impl Relation {
    /// The keyword after `@`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Implements => "implements",
            Self::Verifies => "verifies",
            Self::Configures => "configures",
            Self::Assumes => "assumes",
        }
    }

    /// Every relation, in declaration order.
    pub const ALL: [Self; 4] = [
        Self::Implements,
        Self::Verifies,
        Self::Configures,
        Self::Assumes,
    ];
}

/// A fingerprint level a binding depends on (05 §5.2), in canonical order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    Path,
    Sig,
    Body,
    Deps,
}

impl Level {
    /// Every level, in canonical order.
    pub const ALL: [Self; 4] = [Self::Path, Self::Sig, Self::Body, Self::Deps];

    /// The item as written in a level list.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Path => "path",
            Self::Sig => "sig",
            Self::Body => "body",
            Self::Deps => "deps",
        }
    }

    fn parse(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|level| level.as_str() == word)
    }
}

/// The most digits of a revision (ADR-0018; the reference grammar's
/// `rev = digit{1,9}`).
const MAX_REV_DIGITS: usize = 9;

/// The levels of a marker without a list.
pub const DEFAULT_LEVELS: [Level; 2] = [Level::Sig, Level::Body];

/// Why a level list is not trusted; the first that applies, in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LevelError {
    /// No `]` before the line end, a `*/` or the next `@keyword`.
    Unclosed,
    /// An item that is not exactly `path`, `sig`, `body` or `deps`; an
    /// empty item (`[sig,,body]`, `[,]`) included.
    Unknown,
    /// One level written twice.
    Duplicate,
    /// No item at all: `[]`, `[ ]`.
    Empty,
}

impl LevelError {
    /// Every category, in the order they are tried.
    pub const ALL: [Self; 4] = [Self::Unclosed, Self::Unknown, Self::Duplicate, Self::Empty];

    /// The fixed category name; never text from the file.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::Duplicate => "duplicate",
            Self::Unknown => "unknown",
            Self::Unclosed => "unclosed",
        }
    }
}

/// The level list of a marker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Levels {
    /// No list: the binding depends on [`DEFAULT_LEVELS`].
    Default,
    /// A well-formed list, in canonical order, without repeats.
    Declared(Vec<Level>),
    /// A malformed list: the levels are untrusted (`bad_levels`).
    Invalid(LevelError),
}

impl Levels {
    /// The levels the binding depends on: the declared ones or
    /// [`DEFAULT_LEVELS`]; `None` when the list is invalid.
    #[must_use]
    pub fn effective(&self) -> Option<&[Level]> {
        match self {
            Self::Default => Some(&DEFAULT_LEVELS),
            Self::Declared(levels) => Some(levels),
            Self::Invalid(_) => None,
        }
    }

    /// `default`, `declared` or the [`LevelError`] category.
    #[must_use]
    pub fn state(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Declared(_) => "declared",
            Self::Invalid(error) => error.as_str(),
        }
    }
}

/// One marker as written in a comment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marker {
    pub relation: Relation,
    /// The ID verbatim; empty when the keyword ends the line (or is followed
    /// directly by a level list or `*/`).
    pub id: String,
    /// `@rev` after the ID (ADR-0018): 1 to 9 digits ending the token;
    /// `None` without an `@` (a weak binding) and for a malformed one
    /// (`X@`, `X@3a`, `X@1234567890`: the token is longer than the ID).
    pub rev: Option<u32>,
    /// The `[levels]` after `ID[@rev]`.
    pub levels: Levels,
    /// Free text after the ID (and the level list) to the line end, if any;
    /// a keyword in it is prose, never another marker.
    pub note: Option<String>,
    /// `false` when the ID contains anything outside Latin letters, digits,
    /// `-`, `_`, `.`, `:`, `/` and `#` — a mixed-script ID (ADR-0009), reported,
    /// never fatal. `true` for an empty ID.
    pub id_latin: bool,
    /// Byte offset of the `@` inside the comment text.
    pub offset: usize,
}

impl Marker {
    /// The token's byte range in `comment`, the text this marker was found
    /// in: the ID's first byte to the first whitespace, `[`, `*/`, the next
    /// `@keyword` or line end; empty for an empty ID
    /// (`docs/canon/code-identity.md` "Marker grammar").
    #[must_use]
    pub fn token_range(&self, comment: &str) -> Range<usize> {
        let keyword_end = self.offset + 1 + self.relation.as_str().len();
        let Some(rest) = comment.get(keyword_end..) else {
            return keyword_end..keyword_end;
        };
        let line_end = rest.find('\n').map_or(comment.len(), |n| keyword_end + n);
        let line = &comment[keyword_end..line_end];
        let id_start = keyword_end + (line.len() - line.trim_start().len());
        id_start..token_end(comment, id_start, line_end)
    }

    /// The token as written in `comment`: the ID and, when an `@` follows
    /// it, the revision as written (`R-12@3`, `X@3a`).
    #[must_use]
    pub fn token<'c>(&self, comment: &'c str) -> &'c str {
        comment.get(self.token_range(comment)).unwrap_or_default()
    }
}

/// Every marker in one comment's text (the comment as written, its opener
/// included), in order of appearance.
///
/// A keyword counts only when `@` precedes it directly, whitespace (or the
/// end of the text) follows it, and it stands at a marker position: first
/// on its comment line after the opener, or right after the previous
/// marker's head with only blanks between. So `user@implements.example`,
/// `// see @implements X` and a keyword in a note are no marker
/// (`docs/features/marker-position.md` "Acceptance criteria" MP1-MP3).
#[must_use]
pub fn markers_in(comment: &str) -> Vec<Marker> {
    let mut found = Vec::new();
    let mut line_start = 0;
    loop {
        let line_end = comment[line_start..]
            .find('\n')
            .map_or(comment.len(), |n| line_start + n);
        let mut at = marker_position(comment, line_start, line_end);
        while let Some((relation, keyword_end)) = keyword_start(comment, at) {
            let (marker, next) = marker_at(comment, at, relation, keyword_end, line_end);
            found.push(marker);
            let Some(next) = next else {
                break;
            };
            at = next;
        }
        if line_end == comment.len() {
            break;
        }
        line_start = line_end + 1;
    }
    found
}

/// How many `@keyword` occurrences of one comment's text start no marker:
/// an `@` right before a keyword followed by whitespace or the text's end,
/// outside a marker position (in prose, in a note). Counts only; the
/// keywords [`markers_in`] takes are not among them
/// (`docs/features/marker-position.md` "Acceptance criteria" MP6).
#[must_use]
pub fn prose_keywords_in(comment: &str) -> usize {
    let occurrences = comment
        .match_indices('@')
        .filter(|(at, _)| keyword_at(comment, at + 1).is_some())
        .count();
    // Every marker starts at one such occurrence, each at its own `@`.
    occurrences.saturating_sub(markers_in(comment).len())
}

/// The one marker whose `@` is at `start` (its keyword ends at
/// `keyword_end`, its line at `line_end`), and where the next marker starts
/// when only blanks separate it from this one's head.
fn marker_at(
    comment: &str,
    start: usize,
    relation: Relation,
    keyword_end: usize,
    line_end: usize,
) -> (Marker, Option<usize>) {
    let line = &comment[keyword_end..line_end];
    let id_start = keyword_end + (line.len() - line.trim_start().len());
    let id_end = id_end(comment, id_start, line_end);
    let id = comment[id_start..id_end].to_owned();
    let token_end = token_end(comment, id_start, line_end);
    let mut cursor = id_end;
    let mut rev = None;
    // `id_end` stops at any `@`, `token_end` only at one beginning a
    // keyword: when the token runs past this `@`, the rest of it is the
    // revision as written.
    if token_end > cursor && comment[cursor..line_end].starts_with('@') {
        let digits = &comment[cursor + 1..token_end];
        if (1..=MAX_REV_DIGITS).contains(&digits.len())
            && digits.bytes().all(|byte| byte.is_ascii_digit())
        {
            rev = digits.parse().ok();
        }
        cursor = token_end;
    }
    let (levels, has_note) = match level_list(comment, cursor, line_end) {
        None => (Levels::Default, true),
        Some(Ok((levels, after))) => {
            cursor = after;
            (levels, true)
        }
        Some(Err(stop)) => {
            cursor = stop;
            (Levels::Invalid(LevelError::Unclosed), false)
        }
    };
    // The head ends at `cursor`. Only blanks before the next keyword: that
    // keyword starts the next marker and this one has no note; else the
    // note runs to the line end, any keyword in it prose.
    let after_blanks = skip_blanks(comment, cursor, line_end);
    let next = keyword_start(comment, after_blanks).map(|_| after_blanks);
    let note = if next.is_some() || !has_note {
        None
    } else {
        let note = comment[cursor..line_end]
            .trim()
            .trim_end_matches("*/")
            .trim();
        (!note.is_empty()).then(|| note.to_owned())
    };
    let marker = Marker {
        relation,
        id_latin: is_latin_id(&id),
        id,
        rev,
        levels,
        note,
        offset: start,
    };
    (marker, next)
}

/// Where a keyword may start a marker on the line `start..end` of a
/// comment: past leading blanks and the opener, then blanks. The first line
/// takes `//` with any further `/` or one `!`, or `/*` with one optional
/// `*` or `!`; a text without an opener starts at its first non-blank. A
/// later line (of a block comment) takes at most one `*` that does not
/// start `*/`.
fn marker_position(comment: &str, start: usize, end: usize) -> usize {
    let bytes = comment.as_bytes();
    let mut at = skip_blanks(comment, start, end);
    let rest = &bytes[at..end];
    if start == 0 {
        if rest.starts_with(b"//") {
            at += 2;
            if bytes[at..end].first() == Some(&b'!') {
                at += 1;
            } else {
                while bytes[at..end].first() == Some(&b'/') {
                    at += 1;
                }
            }
        } else if rest.starts_with(b"/*") {
            at += 2;
            if matches!(bytes[at..end].first(), Some(b'*' | b'!')) {
                at += 1;
            }
        }
    } else if rest.first() == Some(&b'*') && rest.get(1) != Some(&b'/') {
        at += 1;
    }
    // Only ASCII bytes were passed, so `at` is a character boundary.
    skip_blanks(comment, at, end)
}

/// The first non-whitespace character from `from` before `to`, or `to`.
fn skip_blanks(text: &str, from: usize, to: usize) -> usize {
    text[from..to]
        .char_indices()
        .find(|(_, c)| !c.is_whitespace())
        .map_or(to, |(index, _)| from + index)
}

/// The relation keyword whose `@` is at `at`, with the offset just after it.
fn keyword_start(text: &str, at: usize) -> Option<(Relation, usize)> {
    if text.as_bytes().get(at) != Some(&b'@') {
        return None;
    }
    keyword_at(text, at + 1)
}

/// Where the ID starting at `from` ends: at whitespace, `@`, `[`, `*/` or `to`.
fn id_end(text: &str, from: usize, to: usize) -> usize {
    ends_at(text, from, to, true)
}

/// Where the token starting at `from` ends: at whitespace, `[`, `*/`, the
/// next `@keyword` or `to`.
fn token_end(text: &str, from: usize, to: usize) -> usize {
    ends_at(text, from, to, false)
}

/// The first whitespace, `[`, `*/` from `from`, and the first `@` when
/// `at_ends` (an ID), else the first `@` beginning a keyword (a token:
/// `X@@verifies Y` holds two markers), or `to`.
fn ends_at(text: &str, from: usize, to: usize, at_ends: bool) -> usize {
    let rest = &text[from..to];
    for (index, c) in rest.char_indices() {
        // `@` is one byte, so `from + index + 1` is a character boundary.
        let at_stops = c == '@' && (at_ends || keyword_at(text, from + index + 1).is_some());
        if c.is_whitespace() || at_stops || c == '[' {
            return from + index;
        }
        // `*` is one byte, so `index + 1` is a character boundary.
        if c == '*' && rest[index + 1..].starts_with('/') {
            return from + index;
        }
    }
    to
}

/// The level list after `ID[@rev]` (ending at `from`): `None` when no `[`
/// follows on the line after spaces/tabs; `Ok((levels, after_bracket))` when
/// a `]` closes it; `Err(stop)` when the line end, a `*/` or the next
/// `@keyword` (at `stop`) comes first.
fn level_list(text: &str, from: usize, line_end: usize) -> Option<Result<(Levels, usize), usize>> {
    let bytes = text.as_bytes();
    let mut open = from;
    while open < line_end && matches!(bytes[open], b' ' | b'\t') {
        open += 1;
    }
    if open >= line_end || bytes[open] != b'[' {
        return None;
    }
    let inner = open + 1;
    // Only ASCII bytes are compared, so every stop is a character boundary.
    let mut at = inner;
    while at < line_end {
        match bytes[at] {
            b']' => return Some(Ok((parse_levels(&text[inner..at]), at + 1))),
            b'*' if bytes.get(at + 1) == Some(&b'/') => return Some(Err(at)),
            b'@' if keyword_at(text, at + 1).is_some() => return Some(Err(at)),
            _ => at += 1,
        }
    }
    Some(Err(line_end))
}

/// The items between `[` and `]`; errors by priority `unknown`, `duplicate`,
/// `empty` (`unclosed` is decided by the caller).
fn parse_levels(inner: &str) -> Levels {
    let blank = |c: char| c == ' ' || c == '\t';
    if inner.trim_matches(blank).is_empty() {
        return Levels::Invalid(LevelError::Empty);
    }
    let mut seen = [false; Level::ALL.len()];
    let mut duplicate = false;
    let mut items = inner.split(',').peekable();
    let mut first = true;
    while let Some(item) = items.next() {
        let word = item.trim_matches(blank);
        // One trailing `,` after at least one item is tolerated.
        if word.is_empty() && !first && items.peek().is_none() {
            break;
        }
        let Some(level) = Level::parse(word) else {
            return Levels::Invalid(LevelError::Unknown);
        };
        let slot = &mut seen[level as usize];
        duplicate |= *slot;
        *slot = true;
        first = false;
    }
    if duplicate {
        return Levels::Invalid(LevelError::Duplicate);
    }
    Levels::Declared(
        Level::ALL
            .into_iter()
            .filter(|level| seen[*level as usize])
            .collect(),
    )
}

/// The relation keyword starting at `at`, with the offset just after it.
fn keyword_at(text: &str, at: usize) -> Option<(Relation, usize)> {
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

/// Latin: ASCII letters, digits, `-`, `_`, `.`, `:`, `/`, `#` (`ID#SECTION`;
/// `docs/canon/code-identity.md` "Marker grammar"); an empty ID is not a
/// script mix (it is counted apart by the callers).
fn is_latin_id(id: &str) -> bool {
    id.chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ':' | '/' | '#'))
}
