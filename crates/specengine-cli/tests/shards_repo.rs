//! docs/features/index-shards.md AC-12 and AC-13 on a scratch copy of this
//! repository's walked documents with the root config's index entry (the
//! root `specengine.toml` with its `[[generators]]` entry replaced by
//! [`SHIPPING`], the root config byte for byte: since 2026-10-06 the
//! archive shard of the spec's "Data" plus live shards beside it, three
//! since 2026-10-10, four since 2026-10-15 (`docs/index-canon-spec.md`
//! ahead of `docs/index-canon.md`), five since docs/features/roadmap-items.md
//! SW-4 (`docs/index-roadmap.md`, the plan items), and the roadmap view
//! `docs/generated/roadmap.md` last since docs/features/roadmap-view.md
//! SW-5, six live shards since docs/features/review-form.md
//! (`docs/index-canon-proposal.md`, the `proposal-*` queue canons, second),
//! seven since docs/features/hub-ops.md "Canon at ship"
//! (`docs/index-canon-hub.md`, the `hub*` hub canons, third), eight since
//! card-tasks (RM-0092: `docs/index-canon-card.md`, the `card*` card canons,
//! fourth), twelve since docs/features/work-references.md
//! (`docs/index-canon-work.md`, the `comments*` and `work-*` canons, sixth),
//! the spec's AC-12 and AC-13 holding for that config).
//! `spec export index` never runs in this repository; every run gets a
//! scratch `HOME`; `git status` is the same before and after.
//!
//! AC-12: export creates the root, `docs/index-archive.md`,
//! `docs/index-canon-spec.md`, `docs/index-canon.md`,
//! `docs/index-decisions.md`, `docs/index-crates.md` and
//! `docs/index-roadmap.md` as
//! `render_index_set` has them; the archive lists exactly the walked Tier 3
//! documents, each live shard exactly the live documents it is the first to
//! claim (`docs/canon/spec-*.md` before `docs/canon/*.md`), the root none
//! of either; all are this repository's committed files byte
//! for byte; all deleted → recreated byte-identical; a rerun → all
//! `unchanged`; `--stdout` deterministic; `spec check` on the copy clean, W
//! the library's = this repository's.
//!
//! AC-13: a live spec set to `shipped` → the root loses exactly its line
//! (byte for byte), the archive gains exactly one, the live shards
//! `unchanged`; a new shipped spec → the root and the live shards
//! `unchanged`, the archive gains one line.

#![cfg(unix)]

mod common;

#[allow(dead_code)]
#[path = "../../specengine-store/tests/parity_config/mod.rs"]
mod parity_config;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

use common::check::library;
use common::{Scratch, read, repository_root, snapshot, spec, write};
use parity_config::{
    EXPORT, GATE, INDEX, INDEX_LIVE_SHARDS, INDEX_OUTPUTS, claiming_shard, root_toml, shard_label,
    skipped_files,
};
use specengine_core::ProjectConfig;
use specengine_core::check::{
    CheckConfig, CheckInput, IndexOutput, Verdict, is_tier3_file, render_index_set, worst_w,
};
use specengine_store::{WorkingTree, check_input};

const SHARD: &str = "docs/index-archive.md";
const ARCHIVE_HEADING: &str = "## Archive \u{2014} Tier 3, by id only";
const POINTERS: &str = "\n## Shards\n\n- [docs/index-archive.md](index-archive.md) Archive \u{2014} Tier 3, by id only\n- [docs/index-canon-spec.md](index-canon-spec.md) `docs/canon/spec-*.md`\n- [docs/index-canon-proposal.md](index-canon-proposal.md) `docs/canon/proposal-*.md`\n- [docs/index-canon-hub.md](index-canon-hub.md) `docs/canon/hub*.md`\n- [docs/index-canon-card.md](index-canon-card.md) `docs/canon/card*.md`\n- [docs/index-canon-code.md](index-canon-code.md) `docs/canon/code-*.md`\n- [docs/index-canon-work.md](index-canon-work.md) `docs/canon/comments*.md`, `docs/canon/work-*.md`\n- [docs/index-canon.md](index-canon.md) `docs/canon/*.md`\n- [docs/index-guide.md](index-guide.md) `docs/guide/*.md`\n- [docs/index-decisions-0.md](index-decisions-0.md) `docs/decisions/ADR-000*.md`, `docs/decisions/ADR-001*.md`, `docs/decisions/ADR-002*.md`, `docs/decisions/ADR-003*.md`\n- [docs/index-decisions.md](index-decisions.md) `docs/decisions/*.md`\n- [docs/index-crates.md](index-crates.md) `crates/*/README.md`\n- [docs/index-roadmap.md](index-roadmap.md) `docs/roadmap/*.md`\n";

