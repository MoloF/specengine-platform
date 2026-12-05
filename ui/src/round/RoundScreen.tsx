import { lazy, Suspense, useCallback, useEffect, useRef, useState } from "react";
import { apiErrorOf } from "../api/client";
import { useProjects, useRoundPosting, useStageDecision, useStageRoundAnswers, type RoundQuery } from "../api/queries";
import type { RoundAnswersOutcome, RoundItem, RoundSheet, Team } from "../api/types";
import { sectionHash } from "../app/routes";
import { actingName, useActing, useAllowed, useConfirmer } from "../board/acting";
import { ActOff } from "../board/ActOff";
import { useTranslate, type Translate } from "../i18n";
import { fill, slot } from "../i18n/fill";
import { Button } from "../ui/Button";
import { CopyButton } from "../ui/CopyButton";
import { EmptyState } from "../ui/EmptyState";
import { focusIsLost } from "../ui/focus";
import { Icon } from "../ui/Icon";
import { listRefusal, notify, refusalOf, type Said } from "../ui/notify";
import { ErrorPanel, Skeleton } from "../ui/states";
import { shownSlot } from "../ui/text";
import { useFocusLater } from "../ui/useFocusLater";
import { useRetainedFailure } from "../ui/useRetainedFailure";
import { useRetryFocus } from "../ui/useRetryFocus";
import { answerOf, stateOf, withDraft, type Draft } from "./drafts";
import { useRoundEntry, type RoundEntry, type RoundMemory } from "./memory";
import { RoundItemCard } from "./RoundItemCard";
import { ROUND_COMMAND, ROUND_LIMIT_MAX } from "./text";

/** The Confirm dialog, a hub's alone, so a local page never loads its chunk. */
const ConfirmDialog = lazy(() => import("../inbox/ConfirmDialog").then((module) => ({ default: module.ConfirmDialog })));

/** The outcome of an answer the daemon staged. */
const STAGED = "staged";

/** `a, b and c`. */
function listed(ids: readonly string[], t: Translate): string {
  return ids.length <= 1 ? ids.join("") : t("round.listed", { rest: ids.slice(0, -1).join(", "), last: ids.at(-1) ?? "" });
}

/** `a, b and c` as keys, for a notification's words. */
function listedSaid(ids: readonly string[]): string | Said {
  return ids.length <= 1 ? ids.join("") : { key: "round.listed", values: { rest: ids.slice(0, -1).join(", "), last: ids.at(-1) ?? "" } };
}

/** What a POST's 200 staged and did not, by item. */
function resultOf(document: RoundAnswersOutcome): { stagedIds: string[]; otherIds: string[] } {
  const stagedIds = document.answers.filter((answer) => answer.outcome === STAGED).map((answer) => answer.id);
  const otherIds = document.answers.filter((answer) => answer.outcome !== STAGED).map((answer) => answer.id);
  return { stagedIds, otherIds };
}

/** What a POST's 200 says, as keys: what was staged, what was not, the next step. */
function summaryOf({ stagedIds, otherIds }: { stagedIds: readonly string[]; otherIds: readonly string[] }): Said {
  const notStaged: string | Said = otherIds.length === 0 ? "" : { key: "round.notStaged", values: { count: otherIds.length, ids: listedSaid(otherIds) } };
  const next: Said = stagedIds.length === 0 ? { key: "round.nextNone" } : { key: "round.nextConfirm", values: { command: ROUND_COMMAND } };
  return { key: "round.summary", values: { staged: { key: "round.stagedCount", values: { count: stagedIds.length } }, notStaged, next } };
}

/**
 * The round's terminal step (`docs/features/ui-round.md` "Description and interactions"): the
 * staged answers are confirmed only on a terminal, one `[y/N]` each, in the project's root. Copy
 * takes the command alone, fixed words; the root is shown, never copied.
 */
function ConfirmOnTerminal({ root, count }: { root: string | null; count: number }) {
  const t = useTranslate();
  return (
    <section className="owner-commands round-confirm" aria-labelledby="round-confirm-title">
      <h2 id="round-confirm-title" className="owner-commands-title">
        <Icon name="terminal" />
        <span>{t("round.confirmTitle")}</span>
      </h2>
      <p className="owner-commands-note">{t("round.stagedOnSheet", { count })}</p>
      <p className="round-confirm-line">
        {fill(t("round.confirmLine", { root: slot("root"), command: slot("command") }), {
          root: <span className="mono">{root === null ? t("round.projectRoot") : <bdi>{root}</bdi>}</span>,
          command: <code className="command-text">{ROUND_COMMAND}</code>,
        })}
      </p>
      <CopyButton text={ROUND_COMMAND} context={t("round.copyContext", { command: ROUND_COMMAND })} failed={t("round.copyFailed")} />
    </section>
  );
}

