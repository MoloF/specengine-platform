import { useEffect, useId, useRef, useState, type KeyboardEvent, type MouseEvent } from "react";
import { apiErrorOf } from "../api/client";
import { useNextReads } from "../api/fastQueries";
import { useConfirmProposal, useConfirmRead, useProposal, useStageDecision, withActing } from "../api/queries";
import type { ApiError, ConfirmBody, Proposal, StageChoice, Team } from "../api/types";
import { sectionHash } from "../app/routes";
import { actingName, useActing } from "../board/acting";
import { useTranslate } from "../i18n";
import { fill, slot } from "../i18n/fill";
import { OwnAnswerText } from "../round/DraftText";
import { useAnnounce } from "../ui/announcer";
import { Button } from "../ui/Button";
import { Dialog } from "../ui/Dialog";
import { Icon } from "../ui/Icon";
import { isTextField } from "../ui/keys";
import { listRefusal, notify, refusalOf, toneOf, type Notice, type Said } from "../ui/notify";
import { Refusal } from "../ui/Refusal";
import { sayAll } from "../ui/said";
import { Skeleton } from "../ui/states";
import { shownConfirmSlot, shownConfirmText, shownSlot, shownText } from "../ui/text";
import { useFocusLater } from "../ui/useFocusLater";
import { useRetainedFailure } from "../ui/useRetainedFailure";
import { ChangeShown, effectOf, headingKey, headingOf, lacksDiff } from "./ConfirmDialog";
import { keptPick, NoteWarning, openingPick, picksOf, stageOf, type Chosen } from "./DecisionDialog";
import { confirmCommand, confirmedSaid, stagedSaid, wordingOf } from "./decisions";
import { AskedFold, AskedText, ItemLead, RecommendedMark } from "./ItemLead";

// One dialog per item, stage then confirm, then the next (docs/features/inbox-fast-confirm.md
// "Description and interactions"), within `docs/canon/hub-confirm.md` "Rules": the stage must exist
// before its question can be read, so the dialog stages, reads, then confirms; each item takes its own
// stage and its own Confirm on a question this dialog drew; no call takes a set, and nothing is sent
// for the next item before the person's own act on it (Q1).

/** The act a fast dialog runs: the two that stage. */
export type FastAct = "accept" | "reject";

/** A read the walk to the next item could not make: the item it was reading and the daemon's refusal. */
interface WalkFailure {
  id: string;
  error: ApiError;
}

/**
 * Where the dialog stands on its item: the choice (its stage sent from it), the question, the notes of a
 * confirm, or the walk from it to the next item stopped by a read that failed (`gone`: the item was confirmed).
 */
type Step =
  | { phase: "choose" }
  | { phase: "confirm"; staged: Proposal }
  | { phase: "notes"; done: Proposal }
  | { phase: "stuck"; failed: WalkFailure; gone: boolean };

/** What an item's outcome says once the walk to the next one is over: its words, tone and details. */
type Told = Pick<Notice, "words" | "tone" | "daemon" | "commit" | "command">;

/**
 * A held key acts once (FC4): a repeated keydown is dropped and its default prevented, so a held Enter
 * stages at most one item and confirms none. A repeat in a text field types as ever, but Enter's.
 */
function heldDown(event: KeyboardEvent<HTMLElement>): boolean {
  if (!event.repeat || (event.key !== "Enter" && isTextField(event.target))) {
    return false;
  }
  event.preventDefault();
  event.stopPropagation();
  return true;
}

/**
 * A click that is the second (or later) of a double click: Stage, Confirm and Next stand in one place,
 * so the second click of a double click would land on the next step, or the next item's act, unseen.
 * It does nothing; a keyboard's click counts 0.
 */
function isRepeatClick(event: MouseEvent<HTMLElement>): boolean {
  return event.detail > 1;
}

/** A plain Enter: no modifier, outside an IME composition. */
function isEnter(event: KeyboardEvent<HTMLElement>): boolean {
  return event.key === "Enter" && !event.nativeEvent.isComposing && !event.altKey && !event.shiftKey && !event.metaKey && !event.ctrlKey;
}

