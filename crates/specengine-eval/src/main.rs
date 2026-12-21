//! `specengine-eval`: the permanent measurement harness (contract:
//! `crates/specengine-eval/README.md`).
//!
//! One subcommand per measurement over a corpus whose path enters at run time.
//! The corpus is read-only; stdout carries exactly one JSON envelope of
//! aggregates (never a file name, path or ID); stderr carries a human summary.
//! Exit 0 = measured (a timed-out measurement is the string `"timeout"` in
//! `result`), 2 = refused before anything was written, 1 = internal failure.

mod ast_hash;
mod bevy;
mod census;
mod check;
mod claims;
mod code_index;
mod constants;
mod harness;
mod import;
mod index;
mod layout;
mod parse;
#[cfg(all(feature = "ra", unix))]
mod ra;
mod ron;
mod scale;
mod w;
mod write_cost;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use clap::{Args, Parser, Subcommand};
use serde::Serialize;
use serde_json::Value;

use crate::harness::{Corpus, HarnessError, Outcome};

#[derive(Parser)]
#[command(
    name = "specengine-eval",
    version,
    about = "Measurement harness over pilot corpora: read-only, JSON aggregates on stdout"
)]
struct Cli {
    #[command(subcommand)]
    measurement: Measurement,
}

#[derive(Subcommand)]
enum Measurement {
    /// Stability of the normalized AST hash under rustfmt and comment stripping (05 §5.2).
    AstHash(CommonArgs),
    /// `.ron` marker extraction by the own lexer
    /// (`docs/canon/code-identity.md` "RON binding"; verdict `lexer`, 05 §9).
    Ron(CommonArgs),
    /// Dry-run census of a spec corpus by `specengine-import`; the convention
    /// comes from `--config` (default for `--label pilot-a` / `pilot-b`:
    /// `SPECENGINE_CENSUS_CONFIG_A` / `_B` when set, else `census.toml` at
    /// the corpus root) (08 §4.3).
    Census(CommonArgs),
    /// The import engine of `specengine-import`, read-only: records by form,
    /// definitions and references, legacy prefixes, header maps, unclaimed
    /// ID-like text, link base and code citations (the "before" report).
    /// Config from `--config` as `census` (default for `--label pilot-a` /
    /// `pilot-b`: `SPECENGINE_CENSUS_CONFIG_A` / `_B` when set).
    Import(CommonArgs),
    /// Which free string constants of the census `[code] roots` carry a code
    /// of the corpus's records (`docs/features/constant-census.md`): each
    /// `const` and `static` item's value, matched whole against the
    /// import's IDs, aliases and hyphenless patterns. Read-only; config
    /// from `--config` as `census` (`SPECENGINE_CENSUS_CONFIG_A` / `_B` for
    /// `--label pilot-a` / `pilot-b` when set); no `[code] roots`: refused.
    Constants(CommonArgs),
    /// The spec parser of `specengine-core` over the census's documents:
    /// front-matter, `{#ID}` sections, references, token estimates. Files
    /// from `--config` as `census` (default for `--label pilot-a` / `pilot-b`:
    /// `SPECENGINE_CENSUS_CONFIG_A` / `_B` when set); IDs from `--scheme`.
    Parse(ParseArgs),
    /// The spec index of `specengine-store` over a scratch copy of the files
    /// the `[paths]` walk finds: full index, unchanged update, one-file
    /// update by walk and by path, and the stored counts. `[ids]` and
    /// `[paths]` from `--scheme`.
    Index(IndexArgs),
    /// The code index (`docs/canon/symbol-index.md` "AC-10 measurement")
    /// over a scratch copy of the `[code]` walk's files and manifests: the
    /// level and signature cost, a full, an unchanged and a one-file
    /// refresh, the stored twins, signatures and items, each Rust file's
    /// role under the layout against `cargo metadata`; with `[code]
    /// frameworks`, the role counts and their read. `[ids]`, `[paths]` and
    /// `[code]` from `--scheme`; under a pilot label
    /// `SPECENGINE_CODE_ROOTS_A` / `_B` give the roots,
    /// `SPECENGINE_CODE_FRAMEWORKS_A` / `_B` their frameworks.
    CodeIndex(IndexArgs),
    /// `spec check` (increment 1) over the `[paths]` walk, read-only:
    /// counts per code and severity, the verdict under `observe` and
    /// `enforce`; paths, IDs and messages only in
    /// `--out/check/<label>/findings.json`. Config from `--scheme`.
    Check(CheckArgs),
    /// The import layout (`docs/features/import-layout.md`): the import
    /// engine's model projected into the target layout under
    /// `--out/layout/<label>/tree/`, read back through `specengine-core`
    /// and compared by identity; the before check, the tree's check under
    /// `observe`, attributed, its source-caused errors as the tree's
    /// baseline, the check under `enforce` with it, and the tree's index.
    /// `--config` as `import` (with its `[layout]`), `--scheme` as `check`
    /// (the before scheme).
    Layout(LayoutArgs),
    /// Task W before and after (`docs/canon/w-measurement.md`): every task
    /// document of `--tasks` replayed twice over the same targets, the
    /// corpus's reading protocol on the untouched corpus and `spec bundle`
    /// (the CLI library) on the after-tree `layout` writes, under
    /// `--out/w/<label>/`; follow-up reads by `spec show`, every bundle
    /// recomputed once more in reverse order. `--config`, `--scheme` and
    /// `--today` as `layout`.
    W(WArgs),
    /// Today's read cost on a seeded synthetic corpus, per size
    /// (`docs/features/scale-eval.md`): each `--nodes` size generated into
    /// `--out/scale/<label>/n<N>/tree/`, indexed and checked, then `show`
    /// (with and without links), `search` and `bundle` timed warm through
    /// the CLI library as MCP calls them, each step of those reads replayed
    /// alone, and W_after over 20 targets. No corpus is read: no `--pilot`,
    /// `--config` or `--scheme`.
    Scale(ScaleArgs),
    /// A write's introduced findings over the walked rows against the whole
    /// disk check (`docs/features/write-cost.md`), on a scratch copy of the
    /// corpus's walked files: `--sample` documents by `--seed`, each edit
    /// of the catalogue; counts and total times on stdout, the cases that
    /// differ in `--out/write-cost/<label>/differ.json`. Config from
    /// `specengine.toml` at the corpus root.
    WriteCost(WriteCostArgs),
    /// How many of the rules the code claims reach an agent
    /// (`docs/features/claims-recall.md`): for each real task of `--tasks`
    /// (between its base and head worktrees of a scratch clone) and one
    /// synthetic task per anchored `implements` or `configures` binding
    /// at the head, at budgets 2000 and 10000, the claims before (the
    /// bundle's layers 1-10) and after (its claims, the affected nodes),
    /// per scope; `spec impact --task`'s outside list against a
    /// recomputation. `[ids]`, `[paths]` and `[code]` from `--scheme`;
    /// under a pilot label `SPECENGINE_CODE_ROOTS_A` / `_B` give the roots.
    Claims(ClaimsArgs),
    /// Syntactic Bevy registration detector; with `--dump`, compared against a
    /// `bevy_dev_tools::schedule_data` dump (`app_data.ron`) (05 §5.1).
    #[command(alias = "bevy")]
    BevyDetector(BevyArgs),
    /// rust-analyzer as a library (`ra_ap_*` 0.0.352), each load with and
    /// without the proc-macro server in a worker process of its own: cold
    /// load, peak RSS, warm re-analysis, share of items with a moniker
    /// (layer C, 05 §5.1). `--timeout` is the budget of each load.
    #[cfg(all(feature = "ra", unix))]
    Ra(RaArgs),
    /// One load of `ra`, started by `ra` itself.
    #[cfg(all(feature = "ra", unix))]
    #[command(hide = true)]
    RaWorker(ra::WorkerArgs),
}