/** The map less `id`'s entry; the same map when it holds none. */
function without<T>(map: ReadonlyMap<string, T>, id: string): ReadonlyMap<string, T> {
  if (!map.has(id)) {
    return map;
  }
  const next = new Map(map);
  next.delete(id);
  return next;
}

/**
 * The Questions screen's body, its own chunk: the round sheet, the owner's drafts and their one
 * POST. The drafts, the limit and the last POST's outcome live in the shell's store per project
 * (`memory`), not here: a POST that settles after the owner left and came back clears its drafts
 * and leaves its outcome for whichever screen is on view, and while one is on its way no screen
 * sends again. A re-read drops the drafts of items no longer on the sheet, saying so, and marks
 * those whose item changed since. Where a hub's `allowed` omits `stage` the sheet is there to read:
 * its answers stand off, Stage and Unstage stay focusable and do nothing. Where it lists `confirm`
 * each staged item has its own Confirm: Stage still only stages, and nothing here confirms a set
 * (`docs/features/hub-confirm.md`). The dialog sits above the sheet's branches: a re-read that empties
 * the sheet cannot take a refusal away with it. What a Stage, an Unstage or a Confirm came to is a
 * notification, never a line in the sheet; a refused Stage stays in the sheet, its form
 * (docs/features/ui-notifications.md "Description and interactions", 6, 7).
 */