/**
 * Phase 1: the review's diff or record as a Confirm shows it, and today's form for the act (Accept the
 * item's picks, nothing picked on an item with options, PQ12 of docs/features/plain-questions.md, and a
 * note; Reject the reason, required), no Editorial. Its act sends one stage against the shown
 * `updated_at`; a refusal keeps the fields, a revision replaces the shown version as the decision
 * dialog does. Enter on the act or on a pick, or Cmd/Ctrl+Enter in a text field, acts.
 */
function ChooseStep({
  project,
  id,
  act,
  opened,
  stageOnly,
  onStage,
  onCancel,
}: {
  project: string;
  id: string;
  act: FastAct;
  /** The review document as the dialog opened on this item. */
  opened: Proposal;
  /** The stage is all this dialog does for the item: its effect line says where it is confirmed. */
  stageOnly: boolean;
  /** One stage; resolves to its refusal, or null once the dialog moved on. */
  onStage: (stage: StageChoice, updatedAt: string) => Promise<ApiError | null>;
  onCancel: () => void;
}) {
  const t = useTranslate();
  const wording = wordingOf(act, id, t);
  const current = useProposal(project, id).data;
  const textId = useId();
  const missingId = useId();
  const pickFirstId = useId();
  const noteHintId = useId();
  const announce = useAnnounce();
  const focusLater = useFocusLater();
  const [shown, setShown] = useState(opened);
  const [changed, setChanged] = useState(false);
  const [chosen, setChosen] = useState<Chosen>(() => (act === "accept" ? openingPick(opened) : null));
  const [answer, setAnswer] = useState("");
  const [answerMissing, setAnswerMissing] = useState(false);
  const [text, setText] = useState("");
  const [missing, setMissing] = useState(false);
  /** The first act under the note's warning was spent; editing the note arms it again. */
  const [warned, setWarned] = useState(false);
  const [refusal, setRefusal] = useState<ApiError | null>(null);
  const [pending, setPending] = useState(false);
  const inFlight = useRef(false);
  const noteButton = useRef<HTMLButtonElement>(null);
  const form = useRef<HTMLFormElement>(null);
  const textArea = useRef<HTMLTextAreaElement>(null);
  const answerField = useRef<HTMLTextAreaElement>(null);
  const actButton = useRef<HTMLButtonElement>(null);

  if (!pending && current !== undefined && current.id === id && current.updated_at !== shown.updated_at) {
    // Storing information from previous renders (react.dev, useState), as the decision dialog does: a
    // revision (a stage made elsewhere among them) replaces the shown version, the pick cleared.
    setShown(current);
    setChanged(true);
    setChosen(act === "accept" ? keptPick(chosen, current) : null);
    setWarned(false);
  }

  const hasOptions = act === "accept" && shown.options.length > 0;
  const picks = act === "accept" ? picksOf(shown) : [];
  const takesOwn = picks.includes("answer");
  const needsPick = hasOptions && chosen === null;
  const recordsWorking = act === "accept" && !hasOptions && shown.working_answer !== null;
  const showMissing = missing && text.trim() === "";
  /** The note differs from the working answer it is accepted with: it is not an answer, said so (`docs/canon/plain-questions.md` "UI"). */
  const notAnAnswer = chosen === "working" && text.trim() !== "" && text.trim() !== (shown.working_answer ?? "").trim();
  const describedBy = [takesOwn ? noteHintId : null, showMissing ? missingId : null].filter((part) => part !== null).join(" ");

  // Focus on the item's first field: Reject's reason; Accept's first pick, else the act.
  useEffect(() => {
    (act === "reject" ? textArea.current : (form.current?.querySelector<HTMLElement>('input[type="radio"]') ?? actButton.current))?.focus();
  }, [act]);

  async function submit() {
    const updatedAt = shown.updated_at;
    if (inFlight.current || updatedAt === null) {
      return;
    }
    if (needsPick) {
      form.current?.querySelector<HTMLElement>('input[type="radio"]')?.focus();
      return;
    }
    const trimmed = text.trim();
    if (wording.required && trimmed === "") {
      setMissing(true);
      textArea.current?.focus();
      return;
    }
    if (chosen === "answer" && answer.trim() === "") {
      setAnswerMissing(true);
      answerField.current?.focus();
      return;
    }
    // As the decision dialog: the first act under the note's warning stages nothing, a second does.
    if (notAnAnswer && !warned) {
      setWarned(true);
      announce(t("inbox.dialog.noteNotAnswer"), "assertive");
      noteButton.current?.focus();
      return;
    }
    inFlight.current = true;
    setPending(true);
    setRefusal(null);
    const option = hasOptions && typeof chosen === "number" ? chosen : null;
    const refused = await onStage(stageOf(act, option, chosen === "answer" ? answer.trim() : null, false, trimmed), updatedAt);
    if (refused !== null) {
      inFlight.current = false;
      setPending(false);
      setRefusal(refused);
      textArea.current?.focus();
    }
  }

  /** The note becomes the own answer, the note cleared, focus in Your answer. */
  function noteAsAnswer() {
    if (inFlight.current) {
      return;
    }
    setAnswer(text);
    setText("");
    setChosen("answer");
    setAnswerMissing(false);
    focusLater(() => answerField.current);
  }

  function keys(event: KeyboardEvent<HTMLElement>) {
    if (heldDown(event) || event.key !== "Enter" || event.nativeEvent.isComposing) {
      return;
    }
    const target = event.target;
    const chord = (event.metaKey || event.ctrlKey) && isTextField(target);
    const onPick = target instanceof HTMLInputElement && target.type === "radio";
    if (chord || (isEnter(event) && (onPick || target === actButton.current))) {
      event.preventDefault();
      void submit();
    }
  }

  return (
    <>
      <div className="dialog-body confirm-body" onKeyDown={keys}>
        {changed && (
          <div key={shown.updated_at} className="notice" role="alert">
            <p className="notice-title">
              <Icon name="alert" />
              <span>{t("inbox.dialog.changed")}</span>
            </p>
            <p>{t("inbox.dialog.changedText")}</p>
          </div>
        )}
        {shown.gist === null ? (
          <p className="dialog-text agent-text" dir="auto">
            {shownConfirmText(shown.summary ?? shown.target_id ?? shown.kind ?? id)}
          </p>
        ) : (
          <ItemLead gist={shown.gist} matters={shown.matters} />
        )}
        <ChangeShown review={shown} />
        {stageOnly && <p className="dialog-text dialog-effect">{wording.effect}</p>}
        {shown.interpretation !== null && (
          // Whatever its kind: the key alone says the change carries a decision (`docs/canon/decision-staging.md` "UI").
          <p className="dialog-text">
            {fill(t("inbox.dialog.interprets", { decision: slot("decision") }), {
              decision: (
                <span className="mono">
                  <bdi>{shownSlot(shown.interpretation.decision)}</bdi>
                </span>
              ),
            })}
          </p>
        )}
        {shown.staged_at !== null && (
          <p className="dialog-text">{fill(t("inbox.dialog.replaces", { at: slot("at") }), { at: <time dateTime={shown.staged_at}>{shown.staged_at}</time> })}</p>
        )}
        <form
          ref={form}
          className="decision-form"
          noValidate
          aria-busy={pending}
          onSubmit={(event) => {
            event.preventDefault();
            void submit();
          }}
        >
          {picks.length > 0 && (
            <fieldset className="option-choice">
              <legend>{hasOptions ? t("inbox.dialog.option") : fill(t("round.answerLegend", { id: slot("id") }), { id: <span className="sr-only">{id}</span> })}</legend>
              {shown.options.map((choice, index) => (
                <label key={`${String(index)}-${choice.label}`} className="option-radio">
                  <input
                    type="radio"
                    name="option"
                    value={index}
                    checked={chosen === index}
                    onChange={() => {
                      setChosen(index);
                    }}
                    data-autofocus={index === 0 ? "" : undefined}
                  />
                  <span className="option-radio-body">
                    <span className="option-radio-label">
                      <span className="mono">[{index}]</span> <bdi>{shownSlot(choice.label)}</bdi>
                      {index === shown.recommendation && <RecommendedMark author={shown.author} />}
                    </span>
                    <span className="option-radio-detail">{choice.effect}</span>
                    <span className="option-radio-detail">{t("inbox.price", { price: choice.price })}</span>
                  </span>
                </label>
              ))}
              {picks.includes("working") && shown.working_answer !== null && (
                <label className="option-radio">
                  <input
                    type="radio"
                    name="option"
                    value="working"
                    checked={chosen === "working"}
                    onChange={() => {
                      setChosen("working");
                    }}
                    data-autofocus={picks[0] === "working" ? "" : undefined}
                  />
                  <span className="option-radio-body">
                    <span className="option-radio-label">{t("round.takeWorking")}</span>
                    <span className="option-radio-detail">
                      <bdi>{shownText(shown.working_answer)}</bdi>
                    </span>
                  </span>
                </label>
              )}
              {takesOwn && (
                <label className="option-radio">
                  <input
                    type="radio"
                    name="option"
                    value="answer"
                    checked={chosen === "answer"}
                    onChange={() => {
                      setChosen("answer");
                    }}
                    data-autofocus={picks[0] === "answer" ? "" : undefined}
                  />
                  <span className="option-radio-body">
                    <span className="option-radio-label">{t("inbox.dialog.ownAnswer")}</span>
                  </span>
                </label>
              )}
            </fieldset>
          )}
          {chosen === "answer" && (
            <OwnAnswerText value={answer} fieldRef={answerField} readOnly={pending} stop={answerMissing && answer.trim() === "" ? t("inbox.dialog.writeAnswer") : null} onChange={setAnswer} />
          )}
          {shown.gist !== null && (
            <AskedFold>
              {shown.summary !== null && <AskedText text={shown.summary} />}
              {shown.working_answer !== null && !recordsWorking && (
                <div className="round-part">
                  <p className="round-label">{t("round.workingAnswer")}</p>
                  <AskedText text={shown.working_answer} />
                </div>
              )}
              {shown.price_of_other !== null && (
                <div className="round-part">
                  <p className="round-label">{t("round.priceOfOther")}</p>
                  <AskedText text={shown.price_of_other} />
                </div>
              )}
            </AskedFold>
          )}
          {act === "accept" && picks.length === 0 && <p className="dialog-text">{t("inbox.dialog.noOptions")}</p>}
          <label className="field-label" htmlFor={textId}>
            {takesOwn ? t("inbox.decision.accept.noteField") : wording.field}
          </label>
          <textarea
            id={textId}
            ref={textArea}
            className="field"
            rows={3}
            value={text}
            readOnly={pending}
            aria-required={wording.required}
            aria-invalid={showMissing}
            aria-describedby={describedBy === "" ? undefined : describedBy}
            data-autofocus={act === "reject" ? "" : undefined}
            onChange={(event) => {
              setText(event.target.value);
              setWarned(false);
            }}
          />
          {takesOwn && (
            // The note's hint and its warning share one cell, as in the decision dialog
            // (docs/features/question-accept-note.md "Acceptance criteria", QA10).
            <div className="note-guide">
              <p id={noteHintId} className={notAnAnswer ? "card-field-hint note-guide-off" : "card-field-hint"}>
                {t("inbox.decision.accept.noteHint")}
              </p>
              <div className="notice note-guide-off" aria-hidden="true" inert>
                <NoteWarning />
              </div>
              <div role="status">
                {notAnAnswer && (
                  <div className="notice">
                    <NoteWarning buttonRef={noteButton} pending={pending} onUse={noteAsAnswer} />
                  </div>
                )}
              </div>
            </div>
          )}
          {showMissing && (
            <p id={missingId} className="field-error" role="alert">
              {wording.missing}
            </p>
          )}
          {needsPick && (
            <p id={pickFirstId} className="note">
              <Icon name="info" />
              <span>{t("inbox.lead.pickFirst")}</span>
            </p>
          )}
        </form>
      </div>
      {refusal !== null && <Refusal error={refusal} heading={t("inbox.dialog.refused")} />}
      <div className="dialog-actions" onKeyDown={keys}>
        <Button
          ref={actButton}
          appearance={act === "reject" ? "danger" : "primary"}
          onClick={(event) => {
            if (!isRepeatClick(event)) {
              void submit();
            }
          }}
          aria-disabled={pending || needsPick}
          aria-describedby={needsPick ? pickFirstId : undefined}
          data-autofocus={act === "accept" && picks.length === 0 ? "" : undefined}
        >
          {pending ? t("inbox.staging") : wording.submit}
        </Button>
        <Button aria-disabled={pending} onClick={onCancel}>
          {t("inbox.dialog.cancel")}
        </Button>
      </div>
    </>
  );
}

