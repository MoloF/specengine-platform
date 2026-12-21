import { useId, useRef, useState, type MouseEvent, type SubmitEvent } from "react";
import { apiErrorOf } from "../api/client";
import { useBundle } from "../api/queries";
import type { BundleBindingRow, BundleClaim, BundleClaimItem, BundleItem, BundleLayers, BundleView, ClaimsSummary, TailEntry } from "../api/types";
import { sectionHash } from "../app/routes";
import { Badge } from "../ui/Badge";
import { Button } from "../ui/Button";
import { EmptyState } from "../ui/EmptyState";
import { oneLine } from "../health/oneLine";
import { ErrorPanel, Skeleton } from "../ui/states";
import { useRetainedFailure } from "../ui/useRetainedFailure";
import { useRetryFocus } from "../ui/useRetryFocus";
import { BindingLine } from "./BindingLine";
import { claimScopeLabel, directionLabel, formLabel, isClaimsLayer, isCodeLayer, KNOWN_CLAIM_SCOPES, layerHeading, layerHeadings, linkStateLook } from "./labels";
import { useTranslate } from "../i18n";
import { fill, slot } from "../i18n/fill";

const DIGITS = /^\d*$/;
/** The bundle's hash as the CLI names it, shown as code. */
const BUNDLE_HASH = "bundle_hash";
/** The largest budget the daemon takes (`u32::MAX`, `docs/canon/spec-cli-bundle.md` "Command"). */
const MAX_BUDGET = 4294967295;

type Follow = (event: MouseEvent<HTMLAnchorElement>) => void;

/** A node's name as a link to it in the tree: an item's, a node left out, a claim or mention named by ID. */
function NodeLink({ project, name, onFollow }: { project: string; name: string; onFollow: Follow }) {
  return (
    <a className="mono" href={sectionHash(project, "tree", name)} onClick={onFollow}>
      {name}
    </a>
  );
}

/** Names as tree links, comma-separated, then "<k> more" past them. */
function NodeNames({ project, names, more, onFollow }: { project: string; names: readonly string[]; more: number; onFollow: Follow }) {
  const t = useTranslate();
  return (
    <span>
      {names.map((name, index) => (
        <span key={name}>
          {index > 0 && ", "}
          <NodeLink project={project} name={name} onFollow={onFollow} />
        </span>
      ))}
      {more > 0 && (
        <>
          {names.length > 0 && ", "}
          {t("tree.bundle.more", { count: more })}
        </>
      )}
    </span>
  );
}

/**
 * Where a layer 11 node's claim sits: the relation as the marker writes it, the scope in words (an
 * unknown one raw), the claiming row's symbol and item kind, its file and line, and its other sites.
 * Every word of the row is shown raw on one line, the marker's words in English; nothing in it is a
 * link (a symbol is a qpath).
 */
function ClaimLine({ claim }: { claim: BundleClaim }) {
  const t = useTranslate();
  const symbol = claim.symbol === null ? null : claim.item_kind === null ? claim.symbol : `${claim.symbol} ${claim.item_kind}`;
  const place = claim.line === null ? claim.file : `${claim.file}:${String(claim.line)}`;
  const rawScope = !(KNOWN_CLAIM_SCOPES as readonly string[]).includes(claim.scope);
  return (
    <p className="bundle-item-meta">
      <span>{t("tree.bundle.claimed")}</span>
      <span className="kind-tag" lang="en">
        {oneLine(claim.relation)}
      </span>
      <span lang={rawScope ? "en" : undefined}>{claimScopeLabel(claim.scope, t)}</span>
      {symbol !== null && <span className="mono">{oneLine(symbol)}</span>}
      <span className="mono">{oneLine(place)}</span>
      {claim.sites > 1 && <span>{t("tree.bundle.otherSites", { count: claim.sites - 1 })}</span>}
    </p>
  );
}

