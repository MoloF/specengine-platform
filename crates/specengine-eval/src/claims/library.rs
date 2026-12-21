//! The measured code's own answer for a real task: `spec impact --task T`
//! (`docs/features/task-claims.md`), T made in a scratch queue under the
//! run's own `HOME` (never a person's): created and planned at the base
//! worktree, linked to one card per discipline, approved there (its
//! snapshot's `HEAD` the base), then read at the head worktree. Nothing it
//! writes leaves `--out`; no spec file is written.

use serde::Serialize;
use serde_json::Value;
use specengine_cli::{
    CardEditRequest, CardNewRequest, ImpactRequest, Outcome, ProposedText, TaskDecisionRequest,
    TaskNewRequest, TaskPlanRequest,
};

use crate::claims::graph::NodeName;
use crate::claims::read::{Reader, Tree};
use crate::claims::tasks::TaskSpec;

/// The queue's clock: every task the same.
const CLOCK: &str = "2026-12-20T00:00:00Z";
const TITLE: &str = "claims-recall task";
const GOAL: &str = "Measure the claims on the code this task changed.";
const PLAN: &[u8] = b"1. Change the code.\n";

/// `spec impact --task`'s answer as the run keeps it.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Library {
    /// The queue's task ID; `None` when it could not be made or approved.
    pub task: Option<String>,
    /// `answered`, `not_found`, `cannot_run`; `not_run` when no task was
    /// approved.
    pub exit: &'static str,
    /// Its `claims.counts`, as printed.
    pub counts: Option<Value>,
    /// Its printed outside claims, `(path, ID)`.
    pub outside: Vec<NodeName>,
    /// The outside claims its cut left out.
    pub outside_cut: u64,
    /// Its `claims.counts.mentions`.
    pub mentions: usize,
    /// Why a step did not go as planned, in order.
    pub notes: Vec<String>,
}