/// `ra`: the shared arguments plus where cargo may write and which loads to run.
#[cfg(all(feature = "ra", unix))]
#[derive(Args, Clone)]
pub struct RaArgs {
    #[command(flatten)]
    pub common: CommonArgs,
    /// Target directory of every cargo invocation of the loads (build
    /// scripts, proc macros, `.rustc_info.json`); default
    /// `<out>/ra/<label>/target`. Refused (exit 2) under the corpus.
    #[arg(long, value_name = "DIR")]
    pub cargo_target_dir: Option<PathBuf>,
    /// Loads to measure: without the proc-macro server (no build scripts),
    /// with it (build scripts into the target directory), or both.
    #[arg(long, value_enum, default_value_t = ra::Modes::Both)]
    pub proc_macros: ra::Modes,
}

/// `parse`: the shared arguments plus the ID scheme.
#[derive(Args, Clone)]
pub struct ParseArgs {
    #[command(flatten)]
    pub common: CommonArgs,
    /// `specengine.toml` whose `[ids]` table is the ID scheme; read-only.
    /// Default: `SPECENGINE_SCHEME_A` / `_B` for `--label pilot-a` /
    /// `pilot-b` when set, else `specengine.toml` at the corpus root.
    /// Missing or invalid: refused (exit 2) with `file:line: message`.
    #[arg(long, value_name = "TOML")]
    pub scheme: Option<PathBuf>,
}

