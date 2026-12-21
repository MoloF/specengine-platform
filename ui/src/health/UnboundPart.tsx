import type { HealthQuery } from "../api/queries";
import type { CoverageGroup, UnboundCounts, UnboundCoverage, UnboundMarker, UnboundRow } from "../api/types";
import { DocLink } from "../doc/DocLink";
import { Badge } from "../ui/Badge";
import { CodePart, CodeRowList, oneLine, RowNotMeasured } from "./codeRows";
import { bindingLabel, idStateLabel, isMeasuredState, unboundReasonLook } from "./labels";
import { useTranslate } from "../i18n";
import { around, fill, slot } from "../i18n/fill";

/**
 * A marker that names an unbound node yet binds it not: where it is, its relation raw, its ID
 * state's and binding's words, and why it does not bind (cannot_verify in cannot-verify's role).
 */
function MarkerLine({ marker }: { marker: UnboundMarker }) {
  const t = useTranslate();
  return (
    <li className="health-code-marker">
      <span className="mono health-code-place">
        {oneLine(marker.path)}:{marker.line}:{marker.column}
      </span>
      <span className="kind-tag">{oneLine(marker.relation)}</span>
      <span className="health-code-fact">
        {fill(t("health.unboundRow.idFact", { word: slot("word") }), { word: <span className="health-code-word">{oneLine(idStateLabel(marker.id_state, t))}</span> })}
      </span>
      <span className="health-code-fact">
        {fill(t("health.unboundRow.bindingFact", { word: slot("word") }), { word: <span className="health-code-word">{oneLine(bindingLabel(marker.binding, t))}</span> })}
      </span>
      <Badge name={t("health.unboundRow.bindsNot")} look={unboundReasonLook(marker.reason, t)} />
    </li>
  );
}

/**
 * One unbound node: its ID linked to the node in the tree, kind and title raw, where it is (plain),
 * the rules it fails (1-based, as configured), how many mentions name it, then the markers that
 * name it without binding it.
 */
function UnboundLine({ project, row }: { project: string; row: UnboundRow }) {
  const t = useTranslate();
  return (
    <li className="health-left-row health-code-row" data-unbound={row.id} tabIndex={-1}>
      <p className="health-code-head">
        <DocLink className="health-code-id" project={project} docRef={row.id}>
          <bdi className="mono">{oneLine(row.id)}</bdi>
        </DocLink>
        {row.kind !== null && <span className="kind-tag">{oneLine(row.kind)}</span>}
        {row.title !== null && <bdi className="health-code-title">{oneLine(row.title)}</bdi>}
      </p>
      <p className="health-code-meta">
        <span className="mono health-code-place">
          {oneLine(row.path)}:{row.line}
        </span>
        <span className="health-code-rules">{fill(t("health.unboundRow.rules", { rules: slot("rules") }), { rules: <span className="mono">{row.rules.join(", ")}</span> })}</span>
        <span className="health-code-mentions">{t("health.unboundRow.mentions", { count: row.mentions })}</span>
      </p>
      {row.markers.length > 0 && (
        <ul className="health-code-markers" aria-label={t("health.unboundRow.markersLabel", { id: oneLine(row.id) })}>
          {row.markers.map((marker, index) => (
            <MarkerLine key={`${String(index)}-${marker.path}:${String(marker.line)}:${String(marker.column)}`} marker={marker} />
          ))}
        </ul>
      )}
    </li>
  );
}

/** Each relation group's line, in the JSON's order: code (implementing and configuring markers), then tests (verifying ones). */
const COVERAGE_LINES = [
  ["code", "health.unboundRow.coverageCode"],
  ["tests", "health.unboundRow.coverageTests"],
] as const;

/**
 * Row 5's coverage per relation group (docs/features/claims-coverage.md "Data"): a line per group the
 * daemon sends, its bound of its selected nodes and its percent as given, never computed here, in
 * words, no colour; a null group left out, never 0; neither group, nothing.
 */
function Coverage({ coverage }: { coverage: UnboundCoverage }) {
  const t = useTranslate();
  const lines = COVERAGE_LINES.flatMap(([group, key]) => {
    const counted: CoverageGroup | null = coverage[group];
    return counted === null ? [] : [{ group, text: t(key, { bound: counted.bound, count: counted.selected, percent: counted.percent }) }];
  });
  if (lines.length === 0) {
    return null;
  }
  return (
    <ul className="health-coverage" aria-label={t("health.unboundRow.coverageLabel")}>
      {lines.map(({ group, text }) => (
        <li key={group} data-coverage={group}>
          {text}
        </li>
      ))}
    </ul>
  );
}

/**
 * Row 5 measured: how many of the selected nodes are unbound, then the coverage per relation group,
 * then those nodes in the daemon's order (by path, then line; never sorted here). None: said as the
 * rule, then over how many selected nodes and the coverage, never a bare 0.
 */
function Unbound({ project, counts, rows }: { project: string; counts: UnboundCounts; rows: UnboundRow[] }) {
  const t = useTranslate();
  if (rows.length === 0) {
    return (
      <>
        <p className="health-left-total health-code-none">
          {fill(t("health.unboundRow.none", { none: slot("none") }), { none: <span className="health-value health-measured">{t("health.amendments.noneWord")}</span> })}
        </p>
        <p className="health-amendments-scope">{t("health.unboundRow.measuredOver", { count: counts.selected })}</p>
        <Coverage coverage={counts.coverage} />
      </>
    );
  }
  const [before, after] = around(t("health.unboundRow.total", { unbound: counts.unbound, count: counts.selected }), String(counts.unbound));
  return (
    <>
      <p className="health-left-total">
        {before}
        <strong className="health-value health-measured">{counts.unbound}</strong>
        {after}
      </p>
      <Coverage coverage={counts.coverage} />
      <CodeRowList rows={rows} label={t("health.unboundRow.listLabel")} order={t("health.code.byPath")} render={(row) => <UnboundLine project={project} row={row} />} />
    </>
  );
}

/**
 * Row 5 of What is left, "Unbound nodes" (docs/features/health-code-ui.md; the body:
 * docs/canon/health-code.md "Row 5: unbound"): the nodes the project's `[[health.bound]]` rules
 * select that no marker binds, with the coverage per relation group when measured
 * (docs/features/claims-coverage.md "Data"), from the view's health read. Four states kept apart: being measured,
 * not measured (off, not configured), could not be measured (the causes or the read's failure,
 * Retry), measured (zero too). Visibility only, never a gate (ADR-0047).
 */
export function UnboundPart({ project, health, failure, busy }: { project: string; health: HealthQuery; failure: Error | null; busy: boolean }) {
  return (
    <CodePart health={health} failure={failure} busy={busy} row="unbound">
      {(report, retry) => {
        const row = report.unbound;
        if (isMeasuredState(row.state) && row.counts !== null && row.rows !== null) {
          return <Unbound project={project} counts={row.counts} rows={row.rows} />;
        }
        return <RowNotMeasured row={row} retrying={health.isFetching} onRetry={retry} />;
      }}
    </CodePart>
  );
}