/**
 * Phase 2: one read of the question, shown with the login and the effect line as a Confirm shows them.
 * Confirm turns on once the question is drawn and its `updated_at` is the stage answer's, and takes
 * focus; a read of another version says the stage was replaced and keeps it off (FC3). Any refusal
 * keeps the item in the daemon's words, Confirm off until Read again.
 */
function ConfirmStep({
  project,
  id,
  staged,
  team,
  onConfirm,
  onCancel,
}: {
  project: string;
  id: string;
  /** The stage's answer: the version this dialog staged, its `updated_at` the one confirmed. */
  staged: Proposal;
  team: Team;
  /** One confirm; resolves to its refusal, or null once the dialog moved on. */
  onConfirm: (body: ConfirmBody) => Promise<ApiError | null>;
  onCancel: () => void;
}) {
  const t = useTranslate();
  const read = useConfirmRead(project, id);
  const failedRead = useRetainedFailure(read.error, read.isFetching);
  const [refusal, setRefusal] = useState<ApiError | null>(null);
  const [pending, setPending] = useState(false);
  const inFlight = useRef(false);
  const body = useRef<HTMLDivElement>(null);
  const confirmButton = useRef<HTMLButtonElement>(null);
  const cancelButton = useRef<HTMLButtonElement>(null);

  const failure = refusal ?? (failedRead === null ? null : apiErrorOf(failedRead));
  const asked = failedRead === null ? read.data : undefined;
  const replaced = asked !== undefined && asked.updated_at !== staged.updated_at;
  const ready = asked !== undefined && !replaced && failure === null && !lacksDiff(staged) && !read.isFetching && !pending;
  const stale = !pending && !read.isFetching && failure !== null;

  // Until the question is drawn focus waits on the body, where Enter does nothing; then on Confirm.
  useEffect(() => {
    body.current?.focus();
  }, []);
  useEffect(() => {
    if (ready) {
      confirmButton.current?.focus();
    }
  }, [ready]);

  async function submit() {
    if (asked === undefined || !ready || inFlight.current) {
      return;
    }
    inFlight.current = true;
    setPending(true);
    const refused = await onConfirm({ question: asked.question, updated_at: asked.updated_at });
    if (refused !== null) {
      inFlight.current = false;
      setPending(false);
      setRefusal(refused);
    }
  }

  function readAgain() {
    setRefusal(null);
    void read.refetch({ cancelRefetch: false });
    cancelButton.current?.focus();
  }

  function keys(event: KeyboardEvent<HTMLElement>) {
    if (!heldDown(event) && isEnter(event) && event.target === confirmButton.current) {
      event.preventDefault();
      void submit();
    }
  }

  const effect = effectOf(staged, t);
  return (
    <>
      <div ref={body} className="dialog-body confirm-body" role="group" aria-label={t("inbox.confirm.does", { id })} tabIndex={0} onKeyDown={keys}>
        <p className="dialog-text agent-text" dir="auto">
          {shownConfirmText(staged.summary ?? staged.target_id ?? staged.kind ?? id)}
        </p>
        <ChangeShown review={staged} />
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
      {replaced && failure === null && !read.isFetching && (
        <div className="notice" role="alert">
          <p className="notice-title">
            <Icon name="alert" />
            <span>{t("inbox.fast.replaced")}</span>
          </p>
        </div>
      )}
      <div className="dialog-actions" onKeyDown={keys}>
        <Button
          ref={confirmButton}
          appearance={staged.staged?.decision === "reject" ? "danger" : "primary"}
          aria-disabled={!ready}
          onClick={(event) => {
            if (!isRepeatClick(event)) {
              void submit();
            }
          }}
        >
          {fill(t(pending ? "inbox.confirm.confirming" : "inbox.confirm.confirm", { id: slot("id") }), { id: <span className="sr-only">{id}</span> })}
        </Button>
        {stale && <Button onClick={readAgain}>{t("inbox.confirm.readAgain")}</Button>}
        <Button ref={cancelButton} aria-disabled={pending} onClick={onCancel}>
          {t("inbox.dialog.cancel")}
        </Button>
      </div>
    </>
  );
}

