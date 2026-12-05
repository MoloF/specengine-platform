import { useEffect, useId, useRef, useState } from "react";
import { apiErrorOf } from "../api/client";
import { useConfirmProposal, useConfirmRead, useProposal } from "../api/queries";
import type { ApiError, Proposal, Team } from "../api/types";
import { useTranslate, type Translate } from "../i18n";
import { sectionHash } from "../app/routes";
import { fill, slot } from "../i18n/fill";
import { Button } from "../ui/Button";
import { Dialog } from "../ui/Dialog";
import { DiffView } from "../ui/DiffView";
import { Icon } from "../ui/Icon";
import { listRefusal, notify, refusalOf, toneOf, type Said } from "../ui/notify";
import { Refusal } from "../ui/Refusal";
import { Skeleton } from "../ui/states";
import { shownConfirmSlot, shownConfirmText } from "../ui/text";
import { useRetainedFailure } from "../ui/useRetainedFailure";
import { confirmedSaid } from "./decisions";

/**
 * The door's refusal, a 401: observed on a hub, a one-factor session's `fetch` of this step-up route
 * gets one from the login door, its body an anchor to the door's login page, never a redirect
 * (docs/features/door-step-up.md "Description and interactions"). The refusal block says so in the
 * page's words and links the door, not one byte of the body (`ui/Refusal.tsx`). A request with no
 * answer, status 0, is a connection dropped, after the commit too, or a door that redirects: it never
 * says that nothing was confirmed (`docs/features/hub-confirm.md` "Description and interactions").
 */

/** The heading of a refusal, as a key; the daemon's own words stand under it, a door's 401 its own notice. */
export function headingKey({ status }: ApiError): Said {
  return { key: status === 0 ? "inbox.confirm.noAnswer" : "inbox.confirm.refused" };
}

/** The heading of a refusal; the daemon's own words stand under it, a door's 401 its own notice. */
export function headingOf(error: ApiError, t: Translate): string {
  return t(headingKey(error).key);
}

/**
 * A kind that applies with no diff to show (`docs/features/hub-confirm.md` "Description and interactions"):
 * nothing to consent to, so Confirm stays off. Read by the keys, never the kind: an applying kind's
 * document carries `new_text`, a deciding kind's and a drift item's never.
 */
export function lacksDiff(review: Proposal): boolean {
  return review.new_text !== null && review.diff === null;
}

/**
 * What the confirm does to the staged choice, the page's words; the question says it in the terminal's.
 * True on every hub: the click pushes nothing, though a `--push` hub's sync sends the commit later
 * (`docs/features/hub-git.md`).
 */
export function effectOf(review: Proposal, t: Translate): string | null {
  const stage = review.staged;
  if (stage === null) {
    return null;
  }
  return stage.decision === "reject" ? t("inbox.confirm.effectReject") : t("inbox.confirm.effectApprove");
}

/**
 * The change itself: the section diff, else the record, each written as shownConfirmText. A deciding
 * kind's record to come stands in the question. An applying kind with no diff: the review's notes
 * in its place, which say why.
 */
export function ChangeShown({ review }: { review: Proposal }) {
  const t = useTranslate();
  if (review.diff !== null) {
    return <DiffView diff={shownConfirmText(review.diff)} />;
  }
  if (lacksDiff(review)) {
    return (
      <div className="notice">
        <p className="notice-title">
          <Icon name="alert" />
          <span>{t("inbox.confirm.noDiff")}</span>
        </p>
        {review.notes.length > 0 && (
          <ul className="note-list" aria-label={t("inbox.confirm.reviewNotes")}>
            {review.notes.map((note, index) => (
              <li key={`${String(index)}-${note}`} className="agent-text" dir="auto" lang="en">
                {shownConfirmText(note)}
              </li>
            ))}
          </ul>
        )}
      </div>
    );
  }
  if (review.record_text === null) {
    return null;
  }
  return (
    <figure className="diff-figure" aria-label={review.record_id === null ? t("inbox.confirm.recordBare") : t("inbox.confirm.record", { id: review.record_id })}>
      <pre className="node-text agent-text" dir="auto">
        {shownConfirmText(review.record_text)}
      </pre>
    </figure>
  );
}

