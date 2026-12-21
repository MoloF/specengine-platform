//! Git for `claims`: every command with a cleared environment (`PATH`, a
//! scratch `HOME` or none, no system or global config, no optional locks,
//! no hooks, no LFS smudge, a fixed identity and clock). On the corpus only
//! `rev-parse`; everything that writes runs under `--out`: the fixture's
//! scratch repository, the shared clone and its worktrees
//! (`docs/features/claims-recall.md` "Rules and edge cases"). Every
//! command has a deadline (`child`).

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use crate::claims::child;

/// The fixture's entries left out of its `base` commit: the overlay, the
/// tasks file and every `expected*.json`.
const OVERLAY: &str = "overlay";
const FIXTURE_TASKS: &str = "tasks.toml";
const EXPECTED_STEM: &str = "expected";
/// The fixture repository's two tags, its only revisions.
pub const BASE_TAG: &str = "base";
pub const HEAD_TAG: &str = "head";
/// The identity and clock of the fixture's commits: one tree, one OID.
pub const IDENTITY: &str = "specengine-eval";
pub const EMAIL: &str = "eval@invalid";
const CLOCK: &str = "2026-12-20T00:00:00Z";
/// The stem of a worktree's scratch branch in the clone.
const WORKTREE_BRANCH: &str = "claims-recall/";

/// A git runner with a fixed, cleared environment and the run's end.
pub struct Git {
    vars: Vec<(OsString, OsString)>,
    run_end: Option<Instant>,
}

impl Git {
    /// `HOME` is `home` when given, else unset (git then reads no global
    /// config either way: `GIT_CONFIG_GLOBAL` names none); no command
    /// outlives `run_end`.
    pub fn new(home: Option<&Path>, run_end: Option<Instant>) -> Self {
        let mut vars: Vec<(OsString, OsString)> = Vec::new();
        if let Some(path) = std::env::var_os("PATH") {
            vars.push(("PATH".into(), path));
        }
        if let Some(home) = home {
            vars.push(("HOME".into(), home.as_os_str().to_owned()));
        }
        for (name, value) in [
            ("GIT_CONFIG_NOSYSTEM", "1"),
            ("GIT_CONFIG_GLOBAL", "/dev/null"),
            ("GIT_OPTIONAL_LOCKS", "0"),
            ("GIT_TERMINAL_PROMPT", "0"),
            ("GIT_NO_REPLACE_OBJECTS", "1"),
            ("GIT_LFS_SKIP_SMUDGE", "1"),
            ("GIT_AUTHOR_NAME", IDENTITY),
            ("GIT_AUTHOR_EMAIL", EMAIL),
            ("GIT_AUTHOR_DATE", CLOCK),
            ("GIT_COMMITTER_NAME", IDENTITY),
            ("GIT_COMMITTER_EMAIL", EMAIL),
            ("GIT_COMMITTER_DATE", CLOCK),
            ("LC_ALL", "C"),
        ] {
            vars.push((name.into(), value.into()));
        }
        Self { vars, run_end }
    }