/// `index`: the shared arguments plus the scheme of the index.
#[derive(Args, Clone)]
pub struct IndexArgs {
    #[command(flatten)]
    pub common: CommonArgs,
    /// `specengine.toml` whose `[ids]` table is the ID scheme and whose
    /// `[paths]` table is the walk; read-only. Default: `SPECENGINE_SCHEME_A`
    /// / `_B` for `--label pilot-a` / `pilot-b` when set, else
    /// `specengine.toml` at the corpus root. Missing or invalid: refused
    /// (exit 2) with `file:line: message`.
    #[arg(long, value_name = "TOML")]
    pub scheme: Option<PathBuf>,
}

/// `check`: the shared arguments plus the config, the baseline and the date.
#[derive(Args, Clone)]
pub struct CheckArgs {
    #[command(flatten)]
    pub common: CommonArgs,
    /// `specengine.toml` giving `[ids]`, `[paths]`, `[budgets]`,
    /// `[classes]` and `[check]`; read-only. Default: `SPECENGINE_SCHEME_A` /
    /// `_B` for `--label pilot-a` / `pilot-b` when set, else
    /// `specengine.toml` at the corpus root. Missing or invalid: refused
    /// (exit 2) with `file:line: message`.
    #[arg(long, value_name = "TOML")]
    pub scheme: Option<PathBuf>,
    /// The debt baseline; default `.spec-debt.toml` at the corpus root when
    /// present. Missing or invalid when given: refused (exit 2).
    #[arg(long, value_name = "TOML")]
    pub baseline: Option<PathBuf>,
    /// Today as `YYYY-MM-DD` (debt expiry); default the UTC date.
    #[arg(long, value_name = "DATE")]
    pub today: Option<String>,
}

/// `layout`: the shared arguments plus the before scheme and the date.
#[derive(Args, Clone)]
pub struct LayoutArgs {
    #[command(flatten)]
    pub common: CommonArgs,
    /// The before scheme: `specengine.toml` of the corpus, loaded as `check`
    /// loads it; read-only. Default: `SPECENGINE_SCHEME_A` / `_B` for
    /// `--label pilot-a` / `pilot-b` when set, else `specengine.toml` at the
    /// corpus root. Missing or invalid: refused (exit 2) with
    /// `file:line: message`.
    #[arg(long, value_name = "TOML")]
    pub scheme: Option<PathBuf>,
    /// Today as `YYYY-MM-DD` (`[layout] debt_expires`, debt expiry);
    /// default the UTC date.
    #[arg(long, value_name = "DATE")]
    pub today: Option<String>,
}

/// `w`: `layout`'s arguments plus the tasks config and the budget.
#[derive(Args, Clone)]
pub struct WArgs {
    #[command(flatten)]
    pub layout: LayoutArgs,
    /// The tasks config (`docs/features/pilot-w.md` AC-01);
    /// read-only. Default: `SPECENGINE_TASKS_A` / `_B` for `--label
    /// pilot-a` / `pilot-b` when set, else `tasks.toml` at the corpus root.
    /// Missing or invalid: refused (exit 2) with `file:line: message`.
    #[arg(long, value_name = "TOML")]
    pub tasks: Option<PathBuf>,
    /// The budget of every bundle, estimated tokens, 1 to 4294967295;
    /// default 10000. Anything else: refused (exit 2).
    #[arg(long, value_name = "N")]
    pub budget: Option<u64>,
}

