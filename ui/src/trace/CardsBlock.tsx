import { useRef, useState, type ReactNode } from "react";
import { apiErrorOf } from "../api/client";
import { useCard, useTrace } from "../api/queries";
import type { CardWrite, ShownNode, TraceCard, TraceDocument, TraceUse } from "../api/types";
import { sectionHash } from "../app/routes";
import { useAllowed } from "../board/acting";
import { DocLink } from "../doc/DocLink";
import { ActOff } from "../board/ActOff";
import { ClearCardDialog, ClearGroupDialog, NewCardDialog } from "../board/CardDialogs";
import { isCard } from "../board/CardPanel";
import { canClear, cardStateLook, isMarked } from "../board/labels";
import { countsText, lastReadWords, rollupLook } from "../flow/labels";
import { useTranslate } from "../i18n";
import { fill, slot } from "../i18n/fill";
import { notify, toneOf, type Said } from "../ui/notify";
import { Badge } from "../ui/Badge";
import { Button } from "../ui/Button";
import { Icon } from "../ui/Icon";
import { ErrorPanel, Skeleton } from "../ui/states";
import { shownSlot } from "../ui/text";
import { useFocusLater } from "../ui/useFocusLater";
import { useRetainedFailure } from "../ui/useRetainedFailure";
import { useRetryFocus } from "../ui/useRetryFocus";
import { holderRow } from "./holderRow";

/** A Clear asked for: the card, the button to go back to; `asked` counts the presses, so a read that failed is read again. */
interface Clearing {
  card: TraceCard;
  trigger: HTMLElement;
  asked: number;
}

/** Each card of a read once: a card on two rows keeps the mark that says something, one a person can clear before any. */
function cardsOf(trace: TraceDocument): TraceCard[] {
  const held = new Map<string, TraceCard>();
  for (const card of trace.nodes.flatMap((node) => node.cards)) {
    const seen = held.get(card.id);
    if (seen === undefined || (isMarked(card) && !isMarked(seen)) || (canClear(card) && !canClear(seen))) {
      held.set(card.id, card);
    }
  }
  return [...held.values()];
}

/** Each node using this one once, what it holds using it included. */
function usesOf(trace: TraceDocument): TraceUse[] {
  return [...new Map(trace.nodes.flatMap((node) => node.uses).map((use) => [use.id, use])).values()];
}

/** A dialog's keys stay in the dialog: the view around the block has Esc and `?` of its own. */
function OwnKeys({ children }: { children: ReactNode }) {
  return (
    <div
      onKeyDown={(event) => {
        event.stopPropagation();
      }}
    >
      {children}
    </div>
  );
}

/** One card: its title, a link to the Board, the word for where it stands, where it is, Clear on a suspect one, idle as a hub's `allowed` says. */
function CardLine({ project, card, clears, onClear }: { project: string; card: TraceCard; clears: boolean; onClear: (card: TraceCard, trigger: HTMLElement) => void }) {
  const t = useTranslate();
  return (
    <li className="cards-line">
      <a className="cards-line-title" href={sectionHash(project, "board", card.id)}>
        <span className="mono cards-line-id">{card.id}</span> <bdi>{shownSlot(card.title)}</bdi>
      </a>
      <Badge look={cardStateLook(card, t)} />
      <span className="muted cards-line-place">
        <bdi>{shownSlot(`${card.flow}/${card.column}`)}</bdi>
      </span>
      {canClear(card) && (
        <Button
          aria-disabled={!clears}
          onClick={(event) => {
            if (clears) {
              onClear(card, event.currentTarget);
            }
          }}
        >
          {fill(t("trace.clear", { id: slot("id") }), { id: <span className="sr-only">{card.id}</span> })}
        </Button>
      )}
    </li>
  );
}

/** A Clear reads its card first: the dialog goes on the revision read now. A card that cannot be read says so, in the daemon's words. */
function ClearCard({ project, clearing, onClose, onDone }: { project: string; clearing: Clearing; onClose: () => void; onDone: (answer: CardWrite) => void }) {
  const t = useTranslate();
  const read = useCard(project, clearing.card.id);
  const answer = read.data;
  if (answer === undefined || !isCard(answer)) {
    const reason = read.error === null ? answer?.reason : apiErrorOf(read.error).message;
    return reason === undefined ? (
      <Skeleton label={t("trace.cardReading", { id: clearing.card.id })} lines={1} />
    ) : (
      <p className="note" role="alert">
        <Icon name="alert" />
        <span>{fill(t("trace.cardFailed", { id: clearing.card.id, reason: slot("reason") }), { reason: <span lang="en">{reason}</span> })}</span>
      </p>
    );
  }
  return (
    <OwnKeys>
      <ClearCardDialog project={project} card={answer} on={clearing.card.on} onClose={onClose} onDone={onDone} />
    </OwnKeys>
  );
}