    /// `git <args>` in `dir` with the cleared environment, no hooks, no
    /// fsmonitor.
    fn command(&self, dir: &Path, args: &[&str]) -> Command {
        let mut command = Command::new("git");
        command
            .current_dir(dir)
            .env_clear()
            .envs(self.vars.iter().map(|(name, value)| (name, value)))
            .args([
                "-c",
                "core.fsmonitor=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args);
        command
    }

    /// Runs `git <args>` in `dir`: its stdout, or `None` when it exits
    /// non-zero; an `Err` when git cannot be started or overruns its
    /// deadline (killed then).
    pub fn try_output(&self, dir: &Path, args: &[&str]) -> Result<Option<Vec<u8>>, String> {
        let mut command = self.command(dir, args);
        let what = format!(
            "`git {}` in {}",
            args.first().copied().unwrap_or_default(),
            dir.display()
        );
        let output = child::output(&mut command, self.run_end, &what)?;
        Ok(output.status.success().then_some(output.stdout))
    }

    /// Runs `git <args>` in `dir`: its stdout; a non-zero exit an error
    /// naming the command and git's first line on stderr.
    pub fn output(&self, dir: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
        let mut command = self.command(dir, args);
        let what = format!(
            "`git {}` in {}",
            args.first().copied().unwrap_or_default(),
            dir.display()
        );
        let output = child::output(&mut command, self.run_end, &what)?;
        if output.status.success() {
            return Ok(output.stdout);
        }
        let stderr = String::from_utf8_lossy(&output.stderr);
        let first = stderr
            .lines()
            .find(|line| !line.trim().is_empty())
            .unwrap_or("no message");
        Err(format!(
            "`git {}` failed in {}: {first}",
            args.join(" "),
            dir.display()
        ))
    }

    /// The full OID of the commit `rev` names in the repository at `dir`;
    /// `None` when it names none.
    pub fn commit_of(&self, dir: &Path, rev: &str) -> Result<Option<String>, String> {
        let spec = format!("{rev}^{{commit}}");
        let found = self.try_output(
            dir,
            &[
                "rev-parse",
                "--verify",
                "--quiet",
                "--end-of-options",
                &spec,
            ],
        )?;
        Ok(found
            .map(|bytes| String::from_utf8_lossy(&bytes).trim().to_owned())
            .filter(|oid| !oid.is_empty()))
    }

    /// The top of the worktree holding `dir` and `dir`'s prefix under it
    /// (`""` or `a/b/`); `None` outside a git worktree.
    pub fn top_and_prefix(&self, dir: &Path) -> Result<Option<(PathBuf, String)>, String> {
        let Some(top) = self.try_output(dir, &["rev-parse", "--show-toplevel"])? else {
            return Ok(None);
        };
        let Some(prefix) = self.try_output(dir, &["rev-parse", "--show-prefix"])? else {
            return Ok(None);
        };
        let top = PathBuf::from(String::from_utf8_lossy(&top).trim_end_matches('\n'));
        let prefix = String::from_utf8_lossy(&prefix)
            .trim_end_matches('\n')
            .to_owned();
        Ok(Some((top, prefix)))
    }

    /// The main working tree of the repository holding `dir`, read from
    /// `--git-common-dir` (its parent when it is a `.git` directory);
    /// `None` for a bare repository or outside one.
    pub fn main_worktree(&self, dir: &Path) -> Result<Option<PathBuf>, String> {
        let Some(found) = self.try_output(dir, &["rev-parse", "--git-common-dir"])? else {
            return Ok(None);
        };
        let common = PathBuf::from(String::from_utf8_lossy(&found).trim_end_matches('\n'));
        let common = if common.is_absolute() {
            common
        } else {
            dir.join(common)
        };
        let Ok(common) = fs::canonicalize(&common) else {
            return Ok(None);
        };
        if common.file_name().is_some_and(|name| name == ".git") {
            Ok(common.parent().map(Path::to_path_buf))
        } else {
            Ok(None)
        }
    }

    /// The fixture's scratch repository at `dest`: its tree but the overlay,
    /// the tasks file and `expected*.json` committed and tagged `base`, then
    /// the overlay copied over, committed and tagged `head`.
    pub fn build_fixture(&self, fixture: &Path, dest: &Path) -> Result<(), String> {
        fs::create_dir_all(dest)
            .map_err(|error| format!("cannot create {}: {error}", dest.display()))?;
        copy_tree(fixture, dest, true)?;
        self.output(dest, &["-c", "init.defaultBranch=main", "init", "--quiet"])?;
        self.commit_all(dest, BASE_TAG)?;
        let overlay = fixture.join(OVERLAY);
        if overlay.is_dir() {
            copy_tree(&overlay, dest, false)?;
        }
        self.commit_all(dest, HEAD_TAG)
    }

    /// Stages every file of `dir`, commits it (empty too) and tags it `tag`.
    fn commit_all(&self, dir: &Path, tag: &str) -> Result<(), String> {
        self.output(dir, &["add", "--all"])?;
        self.output(
            dir,
            &[
                "-c",
                "commit.gpgSign=false",
                "commit",
                "--quiet",
                "--no-verify",
                "--allow-empty",
                "-m",
                tag,
            ],
        )?;
        self.output(dir, &["-c", "tag.gpgSign=false", "tag", tag])?;
        Ok(())
    }

    /// A clone of the repository at `source` sharing its objects (nothing
    /// copied or written there), no checkout.
    pub fn clone_shared(&self, source: &Path, dest: &Path) -> Result<(), String> {
        let parent = dest.parent().unwrap_or(dest);
        let (source, dest) = (source.to_string_lossy(), dest.to_string_lossy());
        self.output(
            parent,
            &[
                "clone",
                "--shared",
                "--no-checkout",
                "--quiet",
                "--",
                &source,
                &dest,
            ],
        )?;
        Ok(())
    }

    /// A worktree of `clone` at `path` checked out at `oid` on a scratch
    /// branch of its own (`task approve` refuses a detached `HEAD` as the
    /// snapshot's place; the branch lives in the clone alone).
    pub fn add_worktree(&self, clone: &Path, path: &Path, oid: &str) -> Result<(), String> {
        let path = path.to_string_lossy();
        let branch = format!("{WORKTREE_BRANCH}{oid}");
        self.output(
            clone,
            &["worktree", "add", "--quiet", "-B", &branch, &path, oid],
        )?;
        Ok(())
    }

    /// Removes the worktree at `path` from `clone` (its files with it; the
    /// scratch branch stays in the clone).
    pub fn remove_worktree(&self, clone: &Path, path: &Path) -> Result<(), String> {
        let path = path.to_string_lossy();
        self.output(clone, &["worktree", "remove", "--force", "--force", &path])?;
        Ok(())
    }

    /// The code files (`.rs`, `.ron`) `base` and `head` differ in, under
    /// `dir` (a worktree's corpus root), relative to it: each with its
    /// status letter (`A`, `D`, `M`, `T`), no rename detection, by path.
    pub fn changed_files(
        &self,
        dir: &Path,
        base: &str,
        head: &str,
    ) -> Result<Vec<(char, String)>, String> {
        let bytes = self.output(
            dir,
            &[
                "diff",
                "--name-status",
                "--no-renames",
                "--no-ext-diff",
                "--no-textconv",
                "-z",
                "--relative",
                base,
                head,
            ],
        )?;
        let text = String::from_utf8_lossy(&bytes);
        let mut fields = text.split('\0').filter(|field| !field.is_empty());
        let mut files = Vec::new();
        while let (Some(status), Some(path)) = (fields.next(), fields.next()) {
            let letter = status.chars().next().unwrap_or('M');
            if path.ends_with(".rs") || path.ends_with(".ron") {
                files.push((letter, path.to_owned()));
            }
        }
        files.sort_by(|a, b| a.1.cmp(&b.1));
        Ok(files)
    }
}

/// Copies the regular files and directories of `from` into `to`; `fixture`
/// leaves out the overlay, the tasks file and `expected*.json` at the top,
/// and `.git` anywhere. Symbolic links are skipped.
fn copy_tree(from: &Path, to: &Path, fixture: bool) -> Result<(), String> {
    let entries =
        fs::read_dir(from).map_err(|error| format!("cannot read {}: {error}", from.display()))?;
    let mut entries: Vec<fs::DirEntry> = entries
        .collect::<Result<_, _>>()
        .map_err(|error| format!("cannot read {}: {error}", from.display()))?;
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let name = entry.file_name();
        let text = name.to_string_lossy();
        if text == ".git"
            || (fixture
                && (text == OVERLAY
                    || text == FIXTURE_TASKS
                    || (text.starts_with(EXPECTED_STEM) && text.ends_with(".json"))))
        {
            continue;
        }
        let kind = entry
            .file_type()
            .map_err(|error| format!("cannot read {}: {error}", entry.path().display()))?;
        let target = to.join(&name);
        if kind.is_dir() {
            fs::create_dir_all(&target)
                .map_err(|error| format!("cannot create {}: {error}", target.display()))?;
            copy_tree(&entry.path(), &target, false)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), &target)
                .map_err(|error| format!("cannot write {}: {error}", target.display()))?;
        }
    }
    Ok(())
}