/// `write-cost`: the shared arguments plus the sample.
#[derive(Args, Clone)]
pub struct WriteCostArgs {
    #[command(flatten)]
    pub common: CommonArgs,
    /// Documents sampled.
    #[arg(long, value_name = "N", default_value_t = 60)]
    pub sample: usize,
    /// The sample's seed.
    #[arg(long, value_name = "S", default_value_t = 0)]
    pub seed: u64,
}

/// `claims`: the shared arguments plus the scheme, the tasks file and the
/// binary whose bundles are counted.
#[derive(Args, Clone)]
pub struct ClaimsArgs {
    #[command(flatten)]
    pub common: CommonArgs,
    /// `specengine.toml` giving `[project]`, `[ids]`, `[paths]` and
    /// `[code]`; read-only. Default: `SPECENGINE_SCHEME_A` / `_B` for
    /// `--label pilot-a` / `pilot-b` when set, else `specengine.toml` at
    /// the corpus root; `SPECENGINE_CODE_ROOTS_A` / `_B` (and
    /// `SPECENGINE_CODE_FRAMEWORKS_A` / `_B`) replace its `[code]`. Missing
    /// or invalid: refused (exit 2) with `file:line: message`.
    #[arg(long, value_name = "TOML")]
    pub scheme: Option<PathBuf>,
    /// The tasks file (`[[task]]`: `label`, `targets`, `affected`,
    /// `disciplines`, `base`, `head`), outside the repository. Default:
    /// `SPECENGINE_CLAIMS_TASKS_A` / `_B` for `--label pilot-a` / `pilot-b`
    /// when set; the fixture's `tasks.toml` without `--pilot`; none: no
    /// real task.
    /// Invalid, or a revision naming no commit: refused (exit 2) with
    /// `file:line: message`.
    #[arg(long, value_name = "TOML")]
    pub tasks: Option<PathBuf>,
    /// A `spec` binary whose `spec bundle --json` answers give before and
    /// after (another build's, say), read under a scratch `HOME` of its
    /// own, each call within `--timeout`; default the library of this
    /// build.
    /// `spec impact --task` is always this build's.
    #[arg(long, value_name = "FILE")]
    pub spec_bin: Option<PathBuf>,
}

/// `scale`: flags of its own (`docs/features/scale-eval.md`
/// "Acceptance criteria", SE-6): the corpus is generated, never read, so
/// there is no `--pilot`, `--config` or `--scheme`. Any flag out of its
/// range is refused (exit 2) before anything is written.
#[derive(Args, Clone)]
pub struct ScaleArgs {
    /// Scratch directory; the run writes only under `<out>/scale/<label>/`.
    /// Refused (exit 2) when it and this repository are nested either way,
    /// or when `<out>/scale` or `<out>/scale/<label>` is a symbolic link.
    #[arg(long, value_name = "DIR")]
    pub out: PathBuf,
    /// Label in the JSON envelope and the detail directory under
    /// `<out>/scale/`; default `synthetic`. Anything but one plain path
    /// component is refused (exit 2).
    #[arg(long, value_name = "LABEL")]
    pub label: Option<String>,
    /// The sizes in part nodes, comma-separated, strictly ascending, each
    /// 500 to 200000; default `1000,10000,100000`. Empty, unsorted or
    /// repeated: refused (exit 2).
    #[arg(long, value_name = "N[,N...]")]
    pub nodes: Option<String>,
    /// The generator's seed; one seed and one size give one tree.
    #[arg(long, value_name = "U64", default_value_t = 1)]
    pub seed: u64,
    /// The budget of every bundle, estimated tokens, 1 to 4294967295;
    /// default 10000. Anything else: refused (exit 2).
    #[arg(long, value_name = "N")]
    pub budget: Option<u64>,
    /// Wall-clock budget of the whole run, generation included, in
    /// seconds; on overrun `result` is the string "timeout" (exit 0) and
    /// the sizes already finished keep their `size.json`.
    #[arg(long, value_name = "SECONDS", default_value_t = 600)]
    pub timeout: u64,
    /// Write each size's tree and `size.json` only: no index, no check, no
    /// timing.
    #[arg(long)]
    pub corpus_only: bool,
}

/// `bevy-detector`: the shared arguments plus the optional schedule dump.
#[derive(Args, Clone)]
pub struct BevyArgs {
    #[command(flatten)]
    pub common: CommonArgs,
    /// `app_data.ron` written by `SerializeSchedulesPlugin` of an instrumented
    /// build; read-only. Unreadable or not a Bevy 0.19 dump: refused (exit 2).
    #[arg(long, value_name = "RON")]
    pub dump: Option<PathBuf>,
}

