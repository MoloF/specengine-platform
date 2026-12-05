import { useCallback, useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore, type FocusEvent, type KeyboardEvent, type MouseEvent, type RefObject } from "react";
import { createPortal } from "react-dom";
import { useTranslate } from "../i18n";
import { useAnnounce } from "./announcer";
import { Icon } from "./Icon";
import { NoticeDetails, ToneMark, Words } from "./NoticeParts";
import { askList, dismissToast, DRAWN, setSpeaker, stickToast, TOAST_MS, useNotifications, type Toast } from "./notify";
import { sayAll, sayIn, shortCommit } from "./said";
import { useMedia } from "./useMedia";

// The toasts (docs/features/ui-notifications.md "Description and interactions", 1 to 4): one region
// for the page, portalled onto `document.body` beside the announcer, outside the app's root, so a
// dialog's inert pass leaves it (`ui/Dialog.tsx`). It speaks each notification once through the
// announcer; nothing in it holds a live role or ever takes focus.

/** Under this width the region spans the screen under the header and draws one toast, none over a dialog. */
const NARROW = "(max-width: 36rem)";

/** A press on a toast keeps focus where it was, as the dialog's scrim does; its click still acts. */
function keepFocus(event: MouseEvent<HTMLElement>) {
  event.preventDefault();
}

function subscribeVisibility(listener: () => void): () => void {
  document.addEventListener("visibilitychange", listener);
  return () => {
    document.removeEventListener("visibilitychange", listener);
  };
}

/** The tab is hidden: every timer waits. */
function useHidden(): boolean {
  return useSyncExternalStore(subscribeVisibility, () => document.visibilityState === "hidden");
}

/** The dialog on top: the last one open that nothing has made inert. */
function topDialog(): HTMLElement | null {
  const open = Array.from(document.querySelectorAll<HTMLElement>('[role="dialog"][aria-modal="true"]')).filter((dialog) => dialog.closest("[inert]") === null);
  return open.at(-1) ?? null;
}

/**
 * Where the region starts and ends, in the viewport's pixels: under the header (wrapped or not), or,
 * over a dialog, between its head and its acts (the panel's bottom without them); under the list's
 * panel while it hangs open. Measured as they change size.
 */
function measure(region: HTMLElement, dialog: HTMLElement | null): void {
  if (dialog !== null) {
    // A form's head, a work item's head, the palette's field under its title; else the title.
    const head = dialog.querySelector<HTMLElement>(":scope > .dialog-head, .issue-view-head, .palette-input") ?? dialog.querySelector<HTMLElement>(".dialog-title");
    const acts = dialog.querySelector<HTMLElement>(":scope > .dialog-actions");
    const top = head === null ? dialog.getBoundingClientRect().top : head.getBoundingClientRect().bottom;
    const end = acts === null ? dialog.getBoundingClientRect().bottom : acts.getBoundingClientRect().top;
    region.style.setProperty("--toast-anchor", `${String(Math.round(top))}px`);
    region.style.setProperty("--toast-end", `${String(Math.round(end))}px`);
    return;
  }
  const above = document.querySelector<HTMLElement>(".notifications-panel") ?? document.querySelector<HTMLElement>(".app-header");
  region.style.setProperty("--toast-anchor", `${String(Math.max(0, Math.round(above?.getBoundingClientRect().bottom ?? 0)))}px`);
  region.style.removeProperty("--toast-end");
}

/**
 * A drawn row that leaves while focus is in it (a slot's replacement, a toast pushed off the stack,
 * "+N more" pressed by key): focus first goes back where it came from, before the row is taken out,
 * so it never falls to the body. A layout effect's cleanup runs while the row still stands.
 */
function useFocusKept(row: RefObject<HTMLElement | null>, onLeave: () => void) {
  useLayoutEffect(() => {
    const node = row.current;
    return () => {
      if (node !== null && document.activeElement instanceof Node && node.contains(document.activeElement)) {
        onLeave();
      }
    };
  }, [row, onLeave]);
}

