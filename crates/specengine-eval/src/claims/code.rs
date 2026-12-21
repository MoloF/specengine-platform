//! The code side of `claims`'s own recomputation, independent of the
//! code it measures (`task-claims`' `code_delta` and `delta_claims`,
//! `bundle-claims`' `claims_of`): a file's items and their direct markers
//! as `spec symbols --file` reads them from the code index, items compared
//! across two worktrees by their text without comments and whitespace (a
//! comment, a marker or formatting changes no item; a RON file is one item,
//! any byte), and an item's place found by line ranges.

use std::collections::{BTreeMap, BTreeSet};

use specengine_cli::SymbolTarget;

/// What a target is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetKind {
    /// A Rust item: its lines are its own.
    Item,
    /// The file's module: holds file-level markers, encloses nothing here.
    Module,
    /// A RON value path.
    Ron,
}

/// One marker on a target.
#[derive(Debug, Clone)]
pub struct Mark {
    pub relation: String,
    /// The ID as written.
    pub id: String,
    pub line: usize,
}

/// One target of a file, as `spec symbols --file` lists it.
#[derive(Debug, Clone)]
pub struct Target {
    pub kind: TargetKind,
    pub qpath: String,
    pub item_kind: Option<String>,
    pub start: usize,
    pub end: usize,
    /// The mentions bound to the target itself.
    pub mentions: usize,
    pub marks: Vec<Mark>,
}

impl Target {
    /// From the CLI's target; `None` for a target kind this build does not
    /// know.
    pub fn from_symbol(symbol: &SymbolTarget) -> Option<Self> {
        let kind = match symbol.target {
            "item" => TargetKind::Item,
            "module" => TargetKind::Module,
            "ron" => TargetKind::Ron,
            _ => return None,
        };
        let start = symbol.start_line.unwrap_or(1);
        let end = symbol.end_line.unwrap_or(start).max(start);
        Some(Self {
            kind,
            qpath: symbol.qpath.clone(),
            item_kind: symbol.item_kind.clone(),
            start,
            end,
            mentions: symbol.mentions.unwrap_or(0),
            marks: symbol
                .bindings
                .iter()
                .map(|binding| Mark {
                    relation: binding.relation.to_owned(),
                    id: binding.id.clone(),
                    line: binding.line,
                })
                .collect(),
        })
    }

    /// Its key across the two sides: qpath and item kind.
    fn key(&self) -> (&str, Option<&str>) {
        (&self.qpath, self.item_kind.as_deref())
    }

    /// Its lines hold `other`'s (equal ranges too).
    fn holds(&self, other: &Self) -> bool {
        self.start <= other.start && other.end <= self.end
    }
}

/// A RON value path's field path: the part after the file's `.ron#`, or
/// the whole text (a map key may hold `#`, so the first `.ron#` parts).
fn field_path(qpath: &str) -> &str {
    const FILE_END: &str = ".ron#";
    qpath
        .find(FILE_END)
        .map_or(qpath, |at| &qpath[at + FILE_END.len()..])
}

/// `inner` is `outer` or a value within it by whole segments (`.`, `[`,
/// `{`); never the root value.
fn ron_within(inner: &str, outer: &str) -> bool {
    if outer == "root" || inner == "root" {
        return false;
    }
    inner == outer
        || inner
            .strip_prefix(outer)
            .is_some_and(|rest| rest.starts_with(['.', '[', '{']))
}

/// A file's targets on one side.
#[derive(Debug, Clone, Default)]
pub struct Listing {
    pub targets: Vec<Target>,
}

