import { Fragment } from "react";
import { useLanguage, useTranslate } from "../i18n";
import { fill, slot } from "../i18n/fill";
import { CopyButton } from "./CopyButton";
import { Disclosure } from "./Disclosure";
import { Icon, type IconName } from "./Icon";
import type { Entry, Tone } from "./notify";
import { sayIn, shortCommit, type Shown } from "./said";
import { shownConfirmText, shownSlot } from "./text";
import { formatLocal, formatUtc } from "./time";

// What a toast and a row of the list share, the tone never by colour alone, Details text only
// (ADR-0036): docs/features/ui-notifications.md "Description and interactions", 3, 5.

const TONE_ICONS: Readonly<Record<Tone, IconName>> = { success: "applied", notice: "info", warning: "severityHigh", error: "alert" };

/**
 * How an entry's data reads in its sentence on screen: the daemon's words escaped as Details writes
 * them (`shownConfirmText`), its commit short, any other value a one-line slot (`shownSlot`), so a
 * format or bidirectional character shows as `\u{..}` and reorders nothing around it.
 */
export function shownIn(entry: Pick<Entry, "daemon" | "commit">): Shown {
  return (value) => (value === entry.commit ? shortCommit(value) : entry.daemon.includes(value) ? shownConfirmText(value) : shownSlot(value));
}

/** A notification's sentence, each of its parts a span of its own (a title, then its line). */
export function Words({ entry, className }: { entry: Entry; className: string }) {
  const t = useTranslate();
  const shown = shownIn(entry);
  return (
    <p className={className}>
      {entry.words.map((said, index) => (
        <Fragment key={index}>
          {index > 0 && " "}
          <span>{sayIn(said, t, shown)}</span>
        </Fragment>
      ))}
    </p>
  );
}

/** The tone's icon and its word. */
export function ToneMark({ tone }: { tone: Tone }) {
  const t = useTranslate();
  return (
    <span className={`notice-tone notice-tone-${tone}`}>
      <Icon name={TONE_ICONS[tone]} />
      <span>{t(`notifications.tone.${tone}`)}</span>
    </span>
  );
}

/** When it was answered, as Activity shows a time: local, the UTC stamp its title. */
export function NoticeTime({ at }: { at: string }) {
  const t = useTranslate();
  const { language } = useLanguage();
  return (
    <time dateTime={at} title={formatUtc(at, t)}>
      {formatLocal(at, language)}
    </time>
  );
}

/**
 * Details, folded: the daemon's notes or refusal verbatim, escaped as a confirm shows text; the
 * commit and the terminal's command, each with Copy; when it was answered. `onOpen`: the toast waits
 * for Dismiss from then on.
 */
export function NoticeDetails({ entry, onOpen }: { entry: Entry; onOpen?: () => void }) {
  const t = useTranslate();
  const { commit, command } = entry;
  return (
    <Disclosure
      summary={t("notifications.details")}
      className="notice-details"
      onToggle={(open) => {
        if (open) {
          onOpen?.();
        }
      }}
    >
      {entry.daemon.length > 0 && (
        <ul className="note-list notice-daemon" aria-label={t("notifications.daemon")}>
          {entry.daemon.map((line, index) => (
            <li key={`${String(index)}-${line}`} className="agent-text" dir="auto" lang="en">
              {shownConfirmText(line)}
            </li>
          ))}
        </ul>
      )}
      {commit !== null && (
        <p className="notice-detail">
          <span>{fill(t("notifications.commit", { commit: slot("commit") }), { commit: <code className="command-text">{commit}</code> })}</span>
          <CopyButton text={commit} context={t("notifications.copyCommit", { commit })} failed={t("notifications.copyFailed")} />
        </p>
      )}
      {command !== null && (
        <p className="notice-detail">
          <span>{fill(t("notifications.command", { command: slot("command") }), { command: <code className="command-text">{command}</code> })}</span>
          <CopyButton text={command} context={t("inbox.copyContext", { command })} failed={t("inbox.copyFailed")} />
        </p>
      )}
      <p className="notice-detail muted">{fill(t("notifications.at", { at: slot("at") }), { at: <NoticeTime at={entry.at} /> })}</p>
    </Disclosure>
  );
}