function ItemRow({ project, item, claim = null, onFollow }: { project: string; item: BundleItem; claim?: BundleClaim | null; onFollow: Follow }) {
  const t = useTranslate();
  const answer = item.working_answer;
  return (
    <li className="bundle-item">
      <p className="bundle-item-head">
        <NodeLink project={project} name={item.name} onFollow={onFollow} />
        <span className="kind-tag">{item.kind ?? "-"}</span>
        <span>{item.title ?? "-"}</span>
      </p>
      <p className="bundle-item-meta">
        <span className="mono">
          {item.path}:{item.line}
        </span>
        <span>{formLabel(item.form, t)}</span>
        <span>{t("tree.binding.tokens", { count: item.tokens_est })}</span>
        {item.status !== null && (
          <span className="status-tag">
            <span className="sr-only">{t("tree.row.status")}</span>
            {item.status}
          </span>
        )}
        {item.archived && <span className="plain-tag">{t("tree.row.archived")}</span>}
      </p>
      {item.via !== null && item.via.length > 0 && (
        <p className="bundle-item-meta">
          {fill(t("tree.bundle.via", { links: slot("links") }), {
            links: item.via.map((via, index) => (
              <span key={`${via.type}-${via.direction}`}>
                {index > 0 && ", "}
                <span className="mono">{via.type}</span> {directionLabel(via.direction, t)}
              </span>
            )),
          })}
        </p>
      )}
      {answer !== null && (
        <p className="bundle-item-meta">
          <span>{t("tree.bundle.workingAnswer")}</span>
          <span className="mono">{answer.name ?? answer.written}</span>
          <span className="mono">
            {answer.path}:{answer.line}
          </span>
          <Badge name={t("tree.links.state")} look={linkStateLook(answer.state, t)} />
        </p>
      )}
      {claim !== null && <ClaimLine claim={claim} />}
    </li>
  );
}

/** Whether the claim counts have a part to say: there is an also line only then (`docs/features/bundle-claims.md` "Data"). */
function hasCounts(summary: ClaimsSummary): boolean {
  return summary.mentions.length > 0 || summary.mentions_more > 0 || summary.file_mentions > 0 || summary.unresolved > 0 || summary.verifies > 0;
}

/** Whether the also line was left out: the tail's one layer 11 entry. */
function isAlsoEntry(entry: TailEntry): boolean {
  return isClaimsLayer(entry.layer);
}

/** Layer 11's also line: the same-item mentions by ID, then each count that is not zero. */
function ClaimCounts({ project, summary, onFollow }: { project: string; summary: ClaimsSummary; onFollow: Follow }) {
  const t = useTranslate();
  const counts = [
    summary.file_mentions > 0 ? t("tree.bundle.fileMentions", { count: summary.file_mentions }) : null,
    summary.unresolved > 0 ? t("tree.bundle.unresolved", { count: summary.unresolved }) : null,
    summary.verifies > 0 ? t("tree.bundle.verifies", { count: summary.verifies }) : null,
  ].filter((count) => count !== null);
  return (
    <li className="bundle-item claim-counts">
      <p className="bundle-item-head">
        <span>{t("tree.bundle.also")}</span>
      </p>
      {(summary.mentions.length > 0 || summary.mentions_more > 0) && (
        <p className="bundle-item-meta">
          <span>{t("tree.bundle.mentions")}</span>
          <NodeNames project={project} names={summary.mentions} more={summary.mentions_more} onFollow={onFollow} />
        </p>
      )}
      {counts.length > 0 && (
        <p className="bundle-item-meta">
          {counts.map((count) => (
            <span key={count}>{count}</span>
          ))}
        </p>
      )}
    </li>
  );
}

/** Layer 11: each claimed node as an item with where its claim sits, then the also line when it was placed. */
function ClaimList({ project, items, counts, onFollow }: { project: string; items: readonly BundleClaimItem[]; counts: ClaimsSummary | null; onFollow: Follow }) {
  return (
    <ul className="bundle-items">
      {items.map((item) => (
        <ItemRow key={`${item.path}:${String(item.line)}`} project={project} item={item} claim={item.claim} onFollow={onFollow} />
      ))}
      {counts !== null && <ClaimCounts project={project} summary={counts} onFollow={onFollow} />}
    </ul>
  );
}

/**
 * What tells two rows apart: their place in the layer, then verify's key and, for a keyless row,
 * its state and category (`docs/canon/spec-verify.md` "Rows"). A listed row has neither
 * (`docs/canon/code-reads.md` "Degrade"), so two keyless ones on one node, relation and file
 * differ by the index alone, as the tail's entries do.
 */
function rowKey(row: BundleBindingRow, index: number): string {
  return [String(index), row.node, row.relation, row.file, row.kind, row.symbol, row.item_kind, row.sync, row.category]
    .map((part) => part ?? "")
    .join("\u0000");
}

/** A layer's entries: nodes as items linked to the tree, code rows as lines. */
function LayerList({
  project,
  layers,
  layer,
  onFollow,
}: {
  project: string;
  layers: BundleLayers;
  layer: Exclude<keyof BundleLayers, "claims">;
  onFollow: Follow;
}) {
  if (isCodeLayer(layer)) {
    return (
      <ul className="bundle-items">
        {layers[layer].map((row, index) => (
          <BindingLine key={rowKey(row, index)} row={row} tokens={row.tokens_est} noId="-" />
        ))}
      </ul>
    );
  }
  return (
    <ul className="bundle-items">
      {layers[layer].map((item) => (
        <ItemRow key={`${item.path}:${String(item.line)}`} project={project} item={item} onFollow={onFollow} />
      ))}
    </ul>
  );
}