/** A confirm answered with notes: "Confirmed.", the notes as text, Confirm gone, focus on Next; Enter goes on, Esc closes. */
function NotesStep({ id, done, onNext, onClose }: { id: string; done: Proposal; onNext: () => void; onClose: () => void }) {
  const t = useTranslate();
  const doneId = useId();
  const next = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    next.current?.focus();
  }, []);

  function keys(event: KeyboardEvent<HTMLElement>) {
    if (!heldDown(event) && isEnter(event) && event.target === next.current) {
      event.preventDefault();
      onNext();
    }
  }

  return (
    <>
      <div id={doneId} className="dialog-body confirm-body" role="group" aria-label={t("inbox.confirm.did", { id })} tabIndex={0} onKeyDown={keys}>
        <p className="dialog-text confirm-done">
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
      <div className="dialog-actions" onKeyDown={keys}>
        <Button
          ref={next}
          appearance="primary"
          aria-describedby={doneId}
          onClick={(event) => {
            if (!isRepeatClick(event)) {
              onNext();
            }
          }}
        >
          {t("inbox.fast.next")}
        </Button>
        <Button onClick={onClose}>{t("inbox.dialog.close")}</Button>
      </div>
    </>
  );
}

/**
 * The walk to the next item stopped on a read that failed: the daemon's words, nothing sent for that
 * item; Read again walks once more, Close or Esc closes.
 */
