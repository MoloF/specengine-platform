import { lazy, Suspense, useEffect, useId, useRef, useState, type KeyboardEvent } from "react";
import { useTranslate } from "../i18n";
import { Icon } from "../ui/Icon";
import { setListOpen, unreadOf, useNotifications } from "../ui/notify";

/** The list itself, a chunk of its own, loaded the first time it opens (docs/features/ui-notifications.md "Rules and edge cases"). */
const NotificationsPanel = lazy(() => import("./NotificationsPanel").then((module) => ({ default: module.NotificationsPanel })));

/**
 * The header's last control (docs/features/ui-notifications.md "Description and interactions", 5): a
 * bell named with the unread count, its badge hidden from speech. It opens the list under itself, a
 * panel and not a dialog, as the config notes hang: Esc in it, the button again or a press outside
 * closes it, focus back on the button from Esc and the button. Opening reads every entry and clears
 * the stack, the outside change aside. "+N more" on the stack opens it too, focus then on its heading.
 */
export function NotificationsButton({ project }: { project: string | null }) {
  const t = useTranslate();
  const panelId = useId();
  const { entries, listAsked, listOpen } = useNotifications();
  const unread = unreadOf(entries);
  const holder = useRef<HTMLDivElement>(null);
  const button = useRef<HTMLButtonElement>(null);
  /** The last "+N more" whose opening focused the heading: a newer one focuses it once drawn. */
  const [headingFor, setHeadingFor] = useState(listAsked);

  // A press outside closes it, focus left where the press put it.
  useEffect(() => {
    if (!listOpen) {
      return undefined;
    }
    function onPress(event: PointerEvent) {
      if (event.target instanceof Node && holder.current?.contains(event.target) !== true) {
        setListOpen(false);
      }
    }
    document.addEventListener("pointerdown", onPress);
    return () => {
      document.removeEventListener("pointerdown", onPress);
    };
  }, [listOpen]);

  // The shell unmounts with the panel open: the store no longer holds it open.
  useEffect(
    () => () => {
      setListOpen(false);
    },
    [],
  );

  function onKeyDown(event: KeyboardEvent<HTMLDivElement>) {
    if (event.key === "Escape" && listOpen && !event.nativeEvent.isComposing) {
      event.preventDefault();
      setListOpen(false);
      button.current?.focus();
    }
  }

  return (
    <div ref={holder} className="notifications" onKeyDown={onKeyDown}>
      <button
        ref={button}
        type="button"
        className="button button-quiet notifications-button"
        aria-expanded={listOpen}
        aria-controls={listOpen ? panelId : undefined}
        onClick={() => {
          setHeadingFor(listAsked);
          setListOpen(!listOpen);
        }}
      >
        <Icon name="bell" />
        <span className="sr-only">{unread === 0 ? t("notifications.title") : t("notifications.button", { count: unread })}</span>
        {unread > 0 && (
          <span className="notifications-count" aria-hidden="true">
            {unread}
          </span>
        )}
      </button>
      {listOpen && (
        <Suspense fallback={null}>
          <NotificationsPanel
            id={panelId}
            project={project}
            focusHeading={listAsked !== headingFor}
            onFocused={() => {
              setHeadingFor(listAsked);
            }}
            onFollow={() => {
              setListOpen(false);
              button.current?.focus();
            }}
          />
        </Suspense>
      )}
    </div>
  );
}