/**
 * A left-out entry: a node linked to the tree; a code row named, with its place, never linked; layer
 * 11's also line as the claim counts, never linked.
 */
function TailLine({ project, entry, onFollow }: { project: string; entry: TailEntry; onFollow: Follow }) {
  const t = useTranslate();
  if (isAlsoEntry(entry)) {
    return (
      <li>
        <span>{t("tree.bundle.claimCounts")}</span>{" "}
        <span className="muted">
          | {t("tree.binding.tokens", { count: entry.tokens_est })} | {layerHeading(entry.layer, t)}
        </span>
      </li>
    );
  }
  if (isCodeLayer(entry.layer)) {
    return (
      <li>
        <span className="mono">{entry.name}</span> <span>{entry.title ?? "-"}</span>{" "}
        <span className="muted">
          | <span className="mono">{entry.path}:{entry.line}</span> | {t("tree.binding.tokens", { count: entry.tokens_est })} | {layerHeading(entry.layer, t)}
        </span>
      </li>
    );
  }
  return (
    <li>
      <NodeLink project={project} name={entry.name} onFollow={onFollow} /> <span>{entry.title ?? "-"}</span>{" "}
      <span className="muted">
        | {t("tree.binding.tokens", { count: entry.tokens_est })} | {layerHeading(entry.layer, t)}
      </span>
    </li>
  );
}

/**
 * The claims line, first under "Not included": the claim nodes neither placed nor named in the tail,
 * by ID, then "<k> more" past them and the command that lists them, shown as the daemon writes it,
 * never copied (its file is not checked).
 */
function ClaimsLine({ project, summary, onFollow }: { project: string; summary: ClaimsSummary; onFollow: Follow }) {
  const t = useTranslate();
  return (
    <li className="claims-line">
      <span>{t("tree.bundle.claimsLine")}</span> <NodeNames project={project} names={summary.unplaced} more={summary.more} onFollow={onFollow} />
      {summary.pointer !== null && (
        <>
          {" "}
          <span className="muted">{t("tree.bundle.claimsPointer")}</span> <code>{oneLine(summary.pointer)}</code>
        </>
      )}
    </li>
  );
}

function BundleBody({ project, bundle, onFollow }: { project: string; bundle: BundleView; onFollow: Follow }) {
  const t = useTranslate();
  if (bundle.reason !== null) {
    return (
      <EmptyState
        level={2}
        title={t("tree.bundle.none")}
        description={
          <p className="verbatim" lang="en">
            {bundle.reason}
          </p>
        }
      />
    );
  }
  const tail = bundle.tail ?? [];
  const more = bundle.more ?? 0;
  const layers = bundle.layers;
  const claims = bundle.claims_summary;
  /** The claims line's nodes: the IDs it names and the count past them. */
  const unplaced = claims === null ? 0 : claims.unplaced.length + claims.more;
  /** The also line when the daemon says it is in the body (`also_placed`), last in layer 11. */
  const counts = claims !== null && claims.also_placed ? claims : null;
  /** The also line left out with no tail entry naming it: only counted in "<k> more", so said in words. */
  const countsLeft = claims !== null && !claims.also_placed && hasCounts(claims) && !tail.some(isAlsoEntry);
  return (
    <>
      <p className="bundle-summary">
        {t("tree.bundle.summary", {
          tokens: bundle.tokens ?? "-",
          budget: bundle.budget ?? "-",
          chars: bundle.chars ?? "-",
          bytes: bundle.bytes ?? "-",
          left: tail.length + more + unplaced,
        })}
      </p>
      {bundle.bundle_hash !== null && (
        <p className="bundle-hash">
          <span className="muted">{BUNDLE_HASH}</span> <span className="mono">{bundle.bundle_hash}</span>
        </p>
      )}
      {bundle.notes.length > 0 && (
        <ul className="note-list" aria-label={t("tree.bundle.notes")}>
          {bundle.notes.map((note) => (
            <li key={note} lang="en">
              {note}
            </li>
          ))}
        </ul>
      )}
      {layers !== null &&
        layerHeadings(t)
          .filter(([key]) => layers[key].length > 0 || (isClaimsLayer(key) && counts !== null))
          .map(([key, heading]) => (
            <section key={key} className="bundle-layer">
              <h2 className="card-section-title">{heading}</h2>
              {isClaimsLayer(key) ? (
                <ClaimList project={project} items={layers.claims} counts={counts} onFollow={onFollow} />
              ) : (
                <LayerList project={project} layers={layers} layer={key} onFollow={onFollow} />
              )}
            </section>
          ))}
      {(tail.length > 0 || more > 0 || unplaced > 0 || countsLeft) && (
        <section className="bundle-layer">
          <h2 className="card-section-title">{t("tree.bundle.notIncluded")}</h2>
          <ul className="bundle-tail">
            {claims !== null && unplaced > 0 && <ClaimsLine project={project} summary={claims} onFollow={onFollow} />}
            {tail.map((entry, index) => (
              // A code row's place may repeat (two relations, one symbol): the index keeps keys distinct.
              <TailLine key={`${String(index)}:${entry.path}:${String(entry.line)}`} project={project} entry={entry} onFollow={onFollow} />
            ))}
            {countsLeft && <li className="muted claim-counts-left">{t("tree.bundle.claimCountsLeft")}</li>}
            {more > 0 && <li className="muted">{t("tree.bundle.more", { count: more })}</li>}
          </ul>
        </section>
      )}
      {bundle.body !== null && (
        <details className="bundle-body">
          <summary>{t("tree.bundle.body")}</summary>
          <pre className="node-text">{bundle.body}</pre>
        </details>
      )}
    </>
  );
}