/** The last row while sticky toasts wait undrawn: it opens the list. */
function MoreRow({ count, onLeave }: { count: number; onLeave: () => void }) {
  const t = useTranslate();
  const row = useRef<HTMLLIElement>(null);
  useFocusKept(row, onLeave);
  return (
    <li ref={row} className="toast-more" onMouseDown={keepFocus}>
      <button type="button" className="button button-quiet" onClick={askList}>
        {t("notifications.more", { count })}
      </button>
    </li>
  );
}

/** One toast: its tone, words, project, link, Details and Dismiss; a success leaves after TOAST_MS of time not paused. */
function ToastItem({ toast, paused, inView, onLeave }: { toast: Toast; paused: boolean; inView: string | null; onLeave: () => void }) {
  const t = useTranslate();
  const { entry, sticky, linkLabel, door } = toast;
  const left = useRef(TOAST_MS);
  const item = useRef<HTMLLIElement>(null);
  useFocusKept(item, onLeave);

  // One timer per drawn timed toast: cleared when paused, stuck, dismissed or unmounted, the time left kept.
  useEffect(() => {
    if (sticky || paused) {
      return undefined;
    }
    const started = Date.now();
    const timer = setTimeout(() => {
      dismissToast(entry.id);
    }, left.current);
    return () => {
      clearTimeout(timer);
      left.current = Math.max(0, left.current - (Date.now() - started));
    };
  }, [sticky, paused, entry.id]);

  /** Gone by a key or a link: focus first goes back where it came from, so it never falls to the body. */
  function leave() {
    onLeave();
    dismissToast(entry.id);
  }

  function onKeyDown(event: KeyboardEvent<HTMLLIElement>) {
    if (event.key === "Escape" && !event.nativeEvent.isComposing) {
      event.preventDefault();
      event.stopPropagation();
      leave();
    }
  }

  return (
    <li ref={item} className={`toast toast-${entry.tone}`} data-toast={entry.id} onMouseDown={keepFocus} onKeyDown={onKeyDown}>
      <div className="toast-head">
        <ToneMark tone={entry.tone} />
        {entry.project !== inView && (
          <bdi className="toast-project mono">{entry.project}</bdi>
        )}
        <button type="button" className="toast-dismiss" onClick={leave}>
          <Icon name="rejected" />
          <span className="sr-only">{t("notifications.dismiss")}</span>
        </button>
      </div>
      <Words entry={entry} className="toast-words" />
      {entry.link !== null && (
        <p className="toast-link">
          <a href={entry.link} onClick={leave}>
            {linkLabel === null ? t("notifications.open") : sayIn(linkLabel, t)}
          </a>
        </p>
      )}
      {door !== null && (
        <p className="toast-link">
          <a href={door} target="_blank" rel="noopener noreferrer" onClick={leave}>
            {t("ui.stepUp.open")}
          </a>
        </p>
      )}
      <NoticeDetails
        entry={entry}
        onOpen={() => {
          stickToast(entry.id);
        }}
      />
    </li>
  );
}

/**
 * The region, mounted once by the Shell (`project`: the one in view, which a toast and its speech do
 * not name). Newest on top, DRAWN at most; one over a dialog from 36rem up, between its head and its
 * acts, where an outside change outranks the rest; none over a dialog under 36rem. Sticky toasts past
 * what is drawn are counted by "+N more", which opens the list. Hovering it, focus inside it and a
 * hidden tab pause every timer. Esc on a toast dismisses it, handled here, focus going back where it
 * came from, else the view's heading.
 */