/**
 * One staged choice, one Confirm (`docs/features/hub-confirm.md` "Description and interactions"): the
 * diff or record, the question a terminal would ask and the login, read when the dialog opens. Focus
 * starts on Cancel, which keeps the stage. The POST carries the read's `question` and `updated_at`
 * and nothing else: this page never sends a choice, and no control here reaches a second item.
 * Confirm stands on only while the document on screen is the version the question was read on, so a
 * person consents to what is shown; a version that moved says so. An applying kind with no diff
 * shows the review's notes in its place and keeps Confirm off.
 *
 * The question stays as read until Read again: a live event never swaps the words under a click. A
 * submit is one call; while it is out, a second click, Cancel and Esc do nothing. Any refusal (a read
 * or a POST; a 403, a 409, status 0) keeps the dialog, in the daemon's words, and leaves Confirm off
 * until Read again, so the same words are not sent twice; status 0 may follow a commit, so it says
 * to read again, never that nothing was confirmed. The door's 401 shows the step-up notice and its
 * link instead, Read again then passing once the second factor is in. Everything of an agent's or
 * the daemon's shows as text, written as the CLI prints it with every format character escaped too
 * (shownConfirmText in src/ui/text.ts), never as markup.
 *
 * A 200 whose review document holds notes (an apply's gap warning, `docs/features/apply-outputs.md`;
 * a reject's follow-up) keeps the dialog open (`docs/features/hub-git.md` "Status and the screen"):
 * `Confirmed.` and the notes as text, Confirm gone, focus on Close; Close, or Esc, hands the document
 * on, once. A clean confirm's document holds none, so it is handed on at once, as before.
 *
 * Every answer is told here, whoever opened the dialog (docs/features/ui-notifications.md
 * "Description and interactions", 6, 7): a clean 200 a success toast linking the item; one with notes
 * a read notice entry, the dialog saying it; a refusal an entry, the dialog showing it, or, once the
 * dialog is gone, an error toast naming the project, a door's 401 its step-up words and login page.
 */