/// The root config's index entry, verbatim: the spec's shipping entry
/// (the archive shard) with the twelve live shards after it (the `code-*`
/// one since docs/features/collision-pass.md, the `comments*`, `work-*`
/// one after it since docs/features/work-references.md, the decisions in two since
/// auto-mode, the guide's `docs/index-guide.md` after the canon's since
/// docs/features/specengine-guide.md), the `spec-*`
/// canon's first (the first matching claim wins), the plan items' last;
/// since docs/features/roadmap-view.md SW-5, the roadmap view
/// `docs/generated/roadmap.md` in `writes` and `roadmap`.
const SHIPPING: &str = "\
[[generators]]
command = \"cargo run -q -p specengine-cli -- export index\"
writes  = [\"docs/index.md\", \"docs/index-archive.md\", \"docs/index-canon-spec.md\", \"docs/index-canon-proposal.md\", \"docs/index-canon-hub.md\", \"docs/index-canon-card.md\", \"docs/index-canon-code.md\", \"docs/index-canon-work.md\", \"docs/index-canon.md\",
           \"docs/index-guide.md\", \"docs/index-decisions-0.md\", \"docs/index-decisions.md\", \"docs/index-crates.md\", \"docs/index-roadmap.md\", \"docs/generated/roadmap.md\"]
index   = true
roadmap = \"docs/generated/roadmap.md\"
gate    = \"cargo run -q -p specengine-cli -- check\"
# Live shards hold Tier 2 canon (cited by path, found by scope; the `spec-*` command canons, the `proposal-*` queue canons, the `hub*` hub canons, the `card*` card canons, the `code-*` code-layer canons and the `comments*`, `work-*` talk and reference canons first, the first matching claim wins), SpecEngine's guide (`docs/guide/`, ADR-0085), decisions (read by id; ADR-0001 to ADR-0039 first, then the rest), crate READMEs (by path) and plan items: docs/README.md \"Generated\".
shards  = [{ path = \"docs/index-archive.md\", tier3 = true },
           { path = \"docs/index-canon-spec.md\", claims = [\"docs/canon/spec-*.md\"] },
           { path = \"docs/index-canon-proposal.md\", claims = [\"docs/canon/proposal-*.md\"] },
           { path = \"docs/index-canon-hub.md\", claims = [\"docs/canon/hub*.md\"] },
           { path = \"docs/index-canon-card.md\", claims = [\"docs/canon/card*.md\"] },
           { path = \"docs/index-canon-code.md\", claims = [\"docs/canon/code-*.md\"] },
           { path = \"docs/index-canon-work.md\", claims = [\"docs/canon/comments*.md\", \"docs/canon/work-*.md\"] },
           { path = \"docs/index-canon.md\", claims = [\"docs/canon/*.md\"] },
           { path = \"docs/index-guide.md\", claims = [\"docs/guide/*.md\"] },
           { path = \"docs/index-decisions-0.md\", claims = [\"docs/decisions/ADR-000*.md\", \"docs/decisions/ADR-001*.md\", \"docs/decisions/ADR-002*.md\", \"docs/decisions/ADR-003*.md\"] },
           { path = \"docs/index-decisions.md\", claims = [\"docs/decisions/*.md\"] },
           { path = \"docs/index-crates.md\", claims = [\"crates/*/README.md\"] },
           { path = \"docs/index-roadmap.md\", claims = [\"docs/roadmap/*.md\"] }]
";

/// The export's report of the index set, one `<verb> <path>: <n> bytes`
/// line per output in config order.
fn export_lines(lines: &[(&str, &str, usize)]) -> String {
    lines
        .iter()
        .map(|(verb, path, bytes)| format!("{verb} {path}: {bytes} bytes\n"))
        .collect()
}

/// `toml` with its `[[generators]]` tables replaced by `block`.
fn with_generators(toml: &str, block: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for line in toml.lines() {
        if line.starts_with('[') {
            inside = line.trim() == "[[generators]]" || line.trim() == "[[generators.shards]]";
        }
        if !inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    format!("{}\n\n{block}", out.trim_end())
}

fn git_status(root: &Path) -> String {
    let output = Command::new("git")
        .current_dir(root)
        .args([
            "--no-optional-locks",
            "status",
            "--porcelain",
            "--untracked-files=all",
            "--",
            ".",
            ":(exclude).claude",
        ])
        .output()
        .expect("git runs");
    assert!(output.status.success(), "git status");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// The walk of `root` under `toml`, and the render set.
fn walk(root: &Path, toml: &str) -> (CheckInput, Vec<IndexOutput>, u64) {
    let project = ProjectConfig::from_toml(toml).expect("the config");
    let check =
        CheckConfig::from_toml(toml).unwrap_or_else(|e| panic!("{}", e.at("specengine.toml")));
    let generator = check.index_generator().expect("the index entry");
    let tree = WorkingTree::new(root, &project.paths).expect("the working tree");
    let input = check_input(&tree, &project.scheme);
    assert!(input.problems.is_empty(), "{:?}", input.problems);
    let outputs = render_index_set(&input, INDEX, generator);
    let w = worst_w(&input, &project.paths, Some(generator));
    (input, outputs, w)
}

/// `link` from `docs/`, root-relative.
fn resolve(link: &str) -> String {
    let mut parts: Vec<&str> = vec!["docs"];
    for part in link.split('/') {
        match part {
            ".." => assert!(parts.pop().is_some(), "{link}"),
            "." | "" => {}
            part => parts.push(part),
        }
    }
    parts.join("/")
}

/// `(heading, target, line)` of every entry line, pointers aside (every
/// output of this repository sits in `docs/`).
fn entries(text: &str) -> Vec<(String, String, String)> {
    let mut heading = String::new();
    let mut out = Vec::new();
    for line in text.lines() {
        if line.starts_with("## ") {
            heading = line.to_owned();
        } else if let Some(rest) = line.strip_prefix("- [") {
            if heading == "## Shards" {
                continue;
            }
            let (_, rest) = rest.split_once("](").expect("`](`");
            let link = rest.split_once(')').expect("`)`").0;
            out.push((heading.clone(), resolve(link), line.to_owned()));
        }
    }
    out
}

/// The lines of `after` not in `before` (as multisets), and the reverse.
fn line_diff(before: &str, after: &str) -> (Vec<String>, Vec<String>) {
    let mut gone: Vec<String> = before.lines().map(str::to_owned).collect();
    let mut added = Vec::new();
    for line in after.lines() {
        if let Some(at) = gone.iter().position(|old| old == line) {
            gone.remove(at);
        } else {
            added.push(line.to_owned());
        }
    }
    (added, gone)
}

/// The repository's walked documents copied to `copy` (the outputs aside),
/// the shipping config written there.
fn shipping_copy(scratch: &Scratch) -> (std::path::PathBuf, String) {
    let repository = repository_root();
    let repo_toml = root_toml();
    let project = ProjectConfig::from_toml(&repo_toml).expect("the root config");
    let tree = WorkingTree::new(&repository, &project.paths).expect("the working tree");
    let input = check_input(&tree, &project.scheme);
    let copy = scratch.dir("copy");
    for file in &input.files {
        if !INDEX_OUTPUTS.contains(&file.path.as_str()) {
            write(
                &copy,
                &file.path,
                fs::read(repository.join(&file.path)).unwrap(),
            );
        }
    }
    // The skill bodies the config's `exclude` keeps out, so the `plugin`
    // root exists on the copy (docs/features/plugin-skills.md AC-12).
    for path in &skipped_files(&repository) {
        write(&copy, path, fs::read(repository.join(path)).unwrap());
    }
    let toml = with_generators(&repo_toml, SHIPPING);
    // Both criteria run on the root config: a shard dropped from it or
    // added to it fails here, not only in AC-12.
    assert!(
        toml == repo_toml,
        "the root config is not the shipping config:\n{repo_toml}"
    );
    write(&copy, "specengine.toml", &toml);
    // The roadmap view's directory, which export never creates (it holds
    // no other document).
    fs::create_dir_all(copy.join(parity_config::VIEW).parent().unwrap()).unwrap();
    (copy, toml)
}

/// AC-12.
#[test]
fn the_shipping_config_writes_the_root_and_the_archive_shard() {
    let repository = repository_root();
    let before = git_status(&repository);
    let repo_toml = root_toml();
    let scratch = Scratch::new("shards-repo");
    let home = scratch.home("h");
    let (copy, toml) = shipping_copy(&scratch);
    // The shipping entry is the root config's (step 2 of "Roles and order";
    // the live shards since 2026-10-06).
    assert!(
        toml == repo_toml,
        "the root config is not the shipping config:\n{repo_toml}"
    );
    for output in INDEX_OUTPUTS {
        assert!(!copy.join(output).exists(), "{output} on the copy");
    }

    let run = spec(&home, &copy, &["export", "index"]);
    run.code(0);
    assert_eq!(run.stderr, "");
    let (input, outputs, w) = walk(&copy, &toml);
    assert_eq!(
        outputs.iter().map(|o| o.path.as_str()).collect::<Vec<_>>(),
        INDEX_OUTPUTS
    );
    let wrote: Vec<(&str, &str, usize)> = outputs
        .iter()
        .map(|o| ("wrote", o.path.as_str(), o.bytes.len()))
        .collect();
    assert_eq!(run.stdout, export_lines(&wrote));
    let written: Vec<Vec<u8>> = INDEX_OUTPUTS.iter().map(|path| read(&copy, path)).collect();
    for (output, bytes) in outputs.iter().zip(&written) {
        assert!(
            *bytes == output.bytes.as_bytes(),
            "{} is the render",
            output.path
        );
    }
    let root = outputs[0].bytes.as_str();
    let shard = outputs[1].bytes.as_str();

    // The shard: its header, back link, one Archive section of exactly the
    // walked Tier 3 documents; the root: none of them, the pointer last.
    assert!(
        shard.starts_with(&format!(
            "---\nclass: generated\ngenerator: {EXPORT}\nsource: front-matter of the repository's documents\n---\n\n# Documentation index: Archive \u{2014} Tier 3, by id only\n\n<!-- Built by `{EXPORT}`. Manual edits are overwritten on rebuild, and `{GATE}` rejects them. -->\n\nA shard of [docs/index.md](index.md), the index's one entry point.\n\n{ARCHIVE_HEADING}\n\n- ["
        )),
        "{shard}"
    );
    assert_eq!(shard.matches("\n## ").count(), 1, "one section: {shard}");
    let tier3: BTreeSet<String> = input
        .files
        .iter()
        .filter(|f| f.parsed.as_ref().is_some_and(is_tier3_file))
        .map(|f| f.path.clone())
        .collect();
    assert!(tier3.len() > 10, "{tier3:?}");
    let in_shard: BTreeSet<String> = entries(shard).into_iter().map(|(_, t, _)| t).collect();
    assert_eq!(
        in_shard, tier3,
        "the shard lists exactly the Tier 3 documents"
    );
    assert_eq!(entries(shard).len(), tier3.len(), "each once");
    let in_root = entries(root);
    assert!(
        in_root
            .iter()
            .all(|(heading, target, _)| heading != ARCHIVE_HEADING && !tier3.contains(target)),
        "a Tier 3 line in the root"
    );
    assert!(root.ends_with(POINTERS), "{root}");
    let listed: BTreeSet<String> = in_root.iter().map(|(_, t, _)| t.clone()).collect();
    assert_eq!(listed.len(), in_root.len(), "each once in the root");
    assert!(listed.is_disjoint(&in_shard));

    // Each live shard: its header with its claim, one section, exactly the
    // walked live documents it is the first to claim (none Tier 3, none in
    // the root or another output; a `spec-*` canon in the first canon shard
    // only).
    let mut seen = listed.union(&in_shard).cloned().collect::<BTreeSet<_>>();
    for (output, (path, claims)) in outputs[2..].iter().zip(INDEX_LIVE_SHARDS) {
        assert_eq!(output.path, path);
        let claim = shard_label(claims);
        let text = output.bytes.as_str();
        assert!(
            text.starts_with(&format!(
                "---\nclass: generated\ngenerator: {EXPORT}\nsource: front-matter of the repository's documents\n---\n\n# Documentation index: {claim}\n\n<!-- Built by `{EXPORT}`. Manual edits are overwritten on rebuild, and `{GATE}` rejects them. -->\n\nA shard of [docs/index.md](index.md), the index's one entry point.\n\n## "
            )),
            "{path}: {text}"
        );
        assert_eq!(text.matches("\n## ").count(), 1, "{path}: one section");
        let claimed_live: BTreeSet<String> = input
            .files
            .iter()
            .filter(|f| claiming_shard(&f.path) == Some(path))
            .filter(|f| !f.parsed.as_ref().is_some_and(is_tier3_file))
            .map(|f| f.path.clone())
            .collect();
        // The `card*` shard holds the eleven card canons (card-tasks,
        // RM-0092; card-questions, RM-0097; card-progress, RM-0098;
        // card-split, RM-0100, written with ADR-0078 at spec time;
        // card-mandate, RM-0104, written with ADR-0079 at spec time;
        // card-context, RM-0108, written at ship; card-upstream, RM-0105,
        // written at ship; card-counts, RM-0086, written at ship as
        // docs/canon/card-counts.md; card-practices, RM-0128, written at
        // ship); every other more than five.
        if claims == ["docs/canon/card*.md"] {
            assert_eq!(
                claimed_live,
                [
                    "docs/canon/card-context.md",
                    "docs/canon/card-counts.md",
                    "docs/canon/card-flows.md",
                    "docs/canon/card-mandate.md",
                    "docs/canon/card-practices.md",
                    "docs/canon/card-progress.md",
                    "docs/canon/card-questions.md",
                    "docs/canon/card-split.md",
                    "docs/canon/card-tasks.md",
                    "docs/canon/card-upstream.md",
                    "docs/canon/cards.md"
                ]
                .into_iter()
                .map(str::to_owned)
                .collect::<BTreeSet<_>>(),
                "{claim}"
            );
        } else if claims == ["docs/canon/comments*.md", "docs/canon/work-*.md"] {
            // The talk and reference canons (docs/features/work-references.md
            // "Pins that move"): comments' two pages and the references' two
            // (its surfaces split off under the Tier 2 cap, as comments' were);
            // the promotion's page since docs/features/reference-promotion.md,
            // and its surfaces split off at that ship (0.52.0).
            assert_eq!(
                claimed_live,
                [
                    "docs/canon/comments-surfaces.md",
                    "docs/canon/comments.md",
                    "docs/canon/work-references-promotion-surfaces.md",
                    "docs/canon/work-references-promotion.md",
                    "docs/canon/work-references-surfaces.md",
                    "docs/canon/work-references.md"
                ]
                .into_iter()
                .map(str::to_owned)
                .collect::<BTreeSet<_>>(),
                "{claim}"
            );
        } else {
            assert!(claimed_live.len() > 5, "{claim}: {claimed_live:?}");
        }
        let in_live: Vec<String> = entries(text).into_iter().map(|(_, t, _)| t).collect();
        assert_eq!(
            in_live.iter().cloned().collect::<BTreeSet<_>>(),
            claimed_live,
            "{path} lists exactly the live documents {claim} is the first to claim"
        );
        assert_eq!(in_live.len(), claimed_live.len(), "{path}: each once");
        for target in in_live {
            assert!(seen.insert(target.clone()), "{target} in two outputs");
        }
    }

    // Against this repository: the committed files themselves.
    for output in &outputs {
        let committed = fs::read_to_string(repository.join(&output.path))
            .unwrap_or_else(|e| panic!("the committed {}: {e}", output.path));
        assert!(
            output.bytes == committed,
            "the committed {} is the render",
            output.path
        );
    }

    // W: the library's with the entry, the same as this repository's.
    let w_here = {
        let project = ProjectConfig::from_toml(&repo_toml).unwrap();
        let tree = WorkingTree::new(&repository, &project.paths).unwrap();
        let input = check_input(&tree, &project.scheme);
        let check = CheckConfig::from_toml(&repo_toml).unwrap();
        worst_w(&input, &project.paths, check.index_generator())
    };
    assert_eq!(w, w_here, "W of the copy is this repository's");
    let report = library(&copy);
    assert_eq!(report.verdict, Verdict::Clean, "{:#?}", report.lines(true));
    assert_eq!(report.counts.worst_w_bytes, w);
    let run = spec(&home, &copy, &["check"]);
    run.code(0);
    assert!(
        run.stdout
            .ends_with(&format!(", worst W {w} B \u{2014} clean\n")),
        "{}",
        run.stdout
    );

    // A rerun: all unchanged.
    let run = spec(&home, &copy, &["export", "index"]);
    run.code(0);
    let unchanged: Vec<(&str, &str, usize)> = outputs
        .iter()
        .map(|o| ("unchanged", o.path.as_str(), o.bytes.len()))
        .collect();
    assert_eq!(run.stdout, export_lines(&unchanged));
    // `--stdout`, twice: the same bytes, every output.
    let first = spec(&home, &copy, &["export", "index", "--stdout"]);
    first.code(0);
    let second = spec(&home, &copy, &["export", "index", "--stdout"]);
    assert_eq!(first.stdout, second.stdout);
    assert_eq!(
        first.stdout,
        outputs
            .iter()
            .map(|o| format!("==> {} <==\n{}", o.path, o.bytes))
            .collect::<String>()
    );

    // All deleted: recreated byte for byte.
    for output in INDEX_OUTPUTS {
        fs::remove_file(copy.join(output)).unwrap();
    }
    let run = spec(&home, &copy, &["export", "index"]);
    run.code(0);
    assert_eq!(run.stdout, export_lines(&wrote));
    for (output, bytes) in INDEX_OUTPUTS.iter().zip(&written) {
        assert!(read(&copy, output) == *bytes, "{output} recreated");
    }

    assert!(snapshot(&home).is_empty(), "something under HOME");
    assert_eq!(
        git_status(&repository),
        before,
        "the repository was written"
    );
}

/// Replaces the front-matter's `status:` line of `path`.
fn set_status(root: &Path, path: &str, status: &str) {
    let text = fs::read_to_string(root.join(path)).unwrap();
    let mut out = String::new();
    let mut fences = 0;
    let mut found = 0;
    for line in text.split_inclusive('\n') {
        if line.trim_end() == "---" {
            fences += 1;
        }
        if fences == 1 && line.starts_with("status:") {
            out.push_str(&format!("status: {status}\n"));
            found += 1;
        } else {
            out.push_str(line);
        }
    }
    assert_eq!(found, 1, "{path}: one status line");
    fs::write(root.join(path), out).unwrap();
}

/// AC-13.
#[test]
fn shipping_a_spec_costs_the_root_nothing() {
    let repository = repository_root();
    let before = git_status(&repository);
    let scratch = Scratch::new("shards-ship");
    let home = scratch.home("h");
    let (copy, toml) = shipping_copy(&scratch);
    spec(&home, &copy, &["export", "index"]).code(0);
    let root_before = String::from_utf8(read(&copy, INDEX)).unwrap();
    let shard_before = String::from_utf8(read(&copy, SHARD)).unwrap();
    let live_before: Vec<Vec<u8>> = INDEX_OUTPUTS[2..]
        .iter()
        .map(|path| read(&copy, path))
        .collect();
    // `<verb> <path>: <n> bytes` for every live shard and the roadmap
    // view (no seed below is a plan item), unchanged.
    let live_unchanged = || -> String {
        INDEX_OUTPUTS[2..]
            .iter()
            .zip(&live_before)
            .map(|(path, bytes)| format!("unchanged {path}: {} bytes\n", bytes.len()))
            .collect()
    };

    // The first live spec, in path order, set to `shipped`.
    let (input, _, _) = walk(&copy, &toml);
    let live_spec = input
        .files
        .iter()
        .filter(|f| {
            let class = f
                .parsed
                .as_ref()
                .and_then(|p| p.document())
                .and_then(|d| d.fields.as_ref())
                .and_then(|fields| fields.class.as_deref());
            class == Some("spec") && !f.parsed.as_ref().is_some_and(is_tier3_file)
        })
        .map(|f| f.path.clone())
        .min()
        .expect("a live spec");
    let line = entries(&root_before)
        .into_iter()
        .find(|(_, target, _)| *target == live_spec)
        .map(|(_, _, line)| line)
        .unwrap_or_else(|| panic!("{live_spec} in the root"));
    set_status(&copy, &live_spec, "shipped");
    let run = spec(&home, &copy, &["export", "index"]);
    run.code(0);
    let root_after = String::from_utf8(read(&copy, INDEX)).unwrap();
    let shard_after = String::from_utf8(read(&copy, SHARD)).unwrap();
    assert_eq!(
        run.stdout,
        format!(
            "wrote {INDEX}: {} bytes\nwrote {SHARD}: {} bytes\n{}",
            root_after.len(),
            shard_after.len(),
            live_unchanged()
        )
    );
    assert!(
        root_after == root_before.replacen(&format!("{line}\n"), "", 1),
        "the root loses exactly the line of {live_spec}:\n{}",
        {
            let (added, gone) = line_diff(&root_before, &root_after);
            format!("added {added:?}\ngone {gone:?}")
        }
    );
    assert_eq!(root_before.len() - root_after.len(), line.len() + 1);
    let (added, gone) = line_diff(&shard_before, &shard_after);
    assert!(gone.is_empty(), "{gone:?}");
    assert_eq!(added.len(), 1, "{added:?}");
    assert!(
        added[0].starts_with("- [")
            && added[0].ends_with(") shipped")
            && resolve(
                added[0]
                    .split_once("](")
                    .unwrap()
                    .1
                    .split_once(')')
                    .unwrap()
                    .0
            ) == live_spec,
        "{added:?}"
    );

    // A new shipped spec: the root unchanged, the shard one line more.
    write(
        &copy,
        "docs/features/zz-new-shipped.md",
        "---\nclass: spec\nstatus: shipped\nscope: [docs]\n---\n\n# A new shipped spec\n",
    );
    let run = spec(&home, &copy, &["export", "index"]);
    run.code(0);
    let shard_new = String::from_utf8(read(&copy, SHARD)).unwrap();
    assert_eq!(
        run.stdout,
        format!(
            "unchanged {INDEX}: {} bytes\nwrote {SHARD}: {} bytes\n{}",
            root_after.len(),
            shard_new.len(),
            live_unchanged()
        )
    );
    assert!(read(&copy, INDEX) == root_after.as_bytes());
    for (path, bytes) in INDEX_OUTPUTS[2..].iter().zip(&live_before) {
        assert!(read(&copy, path) == *bytes, "{path} rewritten");
    }
    let (added, gone) = line_diff(&shard_after, &shard_new);
    assert!(gone.is_empty(), "{gone:?}");
    assert_eq!(
        added,
        ["- [docs/features/zz-new-shipped.md](features/zz-new-shipped.md) shipped"]
    );

    assert!(snapshot(&home).is_empty(), "something under HOME");
    assert_eq!(
        git_status(&repository),
        before,
        "the repository was written"
    );
}
