import { useEffect, useId, useRef } from "react";
// The comments' and the references' English, merged as this chunk lands: a row of theirs reads in words, whatever chunk is loaded.
import "../i18n/enComments";
import "../i18n/enReferences";
import { useTranslate } from "../i18n";
import { Button } from "../ui/Button";
import { EmptyState } from "../ui/EmptyState";
import { NoticeDetails, NoticeTime, ToneMark, Words } from "../ui/NoticeParts";
import { clearList, notePanel, useNotifications } from "../ui/notify";

/**
 * The list of this tab's own acts (docs/features/ui-notifications.md "Description and interactions",
 * 5), a chunk of its own: newest first, each row its time, tone, words, its project when not the one in
 * view, Details as on a toast and a link back from routes.ts (stored as written; one not a hash of the
 * app's was dropped as it was read). Clear empties the list and its storage; empty, the next step.
 */
export function NotificationsPanel({
  id,
  project,
  focusHeading,
  onFocused,
  onFollow,
}: {
  id: string;
  /** The project in view: a row of another names its own. */
  project: string | null;
  /** Opened from "+N more": the heading takes the focus once drawn. */
  focusHeading: boolean;
  onFocused: () => void;
  /** A row's link followed: the panel closes, focus on its button until the route moves it. */
  onFollow: () => void;
}) {
  const t = useTranslate();
  const headingId = useId();
  const heading = useRef<HTMLHeadingElement>(null);
  const { entries } = useNotifications();

  // Drawn: the stack waits under it, measured there (src/ui/ToastRegion.tsx).
  useEffect(() => {
    notePanel(true);
    return () => {
      notePanel(false);
    };
  }, []);

  // Opened from "+N more", whose button went with the stack: the heading takes the focus.
  useEffect(() => {
    if (focusHeading) {
      heading.current?.focus();
      onFocused();
    }
  }, [focusHeading, onFocused]);

  return (
    <section id={id} className="notifications-panel" aria-labelledby={headingId}>
      <div className="notifications-head">
        <h2 ref={heading} id={headingId} className="notifications-title" tabIndex={-1}>
          {t("notifications.title")}
        </h2>
        {entries.length > 0 && (
          <Button
            appearance="subtle"
            spacing="compact"
            onClick={() => {
              clearList();
              heading.current?.focus();
            }}
          >
            {t("notifications.clear")}
          </Button>
        )}
      </div>
      {entries.length === 0 ? (
        <EmptyState level={3} title={t("notifications.empty")} description={<p>{t("notifications.emptyHint")}</p>} />
      ) : (
        <ol className="notifications-list">
          {entries.map((entry) => (
            <li key={entry.id} className={`notifications-row notifications-row-${entry.tone}`}>
              <p className="notifications-row-head">
                <ToneMark tone={entry.tone} />
                <span className="muted">
                  <NoticeTime at={entry.at} />
                </span>
                {entry.project !== project && <bdi className="mono muted">{entry.project}</bdi>}
              </p>
              <Words entry={entry} className="notifications-row-words" />
              {entry.link !== null && (
                <p className="notifications-row-link">
                  <a href={entry.link} onClick={onFollow}>
                    {t("notifications.open")}
                  </a>
                </p>
              )}
              <NoticeDetails entry={entry} />
            </li>
          ))}
        </ol>
      )}
    </section>
  );
}