/// Makes the task in the queue under `queue_home`, approves it at `base`
/// and reads `spec impact --task` at `head`.
pub fn answer(
    reader: &Reader,
    spec: &TaskSpec,
    base: &Tree,
    head: &Tree,
    queue_home: &std::path::Path,
) -> Library {
    let mut library = Library {
        exit: "not_run",
        ..Library::default()
    };
    let env = reader.env(&base.root, queue_home);
    let globals = reader.globals(&base.root);
    let git = reader.git_env(&base.root, queue_home);
    let made = specengine_cli::task_new(
        &env,
        &globals,
        &TaskNewRequest {
            nodes: spec.targets.clone(),
            title: Some(TITLE.to_owned()),
            goal: Some(GOAL.to_owned()),
            author_role: None,
            author_model: None,
            run: None,
            now: CLOCK.to_owned(),
            git: git.clone(),
        },
    );
    let id = match made {
        Ok(outcome) => match (outcome.refusal, outcome.id) {
            (None, Some(id)) => id,
            (refusal, _) => {
                library.notes.push(format!(
                    "task new refused: {}",
                    refusal.unwrap_or_else(|| "no task made".to_owned())
                ));
                return library;
            }
        },
        Err(error) => {
            library
                .notes
                .push(format!("task new failed: {}", error.message));
            return library;
        }
    };
    if !spec.affected.is_empty() {
        let planned = specengine_cli::task_plan(
            &env,
            &globals,
            &TaskPlanRequest {
                id: id.clone(),
                plan: ProposedText::Given(PLAN.to_vec()),
                criteria: Vec::new(),
                affected: spec.affected.clone(),
                now: CLOCK.to_owned(),
                git: git.clone(),
            },
        );
        match planned {
            Ok(outcome) if outcome.refusal.is_none() => {}
            Ok(outcome) => library.notes.push(format!(
                "task plan refused, the affected nodes not recorded: {}",
                outcome.refusal.unwrap_or_default()
            )),
            Err(error) => library.notes.push(format!(
                "task plan failed, the affected nodes not recorded: {}",
                error.message
            )),
        }
    }
    for discipline in &spec.disciplines {
        if let Err(note) = link_card(reader, base, queue_home, &id, discipline) {
            library.notes.push(note);
        }
    }
    let mut consent = |_: &str| true;
    let approved = specengine_cli::task_approve(
        &env,
        &globals,
        &TaskDecisionRequest {
            id: id.clone(),
            note: None,
            now: CLOCK.to_owned(),
            git,
        },
        &mut consent,
    );
    match approved {
        Ok(outcome) if outcome.refusal.is_none() => {}
        Ok(outcome) => {
            library.notes.push(format!(
                "task approve refused: {}",
                outcome.refusal.unwrap_or_default()
            ));
            return library;
        }
        Err(error) => {
            library
                .notes
                .push(format!("task approve failed: {}", error.message));
            return library;
        }
    }
    library.task = Some(id.clone());
    let read = specengine_cli::impact(
        &reader.env(&head.root, queue_home),
        &reader.globals(&head.root),
        &ImpactRequest {
            reference: None,
            symbol: None,
            since: None,
            task: Some(id),
            depth: None,
            git: reader.git_env(&head.root, queue_home),
        },
    );
    let outcome = match read {
        Ok(outcome) => Outcome::Impact(Box::new(outcome)),
        Err(error) => {
            library.exit = exit_word(error.exit);
            library
                .notes
                .push(format!("impact --task: {}", error.message));
            return library;
        }
    };
    library.exit = exit_word(outcome.exit());
    let json = specengine_cli::render_json(&outcome);
    let Ok(document) = serde_json::from_str::<Value>(&json) else {
        library
            .notes
            .push("impact --task's JSON did not parse".to_owned());
        return library;
    };
    let claims = document.get("claims").cloned().unwrap_or(Value::Null);
    if claims.is_null() {
        library
            .notes
            .push("impact --task gave no claims".to_owned());
    }
    library.counts = claims.get("counts").cloned();
    library.mentions = library
        .counts
        .as_ref()
        .and_then(|counts| counts.get("mentions"))
        .and_then(Value::as_u64)
        .and_then(|mentions| usize::try_from(mentions).ok())
        .unwrap_or(0);
    library.outside = claims
        .get("outside")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice)
        .iter()
        .filter_map(|claim| {
            Some((
                claim.get("path")?.as_str()?.to_owned(),
                claim.get("id")?.as_str()?.to_owned(),
            ))
        })
        .collect();
    library.outside_cut = document
        .get("truncated")
        .and_then(|cut| cut.get("outside"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    library
}

/// One card of `discipline` listing task `id`, made in the same queue: the
/// task's bundle then reads that discipline's practices, as the package's.
fn link_card(
    reader: &Reader,
    base: &Tree,
    queue_home: &std::path::Path,
    id: &str,
    discipline: &str,
) -> Result<(), String> {
    let env = reader.env(&base.root, queue_home);
    let globals = reader.globals(&base.root);
    let made = specengine_cli::card_new(
        &env,
        &globals,
        &CardNewRequest {
            title: format!("{TITLE}: {discipline}"),
            discipline: Some(discipline.to_owned()),
            now: CLOCK.to_owned(),
            ..CardNewRequest::default()
        },
    )
    .map_err(|error| format!("card new failed, discipline not linked: {}", error.message))?;
    let card = match (made.refusal, made.id) {
        (None, Some(card)) => card,
        (refusal, _) => {
            return Err(format!(
                "card new refused, discipline not linked: {}",
                refusal.unwrap_or_default()
            ));
        }
    };
    let edited = specengine_cli::card_edit(
        &env,
        &globals,
        &CardEditRequest {
            id: card,
            title: None,
            goal: None,
            targets: Vec::new(),
            criteria: Vec::new(),
            estimate: None,
            due: None,
            parent: None,
            corrects: None,
            evidence: Vec::new(),
            tasks: vec![id.to_owned()],
            mandate: None,
            reason: None,
            revision: None,
            actor: None,
            now: CLOCK.to_owned(),
            tasks_here: true,
        },
    )
    .map_err(|error| format!("card edit failed, discipline not linked: {}", error.message))?;
    match edited.refusal {
        None => Ok(()),
        Some(refusal) => Err(format!(
            "card edit refused, discipline not linked: {refusal}"
        )),
    }
}

fn exit_word(exit: specengine_cli::Exit) -> &'static str {
    match exit {
        specengine_cli::Exit::Answered => "answered",
        specengine_cli::Exit::NotFound => "not_found",
        specengine_cli::Exit::CannotRun => "cannot_run",
    }
}
