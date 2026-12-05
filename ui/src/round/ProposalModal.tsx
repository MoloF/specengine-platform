import { useProjectName, useProposal } from "../api/queries";
import { homeHash, sectionHash } from "../app/routes";
import { useTranslate } from "../i18n";
import { fill, slot } from "../i18n/fill";
import { statusLozenge } from "../inbox/labels";
import { proposalDetails, ProposalMain } from "../inbox/ProposalCard";
import { ProposalSummary } from "../inbox/ProposalSummary";
import { targetsOf } from "../inbox/targets";
import { citedLinks } from "../markdown/CitedText";
import { Breadcrumbs, type Crumb } from "../ui/Breadcrumbs";
import { Button, buttonClasses } from "../ui/Button";
import { Dialog } from "../ui/Dialog";
import { Icon } from "../ui/Icon";
import { IssueView } from "../ui/IssueView";
import { Lozenge } from "../ui/Lozenge";
import { PropertyList } from "../ui/PropertyList";
import { useNow } from "../ui/useNow";

// Questions' item modal (docs/features/ui-ergonomics.md "Description and interactions", 6): the
// `proposal` pair of `#/<p>/questions`, over the sheet, which stays mounted and inert beneath. It reads
// the item's review document (`useProposal`, re-read as the Inbox pane's is, so an item decided
// meanwhile shows its new status) and draws the Inbox pane's work item to read: the title, the status,
// Details and the review's body. It decides nothing: no decision bar, no staged choice's Unstage or
// Confirm, no References or Comments; "Open in Inbox" in its head is where the acts are. An unknown ID
// says so; a failed read shows the daemon's words and Retry. Focus starts on its title; Esc, Close and
// the scrim close it, as a work item's modal does.

/** A plain function: no other proposal is selected here. */
function selectNothing(): void {
  return undefined;
}

export function ProposalModal({ project, id, onClose }: { project: string; id: string; onClose: () => void }) {
  const t = useTranslate();
  const review = useProposal(project, id);
  const projectName = useProjectName(project);
  const now = useNow();
  const unknown = review.data !== undefined && review.data.id === null;
  const reviewed = review.data === undefined || review.data.id === null ? undefined : review.data;
  const crumbs: Crumb[] = [
    { key: "project", label: projectName, href: homeHash(project) },
    { key: "questions", label: t("round.title"), href: sectionHash(project, "questions") },
    { key: "proposal", label: id, mono: true },
  ];
  const tools = (
    <>
      <a className={buttonClasses("subtle", "compact")} href={sectionHash(project, "inbox", id)}>
        <Icon name="inbox" />
        <span>{fill(t("round.openInInbox", { id: slot("id") }), { id: <span className="sr-only">{t("round.openInInboxId", { id })}</span> })}</span>
      </a>
      <Button appearance="subtle" spacing="compact" icon="rejected" onClick={onClose}>
        <span>{t("ui.close")}</span>
      </Button>
    </>
  );
  const status = reviewed?.status ?? null;

  return (
    <Dialog
      title={<bdi>{reviewed === undefined ? id : <ProposalSummary proposal={reviewed} links={citedLinks(project, reviewed.cited)} />}</bdi>}
      onClose={onClose}
      className="proposal-modal"
      closeOnScrim
      focusTitle
      frame={(heading) => (
        <IssueView
          breadcrumbs={<Breadcrumbs items={crumbs} />}
          tools={tools}
          title={heading}
          meta={status === null ? null : <Lozenge {...statusLozenge(status, t)} />}
          main={
            unknown ? (
              <p className="note" role="status">
                <Icon name="info" />
                <span>{t("inbox.unknown", { id })}</span>
              </p>
            ) : (
              <ProposalMain project={project} id={id} targets={reviewed === undefined ? [] : targetsOf(reviewed)} review={review} others={[]} now={now} onSelect={selectNothing} />
            )
          }
          side={reviewed === undefined ? null : <PropertyList label={t("inbox.card.details")} items={proposalDetails(project, reviewed, reviewed, t)} />}
        />
      )}
    />
  );
}
