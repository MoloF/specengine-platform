import { lazy, Suspense, useEffect, useRef, type KeyboardEvent } from "react";
import { useRound } from "../api/queries";
import { closeProposal, forgetProposal } from "../app/location";
import { aboutOf } from "../app/sections";
import { useConfirmer } from "../board/acting";
import { useTranslate } from "../i18n";
import { useOpenShortcuts } from "../app/shortcuts";
import { hasModifier, isTextField } from "../ui/keys";
import { Skeleton } from "../ui/states";
import { useFocusLater } from "../ui/useFocusLater";
import { useRoundEntry, type RoundMemory } from "./memory";

/** The sheet, its drafts and their POST arrive in a chunk of their own; the heading stays put meanwhile. */
const RoundScreen = lazy(() => import("./RoundScreen").then((module) => ({ default: module.RoundScreen })));

/** An item's read-only modal, a chunk of its own, loaded only when one opens (docs/features/ui-ergonomics.md "Rules and edge cases"). */
const ProposalModal = lazy(() => import("./ProposalModal").then((module) => ({ default: module.ProposalModal })));

/** An item's "Open in Inbox" on the sheet, if it is drawn. */
function openLinkOf(id: string): HTMLElement | null {
  const item = Array.from(document.querySelectorAll<HTMLElement>(".questions-view [data-item]")).find((element) => element.dataset.item === id);
  return item?.querySelector<HTMLElement>(".round-open") ?? null;
}

/**
 * Questions (`#/<project>/questions`, `docs/features/ui-round.md`): the open questions and
 * discrepancies on one sheet, in round order, answered here and staged at once; each answer is
 * confirmed on a terminal by `spec round answer --staged`, one `[y/N]` each (ADR-0035, ADR-0038), or,
 * where `allowed` lists `confirm`, here by its own Confirm, as the about line says then. One
 * `getRound` on entering, read again on every proposal or task event (useLiveQueue). No hotkey
 * answers or stages (W-18): `?` lists the keys, as on every screen. The route's `proposal` pair opens
 * that item's read-only modal over the sheet, which stays mounted beneath, its drafts kept; once it
 * is gone focus goes back to the item's "Open in Inbox", else the view's heading
 * (docs/features/ui-ergonomics.md "Description and interactions", 6).
 */
export function QuestionsView({ project, memory, proposal = null }: { project: string; memory: RoundMemory; proposal?: string | null }) {
  const t = useTranslate();
  const openShortcuts = useOpenShortcuts();
  const focusLater = useFocusLater();
  const { limit } = useRoundEntry(memory, project);
  const round = useRound(project, limit);
  const confirms = useConfirmer(project) !== null;
  const heading = useRef<HTMLHeadingElement>(null);
  const shownBefore = useRef(proposal);

  // A modal this view finds open as it mounts came by URL or history: no entry of this page's to go back to.
  useEffect(() => {
    forgetProposal();
  }, []);

  useEffect(() => {
    const was = shownBefore.current;
    shownBefore.current = proposal;
    if (was !== null && was !== proposal) {
      forgetProposal();
      if (proposal === null) {
        focusLater(() => openLinkOf(was) ?? heading.current);
      }
    }
  }, [proposal, focusLater]);

  function onKeyDown(event: KeyboardEvent<HTMLElement>) {
    if (event.defaultPrevented || hasModifier(event) || isTextField(event.target)) {
      return;
    }
    if (event.key === "?") {
      event.preventDefault();
      openShortcuts();
    }
  }

  return (
    <section
      className="view questions-view"
      aria-labelledby="questions-title"
      aria-busy={round.data === undefined && round.error === null}
      onKeyDown={onKeyDown}
    >
      <header className="view-head">
        <h1 ref={heading} id="questions-title" tabIndex={-1}>
          {t("round.title")}
        </h1>
        {/* A hub that confirms here says so; elsewhere each staged answer is asked again on a terminal (UE9). */}
        <p className="view-about">{t(confirms ? "round.aboutHub" : "round.about", { about: aboutOf("questions", t) })}</p>
      </header>
      <Suspense fallback={<Skeleton label={t("round.loading", { project })} lines={5} />}>
        <RoundScreen project={project} round={round} memory={memory} />
      </Suspense>
      {proposal !== null && (
        <Suspense key={proposal} fallback={null}>
          <ProposalModal project={project} id={proposal} onClose={closeProposal} />
        </Suspense>
      )}
    </section>
  );
}