export function RoundScreen({ project, round, memory }: { project: string; round: RoundQuery; memory: RoundMemory }) {
  const t = useTranslate();
  const stage = useStageRoundAnswers(project);
  const posting = useRoundPosting(project);
  const decide = useStageDecision(project);
  const canStage = useAllowed(project)("stage");
  // The stored "Acting as" name, or a hub's login: sent as each staged answer's `as`.
  const [acting] = useActing();
  const confirmer = useConfirmer(project);
  const projects = useProjects();
  const focusLater = useFocusLater();
  const failure = useRetainedFailure(round.error, round.isFetching);
  const top = useRef<HTMLDivElement>(null);
  /** A refused Stage at length, above the bar: the bar's outcome line brings it into view. */
  const atLength = useRef<HTMLElement>(null);
  const retried = useRetryFocus(round.data, () => top.current);
  /** This screen sent a write not yet answered: a second click before the next render sends nothing. */
  const sending = useRef(false);
  /** An item just unstaged: its heading takes the focus once its Unstage is gone with the stage. */
  const unstaged = useRef<string | null>(null);
  /** The last sheet whose items the drafts were held against. */
  const seen = useRef<RoundSheet | null>(null);
  /** What opened the Confirm dialog: focus goes back there on Cancel. */
  const returnFocus = useRef<HTMLElement | null>(null);
  /** The open Confirm dialog: its item and the `[team]` row it opened under. */
  const [confirming, setConfirming] = useState<{ id: string; team: Team } | null>(null);
  const entry = useRoundEntry(memory, project);
  const { drafts, refused, failure: postFailure, limit } = entry;

  const update = useCallback(
    (change: (current: RoundEntry) => RoundEntry) => {
      memory.update(project, change);
    },
    [memory, project],
  );

  // This project's Questions screen is on view: a POST settling now is shown here, not only spoken.
  useEffect(() => memory.attach(project), [memory, project]);

  const sheet = round.data;
  // A new sheet drops the drafts of items it no longer lists, and says so for those holding an answer:
  // a warning toast, a new drop replacing the one shown (docs/features/ui-notifications.md "Description and interactions", 6, row 8).
  useEffect(() => {
    if (sheet === undefined || round.isPlaceholderData || sheet === seen.current) {
      return;
    }
    seen.current = sheet;
    const onSheet = new Set(sheet.items.map((item) => item.id));
    const held = memory.read(project).drafts;
    const gone = [...held.keys()].filter((id) => !onSheet.has(id));
    if (gone.length === 0) {
      return;
    }
    const answered = gone.filter((id) => held.get(id)?.pick !== "open");
    update((current) => ({ ...current, drafts: gone.reduce((next, id) => withDraft(next, id, undefined), current.drafts) }));
    if (answered.length > 0) {
      const ids = listedSaid(answered);
      notify({
        project,
        words: [answered.length === 1 ? { key: "round.droppedOne", values: { ids } } : { key: "round.droppedMany", values: { ids } }, { key: "round.droppedWhy" }],
        tone: "warning",
        toast: true,
        slot: "dropped-drafts",
        link: sectionHash(project, "questions"),
      });
    }
  }, [sheet, round.isPlaceholderData, update, memory, project]);

  // After an Unstage the button that had focus goes with the stage: focus its item's heading.
  useEffect(() => {
    const id = unstaged.current;
    const item = sheet?.items.find((candidate) => candidate.id === id);
    if (id === null || item === undefined || item.staged !== null) {
      return;
    }
    unstaged.current = null;
    if (focusIsLost()) {
      const items = top.current?.querySelectorAll<HTMLElement>("[data-item]") ?? [];
      Array.from(items)
        .find((element) => element.dataset.item === id)
        ?.querySelector<HTMLElement>("h2")
        ?.focus();
    }
  }, [sheet]);

  const items = sheet?.items ?? [];
  const ready = items.flatMap((item) => {
    const answer = answerOf(item, drafts.get(item.id), actingName(acting));
    return answer === null ? [] : [{ item, answer }];
  });
  const changed = items.filter((item) => stateOf(item, drafts.get(item.id)) === "changed").map((item) => item.id);
  const unwritten = items.filter((item) => stateOf(item, drafts.get(item.id)) === "unwritten").map((item) => item.id);
  const replacing = ready.filter(({ item }) => item.staged_at !== null).map(({ item }) => item);
  const staged = items.filter((item) => item.staged !== null && item.staged_at !== null).length;
  const busy = posting || stage.isPending || decide.isPending;
  const root = projects.data?.find((candidate) => candidate.slug === project)?.root ?? null;

  const changeDraft = useCallback(
    (id: string, draft: Draft) => {
      update((current) => ({ ...current, drafts: withDraft(current.drafts, id, draft), refused: without(current.refused, id) }));
    },
    [update],
  );

  /**
   * The ready drafts in one POST, in sheet order; nothing while one is on its way, from here or
   * from a screen the owner left. A 200 clears the drafts it staged (unless edited meanwhile) and
   * keeps the refused ones with the daemon's reason; a failure keeps every draft, its message
   * verbatim; no answer at all reads the sheet again (useStageRoundAnswers). The outcome goes to
   * the store whether or not this screen is still on view. Its outcome is a toast, a notice with the
   * daemon's notes or an item not staged (each item's reason stays on it). A failure is a toast only
   * when no Questions screen of the project is on view (one that is shows it, its form); a toast of a
   * project not in view names it.
   */
  async function submit() {
    if (sending.current || busy || !canStage || ready.length === 0) {
      return;
    }
    sending.current = true;
    const sent = new Map(ready.map(({ item }) => [item.id, drafts.get(item.id)]));
    const questions = sectionHash(project, "questions");
    update((current) => ({ ...current, failure: null }));
    let document: RoundAnswersOutcome;
    try {
      document = await stage.mutateAsync(ready.map(({ answer }) => answer));
    } catch (error) {
      sending.current = false;
      const refusal = apiErrorOf(error);
      update((current) => ({ ...current, failure: refusal }));
      const words: Said[] = [{ key: refusal.status === 0 ? "round.noAnswer" : "round.refused" }];
      if (memory.onView(project)) {
        listRefusal(project, refusal, words, questions);
      } else {
        // No sheet shows it: a toast, its project named by the region where it is not the one in view.
        notify({ project, ...refusalOf(refusal, words), tone: "error", toast: true, link: questions });
      }
      return;
    }
    sending.current = false;
    const outcome = resultOf(document);
    const summary = summaryOf(outcome);
    notify({
      project,
      words: [summary],
      // Notes, or an answer not staged: a notice, which waits to be read.
      tone: document.notes.length > 0 || outcome.otherIds.length > 0 ? "notice" : "success",
      toast: true,
      daemon: document.notes,
      command: outcome.stagedIds.length > 0 ? ROUND_COMMAND : null,
      link: questions,
    });
    update((current) => ({
      ...current,
      drafts: outcome.stagedIds.reduce((next, id) => (current.drafts.get(id) === sent.get(id) ? withDraft(next, id, undefined) : next), current.drafts),
      refused: new Map(document.answers.filter((answer) => answer.outcome !== STAGED).map((answer) => [answer.id, answer])),
    }));
  }

  /**
   * Drops an item's staged choice (the decision route's DELETE), tracked from the stage this sheet
   * shows and the time it was read; nothing while the sheet shown is the last limit's, kept up while
   * another is read (it has no read time of its own).
   */
  async function unstage(item: RoundItem) {
    if (sending.current || busy || round.isPlaceholderData) {
      return;
    }
    sending.current = true;
    const link = sectionHash(project, "questions");
    try {
      await decide.mutateAsync({ id: item.id, stage: null, shown: { staged: item.staged !== null, readAt: round.dataUpdatedAt } });
    } catch (error) {
      sending.current = false;
      const refusal = apiErrorOf(error);
      // The stage stays on its item; the refusal is an error toast (row 7).
      notify({ project, ...refusalOf(refusal, [{ key: "round.unstageRefused", values: { id: item.id, message: refusal.message } }]), tone: "error", toast: true, link });
      return;
    }
    sending.current = false;
    // The stage goes from its item: listed only.
    notify({ project, words: [{ key: "round.unstaged", values: { id: item.id } }], tone: "success", toast: false, link });
    if (top.current !== null) {
      unstaged.current = item.id;
    }
  }

  /** Opens the Confirm dialog on this one item, nothing while a write is on its way. */
  function openConfirm(item: RoundItem) {
    if (confirmer === null || confirming !== null || sending.current || busy || round.isPlaceholderData) {
      return;
    }
    returnFocus.current = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    setConfirming({ id: item.id, team: confirmer });
  }

  /** Cancel keeps the stage: nothing is sent, focus goes back to the item's Confirm. */
  function closeConfirm() {
    setConfirming(null);
    const back = returnFocus.current;
    focusLater(() => (back?.isConnected === true ? back : null));
  }

  /** The daemon's answer, which the dialog has told; the item has left the sheet, so focus goes to the sheet. */
  function confirmed() {
    setConfirming(null);
    focusLater(() => top.current);
  }

  // The cards are memoised: they get stable callbacks, which call this render's functions.
  const latestUnstage = useRef(unstage);
  const latestConfirm = useRef(openConfirm);
  useEffect(() => {
    latestUnstage.current = unstage;
    latestConfirm.current = openConfirm;
  });
  const onUnstage = useCallback((item: RoundItem) => {
    void latestUnstage.current(item);
  }, []);
  const onConfirm = useCallback((item: RoundItem) => {
    latestConfirm.current(item);
  }, []);

  if (sheet === undefined) {
    return (
      <div className="round" ref={top} tabIndex={-1}>
        {failure === null ? (
          <div aria-busy="true">
            <Skeleton label={t("round.loading", { project })} lines={5} />
          </div>
        ) : (
          <ErrorPanel
            title={t("round.failed")}
            message={apiErrorOf(failure).message}
            retrying={round.isFetching}
            attempt={round.errorUpdateCount}
            onRetry={() => {
              retried();
              void round.refetch({ cancelRefetch: false });
            }}
          />
        )}
      </div>
    );
  }

  const confirmDialog =
    confirming === null ? null : (
      <Suspense key="confirm" fallback={null}>
        <ConfirmDialog
          key={confirming.id}
          project={project}
          id={confirming.id}
          team={confirming.team}
          onClose={closeConfirm}
          onConfirmed={confirmed}
        />
      </Suspense>
    );
  const notes =
    sheet.notes.length === 0 ? null : (
      <ul className="note-list" aria-label={t("round.notes")}>
        {sheet.notes.map((note, index) => (
          <li key={`${String(index)}-${note}`} lang="en">
            {shownSlot(note)}
          </li>
        ))}
      </ul>
    );
  const rereadFailure =
    round.error === null ? null : (
      <p className="note" role="alert">
        {fill(t("round.failedAgain", { message: slot("message") }), { message: <span lang="en">{apiErrorOf(round.error).message}</span> })}
      </p>
    );

  if (items.length === 0) {
    return (
      <div className="round" ref={top} tabIndex={-1}>
        <EmptyState
          level={2}
          title={t("round.emptyTitle")}
          description={
            <>
              {notes}
              <p>{t("round.emptyWhy")}</p>
              <p>
                {fill(t("round.emptyNext", { inbox: slot("inbox"), tasks: slot("tasks") }), {
                  inbox: <a href={sectionHash(project, "inbox")}>{t("round.emptyInbox")}</a>,
                  tasks: <a href={sectionHash(project, "tasks")}>{t("round.emptyTasks")}</a>,
                })}
              </p>
            </>
          }
        />
        {rereadFailure}
        {confirmDialog}
      </div>
    );
  }

  const all = Math.min(items.length + sheet.more, ROUND_LIMIT_MAX);
  const answered = ready.length;
  const details = replacing.length > 0 || changed.length > 0 || unwritten.length > 0 || postFailure !== null;
  return (
    <div className="round" ref={top} tabIndex={-1}>
      <div className="round-intro">
        <p className="round-count">{t("round.itemCount", { count: items.length, minutes: sheet.minutes })}</p>
        {notes}
        {sheet.more > 0 && all > items.length && all !== limit && (
          <Button
            aria-disabled={round.isFetching}
            onClick={() => {
              if (!round.isFetching) {
                update((current) => ({ ...current, limit: all }));
              }
            }}
          >
            {all === items.length + sheet.more ? t("round.showAll", { count: all }) : t("round.showMost", { count: all })}
          </Button>
        )}
        <p className="note">
          <Icon name="info" />
          <span>{t("round.draftsKept")}</span>
        </p>
      </div>
      {rereadFailure}
      {staged > 0 && <ConfirmOnTerminal root={root} count={staged} />}
      <ol className="round-list" aria-label={t("round.listLabel")} aria-busy={round.isPlaceholderData}>
        {items.map((item) => (
          <RoundItemCard
            key={item.id}
            project={project}
            item={item}
            draft={drafts.get(item.id)}
            result={refused.get(item.id)}
            busy={busy || round.isPlaceholderData}
            canStage={canStage}
            canConfirm={confirmer !== null}
            onDraft={changeDraft}
            onUnstage={onUnstage}
            onConfirm={onConfirm}
          />
        ))}
      </ol>
      {details && (
        // Out of the sticky bar, so the bar stays short and never covers the control in focus.
        <section ref={atLength} className="round-stage-details" aria-label={t("round.detailsLabel")} tabIndex={-1}>
          {replacing.length > 0 && (
            <p className="round-stage-note">
              {fill(t("round.replaces", { items: slot("items") }), {
                items: replacing.map((item, index) => (
                  <span key={item.id}>
                    {index > 0 && (index === replacing.length - 1 ? t("round.and") : ", ")}
                    <span className="mono">{item.id}</span> (<time dateTime={item.staged_at ?? ""}>{item.staged_at}</time>)
                  </span>
                )),
              })}
            </p>
          )}
          {changed.length > 0 && <p className="round-stage-note">{t("round.leftOutChanged", { ids: listed(changed, t) })}</p>}
          {unwritten.length > 0 && <p className="round-stage-note">{t("round.leftOutUnwritten", { ids: listed(unwritten, t) })}</p>}
          {postFailure !== null && (
            <div className="refusal" role="alert">
              <p className="refusal-title">
                <Icon name="alert" />
                <span>{postFailure.status === 0 ? t("round.noAnswer") : t("round.refused")}</span>
              </p>
              <p className="verbatim" lang="en">
                {postFailure.message}
              </p>
            </div>
          )}
        </section>
      )}
      <section className="round-stage" aria-labelledby="round-stage-title" aria-busy={busy}>
        <h2 id="round-stage-title" className="sr-only">
          {t("round.stageTitle")}
        </h2>
        <p className="round-stage-count">{posting ? t("round.posting") : answered === 0 ? t("round.nonePicked") : t("round.ready", { count: answered })}</p>
        {!posting && postFailure !== null && (
          // A refused Stage in one line, here where it was pressed; at length above the bar, its form.
          <p className="round-stage-outcome">
            <button
              type="button"
              className="link-button"
              onClick={() => {
                atLength.current?.focus();
              }}
            >
              {postFailure.status === 0 ? t("round.outcomeNoAnswer") : t("round.outcomeRefused")}
            </button>
          </p>
        )}
        {!canStage && <ActOff act="stage" />}
        <Button
          appearance="primary"
          aria-disabled={busy || !canStage || answered === 0}
          onClick={() => {
            void submit();
          }}
        >
          {posting ? t("round.staging") : t("round.stage", { count: answered })}
        </Button>
      </section>
      {confirmDialog}
    </div>
  );
}