function StuckStep({ failed, onRetry, onClose }: { failed: WalkFailure; onRetry: () => void; onClose: () => void }) {
  const t = useTranslate();
  const again = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    again.current?.focus();
  }, []);

  function keys(event: KeyboardEvent<HTMLElement>) {
    heldDown(event);
  }

  return (
    <>
      <div className="dialog-body confirm-body" onKeyDown={keys}>
        <Refusal error={failed.error} heading={t("inbox.fast.walkFailed", { id: failed.id })} />
      </div>
      <div className="dialog-actions" onKeyDown={keys}>
        <Button
          ref={again}
          appearance="primary"
          onClick={(event) => {
            if (!isRepeatClick(event)) {
              onRetry();
            }
          }}
        >
          {t("inbox.confirm.readAgain")}
        </Button>
        <Button onClick={onClose}>{t("inbox.dialog.close")}</Button>
      </div>
    </>
  );
}

/**
 * The Inbox's fast dialog (docs/features/inbox-fast-confirm.md): Shift+A or Shift+R, or a Shift+click on
 * Accept or Reject, opens it on the selected item. It stages the person's choice (one `POST …/decision`);
 * where `team` lists `confirm` and the item has no agent task, it reads the question (one
 * `GET …/confirm`) and, on the person's Confirm, sends one `POST …/confirm` with the read's two strings;
 * else the stage is all it does. Then it shows the next item of the list as it stood at the click, past
 * drift items and, where it confirms, items with an agent task, in phase 1, nothing sent for it until
 * the person acts (Q1); none left, it closes.
 *
 * Each item says its outcome once through the notifications (docs/features/ui-notifications.md): a stage
 * it goes on to confirm is listed only; a confirm, or a stage-only item, is a success toast linking the
 * item, naming the items passed, and `inbox.fast.none` after the last; a confirm with notes stays in the
 * dialog, listed as a notice, no toast; a refusal stays in the dialog, listed, no toast. One call at a
 * time: while a call or the walk to the next item is out, no key or click acts and Esc does nothing.
 */