impl Listing {
    /// The Rust items whose key is `qpath` (with any item kind).
    fn items_named<'a>(&'a self, qpath: &'a str) -> impl Iterator<Item = &'a Target> + 'a {
        self.targets
            .iter()
            .filter(move |target| target.kind == TargetKind::Item && target.qpath == qpath)
    }

    /// The target a `spec verify` row's key names: an item (an inline
    /// module too) by qpath, else the file's module of that qpath; a RON
    /// value by its field path.
    pub fn find(&self, kind: &str, symbol: &str) -> Option<&Target> {
        match kind {
            "item" | "module" => self
                .targets
                .iter()
                .find(|target| target.kind == TargetKind::Item && target.qpath == symbol)
                .or_else(|| {
                    self.targets
                        .iter()
                        .find(|target| target.kind == TargetKind::Module && target.qpath == symbol)
                }),
            "ron" => {
                let path = field_path(symbol);
                self.targets.iter().find(|target| {
                    target.kind == TargetKind::Ron && field_path(&target.qpath) == path
                })
            }
            _ => None,
        }
    }

    /// `target` (of this listing) is on a bound item of `bound` (qpaths, or
    /// RON `file#path`s): the item, an item enclosing it or one within it,
    /// by lines; a RON path by segments.
    pub fn same_item(&self, target: &Target, bound: &BTreeSet<String>) -> bool {
        match target.kind {
            TargetKind::Module => false,
            TargetKind::Item => bound.iter().any(|qpath| {
                self.items_named(qpath)
                    .any(|item| item.holds(target) || target.holds(item))
            }),
            TargetKind::Ron => {
                let path = field_path(&target.qpath);
                bound.iter().any(|written| {
                    let other = field_path(written);
                    ron_within(path, other) || ron_within(other, path)
                })
            }
        }
    }
}

/// A RON file's targets from `spec verify`'s rows in it (kept from before
/// `spec symbols --file` listed RON values; redundant now, harmless): one
/// per anchored value, its rows' markers on it (each row's ID its
/// canonical one); the rows bound to no value on the file's module.
pub fn ron_listing<'r>(
    file: &str,
    rows: impl Iterator<Item = (&'r str, &'r str, Option<&'r str>, Option<&'r str>, usize)>,
) -> Listing {
    let mut targets: BTreeMap<(bool, String), Target> = BTreeMap::new();
    for (node, relation, kind, symbol, line) in rows {
        let (key, kind) = match (kind, symbol) {
            (Some("ron"), Some(symbol)) => ((true, symbol.to_owned()), TargetKind::Ron),
            _ => ((false, file.to_owned()), TargetKind::Module),
        };
        targets
            .entry(key.clone())
            .or_insert_with(|| Target {
                kind,
                qpath: key.1,
                item_kind: None,
                start: line,
                end: line,
                mentions: 0,
                marks: Vec::new(),
            })
            .marks
            .push(Mark {
                relation: relation.to_owned(),
                id: node.to_owned(),
                line,
            });
    }
    Listing {
        targets: targets.into_values().collect(),
    }
}

/// How a file differs between the two sides, by item.
#[derive(Debug, Clone, Default)]
pub struct FileDelta {
    /// The base side's targets; `None` when the file is absent there or the
    /// code walk does not read it.
    pub old: Option<Listing>,
    pub new: Option<Listing>,
    /// Indexes into `old`'s targets: the items removed or changed.
    pub old_delta: Vec<usize>,
    /// Indexes into `new`'s targets: the items added or changed.
    pub new_delta: Vec<usize>,
    pub added: usize,
    pub removed: usize,
    pub changed: usize,
}

