import { useQueryClient } from "@tanstack/react-query";
import { useClient } from "./provider";
import { queryKeys } from "./queries";
import type { Inbox, Proposal } from "./types";

/**
 * The reads the Inbox's fast dialog walks to the next item with
 * (docs/features/inbox-fast-confirm.md "Description and interactions", Advance), in a module of its own so
 * they arrive with the dialog's chunk: reads alone, nothing sent for any item. `review` reads a
 * proposal's review document anew through the cache the Inbox's card shares (its `drift` and `task_id`
 * say whether the dialog passes it; its `updated_at` is what a stage is sent against); `known` the one the
 * cache holds, of any age, unread; `listed` says
 * whether the inbox as last read still lists an ID, true while none is read.
 */
export function useNextReads(project: string): { review: (id: string) => Promise<Proposal>; known: (id: string) => Proposal | undefined; listed: (id: string) => boolean } {
  const client = useClient();
  const queryClient = useQueryClient();
  return {
    review: (id) => queryClient.query({ queryKey: queryKeys.proposal(project, id), queryFn: ({ signal }) => client.getProposal(project, id, signal) }),
    known: (id) => queryClient.getQueryData<Proposal>(queryKeys.proposal(project, id)),
    listed: (id) => {
      const inbox = queryClient.getQueryData<Inbox>(queryKeys.inbox(project));
      return inbox === undefined || inbox.proposals.some((entry) => entry.id === id);
    },
  };
}
