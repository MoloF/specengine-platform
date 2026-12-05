---
class: canon
tier: 2
scope: [ui]
owner: owner
reviewed: 2026-12-05
---

# Board lanes, columns, Show and Find: how a board groups and cuts its cards

The Board's two selects and Find beside Discipline and Assignee, and its collapsible columns (`board-screen.md` "Flows, filters, lanes"). Lanes moved here from `board-screen.md` at its cap; Show built by `board-subtasks` (RM-0114), Find and the columns by `ui-ergonomics` (RM-0148), no ADR; the words are the owner's "task" for a card (ADR-0076). Code: UI `src/board/swimlanes.ts`, `level.ts`, `filter.ts`, `columns.ts`, `BoardView.tsx`, `BoardColumn.tsx`, `BoardCard.tsx`. Criteria: `docs/features/board-subtasks.md`, `docs/features/ui-ergonomics.md`.

## Lanes

A select, None (the default), Assignee or Parent, in `localStorage` `specengine.board.lanes.<p>`; unknown or missing reads None. Assignee lanes by name folded with `normalize("NFC").toLowerCase()`, ties by the raw name, then Unassigned. Parent lanes by the parent ID's number, each head the parent's ID (a link to its modal), title, flow title and status lozenge, a hidden flow's too, then Everything else. Unassigned and Everything else stand only when they hold a card. A same-flow parent is both a head and a tile. A head spans the grid, label sticky at the left. A lane collapses (`aria-expanded`) to its cells' counts, no tile, and stays collapsed through re-reads for the visit (Shell screen state).

## Show

A select between Assignee and Lanes, with Lanes' look: **All tasks** (`all`, the default, the board as before), **Tasks only** (`tasks`: rows whose `parent` is null), **Subtasks only** (`subtasks`: rows with a `parent`, at any depth). Per viewer and project in `localStorage` `specengine.board.level.<p>` (`level.ts` `recallLevel`, `rememberLevel`): unknown, missing or a refusing storage reads `all`, a refused write keeps the choice for the page. Never in the URL or the Shell's screen state.

- **One more cut** (`matchesLevel`, `parent` alone), ANDed with Discipline and Assignee where the rows shown are cut: every flow tab, Show cancelled's rows, every lane mode. `getCards` is unchanged and sends no `parent`.
- **Heads and counts.** Column heads come from every standing row of the flow, so none moves with the level. A column's, a lane's and a collapsed lane's counts are of the rows shown; a parent's "<n> subtasks" rollup and Returned count stay the whole list's.
- **The parent line**, under Subtasks only: after the source, "Subtask of <link>", the parent's ID and title from the whole list, any flow, else its ID alone, to `#/<p>/board/<parent>`, above the stretched title link. The link is out of the Tab order, as the source link; the tile's accessible name says the parent. It opens the parent's modal as a tile does, one history entry; closing it returns focus to the subtask's tile. All tasks draws no parent line.
- **With Lanes.** Parent lanes under Subtasks only: one lane per parent, no Everything else. Under Tasks only: Everything else alone. Assignee lanes cut the rows shown.
- **Empty.** With Discipline or Assignee set: "No task matches the filters." and Clear filters, which leaves the level. Else Tasks only says "No task without a parent here.", Subtasks only "No subtask here.", each with the primary "Show all tasks", which sets and stores `all`. No card at all: the board's empty state.
- **Routes and writes.** A URL naming a hidden card opens its modal (`getCard`; closing focuses the board's heading); a route never changes the level. A card written while hidden lets focus go and the polite region says so. A drop never sets or clears a parent. The tab stop and the arrows walk drawn tiles only.
- **Words.** `board.level.*`, eight keys in both catalogs; none built on "accept" or its Russian stem (`words.test.ts`); `src/board/` branches on no column, flow, discipline or event word (`policy.test.ts`).

## Find

A search field, first among the filters: Find, "ID or title" (`board.find`, `board.findHint`). A card stays drawn when its ID or its title, folded, holds the field's search text, folded: `src/ui/idText.ts` `searchText`, a clean ID, else the text trimmed (`proposal-review.md` "Inbox"). So `C-0003`, `c-0003`, `0003`, a title fragment in another case and a pasted `` `C-0003`, `` each find C-0003. A paste whose whole text cleans to one ID puts that ID in place of the selection, its default prevented; any other paste is the field's own.

- **One more cut.** `BoardFilters.find` holds the raw text (`NO_FILTERS.find` is `""`); `matchesFilters` ANDs it with Discipline and Assignee, Show cuts too, all before a cell's 200 cap, so a match past it is drawn.
- **State.** Per-project Shell screen state, as Discipline and Assignee: it survives a section switch, not a reload; Clear filters empties it. No match: "No task matches the filters.". Heads stand still; a head's count is of the rows drawn. Cmd/Ctrl+F stays the browser's.
- **Limits.** Find matches the tab shown: a card on another tab, hidden by Show, cancelled or cut by the list's truncation reads "No task matches the filters.". `matchesFilters` folds the search text once per row.

## Columns

Each column of the tab's flow, not "Not in the flow", has a toggle in its head: a button named by the column's title, `aria-expanded`, the chevron, then the lozenge. Collapsed, the column narrows to `--board-column-collapsed`, its head written vertically (toggle, lozenge, count), and its cell in every lane draws no tile; the count stays the rows it holds after the filters. The others keep `--board-column-open`. A collapse, the person's own act, moves the heads after it: the one exception to "no column header moves" (`board-screen.md` "The grid").

- **Stored** per viewer and project in `localStorage` `specengine.board.columns.<p>` (`columns.ts` `recallColumns`, `rememberColumns`): a JSON array of `<flow>/<column>` keys, the served flow `name` and column `id`, as `["copy/filed", "plates/struck"]`; it survives a reload and a tab switch. Not an array, or a non-string entry: nothing collapsed. A key naming no served column is ignored and dropped at the next write; a write stores each key once. A read or write that throws keeps the choice for the page.
- **Under 36rem**, where the columns stack, a stored collapse is not applied (`useMedia("(max-width: 36rem)")`, `src/ui/useMedia.ts`, shared with Flow); the choice stays stored.
- **Keys and writes.** The arrows over tiles skip a collapsed column; a tile dropped on its cell moves there, as onto an expanded cell's empty space. A write putting a card into a collapsed column lets focus go to the board's heading, and the polite region says "C-0003 moved to Edit, which is collapsed." (`board.column.collapsedMove`).
- A collapsed column hides the tiles it counts. A column is its key, never a word (`policy.test.ts`).

## Tests

UI `src/board/level.test.ts` (BS1, BS2), `filter.test.ts` (UE4), `columns.test.ts` (UE8), `BoardView.test.tsx` (BS3-BS10, UE3, UE4, UE8), `swimlanes.test.ts`, `words.test.ts`, `policy.test.ts`, `mocks/board.smoke.test.tsx`.