/// Arguments shared by every measurement: the CLI contract of the crate README.
#[derive(Args, Clone)]
pub struct CommonArgs {
    /// Corpus root, read-only. Without it: `SPECENGINE_PILOT_A` / `_B` when
    /// `--label` is `pilot-a` / `pilot-b`, otherwise the measurement's fixture.
    #[arg(long, value_name = "DIR")]
    pub pilot: Option<PathBuf>,
    /// Scratch directory for per-file detail; refused (exit 2) when it lies under the corpus.
    #[arg(long, value_name = "DIR")]
    pub out: PathBuf,
    /// Corpus label in the JSON envelope: `pilot-a`, `pilot-b` or `fixtures`.
    /// It names the detail directory under `--out`, so anything but one plain
    /// path component (empty, `.`, `..`, a separator, absolute) is refused (exit 2).
    #[arg(long, value_name = "LABEL")]
    pub label: Option<String>,
    /// Measurement-specific configuration (TOML): the corpus convention of
    /// `census`, `import`, `parse` and `constants` (default `census.toml` at the corpus
    /// root; all first take `SPECENGINE_CENSUS_CONFIG_A` / `_B` for `--label
    /// pilot-a` / `pilot-b` when set); `ast-hash`, `ron`, `bevy-detector` and `ra` take none;
    /// `index` and `check` refuse it (exit 2): their configuration is `--scheme`.
    #[arg(long, value_name = "TOML")]
    pub config: Option<PathBuf>,
    /// Wall-clock budget in seconds; on overrun `result` is the string "timeout" (exit 0).
    /// `ra`: the budget of each load; an overrun makes that load's unreported fields "timeout".
    #[arg(long, value_name = "SECONDS", default_value_t = 600)]
    pub timeout: u64,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.measurement {
        Measurement::AstHash(args) => {
            let timeout = Duration::from_secs(args.timeout);
            measure_with(
                "ast-hash",
                &args,
                ast_hash::FIXTURE,
                // The end of `--timeout`, taken before the run's own timer
                // starts, so never after it: the cargo calls end in time.
                move |_: &Path| Ok(Instant::now().checked_add(timeout)),
                ast_hash::run,
            )
        }
        Measurement::Ron(args) => measure("ron", &args, ron::FIXTURE, ron::run),
        Measurement::Census(args) => {
            let config = args.config.clone();
            let label = args.label.clone();
            measure_with(
                "census",
                &args,
                census::FIXTURE,
                move |root: &Path| census::load_config(config.as_deref(), root, label.as_deref()),
                census::run,
            )
        }
        Measurement::Import(args) => {
            let config = args.config.clone();
            let label = args.label.clone();
            measure_with(
                "import",
                &args,
                import::FIXTURE,
                move |root: &Path| census::load_config(config.as_deref(), root, label.as_deref()),
                import::run,
            )
        }
        Measurement::Constants(args) => {
            let config = args.config.clone();
            let label = args.label.clone();
            measure_with(
                constants::MEASUREMENT,
                &args,
                constants::FIXTURE,
                move |root: &Path| constants::prepare(root, config.as_deref(), label.as_deref()),
                constants::run,
            )
        }
        Measurement::Parse(args) => {
            let config = args.common.config.clone();
            let scheme = args.scheme.clone();
            let label = args.common.label.clone();
            measure_with(
                "parse",
                &args.common,
                parse::FIXTURE,
                move |root: &Path| {
                    parse::prepare(root, config.as_deref(), scheme.as_deref(), label.as_deref())
                },
                parse::run,
            )
        }
        Measurement::Index(args) => {
            if let Some(refused) = refuse_config("index", &args.common) {
                return refused;
            }
            let scheme = args.scheme.clone();
            let label = args.common.label.clone();
            measure_with(
                "index",
                &args.common,
                index::FIXTURE,
                move |root: &Path| index::prepare(root, scheme.as_deref(), label.as_deref()),
                index::run,
            )
        }
        Measurement::CodeIndex(args) => {
            if let Some(refused) = refuse_config(code_index::MEASUREMENT, &args.common) {
                return refused;
            }
            let scheme = args.scheme.clone();
            let label = args.common.label.clone();
            let timeout = Duration::from_secs(args.common.timeout);
            measure_with(
                code_index::MEASUREMENT,
                &args.common,
                code_index::FIXTURE,
                move |root: &Path| {
                    code_index::prepare(root, scheme.as_deref(), label.as_deref(), timeout)
                },
                code_index::run,
            )
        }
        Measurement::Check(args) => {
            if let Some(refused) = refuse_config("check", &args.common) {
                return refused;
            }
            let scheme = args.scheme.clone();
            let baseline = args.baseline.clone();
            let today = args.today.clone();
            let label = args.common.label.clone();
            measure_with(
                "check",
                &args.common,
                check::FIXTURE,
                move |root: &Path| {
                    check::prepare(
                        root,
                        scheme.as_deref(),
                        baseline.as_deref(),
                        today.as_deref(),
                        label.as_deref(),
                    )
                },
                check::run,
            )
        }
        Measurement::Layout(args) => {
            let config = args.common.config.clone();
            let scheme = args.scheme.clone();
            let today = args.today.clone();
            let label = args.common.label.clone();
            let out = args.common.out.clone();
            let run_label = harness::label_of(&args.common).to_owned();
            measure_with(
                "layout",
                &args.common,
                layout::FIXTURE,
                move |root: &Path| {
                    layout::check_out(root, &out, layout::MEASUREMENT, &run_label)?;
                    layout::prepare(
                        root,
                        config.as_deref(),
                        scheme.as_deref(),
                        today.as_deref(),
                        label.as_deref(),
                    )
                },
                layout::run,
            )
        }
        Measurement::W(args) => {
            let run_label = harness::label_of(&args.layout.common).to_owned();
            measure_with(
                w::MEASUREMENT,
                &args.layout.common,
                w::FIXTURE,
                |root: &Path| w::prepare(root, &args, &run_label),
                w::run,
            )
        }
        Measurement::WriteCost(args) => {
            if let Some(refused) = refuse_config(write_cost::MEASUREMENT, &args.common) {
                return refused;
            }
            let (sample, seed) = (args.sample, args.seed);
            measure_with(
                write_cost::MEASUREMENT,
                &args.common,
                write_cost::FIXTURE,
                move |root: &Path| write_cost::prepare(root, sample, seed),
                write_cost::run,
            )
        }
        Measurement::Claims(args) => {
            if let Some(refused) = refuse_config(claims::MEASUREMENT, &args.common) {
                return refused;
            }
            let run_label = harness::label_of(&args.common).to_owned();
            measure_with(
                claims::MEASUREMENT,
                &args.common,
                claims::FIXTURE,
                |root: &Path| claims::prepare(root, &args, &run_label),
                claims::run,
            )
        }
        Measurement::Scale(args) => match scale::prepare(&args) {
            Ok((label, setup)) => {
                run_measured(scale::MEASUREMENT, label, args.timeout, move || {
                    scale::run(setup)
                })
            }
            Err(HarnessError::Refused(message)) => {
                eprintln!("{}: refused: {message}", scale::MEASUREMENT);
                ExitCode::from(2)
            }
            Err(HarnessError::Internal(message)) => {
                eprintln!("{}: internal failure: {message}", scale::MEASUREMENT);
                ExitCode::from(1)
            }
        },
        Measurement::BevyDetector(args) => {
            let dump = args.dump.clone();
            measure_with(
                "bevy-detector",
                &args.common,
                bevy::FIXTURE,
                move |_: &Path| bevy::load_dump(dump.as_deref()),
                bevy::run,
            )
        }
        #[cfg(all(feature = "ra", unix))]
        Measurement::Ra(args) => {
            let target_dir = args.cargo_target_dir.clone();
            let modes = args.proc_macros;
            let per_load = args.common.timeout;
            // The harness budget covers every load; each load is bounded by
            // `--timeout` inside `ra::run`, which kills its processes.
            let mut outer = args.common.clone();
            outer.timeout = ra::outer_budget(per_load, modes);
            measure_with(
                "ra",
                &outer,
                ra::FIXTURE,
                move |root: &Path| ra::prepare(root, target_dir.as_deref(), per_load, modes),
                move |corpus, setup| ra::run(corpus, setup, modes, per_load),
            )
        }
        #[cfg(all(feature = "ra", unix))]
        Measurement::RaWorker(args) => ra::worker_main(args),
    }
}