export function ToastRegion({ project }: { project: string | null }) {
  const t = useTranslate();
  const announce = useAnnounce();
  const { toasts, dialogs, panelDrawn } = useNotifications();
  const narrow = useMedia(NARROW);
  const hidden = useHidden();
  const region = useRef<HTMLDivElement>(null);
  const [hovered, setHovered] = useState(false);
  const [focused, setFocused] = useState(false);
  /** What had focus before it entered the region: it goes back there. */
  const cameFrom = useRef<HTMLElement | null>(null);
  const said = useRef({ t, project });
  useEffect(() => {
    said.current = { t, project };
  });

  // The one voice: each notification spoken once, in the language shown, naming its project when not the
  // one in view; a refusal with the daemon's words its sentence does not already hold, as its alert said them.
  useEffect(() => {
    setSpeaker((entry, assertive) => {
      const { t: shown, project: inView } = said.current;
      // A commit is said short, as the toast shows it.
      const sentence = sayAll(entry.words, shown, (value) => (value === entry.commit ? shortCommit(value) : value));
      const words = [sentence, ...(entry.tone === "error" ? entry.daemon.filter((line) => !sentence.includes(line)) : [])].join(" ");
      announce(entry.project === inView ? words : shown("notifications.of", { project: entry.project, said: words }), assertive ? "assertive" : "polite");
    });
    return () => {
      setSpeaker(null);
    };
  }, [announce]);

  const room = dialogs > 0 ? (narrow ? 0 : 1) : narrow ? 1 : DRAWN;
  const outside = toasts.find((toast) => toast.slot === "outside-stage");
  const first = toasts[0];
  const one = outside ?? first;
  const drawn = room === 1 ? (one === undefined ? [] : [one]) : toasts.slice(0, room);
  const more = room === 0 ? 0 : toasts.filter((toast) => toast.sticky && !drawn.includes(toast)).length;
  const shown = drawn.length > 0;

  // Nothing drawn: no pointer over it, no focus in it, whatever the last events said.
  if (!shown && (hovered || focused)) {
    setHovered(false);
    setFocused(false);
  }

  // One ResizeObserver: the header, or the dialog on top, or the list's open panel; disconnected as they change or the region goes.
  useLayoutEffect(() => {
    const node = region.current;
    if (node === null || !shown) {
      return undefined;
    }
    const dialog = dialogs > 0 ? topDialog() : null;
    measure(node, dialog);
    const observer = new ResizeObserver(() => {
      measure(node, dialog);
    });
    const watched = dialog ?? (panelDrawn ? document.querySelector(".notifications-panel") : null) ?? document.querySelector(".app-header");
    if (watched !== null) {
      observer.observe(watched);
    }
    return () => {
      observer.disconnect();
    };
  }, [dialogs, shown, panelDrawn]);

  function onFocus(event: FocusEvent<HTMLElement>) {
    const from = event.relatedTarget;
    if (!(from instanceof Node) || !event.currentTarget.contains(from)) {
      cameFrom.current = from instanceof HTMLElement ? from : null;
    }
    setFocused(true);
  }

  function onBlur(event: FocusEvent<HTMLElement>) {
    const to = event.relatedTarget;
    if (!(to instanceof Node) || !event.currentTarget.contains(to)) {
      setFocused(false);
    }
  }

  /** Focus inside the region leaves before its toast goes: back where it came from, else the view's heading, never the body. */
  const focusBack = useCallback(() => {
    if (!(document.activeElement instanceof Node) || region.current?.contains(document.activeElement) !== true) {
      return;
    }
    const back = cameFrom.current;
    const target = back !== null && back.isConnected && back.closest("[inert]") === null ? back : document.querySelector<HTMLElement>("#main h1");
    target?.focus();
  }, []);

  // Focus no longer in the region, however it left (a row taken out from under it): no timer stays paused for it.
  useLayoutEffect(() => {
    if (focused && !(document.activeElement instanceof Node && region.current?.contains(document.activeElement) === true)) {
      setFocused(false);
    }
  }, [focused, toasts]);

  const classes = ["toast-region", dialogs > 0 && "toast-region-dialog"].filter(Boolean).join(" ");
  return createPortal(
    <div ref={region} className={classes} data-toast-region="">
      {shown && (
        <section
          className="toast-stack"
          aria-label={t("notifications.title")}
          onMouseEnter={() => {
            setHovered(true);
          }}
          onMouseLeave={() => {
            setHovered(false);
          }}
          onFocus={onFocus}
          onBlur={onBlur}
        >
          <ol className="toast-list">
            {drawn.map((toast) => (
              <ToastItem key={toast.entry.id} toast={toast} paused={hovered || focused || hidden} inView={project} onLeave={focusBack} />
            ))}
            {more > 0 && <MoreRow count={more} onLeave={focusBack} />}
          </ol>
        </section>
      )}
    </div>,
    document.body,
  );
}
