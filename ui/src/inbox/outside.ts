import type { OutsideStage } from "../api/queries";
import { sectionHash } from "../app/routes";
import type { Notice } from "../ui/notify";
import { utcStamp } from "../ui/time";

/**
 * A stage changed outside this tab (`docs/canon/decision-staging.md` "UI", "Threat model"): the live
 * tail named a stage or an unstage no write of this tab made. Who made it is unknowable; the owner
 * checks the choice before confirming it. A warning toast on every screen, sticky, spoken
 * assertively, with Show and Dismiss; the next change replaces it, and it is no act of this tab, so
 * nothing is listed (docs/features/ui-notifications.md "Description and interactions", 6, row 16).
 */
export function outsideNotice(change: OutsideStage): Notice {
  const { project, id, stagedAt } = change;
  return {
    project,
    tone: "warning",
    toast: true,
    listed: false,
    slot: "outside-stage",
    words:
      stagedAt === null
        ? [{ key: "inbox.outside.removed", values: { id } }, { key: "inbox.outside.nothing" }]
        : [{ key: "inbox.outside.changed", values: { id } }, { key: "inbox.outside.staged", values: { at: utcStamp(stagedAt) } }],
    link: sectionHash(project, "inbox", id),
    linkLabel: { key: "inbox.outside.show", values: { id } },
  };
}