/// `index` and `check` take their whole configuration from `--scheme`: a
/// `--config` is refused (exit 2) before anything is resolved or written,
/// never silently ignored.
fn refuse_config(name: &'static str, args: &CommonArgs) -> Option<ExitCode> {
    let config = args.config.as_ref()?;
    eprintln!(
        "{name}: refused: --config {} is not read by `{name}` (its configuration is --scheme); nothing written",
        config.display()
    );
    Some(ExitCode::from(2))
}

/// The one JSON object on stdout.
#[derive(Serialize)]
struct Envelope {
    measurement: &'static str,
    label: String,
    versions: Versions,
    wall_ms: u128,
    result: Value,
}

#[derive(Serialize)]
struct Versions {
    #[serde(rename = "tree-sitter")]
    tree_sitter: &'static str,
    #[serde(rename = "tree-sitter-rust")]
    tree_sitter_rust: &'static str,
    abi: usize,
}

/// Resolves the corpus, runs `run` under the budget and prints the envelope.
fn measure<R>(
    name: &'static str,
    args: &CommonArgs,
    fixture: &str,
    run: fn(&Corpus) -> Result<R, String>,
) -> ExitCode
where
    R: Serialize + Send + 'static,
{
    measure_with(
        name,
        args,
        fixture,
        |_| Ok(()),
        move |corpus, ()| run(corpus),
    )
}

