import type { InboxEntry } from "../api/types";
import { searchText } from "../ui/idText";

/** Text compared by the filter: NFC, lower case, so composed and decomposed forms match. */
export function fold(text: string): string {
  return text.normalize("NFC").toLowerCase();
}

/**
 * Whether an inbox entry's ID, gist, summary, rationale, kind, branch, targets, severity, status or
 * record hold the query's search text: a typed or pasted ID with what clings to it cleaned, else the
 * query trimmed (docs/features/ui-ergonomics.md "Description and interactions", 5).
 */
export function matchesFilter(proposal: InboxEntry, query: string): boolean {
  const needle = fold(searchText(query));
  if (needle === "") {
    return true;
  }
  const haystack = [
    proposal.id,
    proposal.gist,
    proposal.summary,
    proposal.rationale,
    proposal.kind,
    proposal.branch,
    proposal.severity,
    proposal.status,
    proposal.record_id,
    ...proposal.target_ids,
  ]
    .filter((part): part is string => part !== null)
    .join("\n");
  return fold(haystack).includes(needle);
}