/**
 * A node's cards (docs/features/trace-views.md "A node's cards"), beside it in the Spec tree and the
 * document view: `getTrace(ref)`'s rollup, each card with its mark, linked to the Board, the nodes using
 * it, New card. A suspect card takes its Clear here, the dialog of the Board; a group's block adds
 * Clear all, no effect only. Nothing here is counted: a group says the counts served for it. On a hub
 * Clear and Clear all stand idle where `allowed` omits them (`docs/features/hub-team.md`). In the
 * document view (`section` "doc") a using node opens as a document and the head holds New card, so
 * `newCard` is off (docs/features/doc-modal.md "Acceptance criteria", DM-12). Its state is the row of
 * `holder`, the node `nodeRef` resolved to, so a REF written as an alias reads as its canonical ID does.
 */
export function CardsBlock({
  project,
  nodeRef,
  holder,
  section,
  heading: Heading,
  newCard = true,
}: {
  project: string;
  nodeRef: string;
  /** The node `nodeRef` resolved to: its row is found by its ID, else its path. */
  holder: Pick<ShownNode, "id" | "path">;
  section: "flow" | "tree" | "doc";
  heading: "h2" | "h3" | "h4";
  newCard?: boolean;
}) {
  const t = useTranslate();
  const read = useTrace(project, { ref: nodeRef });
  const failure = useRetainedFailure(read.error, read.isFetching);
  const allows = useAllowed(project);
  const focusLater = useFocusLater();
  const [creating, setCreating] = useState(false);
  const [clearing, setClearing] = useState<Clearing | null>(null);
  const [clearingAll, setClearingAll] = useState(false);
  const presses = useRef(0);
  const title = useRef<HTMLHeadingElement>(null);
  const newButton = useRef<HTMLButtonElement>(null);
  const allButton = useRef<HTMLButtonElement>(null);
  const retried = useRetryFocus(read.dataUpdatedAt === 0 ? undefined : read.dataUpdatedAt, () => title.current);

  function retry() {
    retried();
    void read.refetch({ cancelRefetch: false });
  }

  function backTo(target: HTMLElement | null) {
    focusLater(() => (target?.isConnected === true ? target : title.current));
  }

  /**
   * A Clear's outcome: the card's mark goes from the list, so it is listed only; with the daemon's notes,
   * a notice toast holding them (docs/features/ui-notifications.md "Description and interactions", 6, row 15).
   */
  function told(words: Said, notes: readonly string[], card: string | null) {
    notify({ project, words: [words], tone: toneOf({ refused: false, notes }), toast: notes.length > 0, daemon: notes, link: card === null ? null : sectionHash(project, "board", card) });
  }

  function afterClear(answer: CardWrite, trigger: HTMLElement) {
    setClearing(null);
    backTo(trigger);
    told(answer.id === null ? { key: "trace.clearedCard" } : { key: "trace.cleared", values: { id: answer.id } }, answer.notes, answer.id);
  }

  let body: ReactNode;
  const trace = read.data;
  if (trace === undefined) {
    body =
      failure === null ? (
        <Skeleton label={t("trace.reading", { ref: nodeRef })} lines={2} />
      ) : (
        <ErrorPanel
          title={t("trace.failed", { ref: nodeRef })}
          message={apiErrorOf(failure).message}
          retrying={read.isFetching}
          attempt={read.errorUpdateCount}
          onRetry={retry}
        />
      );
  } else if (trace.reason !== null) {
    body = (
      <p className="verbatim" lang="en">
        {trace.reason}
      </p>
    );
  } else {
    const row = holderRow(trace, holder);
    const cards = cardsOf(trace);
    const uses = usesOf(trace);
    const group = trace.nodes.length > 1;
    const clearable = cards.filter(canClear).length;
    const clearsAll = allows("group_clear");
    body = (
      <>
        {/* A state read before a failure is no state now: the failure line below speaks for what stands under it. */}
        {read.error === null &&
          (row === undefined ? (
            <p className="cards-state muted">{t("trace.noRow", { ref: nodeRef })}</p>
          ) : (
            <p className="cards-state">{group ? countsText(row.counts, t) : <Badge look={rollupLook(row.rollup, t)} />}</p>
          ))}
        {trace.notes.length > 0 && (
          <ul className="note-list" aria-label={t("trace.notes", { ref: nodeRef })}>
            {trace.notes.map((note, index) => (
              <li key={`${String(index)}-${note}`} lang="en">
                {note}
              </li>
            ))}
          </ul>
        )}
        {read.error !== null && (
          <div className="flow-failed">
            <p className="note" role="alert">
              <Icon name="alert" />
              <span>
                {fill(t("trace.failedAgain", { ref: nodeRef, message: slot("message") }), { message: <span lang="en">{apiErrorOf(read.error).message}</span> })}
                <br />
                {lastReadWords(t)}
              </span>
            </p>
            <Button icon="retry" aria-disabled={read.isFetching} onClick={read.isFetching ? undefined : retry}>
              <span>{read.isFetching ? t("ui.retrying") : t("ui.retry")}</span>
            </Button>
          </div>
        )}
        {cards.length === 0 && row !== undefined && <p className="muted">{t("trace.none")}</p>}
        {cards.length > 0 && (
          <ul className="cards-lines" aria-label={t("trace.cardsOf", { ref: nodeRef })}>
            {cards.map((shown) => (
              <CardLine
                key={shown.id}
                project={project}
                card={shown}
                clears={allows("clear")}
                onClear={(card, trigger) => {
                  presses.current += 1;
                  setClearing({ card, trigger, asked: presses.current });
                }}
              />
            ))}
          </ul>
        )}
        {clearable > 0 && !allows("clear") && <ActOff act="clear" />}
        {uses.length > 0 && (
          <>
            <p className="field-label">{t("trace.usedBy")}</p>
            <ul className="cards-lines" aria-label={t("trace.usingOf", { ref: nodeRef })}>
              {uses.map((use) => (
                <li key={use.id} className="cards-line">
                  {section === "doc" ? (
                    <DocLink className="mono cards-line-title" project={project} docRef={use.id}>
                      <bdi>{shownSlot(use.id)}</bdi>
                    </DocLink>
                  ) : (
                    <a className="mono cards-line-title" href={sectionHash(project, section, use.id)}>
                      <bdi>{shownSlot(use.id)}</bdi>
                    </a>
                  )}
                  <Badge look={rollupLook(use.rollup, t)} />
                  <span className="muted cards-line-place">{t("trace.usesCards", { count: use.cards })}</span>
                </li>
              ))}
            </ul>
          </>
        )}
        {group && clearable > 0 && (
          <p className="cards-actions">
            <Button
              ref={allButton}
              aria-haspopup="dialog"
              aria-disabled={!clearsAll}
              onClick={() => {
                if (clearsAll) {
                  setClearingAll(true);
                }
              }}
            >
              {t("trace.clearAll")}
            </Button>
          </p>
        )}
        {group && clearable > 0 && !clearsAll && <ActOff act="group_clear" />}
        {clearingAll && (
          <OwnKeys>
            <ClearGroupDialog
              project={project}
              group={nodeRef}
              cards={clearable}
              onClose={() => {
                setClearingAll(false);
                backTo(allButton.current);
              }}
              onDone={(answer) => {
                setClearingAll(false);
                backTo(allButton.current);
                told({ key: "trace.clearedGroup", values: { count: answer.cleared.length, group: answer.group } }, answer.notes, null);
              }}
            />
          </OwnKeys>
        )}
      </>
    );
  }

  return (
    <section className="cards-block" aria-label={t("trace.title")}>
      <div className="cards-head">
        <Heading ref={title} tabIndex={-1} className="card-section-title">
          {t("trace.title")}
        </Heading>
        {newCard && (
          <Button
            ref={newButton}
            appearance="subtle"
            icon="cardNew"
            aria-haspopup="dialog"
            onClick={() => {
              setCreating(true);
            }}
          >
            <span>{t("trace.newCard")}</span>
          </Button>
        )}
      </div>
      {body}
      {clearing !== null && (
        <ClearCard
          key={clearing.asked}
          project={project}
          clearing={clearing}
          onClose={() => {
            setClearing(null);
            backTo(clearing.trigger);
          }}
          onDone={(answer) => {
            afterClear(answer, clearing.trigger);
          }}
        />
      )}
      {creating && (
        <OwnKeys>
          <NewCardDialog
            project={project}
            target={nodeRef}
            onClose={() => {
              setCreating(false);
              backTo(newButton.current);
            }}
            onDone={({ id }) => {
              setCreating(false);
              backTo(newButton.current);
              if (id !== null) {
                // The card is on the Board, not here: a toast linking it (row 14).
                notify({ project, words: [{ key: "trace.created", values: { id } }], tone: "success", toast: true, link: sectionHash(project, "board", id) });
              }
            }}
          />
        </OwnKeys>
      )}
    </section>
  );
}