/// The items `old` and `new` (each with its file's text) differ by: a
/// Rust item on one side alone is removed or added; on both, changed when
/// its text without comments and whitespace differs. A RON file is one
/// item, changed by any byte.
pub fn file_delta(
    ron: bool,
    old: Option<(Listing, String)>,
    new: Option<(Listing, String)>,
) -> FileDelta {
    let mut delta = FileDelta::default();
    if ron {
        let differ = match (&old, &new) {
            (Some((_, a)), Some((_, b))) => a != b,
            _ => true,
        };
        if differ {
            if let Some((listing, _)) = &old {
                delta.old_delta = ron_values(listing);
            }
            if let Some((listing, _)) = &new {
                delta.new_delta = ron_values(listing);
            }
            match (&old, &new) {
                (Some(_), Some(_)) => delta.changed = 1,
                (Some(_), None) => delta.removed = 1,
                (None, Some(_)) => delta.added = 1,
                (None, None) => {}
            }
        }
        delta.old = old.map(|(listing, _)| listing);
        delta.new = new.map(|(listing, _)| listing);
        return delta;
    }
    let keyed =
        |side: &Option<(Listing, String)>| -> BTreeMap<(String, Option<String>), Vec<usize>> {
            let mut map: BTreeMap<(String, Option<String>), Vec<usize>> = BTreeMap::new();
            if let Some((listing, _)) = side {
                for (index, target) in listing.targets.iter().enumerate() {
                    if target.kind == TargetKind::Item {
                        let (qpath, kind) = target.key();
                        map.entry((qpath.to_owned(), kind.map(str::to_owned)))
                            .or_default()
                            .push(index);
                    }
                }
            }
            map
        };
    let (old_keys, new_keys) = (keyed(&old), keyed(&new));
    let lines = |side: &Option<(Listing, String)>| -> Vec<String> {
        side.as_ref()
            .map(|(_, text)| text.lines().map(str::to_owned).collect())
            .unwrap_or_default()
    };
    let (old_lines, new_lines) = (lines(&old), lines(&new));
    let keys: BTreeSet<&(String, Option<String>)> =
        old_keys.keys().chain(new_keys.keys()).collect();
    for key in keys {
        let olds = old_keys.get(key).map_or(&[][..], Vec::as_slice);
        let news = new_keys.get(key).map_or(&[][..], Vec::as_slice);
        // Twins of one key pair in order; the rest stand alone.
        for pair in 0..olds.len().max(news.len()) {
            match (olds.get(pair), news.get(pair)) {
                (Some(&o), Some(&n)) => {
                    let (Some((a, _)), Some((b, _))) = (&old, &new) else {
                        continue;
                    };
                    let before = stripped(&item_text(&old_lines, &a.targets[o]));
                    let after = stripped(&item_text(&new_lines, &b.targets[n]));
                    if before != after {
                        delta.old_delta.push(o);
                        delta.new_delta.push(n);
                        delta.changed += 1;
                    }
                }
                (Some(&o), None) => {
                    delta.old_delta.push(o);
                    delta.removed += 1;
                }
                (None, Some(&n)) => {
                    delta.new_delta.push(n);
                    delta.added += 1;
                }
                (None, None) => {}
            }
        }
    }
    delta.old_delta.sort_unstable();
    delta.new_delta.sort_unstable();
    delta.old = old.map(|(listing, _)| listing);
    delta.new = new.map(|(listing, _)| listing);
    delta
}

/// A RON listing's value paths: the file as one item.
fn ron_values(listing: &Listing) -> Vec<usize> {
    listing
        .targets
        .iter()
        .enumerate()
        .filter(|(_, target)| target.kind == TargetKind::Ron)
        .map(|(index, _)| index)
        .collect()
}

/// Where a marker sits relative to one side's delta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    /// On a delta item or an item enclosing one.
    OnItem,
    /// On the file's module or an item of no delta.
    FileLevel,
}

/// Each target of `listing` with its spot: none when the side has no delta
/// item (its markers are not read, as the delta reads only the files its
/// items lie in).
pub fn spots(listing: &Listing, delta: &[usize]) -> Vec<(usize, Spot)> {
    if delta.is_empty() {
        return Vec::new();
    }
    listing
        .targets
        .iter()
        .enumerate()
        .map(|(index, target)| {
            let on = match target.kind {
                TargetKind::Module => false,
                TargetKind::Ron => delta.contains(&index),
                TargetKind::Item => delta.iter().any(|&d| {
                    index == d
                        || listing
                            .targets
                            .get(d)
                            .is_some_and(|item| target.holds(item))
                }),
            };
            (index, if on { Spot::OnItem } else { Spot::FileLevel })
        })
        .collect()
}