export function ConfirmDialog({
  project,
  id,
  team,
  onClose,
  onConfirmed,
}: {
  project: string;
  id: string;
  /** This login's row of `[team]`, as read when the dialog opened: a later read cannot pull it away. */
  team: Team;
  onClose: () => void;
  /** The daemon confirmed it: its answer, the review document, handed on once. The caller closes the dialog. */
  onConfirmed: (review: Proposal) => void;
}) {
  const t = useTranslate();
  const read = useConfirmRead(project, id);
  const proposal = useProposal(project, id);
  const write = useConfirmProposal(project);
  const failedRead = useRetainedFailure(read.error ?? proposal.error, read.isFetching || proposal.isFetching);
  const [refusal, setRefusal] = useState<ApiError | null>(null);
  const [pending, setPending] = useState(false);
  const inFlight = useRef(false);
  /** The dialog is on screen: a refusal after the owner left (browser Back) is a toast. */
  const mounted = useRef(false);
  const cancelButton = useRef<HTMLButtonElement>(null);
  /** A 200 whose document holds notes: shown here until Close hands it on. */
  const [done, setDone] = useState<Proposal | null>(null);
  /** The document went to onConfirmed: never twice, whatever is pressed after. */
  const handedOn = useRef(false);
  const closeButton = useRef<HTMLButtonElement>(null);
  const doneId = useId();

  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
    };
  }, []);

  // Confirm went with its answer: focus moves to Close, never left on the page's body.
  useEffect(() => {
    if (done !== null) {
      closeButton.current?.focus();
    }
  }, [done]);

  /** The daemon's answer to the caller, once. */
  function handOn(review: Proposal) {
    if (!handedOn.current) {
      handedOn.current = true;
      onConfirmed(review);
    }
  }

  const failure = refusal ?? (failedRead === null ? null : apiErrorOf(failedRead));
  /** The item's place: read-only in the Inbox once decided. */
  const link = sectionHash(project, "inbox", id);
  const asked = failedRead === null ? read.data : undefined;
  const review = proposal.data?.id === id ? proposal.data : undefined;
  const sameVersion = asked !== undefined && review !== undefined && review.updated_at === asked.updated_at;
  // Never while a POST or a read is out: the POST's own commit moves the document, and its notice
  // says nothing was confirmed.
  const moved = asked !== undefined && proposal.data !== undefined && !sameVersion && !proposal.isFetching && !read.isFetching && !pending;
  const noDiff = review !== undefined && lacksDiff(review);
  const ready = sameVersion && failure === null && !noDiff && !read.isFetching && !pending;
  const stale = !pending && !read.isFetching && (failure !== null || moved || noDiff);

  function cancel() {
    if (done !== null) {
      handOn(done);
    } else if (!inFlight.current) {
      onClose();
    }
  }

  /** Reads the question and the document anew; the next click answers what then stands on screen. */
  function readAgain() {
    setRefusal(null);
    void read.refetch({ cancelRefetch: false });
    void proposal.refetch({ cancelRefetch: false });
    cancelButton.current?.focus();
  }

  /** One POST. Only the call is guarded: what follows a success can never show as a refusal. */
  async function submit() {
    if (asked === undefined || !ready || inFlight.current) {
      return;
    }
    inFlight.current = true;
    setPending(true);
    let answered: Proposal;
    try {
      answered = await write.mutateAsync({ id, body: { question: asked.question, updated_at: asked.updated_at } });
    } catch (error) {
      inFlight.current = false;
      const refused = apiErrorOf(error);
      const words: Said[] = [{ key: "inbox.confirm.refusedSaid", values: { heading: headingKey(refused), id, message: refused.message } }];
      if (mounted.current) {
        setPending(false);
        setRefusal(refused);
        listRefusal(project, refused, words, link);
      } else {
        // The door's body is never shown or spoken: its notice's own words are, and its login page.
        notify({ project, ...refusalOf(refused, words), tone: "error", toast: true, link });
      }
      return;
    }
    const told = { project, words: [confirmedSaid(id, answered)], tone: toneOf({ refused: false, notes: answered.notes }), daemon: answered.notes, commit: answered.applied_commit, link };
    // Notes to read: the dialog stays, Confirm gone, and says them; the POST is spent, so nothing sends it again.
    if (answered.notes.length > 0 && mounted.current) {
      notify({ ...told, toast: false, silent: true });
      setPending(false);
      setDone(answered);
      return;
    }
    notify({ ...told, toast: true });
    handOn(answered);
  }

  if (done !== null) {
    return (
      <Dialog title={t("inbox.confirm.title", { id })} onClose={cancel} className="confirm-dialog">
        <div id={doneId} className="dialog-body confirm-body" role="group" aria-label={t("inbox.confirm.did", { id })} tabIndex={0}>
          <p className="dialog-text confirm-done">
            {/* A check, no state's icon: a staged reject is confirmed too. */}
            <Icon name="selected" />
            <span>{t("inbox.confirm.done")}</span>
          </p>
          <ul className="note-list" aria-label={t("inbox.confirm.daemonNotes")}>
            {done.notes.map((note, index) => (
              <li key={`${String(index)}-${note}`} className="agent-text" dir="auto" lang="en">
                {shownConfirmText(note)}
              </li>
            ))}
          </ul>
        </div>
        <div className="dialog-actions">
          <Button ref={closeButton} data-autofocus="" aria-describedby={doneId} onClick={cancel}>
            {t("inbox.dialog.close")}
          </Button>
        </div>
      </Dialog>
    );
  }

  const effect = review === undefined ? null : effectOf(review, t);
  return (
    <Dialog title={t("inbox.confirm.title", { id })} onClose={cancel} className="confirm-dialog">
      <div className="dialog-body confirm-body" role="group" aria-label={t("inbox.confirm.does", { id })} tabIndex={0}>
        {review !== undefined && (
          <>
            <p className="dialog-text agent-text" dir="auto">
              {shownConfirmText(review.summary ?? review.target_id ?? review.kind ?? id)}
            </p>
            <ChangeShown review={review} />
          </>
        )}
        {effect !== null && <p className="dialog-text dialog-effect">{effect}</p>}
        <dl className="pairs">
          <dt>{t("inbox.confirm.as")}</dt>
          <dd>
            <span className="mono">
              <bdi>{shownConfirmSlot(team.login)}</bdi>
            </span>
            {team.name !== null && (
              <>
                {" "}
                (<bdi>{shownConfirmSlot(team.name)}</bdi>)
              </>
            )}
          </dd>
        </dl>
        {asked === undefined
          ? failedRead === null && (
              <div aria-busy="true">
                <Skeleton label={t("inbox.confirm.reading", { id })} lines={2} />
              </div>
            )
          : (
              <figure className="diff-figure" aria-label={t("inbox.confirm.question")}>
                <pre className="node-text agent-text" dir="auto" lang="en">
                  {shownConfirmText(asked.question)}
                </pre>
              </figure>
            )}
      </div>
      {failure !== null && <Refusal error={failure} heading={headingOf(failure, t)} />}
      {moved && failure === null && (
        <div className="notice" role="alert">
          <p className="notice-title">
            <Icon name="alert" />
            <span>{t("inbox.confirm.moved")}</span>
          </p>
          <p>{t("inbox.confirm.movedText")}</p>
        </div>
      )}
      <div className="dialog-actions">
        <Button
          appearance={review?.staged?.decision === "reject" ? "danger" : "primary"}
          aria-disabled={!ready}
          onClick={() => {
            void submit();
          }}
        >
          {fill(t(pending ? "inbox.confirm.confirming" : "inbox.confirm.confirm", { id: slot("id") }), { id: <span className="sr-only">{id}</span> })}
        </Button>
        {stale && <Button onClick={readAgain}>{t("inbox.confirm.readAgain")}</Button>}
        <Button ref={cancelButton} data-autofocus="" aria-disabled={pending} onClick={cancel}>
          {t("inbox.dialog.cancel")}
        </Button>
      </div>
    </Dialog>
  );
}