export function FastDecision({
  project,
  act,
  id: openedId,
  opened,
  order,
  team,
  onShow,
  onClose,
}: {
  project: string;
  act: FastAct;
  /** The selected item. */
  id: string;
  /** Its review document as opened; a re-read never pulls the dialog away. */
  opened: Proposal;
  /** The IDs of the list as shown at the click, in its order and filter. */
  order: readonly string[];
  /** This login's `[team]` row where it lists `confirm`; null: the dialog stages only (a local daemon among them). */
  team: Team | null;
  /** The dialog shows `id` now: the route and the list follow it. */
  onShow: (id: string) => void;
  /** The dialog closes: `gone` the item it confirmed and the route still names, `end` true when none is left. */
  onClose: (gone: string | null, end: boolean) => void;
}) {
  const t = useTranslate();
  const announce = useAnnounce();
  const [acting] = useActing();
  const stage = useStageDecision(project);
  const write = useConfirmProposal(project);
  const reads = useNextReads(project);
  const [list] = useState(order);
  const [item, setItem] = useState<{ id: string; review: Proposal }>({ id: openedId, review: opened });
  const [step, setStep] = useState<Step>({ phase: "choose" });
  /** Bumped per item shown: each step of each item is a component of its own. */
  const [round, setRound] = useState(0);
  /** A call or the walk to the next item is out: nothing else acts, and Esc does nothing. */
  const busy = useRef(false);
  const mounted = useRef(false);

  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
    };
  }, []);

  const linkOf = (id: string) => sectionHash(project, "inbox", id);
  /** The item's stage is all the dialog does for it: no confirm here, or an agent task's item (a terminal's). */
  const stageOnlyOf = (review: Proposal) => team === null || review.task_id !== null;
  /** The walk passes it: a drift item, or, where the dialog confirms, one with an agent task. Both keys are fixed when the item is raised. */
  const passes = (review: Proposal) => review.drift !== null || (team !== null && review.task_id !== null);

  /**
   * The first item after `from` in the list as it stood at the click that the dialog decides: past one
   * the inbox no longer lists, past a drift item and, where the dialog confirms, past one with an agent
   * task, each of those two named. Reads alone: an item the cache already holds as one to pass is passed
   * unread (its `drift` and `task_id` never change); the one shown next is read anew. `end` when none is
   * left; a read that fails stops the walk, `failed` naming it.
   */
  async function seek(from: string): Promise<{ next: Proposal | null; passed: string[]; end: boolean; failed: WalkFailure | null }> {
    const passed: string[] = [];
    for (const id of list.slice(list.indexOf(from) + 1)) {
      if (!reads.listed(id)) {
        continue;
      }
      const known = reads.known(id);
      if (known !== undefined && known.id !== null && passes(known)) {
        passed.push(id);
        continue;
      }
      let review: Proposal;
      try {
        review = await reads.review(id);
      } catch (error) {
        return { next: null, passed, end: false, failed: { id, error: apiErrorOf(error) } };
      }
      if (review.id === null) {
        continue;
      }
      if (passes(review)) {
        passed.push(id);
        continue;
      }
      return { next: review, passed, end: false, failed: null };
    }
    return { next: null, passed, end: true, failed: null };
  }

  /** The words after an item's own: the items passed, and that none is left. */
  function afterWords(passed: readonly string[], end: boolean): Said[] {
    return [...(passed.length > 0 ? [{ key: "inbox.fast.passed", values: { ids: passed.join(", ") } } as const] : []), ...(end ? [{ key: "inbox.fast.none" } as const] : [])];
  }

  /**
   * Goes on from `from`: walks to the next item, then says the outcome of `from` once (`told`, a toast),
   * or, after a confirm with notes already listed, speaks only what the walk found; then shows the next
   * item in phase 1, or closes when none is left. A read that stopped the walk is said in the toast, a
   * notice, in the daemon's words; a door's 401 in its step-up words and its login page, live only, never
   * a byte of its body (`docs/canon/ui-client.md` "The door's link"); the dialog stays on it with Read
   * again. `gone`: `from` was confirmed, out of the inbox.
   */
  async function advance(from: string, told: Told | null, gone: boolean) {
    busy.current = true;
    const { next, passed, end, failed } = await seek(from);
    const after = afterWords(passed, end);
    let stopped: Pick<Notice, "words" | "daemon" | "door"> = { words: [], daemon: [] };
    if (failed !== null) {
      const refused = refusalOf(failed.error, [{ key: "inbox.fast.walkFailedSaid", values: { id: failed.id, message: failed.error.message } }]);
      stopped = "door" in refused ? { ...refused, words: [{ key: "inbox.fast.walkFailed", values: { id: failed.id } }, ...refused.words] } : refused;
    }
    if (told !== null) {
      notify({
        project,
        ...told,
        tone: failed !== null && told.tone === "success" ? "notice" : told.tone,
        words: [...told.words, ...after, ...stopped.words],
        daemon: [...(told.daemon ?? []), ...(stopped.daemon ?? [])],
        door: stopped.door ?? null,
        toast: true,
        link: linkOf(from),
      });
    } else if (after.length > 0 && mounted.current) {
      announce(sayAll(after, t));
    }
    busy.current = false;
    if (!mounted.current) {
      return;
    }
    if (failed !== null) {
      setStep({ phase: "stuck", failed, gone });
      return;
    }
    if (next === null || next.id === null) {
      onClose(gone ? from : null, end);
      return;
    }
    onShow(next.id);
    setItem({ id: next.id, review: next });
    setStep({ phase: "choose" });
    setRound((value) => value + 1);
  }

  /** One stage of `id`: a refusal stays in the dialog, listed; a stage confirmed here goes to its question, else on. */
  async function stageIt(id: string, choice: StageChoice, updatedAt: string): Promise<ApiError | null> {
    busy.current = true;
    let answer: Proposal;
    try {
      answer = await stage.mutateAsync(withActing({ id, stage: choice, updatedAt }, actingName(acting)));
    } catch (error) {
      busy.current = false;
      const refusal = apiErrorOf(error);
      const words: Said[] = [{ key: "inbox.stageRefusedSaid", values: { id, message: refusal.message } }];
      if (mounted.current) {
        listRefusal(project, refusal, words, linkOf(id));
      } else {
        notify({ project, ...refusalOf(refusal, words), tone: "error", toast: true, link: linkOf(id) });
      }
      return refusal;
    }
    const command = confirmCommand(choice.decision, id);
    if (!stageOnlyOf(answer)) {
      // Listed only: the dialog's own next step, the question, says it (no stage toast).
      notify({ project, words: [stagedSaid(id, choice.decision, answer)], tone: "success", toast: false, silent: true, command, link: linkOf(id) });
      busy.current = false;
      if (mounted.current) {
        setStep({ phase: "confirm", staged: answer });
      }
      return null;
    }
    const verb: Said = { key: choice.decision === "approve" ? "inbox.decision.accept.verb" : "inbox.decision.reject.verb" };
    const confirm: Said = command === null ? { key: "inbox.confirmOnTerminal" } : { key: "inbox.confirmCommand", values: { command } };
    await advance(id, { words: [{ key: "inbox.fast.stage", values: { verb, id, confirm } }], tone: "success", command }, false);
    return null;
  }

  /** One confirm of `id` with the read's two strings: a refusal stays in the dialog, listed; notes stay to be read; else on. */
  async function confirmIt(id: string, body: ConfirmBody): Promise<ApiError | null> {
    busy.current = true;
    let answered: Proposal;
    try {
      answered = await write.mutateAsync({ id, body });
    } catch (error) {
      busy.current = false;
      const refused = apiErrorOf(error);
      const words: Said[] = [{ key: "inbox.confirm.refusedSaid", values: { heading: headingKey(refused), id, message: refused.message } }];
      if (mounted.current) {
        listRefusal(project, refused, words, linkOf(id));
      } else {
        notify({ project, ...refusalOf(refused, words), tone: "error", toast: true, link: linkOf(id) });
      }
      return refused;
    }
    const told: Told = { words: [confirmedSaid(id, answered)], tone: toneOf({ refused: false, notes: answered.notes }), daemon: answered.notes, commit: answered.applied_commit };
    if (answered.notes.length > 0 && mounted.current) {
      // Important information is read: the dialog says the notes, listed as a notice, no toast.
      notify({ project, ...told, toast: false, silent: true, link: linkOf(id) });
      busy.current = false;
      setStep({ phase: "notes", done: answered });
      return null;
    }
    await advance(id, told, true);
    return null;
  }

  function close() {
    if (!busy.current) {
      onClose(step.phase === "notes" || (step.phase === "stuck" && step.gone) ? item.id : null, false);
    }
  }

  const key = `${item.id}-${String(round)}`;
  return (
    <Dialog title={wordingOf(act, item.id, t).title} onClose={close} className="confirm-dialog fast-decision">
      {step.phase === "choose" && (
        <ChooseStep
          key={key}
          project={project}
          id={item.id}
          act={act}
          opened={item.review}
          stageOnly={stageOnlyOf(item.review)}
          onStage={(choice, updatedAt) => stageIt(item.id, choice, updatedAt)}
          onCancel={close}
        />
      )}
      {step.phase === "confirm" && team !== null && (
        <ConfirmStep key={key} project={project} id={item.id} staged={step.staged} team={team} onConfirm={(body) => confirmIt(item.id, body)} onCancel={close} />
      )}
      {step.phase === "notes" && (
        <NotesStep
          key={key}
          id={item.id}
          done={step.done}
          onNext={() => {
            if (!busy.current) {
              void advance(item.id, null, true);
            }
          }}
          onClose={close}
        />
      )}
      {step.phase === "stuck" && (
        <StuckStep
          key={key}
          failed={step.failed}
          onRetry={() => {
            if (!busy.current) {
              void advance(item.id, null, step.gone);
            }
          }}
          onClose={close}
        />
      )}
    </Dialog>
  );
}