/// The lines `start..=end` of a file's text.
fn item_text(lines: &[String], target: &Target) -> String {
    let from = target.start.saturating_sub(1).min(lines.len());
    let to = target.end.min(lines.len()).max(from);
    lines[from..to].join("\n")
}

/// Rust source without its comments and whitespace; string, byte-string,
/// raw-string and character literals kept whole (a lifetime is code).
pub fn stripped(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        let next = chars.get(at + 1).copied();
        if c == '/' && next == Some('/') {
            while at < chars.len() && chars[at] != '\n' {
                at += 1;
            }
        } else if c == '/' && next == Some('*') {
            let mut depth = 0usize;
            while at < chars.len() {
                if chars[at] == '/' && chars.get(at + 1) == Some(&'*') {
                    depth += 1;
                    at += 2;
                } else if chars[at] == '*' && chars.get(at + 1) == Some(&'/') {
                    depth = depth.saturating_sub(1);
                    at += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    at += 1;
                }
            }
        } else if let Some(end) = raw_string_end(&chars, at) {
            out.extend(&chars[at..end]);
            at = end;
        } else if c == '"' {
            let end = quoted_end(&chars, at, '"');
            out.extend(&chars[at..end]);
            at = end;
        } else if c == '\'' {
            match char_literal_end(&chars, at) {
                Some(end) => {
                    out.extend(&chars[at..end]);
                    at = end;
                }
                None => {
                    out.push(c);
                    at += 1;
                }
            }
        } else if c.is_whitespace() {
            at += 1;
        } else {
            out.push(c);
            at += 1;
        }
    }
    out
}

/// The end (exclusive) of a quoted literal opening at `at` with `quote`,
/// backslash escapes honoured; the text's end when unclosed.
fn quoted_end(chars: &[char], at: usize, quote: char) -> usize {
    let mut index = at + 1;
    while index < chars.len() {
        match chars[index] {
            '\\' => index += 2,
            c if c == quote => return index + 1,
            _ => index += 1,
        }
    }
    chars.len()
}

/// The end of a raw (byte or C) string literal `r#"…"#` opening at `at`:
/// `r`, `br` or `cr`, then hashes, then a quote; `None` when none opens.
fn raw_string_end(chars: &[char], at: usize) -> Option<usize> {
    if at > 0 && (chars[at - 1].is_alphanumeric() || chars[at - 1] == '_') {
        return None;
    }
    let mut index = at;
    if matches!(chars.get(index), Some('b' | 'c')) {
        index += 1;
    }
    if chars.get(index) != Some(&'r') {
        return None;
    }
    index += 1;
    let mut hashes = 0;
    while chars.get(index) == Some(&'#') {
        hashes += 1;
        index += 1;
    }
    if chars.get(index) != Some(&'"') {
        return None;
    }
    index += 1;
    while index < chars.len() {
        if chars[index] == '"' && (1..=hashes).all(|k| chars.get(index + k) == Some(&'#')) {
            return Some(index + 1 + hashes);
        }
        index += 1;
    }
    Some(chars.len())
}

/// The end of a character literal opening at `at` (`'a'`, `'\n'`,
/// `'\u{1F600}'`); `None` for a lifetime or a label.
fn char_literal_end(chars: &[char], at: usize) -> Option<usize> {
    match chars.get(at + 1)? {
        '\\' => {
            let mut index = at + 2;
            while index < chars.len() && index <= at + 12 {
                if chars[index] == '\'' && index > at + 2 {
                    return Some(index + 1);
                }
                index += 1;
            }
            None
        }
        '\'' => None,
        _ => (chars.get(at + 2) == Some(&'\'')).then_some(at + 3),
    }
}

#[cfg(test)]
mod tests {
    //! The item text comparison and the RON path rules the claims
    //! measurement reads code by (docs/features/claims-recall.md
    //! "Acceptance criteria": RT2 recomputes the changed items with them).
    //! Literals are kept whole, comments and whitespace are not, a lifetime
    //! or a label is code; a RON path is within another by whole segments.