/// [`measure`] with a `setup` over the corpus root that runs before anything
/// is written (a refusal on error, exit 2) and hands its value to `run`.
fn measure_with<C, R>(
    name: &'static str,
    args: &CommonArgs,
    fixture: &str,
    setup: impl FnOnce(&Path) -> Result<C, String>,
    run: impl FnOnce(&Corpus, C) -> Result<R, String> + Send + 'static,
) -> ExitCode
where
    C: Send + 'static,
    R: Serialize + Send + 'static,
{
    let (corpus, prepared) = match harness::prepare_with(args, fixture, setup) {
        Ok(prepared) => prepared,
        Err(HarnessError::Refused(message)) => {
            eprintln!("{name}: refused: {message}");
            return ExitCode::from(2);
        }
        Err(HarnessError::Internal(message)) => {
            eprintln!("{name}: internal failure: {message}");
            return ExitCode::from(1);
        }
    };
    let label = corpus.label.clone();
    run_measured(name, label, args.timeout, move || run(&corpus, prepared))
}

/// Runs `work` under `timeout` seconds and prints the envelope of `name`
/// and `label` with its result: exit 0 when measured or timed out (the
/// result is then the string `"timeout"`), 1 when `work` failed or
/// panicked. The wall clock starts here.
fn run_measured<R>(
    name: &'static str,
    label: String,
    timeout: u64,
    work: impl FnOnce() -> Result<R, String> + Send + 'static,
) -> ExitCode
where
    R: Serialize + Send + 'static,
{
    let started = Instant::now();
    let outcome = harness::run_with_timeout(Duration::from_secs(timeout), work);
    let result = match outcome {
        Outcome::Finished(Ok(result)) => match serde_json::to_value(result) {
            Ok(value) => value,
            Err(error) => {
                eprintln!("{name}: internal failure: {error}");
                return ExitCode::from(1);
            }
        },
        Outcome::Finished(Err(message)) => {
            eprintln!("{name}: internal failure: {message}");
            return ExitCode::from(1);
        }
        Outcome::TimedOut => {
            eprintln!("{name}: timed out after {timeout} s");
            Value::String("timeout".to_owned())
        }
        Outcome::Panicked => {
            eprintln!("{name}: internal failure: the measurement panicked");
            return ExitCode::from(1);
        }
    };
    let grammar = specengine_code::grammar_info();
    let envelope = Envelope {
        measurement: name,
        label,
        versions: Versions {
            tree_sitter: grammar.tree_sitter,
            tree_sitter_rust: grammar.tree_sitter_rust,
            abi: grammar.abi,
        },
        wall_ms: started.elapsed().as_millis(),
        result,
    };
    match serde_json::to_string(&envelope) {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{name}: internal failure: {error}");
            ExitCode::from(1)
        }
    }
}