/**
 * The Bundle tab: the context an agent gets for this node. Read when the tab first opens, with the
 * project's default budget; then once per "Get bundle". The budget field takes digits only; a
 * refusal (a budget under the minimum) is shown in the daemon's words and the typed value stays.
 */
export function BundlePanel({ project, nodeRef, onFollow }: { project: string; nodeRef: string; onFollow: Follow }) {
  const t = useTranslate();
  const fieldId = useId();
  const [typed, setTyped] = useState("");
  const [budget, setBudget] = useState<number | null>(null);
  /** What the budget field says is wrong: not digits, or more than the daemon takes. */
  const [fieldError, setFieldError] = useState<"digits" | "tooLarge" | null>(null);
  /** Retry was pressed: its panel, and the Retry that has focus, stay up until the answer. */
  const [retrying, setRetrying] = useState(false);
  const query = useBundle(project, budget === null ? { node_ids: [nodeRef] } : { node_ids: [nodeRef], budget }, true);
  const failure = useRetainedFailure(query.error, retrying && query.isFetching);
  const result = useRef<HTMLDivElement>(null);
  const retried = useRetryFocus(query.data, () => result.current);

  function submit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    const value = typed.trim();
    if (!DIGITS.test(value)) {
      setFieldError("digits");
      return;
    }
    const next = value === "" ? null : Number(value);
    if (next !== null && next > MAX_BUDGET) {
      setFieldError("tooLarge");
      return;
    }
    setFieldError(null);
    setRetrying(false);
    if (next === budget) {
      void query.refetch({ cancelRefetch: false });
    } else {
      setBudget(next);
    }
  }

  const errorId = `${fieldId}-error`;
  let content;
  if (failure !== null) {
    content = (
      <ErrorPanel
        title={t("tree.bundle.failed")}
        message={apiErrorOf(failure).message}
        retrying={query.isFetching}
        attempt={query.errorUpdateCount}
        onRetry={() => {
          retried();
          setRetrying(true);
          void query.refetch({ cancelRefetch: false });
        }}
      />
    );
  } else if (query.data === undefined) {
    content = (
      <div aria-busy="true">
        <Skeleton label={t("tree.bundle.loading", { ref: nodeRef })} lines={5} />
      </div>
    );
  } else {
    content = (
      <div ref={result} tabIndex={-1} className="bundle-result" aria-busy={query.isFetching}>
        <BundleBody project={project} bundle={query.data} onFollow={onFollow} />
      </div>
    );
  }

  return (
    <div className="bundle-panel">
      <p className="muted">{t("tree.bundle.about", { ref: nodeRef })}</p>
      <form className="bundle-form" onSubmit={submit} noValidate>
        <div className="bundle-field">
          <label className="field-label" htmlFor={fieldId}>
            {t("tree.bundle.budget")}
          </label>
          <input
            id={fieldId}
            className="field"
            inputMode="numeric"
            autoComplete="off"
            spellCheck={false}
            placeholder={t("tree.bundle.default")}
            value={typed}
            aria-invalid={fieldError !== null}
            aria-describedby={fieldError === null ? undefined : errorId}
            onChange={(event) => {
              setTyped(event.target.value);
              if (fieldError !== null && DIGITS.test(event.target.value.trim())) {
                setFieldError(null);
              }
            }}
          />
        </div>
        <Button type="submit">{t("tree.bundle.get")}</Button>
        {fieldError !== null && (
          <p id={errorId} className="field-error" role="alert">
            {fieldError === "digits" ? t("tree.bundle.digits") : t("tree.bundle.tooLarge", { max: MAX_BUDGET })}
          </p>
        )}
      </form>
      {content}
    </div>
  );
}