    use super::{field_path, ron_within, stripped};

    #[test]
    fn stripped_drops_comments_and_whitespace_only() {
        let spaced =
            "pub fn f() -> u32 {\n    // a note\n    1 /* one /* nested */ two */ + 2\n}\n";
        let tight = "pub fn f()->u32{1+2}";
        assert_eq!(stripped(tight), "pubfnf()->u32{1+2}");
        assert_eq!(stripped(spaced), stripped(tight));
        assert_eq!(stripped("/// doc\n//! inner\nfn g() {}"), "fng(){}");
        assert_ne!(stripped(spaced), stripped("pub fn f() -> u32 { 1 + 3 }"));
    }

    #[test]
    fn stripped_keeps_every_literal_whole() {
        assert_eq!(stripped(r#"let a = "x // y";"#), r#"leta="x // y";"#);
        assert_eq!(
            stripped(r#"let a = "esc \" // still";"#),
            r#"leta="esc \" // still";"#
        );
        assert_eq!(
            stripped(r###"let a = r#"q "x" // y"#;"###),
            r###"leta=r#"q "x" // y"#;"###
        );
        assert_eq!(stripped(r#"let a = b"/* z */";"#), r#"leta=b"/* z */";"#);
        assert_eq!(
            stripped(r#"let a = "two  spaces";"#),
            r#"leta="two  spaces";"#
        );
        // A quote, an escaped quote, a slash and a space as characters.
        assert_eq!(
            stripped("let a = '\"'; // c\nlet b = 1;"),
            "leta='\"';letb=1;"
        );
        assert_eq!(
            stripped("let a = '\\''; // c\nlet b = 2;"),
            "leta='\\'';letb=2;"
        );
        assert_eq!(stripped("let a = '/'; let b = 3; // c"), "leta='/';letb=3;");
        assert_eq!(stripped("let a = ' ';"), "leta=' ';");
        assert_eq!(stripped("let a = '\\u{1F600}';"), "leta='\\u{1F600}';");
        // A change inside a literal is a change.
        assert_ne!(stripped(r#"let a = "x y";"#), stripped(r#"let a = "xy";"#));
    }

    #[test]
    fn stripped_reads_lifetimes_and_labels_as_code() {
        assert_eq!(
            stripped("fn f<'a>(x: &'a str) -> &'a str { 'outer: loop { break 'outer; } x }"),
            "fnf<'a>(x:&'astr)->&'astr{'outer:loop{break'outer;}x}"
        );
        assert_eq!(
            stripped("fn g<'a, 'b>() -> char { 'b' }"),
            "fng<'a,'b>()->char{'b'}"
        );
        assert_eq!(
            stripped("fn h<'a>(x: &'a u8) { /* 'a' */ }"),
            "fnh<'a>(x:&'au8){}"
        );
    }

    #[test]
    fn field_path_is_the_part_after_the_first_ron_anchor() {
        assert_eq!(field_path("data/items.ron#items[0].name"), "items[0].name");
        assert_eq!(
            field_path("data/items.ron#map{\"a.ron#b\"}"),
            "map{\"a.ron#b\"}"
        );
        assert_eq!(field_path("items[0].name"), "items[0].name");
    }

    #[test]
    fn ron_within_goes_by_whole_segments_never_the_root() {
        assert!(ron_within("items", "items"));
        assert!(ron_within("items[0]", "items"));
        assert!(ron_within("items[0].name", "items[0]"));
        assert!(ron_within("items{\"k\"}", "items"));
        assert!(ron_within("items.name", "items"));
        assert!(!ron_within("itemsx", "items"));
        assert!(!ron_within("items_more", "items"));
        assert!(!ron_within("items", "items[0]"));
        assert!(!ron_within("items[0]", "root"));
        assert!(!ron_within("root", "root"));
    }
}
