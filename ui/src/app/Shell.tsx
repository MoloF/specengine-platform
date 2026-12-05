import { lazy, Suspense, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type MouseEvent } from "react";
import { apiErrorOf } from "../api/client";
import { useDataSource } from "../api/provider";
import { useCardWriting, useIdentity, useLiveQueue, useProjects, useWorkspaces } from "../api/queries";
import type { Project } from "../api/types";
import { BoardView, type BoardMemory, type BoardState } from "../board/BoardView";
import { DocModal } from "../doc/DocModal";
import { DocPage } from "../doc/DocPage";
import { FlowView, type FlowMemory, type FlowState } from "../flow/FlowView";
import { HealthView } from "../health/HealthView";
import type { DocumentsMemory, DocumentsState } from "../documents/DocumentsView";
import type { GraphMemory, GraphSettings } from "../graph/settings";
import { HomeView } from "../overview/HomeView";
import { InboxView } from "../inbox/InboxView";
import { outsideNotice } from "../inbox/outside";
import { Palette } from "../palette/Palette";
import { createRoundMemory } from "../round/memory";
import type { RoadmapMemory, RoadmapTab } from "../roadmap/RoadmapView";
import { QuestionsView } from "../round/QuestionsView";
import { useTranslate } from "../i18n";
import { TreeView } from "../tree/TreeView";
import { Announcer } from "../ui/announcer";
import { focusables } from "../ui/Dialog";
import { focusIsLost } from "../ui/focus";
import { Icon } from "../ui/Icon";
import { bindNotifications, notify } from "../ui/notify";
import { ErrorPanel, Skeleton } from "../ui/states";
import { ToastRegion } from "../ui/ToastRegion";
import { useFocusLater } from "../ui/useFocusLater";
import { useRetainedFailure } from "../ui/useRetainedFailure";
import { choosesByLogin, isDirection, landingHash, useWorkspaceChoice } from "../workspace/choice";
import { ModuleBar } from "../workspace/ModuleBar";
import { ConfigNotes, WorkspaceSwitcher } from "../workspace/WorkspaceControls";
import { isJumpChord, JUMP_KEYSHORTCUTS } from "./chord";
import { DataSource } from "./DataSource";
import { ErrorBoundary } from "./ErrorBoundary";
import { LanguageSwitcher } from "./LanguageSwitcher";
import { NotificationsButton } from "./NotificationsButton";
import { ThemeSwitcher } from "./ThemeSwitcher";
import { closeDoc, forgetDoc, openDocFrom, pushHash, replaceHash, useHash } from "./location";
import { ALL_SECTIONS, feedHash, guideRefOf, homeHash, mentionsHash, navOf, parseHash, sectionHash, type Route } from "./routes";
import { ShortcutsDialog, ShortcutsOpener } from "./shortcuts";
import { SyncLine } from "./SyncLine";
import { NotFound, ViewFailure } from "./views";

/**
 * The Roadmap and the Graph arrive in chunks of their own, out of first load
 * (docs/features/handoff-progress.md "Acceptance criteria", S-1); a skeleton stands meanwhile.
 */
const RoadmapView = lazy(() => import("../roadmap/RoadmapView").then((module) => ({ default: module.RoadmapView })));
const GraphView = lazy(() => import("../graph/GraphView").then((module) => ({ default: module.GraphView })));
/**
 * Activity, the feed, a chunk of its own too (docs/features/auto-feed.md "The UI"); so is a task's
 * page, a view reached by its link alone, which keeps first load within its budget as the feed joins it.
 */
const CardPage = lazy(() => import("../board/CardPage").then((module) => ({ default: module.CardPage })));
const FeedView = lazy(() => import("../feed/FeedView").then((module) => ({ default: module.FeedView })));
/**
 * Agent tasks, a chunk of its own, as the Roadmap's: a section off the implicit department's nav, so
 * first load keeps room for the comments' glue (docs/features/comments.md "UI"; docs/canon/ui-languages.md "Size").
 */
const TasksView = lazy(() => import("../tasks/TasksView").then((module) => ({ default: module.TasksView })));
/** Documents, every document as a library, a chunk of its own (docs/features/doc-library.md "Acceptance criteria", DL19). */
const DocumentsView = lazy(() => import("../documents/DocumentsView").then((module) => ({ default: module.DocumentsView })));
/** A topic of SpecEngine's guide, a chunk of its own, reached by its link alone (docs/features/specengine-guide.md "The UI"). */
const GuideTopicView = lazy(() => import("../guide/GuideTopicView").then((module) => ({ default: module.GuideTopicView })));
/** Mentions and the nav's badge, chunks of their own, the badge read once the nav stands (docs/features/comments.md "UI"). */
const MentionsView = lazy(() => import("../comments/MentionsView").then((module) => ({ default: module.MentionsView })));
const MentionsBadge = lazy(() => import("../comments/MentionsBadge").then((module) => ({ default: module.MentionsBadge })));

/**
 * Calls `onLanded` once committed beside a lazy view: a Suspense boundary resolves without the
 * Shell rendering again, so the heading a jump or a new view waits on is focused from here.
 */
function Landed({ onLanded }: { onLanded: () => void }) {
  useEffect(() => {
    onLanded();
  }, [onLanded]);
  return null;
}

/** The chord's hint on the "Jump to" button: Cmd on an Apple keyboard, else Ctrl; the cap is the catalog's. */
const CHORD_HINT = /Mac|iPhone|iPad/.test(navigator.userAgent) ? "app.chordApple" : "app.chordOther";

/** One key per view: per section of a project, per card's page, per guide topic, per project's home; `#/` is "home". */
function viewKeyOf(route: Route): string {
  if (route.type === "section") {
    // A guide topic is a view of its own; its rules, places in it.
    const guide = route.section === "documents" ? guideRefOf(route.id) : null;
    if (guide !== null) {
      return `${route.project}/documents/guide/${guide.topic}`;
    }
    return route.view === undefined ? `${route.project}/${route.section}` : `${route.project}/${route.section}/${route.id ?? ""}/${route.view}`;
  }
  if (route.type === "feed") {
    // Its two tabs are one view: a tab's switch keeps the focus where it is.
    return `${route.project}/feed`;
  }
  if (route.type === "mentions") {
    return `${route.project}/mentions`;
  }
  return route.type === "project" ? `project:${route.project}` : route.type;
}

/** The project a route names, if any. */
function projectOf(route: Route): string | null {
  return route.type === "section" || route.type === "project" || route.type === "feed" || route.type === "mentions" ? route.project : null;
}

/** The document a route opens in the modal, if any. */
function docRefOf(route: Route): string | null {
  return route.type === "section" || route.type === "project" || route.type === "mentions" ? (route.doc ?? null) : null;
}

/**
 * What the document view keeps per project for the page's life: Inside and History expanded or not
 * (docs/features/doc-modal.md "Acceptance criteria", DM-13; docs/features/node-history.md "Acceptance criteria", NH7).
 */
export interface DocState {
  insideOpen: boolean;
  historyOpen: boolean;
}

/** A project's document view before any choice: both parts collapsed. */
const DOC_STATE: DocState = { insideOpen: false, historyOpen: false };

/**
 * Where focus goes once the document modal is gone: its opener while it stands and is not inert;
 * else the dialog left on top (a card's modal: its title); else the view's `h1`.
 */
function afterDocModal(opener: HTMLElement | SVGElement | null, main: HTMLElement | null): HTMLElement | SVGElement | null {
  if (opener !== null && opener.isConnected && opener.closest("[inert]") === null) {
    return opener;
  }
  const open = Array.from(document.querySelectorAll<HTMLElement>('[role="dialog"]')).filter((dialog) => dialog.closest("[inert]") === null);
  const under = open.at(-1);
  if (under !== undefined) {
    return under.querySelector<HTMLElement>(".dialog-title[tabindex]") ?? focusables(under)[0] ?? under;
  }
  return main?.querySelector<HTMLElement>("h1") ?? main;
}

/**
 * The labelled project select. When the projects cannot be read it says so with the daemon's
 * message and a Retry, instead of waiting forever; after a successful retry focus lands on the
 * select rather than nowhere.
 */
function ProjectSwitcher({
  route,
  projects,
  failure,
  retrying,
  onRetry,
}: {
  route: Route;
  projects: Project[] | undefined;
  /** The daemon's message when the projects could not be read and none are known. */
  failure: string | null;
  retrying: boolean;
  onRetry: () => void;
}) {
  const t = useTranslate();
  const select = useRef<HTMLSelectElement>(null);
  const retried = useRef(false);
  const current = projectOf(route) ?? "";
  const known = projects ?? [];
  const listed = known.some((project) => project.slug === current);

  useEffect(() => {
    if (!retried.current || projects === undefined) {
      return;
    }
    retried.current = false;
    if (focusIsLost()) {
      select.current?.focus();
    }
  }, [projects]);

  if (projects === undefined && failure !== null) {
    return (
      <div className="project-switcher project-switcher-failed">
        <span className="project-switcher-error">
          <Icon name="alert" />
          <span>{t("app.project.failed")}</span>
        </span>
        <span className="verbatim" lang="en">
          {failure}
        </span>
        {/* The accessible name starts with the visible label (WCAG 2.5.3); the rest is for screen readers. */}
        <button
          type="button"
          className="button"
          aria-disabled={retrying}
          onClick={() => {
            if (!retrying) {
              retried.current = true;
              onRetry();
            }
          }}
        >
          <Icon name="retry" />
          <span>
            {retrying ? t("ui.retrying") : t("ui.retry")} <span className="sr-only">{t("app.project.retryWhat")}</span>
          </span>
        </button>
      </div>
    );
  }

  return (
    <div className="header-select project-switcher">
      <label htmlFor="project-switcher" className="sr-only">
        {t("app.project.label")}
      </label>
      <Icon name="project" />
      <select
        id="project-switcher"
        ref={select}
        className="field header-field"
        value={current}
        disabled={projects === undefined}
        onChange={(event) => {
          // A section keeps its section; the home and any other route land on the other project's home.
          const other = event.target.value;
          pushHash(route.type === "section" ? sectionHash(other, route.section) : route.type === "feed" ? feedHash(other, route.tab) : route.type === "mentions" ? mentionsHash(other) : homeHash(other));
        }}
      >
        {!listed && (
          <option value={current} disabled>
            {projects === undefined ? t("app.project.loading") : current === "" ? t("app.project.choose") : current}
          </option>
        )}
        {known.map((project) => (
          <option key={project.slug} value={project.slug}>
            {project.name ?? project.slug}
          </option>
        ))}
      </select>
    </div>
  );
}

/**
 * Header, the home and the chosen workspace's sections, the current view inside its own error
 * boundary, the jump palette. A workspace orders the nav and hides no route: every section renders
 * at its hash, from the palette and from any link (docs/features/workspaces.md "The UI", W4).
 */
export function Shell({ scenario }: { scenario: string | null }) {
  const t = useTranslate();
  const hash = useHash();
  const route = parseHash(hash);
  const projects = useProjects();
  const projectsFailure = useRetainedFailure(projects.error, projects.isFetching);
  const dataSource = useDataSource();
  const focusLater = useFocusLater();
  const main = useRef<HTMLElement>(null);
  const shortcutsTrigger = useRef<HTMLElement | null>(null);
  const shownKey = useRef(viewKeyOf(route));
  /** Retry was pressed on the home view's error panel; the answer takes away the Retry that had focus. */
  const homeRetried = useRef(false);
  const [shortcutsOpen, setShortcutsOpen] = useState(false);
  const [paletteOpen, setPaletteOpen] = useState(false);
  /** The palette is open, as the document's key listener sees it, ahead of the next render. */
  const paletteShown = useRef(false);
  const paletteTrigger = useRef<HTMLElement | null>(null);
  const paletteInput = useRef<HTMLInputElement>(null);
  /** A jump's hash: once the route shows it, the view's `h1` takes the focus (once). */
  const jumpedTo = useRef<string | null>(null);
  /** A new view whose heading was not drawn yet (a lazy view's skeleton), and what had focus then. */
  const headingWanted = useRef<{ key: string; from: Element | null } | null>(null);
  /** The hash the Shell last rendered, set before any effect of that commit, a lazy view's included. */
  const renderedHash = useRef(hash);
  useLayoutEffect(() => {
    renderedHash.current = hash;
  });
  /** The Graph's options per project for this page's life; never in the hash (docs/features/ui-graph.md). */
  const graphSettings = useRef(new Map<string, GraphSettings>());
  const graphMemory = useMemo<GraphMemory>(
    () => ({
      recall: (project) => graphSettings.current.get(project),
      remember: (project, settings) => {
        graphSettings.current.set(project, settings);
      },
    }),
    [],
  );
  /** The Roadmap's tab per project for this page's life; never in the hash (docs/features/roadmap-screen.md). */
  const roadmapTabs = useRef(new Map<string, RoadmapTab>());
  const roadmapMemory = useMemo<RoadmapMemory>(
    () => ({
      recall: (project) => roadmapTabs.current.get(project),
      remember: (project, tab) => {
        roadmapTabs.current.set(project, tab);
      },
    }),
    [],
  );
  /** The Flow's tab and last place per project for this page's life: a bare `#/<p>/flow` takes the last place (docs/features/writer-studio.md D5). */
  const flowStates = useRef(new Map<string, FlowState>());
  const flowMemory = useMemo<FlowMemory>(
    () => ({
      recall: (project) => flowStates.current.get(project),
      remember: (project, state) => {
        flowStates.current.set(project, state);
      },
    }),
    [],
  );
  /** The Board's tab, filters, Show cancelled and folded lanes per project for this page's life; never in the hash (`ui/README.md` "Screen rules", Shell). */
  const boardStates = useRef(new Map<string, BoardState>());
  const boardMemory = useMemo<BoardMemory>(
    () => ({
      recall: (project) => boardStates.current.get(project),
      remember: (project, state) => {
        boardStates.current.set(project, state);
      },
    }),
    [],
  );
  /** Documents' facets, Include archive and order per project for this page's life; its module is the stored choice (docs/canon/spec-library.md "The screen"). */
  const documentsStates = useRef(new Map<string, DocumentsState>());
  const documentsMemory = useMemo<DocumentsMemory>(
    () => ({
      recall: (project) => documentsStates.current.get(project),
      remember: (project, state) => {
        documentsStates.current.set(project, state);
      },
    }),
    [],
  );
  /** The Questions screen's drafts, limit and last outcome per project for this page's life; a reload drops them (docs/features/ui-round.md). */
  const [roundMemory] = useState(createRoundMemory);
  /** The document view's choices per project for this page's life: Inside and History kept open or not. */
  const [docStates, setDocStates] = useState<ReadonlyMap<string, DocState>>(() => new Map());
  const firstProject = projects.data?.[0]?.slug ?? null;
  const viewKey = viewKeyOf(route);
  const routeProject = projectOf(route);
  /** The route's project once the daemon has named it among its projects. */
  const shownProject = routeProject !== null && projects.data?.some((project) => project.slug === routeProject) === true ? routeProject : null;
  // The shown project's live queue; a stage it says changed outside this tab is a sticky warning toast
  // on every screen (docs/canon/decision-staging.md "UI"; docs/features/ui-notifications.md "Description and interactions", 6).
  const live = useLiveQueue(shownProject);
  const outsideChange = live.outside;
  /**
   * The last change raised, by project and sequence number (a tail numbers its own project's events):
   * coming back to the project hands the same one over again, never raised twice; another project's
   * change of the same number is raised.
   */
  const outsideRaised = useRef<string | null>(null);
  useEffect(() => {
    const key = outsideChange === null ? null : `${outsideChange.project}/${String(outsideChange.seq)}`;
    if (outsideChange === null || key === outsideRaised.current) {
      return;
    }
    outsideRaised.current = key;
    notify(outsideNotice(outsideChange));
  }, [outsideChange]);
  const navProject = routeProject ?? firstProject;
  // The nav's project's workspaces and modules (docs/features/workspaces.md "The UI"): a config
  // read, no turn; while it is out the nav is a skeleton, and failed it lists every section.
  const workspaces = useWorkspaces(navProject ?? "", navProject !== null);
  const workspacesFailure = useRetainedFailure(workspaces.error, workspaces.isFetching);
  // Whose choice the lens is (docs/features/hub-department.md "Acceptance criteria", HD3): a hub's
  // login, null locally, once the identity is read; while it is out a lens the login could change waits
  // with the nav's skeleton; failed, no stored choice is read or written and the lens lands on the
  // served default.
  const identity = useIdentity();
  const identityFailure = useRetainedFailure(identity.error, identity.isFetching);
  // The list of this tab's acts is the login's: stored once the identity says whose (a local daemon's
  // none); until then, or failed, kept for the page (docs/features/ui-notifications.md "Data").
  const listLogin = identity.data === undefined ? undefined : identity.data.login;
  useEffect(() => {
    bindNotifications(listLogin);
  }, [listLogin]);
  const identityPending = identity.data === undefined && identityFailure === null;
  /** The workspaces document the lens is chosen over: none while the login it is chosen for is out and could change it. */
  const lens = identityPending && workspaces.data !== undefined && choosesByLogin(workspaces.data) ? undefined : workspaces.data;
  const choice = useWorkspaceChoice(navProject, identity.data?.login, lens);
  /** The workspaces read failed with no answer to keep: every section is shown. */
  const workspacesFailed = workspaces.data === undefined && workspacesFailure !== null;
  const navRef = useRef<HTMLElement>(null);
  /** Retry was pressed in the config notes; its answer may take the button that had focus. */
  const workspacesRetried = useRef(false);
  /**
   * The root the Spec tree and the Flow read from: the chosen module's, null for the whole project
   * (no module, or the read failed), undefined while the read is out, so neither view reads before
   * its module is known (WS-9). A direction has no root: the Tree lists its kinds instead
   * (`moduleKinds`), and Flow reads it as All modules
   * (docs/features/departments.md "Acceptance criteria", DP-11, DP-12).
   */
  const moduleRoot = lens !== undefined ? (choice.module?.root ?? null) : workspacesFailed ? null : undefined;
  const moduleKinds = choice.module !== null && isDirection(choice.module) ? choice.module.kinds : null;
  const landingProject = route.type === "home" ? firstProject : null;
  const landing = landingProject === null ? null : lens !== undefined ? landingHash(landingProject, choice.workspace) : workspacesFailed ? homeHash(landingProject) : null;

  // `#/` is the first project's landing in its chosen workspace, once its workspaces and the login are
  // read (a first visit's, the default's: docs/features/hub-department.md "Acceptance criteria", HD3), or
  // its home if they cannot be; without a history entry of its own. A typed `#/<p>` is never redirected.
  useEffect(() => {
    if (landing !== null) {
      replaceHash(landing, { keepDoc: false });
    }
  }, [landing]);

  // The document modal (docs/features/doc-modal.md "Acceptance criteria", DM-9): the route's `doc`,
  // held while a card write is out, so Back takes effect once it settles; on a project's route only,
  // never over a project the daemon does not list.
  const routeDoc = docRefOf(route);
  const writing = useCardWriting(routeProject ?? "");
  const [shownDoc, setShownDoc] = useState<string | null>(routeDoc);
  if (shownDoc !== routeDoc && !writing) {
    setShownDoc(routeDoc);
  }
  const docShown = shownDoc !== null && routeProject !== null && !(projects.data !== undefined && !projects.data.some((project) => project.slug === routeProject));
  // The modal gone, by whatever means: focus back to its opener, else the dialog under it, else the view's heading.
  const docBefore = useRef(docShown);
  // A modal this page finds open on its first render came by URL: no entry of its own to go back to.
  useEffect(() => {
    forgetDoc();
  }, []);
  useEffect(() => {
    const was = docBefore.current;
    docBefore.current = docShown;
    if (was && !docShown) {
      const opener = forgetDoc();
      focusLater(() => afterDocModal(opener, main.current));
    }
  }, [docShown, focusLater]);
  const docState = routeProject === null ? DOC_STATE : (docStates.get(routeProject) ?? DOC_STATE);
  const { insideOpen, historyOpen } = docState;
  /** One choice of the route's project's document view changed, the other kept. */
  function setDocState(change: Partial<DocState>) {
    if (routeProject !== null) {
      setDocStates((states) => new Map(states).set(routeProject, { ...(states.get(routeProject) ?? DOC_STATE), ...change }));
    }
  }
  function setInsideOpen(open: boolean) {
    setDocState({ insideOpen: open });
  }
  function setHistoryOpen(open: boolean) {
    setDocState({ historyOpen: open });
  }

  // A Retry in the config notes answered: the nav changed under it; focus lost with the button goes there.
  useEffect(() => {
    if (!workspacesRetried.current || workspaces.data === undefined) {
      return;
    }
    workspacesRetried.current = false;
    if (focusIsLost()) {
      navRef.current?.querySelector<HTMLElement>("a")?.focus();
    }
  }, [workspaces.data]);

  // A palette jump: focus went to main as the palette closed; the destination's heading takes it
  // once rendered, also when the view stays the same (one task to another). A lazy view's heading
  // lands with its chunk, without a render of the Shell: `Landed` runs this again then.
  const focusJumped = useCallback(() => {
    const wanted = jumpedTo.current;
    if (wanted === null || renderedHash.current !== wanted) {
      return;
    }
    const heading = main.current?.querySelector<HTMLElement>("h1");
    if (heading !== null && heading !== undefined) {
      jumpedTo.current = null;
      heading.focus();
    }
  }, []);
  useEffect(() => {
    focusJumped();
  });

  // The chord, Cmd-K or Ctrl-K: the shell's one document key listener (capture), for the palette
  // only, from anywhere, a text field included. Every other key passes untouched.
  const chordAction = useRef<() => void>(() => undefined);
  useEffect(() => {
    chordAction.current = () => {
      // Over no dialog, or over the document modal when it is the top one (focus in it): the palette picks documents there too.
      const active = document.activeElement;
      const overDoc = active !== null && active.closest(".doc-modal") !== null;
      if (paletteShown.current) {
        paletteInput.current?.focus();
      } else if (document.querySelector('[role="dialog"]') === null || overDoc) {
        openPalette(document.activeElement instanceof HTMLElement && document.activeElement !== document.body ? document.activeElement : null);
      }
    };
  });
  useEffect(() => {
    function onChord(event: KeyboardEvent) {
      if (!isJumpChord(event)) {
        return;
      }
      event.preventDefault();
      chordAction.current();
    }
    document.addEventListener("keydown", onChord, true);
    return () => {
      document.removeEventListener("keydown", onChord, true);
    };
  }, []);

  // A new view focuses its heading. Leaving home does so only after a Retry there whose button has
  // gone with focus on it; on first load focus stays at the top of the page. A dialog the new view
  // opened (the Board's card) keeps the focus it took.
  useEffect(() => {
    const previous = shownKey.current;
    shownKey.current = viewKey;
    if (previous === viewKey) {
      return;
    }
    headingWanted.current = null;
    const afterRetry = previous === "home" && homeRetried.current && focusIsLost();
    if (previous === "home") {
      homeRetried.current = false;
    }
    if ((previous !== "home" || afterRetry) && (document.activeElement?.closest('[role="dialog"]') ?? null) === null) {
      const heading = main.current?.querySelector<HTMLElement>("h1");
      if (heading !== null && heading !== undefined) {
        heading.focus();
      } else {
        headingWanted.current = { key: viewKey, from: document.activeElement };
      }
    }
  }, [viewKey]);

  // A lazy view landed: a jump's heading, else a new view's heading, if focus has not moved meanwhile.
  const onLanded = useCallback(() => {
    focusJumped();
    const wanted = headingWanted.current;
    headingWanted.current = null;
    if (wanted === null || wanted.key !== shownKey.current) {
      return;
    }
    if ((document.activeElement === wanted.from || focusIsLost()) && (document.activeElement?.closest('[role="dialog"]') ?? null) === null) {
      main.current?.querySelector<HTMLElement>("h1")?.focus();
    }
  }, [focusJumped]);

  // A Retry on home answered with no projects stays on home: its heading takes the focus.
  useEffect(() => {
    if (!homeRetried.current || projects.data?.length !== 0) {
      return;
    }
    homeRetried.current = false;
    if (focusIsLost()) {
      main.current?.querySelector<HTMLElement>("h1")?.focus();
    }
  }, [projects.data]);

  function retryProjects() {
    void projects.refetch({ cancelRefetch: false });
  }

  function openShortcuts() {
    shortcutsTrigger.current = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    setShortcutsOpen(true);
  }

  function closeShortcuts() {
    setShortcutsOpen(false);
    const back = shortcutsTrigger.current;
    focusLater(() => (back?.isConnected === true ? back : null));
  }

  function openPalette(trigger: HTMLElement | null) {
    paletteTrigger.current = trigger;
    paletteShown.current = true;
    jumpedTo.current = null;
    setPaletteOpen(true);
  }

  function closePalette() {
    paletteShown.current = false;
    setPaletteOpen(false);
    const back = paletteTrigger.current;
    focusLater(() => (back?.isConnected === true ? back : main.current));
  }

  /** One history entry, none to the hash shown; focus to main, then the destination's heading. */
  function jump(target: string) {
    paletteShown.current = false;
    setPaletteOpen(false);
    jumpedTo.current = target;
    if (target !== window.location.hash) {
      pushHash(target);
    }
    focusLater(() => main.current);
  }

  /**
   * A document picked in the palette, of the palette's project: the modal over the current screen, or
   * the open one's document replaced; over that project's home when the current route shows no modal
   * of it (no project, a route naming nothing, a project the daemon does not list, another project).
   */
  function jumpToDoc(ref: string, project: string) {
    paletteShown.current = false;
    setPaletteOpen(false);
    jumpedTo.current = null;
    const trigger = paletteTrigger.current;
    const here = (route.type === "project" || route.type === "section") && route.project === project && !(projects.data !== undefined && !projects.data.some((listed) => listed.slug === project));
    openDocFrom(ref, trigger, here ? window.location.hash : homeHash(project));
    // The same document already open: nothing mounts, so focus goes back where the palette was asked.
    focusLater(() => (document.activeElement !== null && document.activeElement !== document.body ? null : trigger?.isConnected === true ? trigger : main.current));
  }

  const inboxHref = navProject === null ? "#/" : sectionHash(navProject, "inbox");

  function chooseWorkspace(name: string) {
    if (navProject === null || lens === undefined) {
      return;
    }
    choice.chooseWorkspace(name);
    // Its landing, one history entry (none when it is the hash shown).
    pushHash(landingHash(navProject, lens.workspaces.find((workspace) => workspace.name === name) ?? null));
  }

  function retryWorkspaces() {
    workspacesRetried.current = true;
    void workspaces.refetch({ cancelRefetch: false });
  }

  // The nav: the chosen workspace's sections; every section when the read failed, or with no project
  // to read them for (the projects could not be read, or there are none); a skeleton while it is out.
  const navPending = navProject === null ? projects.data === undefined && projectsFailure === null : lens === undefined && !workspacesFailed;
  const navSections = choice.workspace?.sections ?? ALL_SECTIONS;
  const routeModules = route.type === "section" && route.section === "tree" ? (workspaces.data?.modules ?? []) : [];
  const guideTopic = route.type === "section" && route.section === "documents" ? guideRefOf(route.id) : null;

  let view;
  if (route.type === "not_found") {
    view = <NotFound reason={t("app.notFound.nothingAt", { hash })} inboxHref={inboxHref} />;
  } else if (route.type === "home") {
    if (projects.data === undefined && projectsFailure !== null) {
      view = (
        <section className="view" aria-labelledby="view-title">
          <header className="view-head">
            <h1 id="view-title" tabIndex={-1}>
              {t("app.start.projects")}
            </h1>
          </header>
          <ErrorPanel
            title={t("app.start.failed")}
            message={apiErrorOf(projectsFailure).message}
            retrying={projects.isFetching}
            attempt={projects.errorUpdateCount}
            onRetry={() => {
              homeRetried.current = true;
              retryProjects();
            }}
          />
        </section>
      );
    } else if (projects.data?.length === 0) {
      view = (
        <section className="view" aria-labelledby="view-title">
          <header className="view-head">
            <h1 id="view-title" tabIndex={-1}>
              {t("app.start.none")}
            </h1>
          </header>
          <p>{t("app.start.noneNext")}</p>
        </section>
      );
    } else {
      view = <Skeleton label={t("app.start.opening")} lines={3} />;
    }
  } else if (projects.data !== undefined && !projects.data.some((project) => project.slug === route.project)) {
    view = <NotFound reason={t("app.notFound.noProject", { project: route.project })} inboxHref={inboxHref} />;
  } else if (route.type === "project") {
    // The chosen department's Overview (docs/features/department-overview.md "Acceptance criteria",
    // DO12): its departments null while their read is out, none when it failed.
    view = (
      <HomeView
        key={route.project}
        project={route.project}
        workspace={choice.workspace}
        module={choice.module}
        workspaces={lens?.workspaces ?? (workspacesFailed ? [] : null)}
      />
    );
  } else if (route.type === "feed") {
    view = (
      <Suspense key={route.project} fallback={<Skeleton label={t("feed.loading", { project: route.project })} lines={6} />}>
        <FeedView project={route.project} tab={route.tab} />
        <Landed onLanded={onLanded} />
      </Suspense>
    );
  } else if (route.type === "mentions") {
    view = (
      <Suspense key={route.project} fallback={<Skeleton label={t("app.lazy.mentions")} lines={6} />}>
        <MentionsView project={route.project} />
        <Landed onLanded={onLanded} />
      </Suspense>
    );
  } else if (route.section === "inbox") {
    view = <InboxView key={route.project} project={route.project} selectedId={route.id} />;
  } else if (route.section === "tasks") {
    view = (
      <Suspense key={route.project} fallback={<Skeleton label={t("app.lazy.tasks")} lines={6} />}>
        <TasksView project={route.project} taskId={route.id} />
        <Landed onLanded={onLanded} />
      </Suspense>
    );
  } else if (route.section === "tree" && route.view !== undefined && route.id !== null) {
    view = <DocPage key={`${route.project}/${route.id}`} project={route.project} docRef={route.id} insideOpen={insideOpen} onInside={setInsideOpen} historyOpen={historyOpen} onHistory={setHistoryOpen} />;
  } else if (route.section === "board" && route.view !== undefined && route.id !== null) {
    view = (
      <Suspense key={`${route.project}/${route.id}`} fallback={<Skeleton label={t("board.panel.loading", { id: route.id })} lines={6} />}>
        <CardPage project={route.project} id={route.id} />
        <Landed onLanded={onLanded} />
      </Suspense>
    );
  } else if (route.section === "board") {
    view = (
      <BoardView
        key={route.project}
        project={route.project}
        cardId={route.id}
        memory={boardMemory}
        flows={choice.workspace?.flows ?? null}
        flowsKnown={lens !== undefined || workspacesFailed}
        lens={choice.workspace?.name ?? null}
      />
    );
  } else if (route.section === "roadmap") {
    view = (
      <Suspense key={route.project} fallback={<Skeleton label={t("app.lazy.roadmap")} lines={6} />}>
        <RoadmapView project={route.project} itemId={route.id} memory={roadmapMemory} />
        <Landed onLanded={onLanded} />
      </Suspense>
    );
  } else if (route.section === "flow") {
    // The module is in Flow's hash, the stored one its default; its bar is in the places pane (docs/features/writer-studio.md D4).
    view = (
      <FlowView
        key={route.project}
        project={route.project}
        nodeRef={route.id}
        query={route.query}
        memory={flowMemory}
        modules={workspaces.data?.modules ?? []}
        storedModule={choice.module}
        onChooseModule={choice.chooseModule}
        moduleKnown={moduleRoot !== undefined}
      />
    );
  } else if (route.section === "tree") {
    view = (
      <TreeView
        key={route.project}
        project={route.project}
        nodeRef={route.id}
        moduleRoot={moduleRoot ?? null}
        moduleKinds={moduleKinds}
        moduleTitle={moduleKinds === null ? null : (choice.module?.title ?? null)}
        moduleKnown={moduleRoot !== undefined}
      />
    );
  } else if (route.section === "documents" && guideTopic !== null) {
    // A topic of SpecEngine's guide, read only, no project turn (docs/features/specengine-guide.md "The UI").
    view = (
      <Suspense key={`${route.project}/${guideTopic.topic}`} fallback={<Skeleton label={t("app.lazy.guide")} lines={6} />}>
        <GuideTopicView project={route.project} topic={guideTopic.topic} rule={guideTopic.rule} memory={documentsMemory} />
        <Landed onLanded={onLanded} />
      </Suspense>
    );
  } else if (route.section === "documents") {
    // The Module facet is the module bar's stored choice, read and written here (docs/canon/spec-library.md "The screen").
    view = (
      <Suspense key={route.project} fallback={<Skeleton label={t("app.lazy.documents")} lines={6} />}>
        <DocumentsView
          project={route.project}
          memory={documentsMemory}
          modules={workspaces.data?.modules ?? []}
          module={choice.module}
          onChooseModule={choice.chooseModule}
          moduleKnown={moduleRoot !== undefined}
        />
        <Landed onLanded={onLanded} />
      </Suspense>
    );
  } else if (route.section === "graph") {
    view = (
      <Suspense key={route.project} fallback={<Skeleton label={t("app.lazy.graph")} lines={6} />}>
        <GraphView project={route.project} nodeRef={route.id} memory={graphMemory} />
        <Landed onLanded={onLanded} />
      </Suspense>
    );
  } else if (route.section === "health") {
    view = <HealthView key={route.project} project={route.project} />;
  } else {
    view = <QuestionsView key={route.project} project={route.project} memory={roundMemory} proposal={route.proposal ?? null} />;
  }

  return (
    <ShortcutsOpener value={openShortcuts}>
      <Announcer>
        <a
          className="skip-link"
          href="#main"
          onClick={(event) => {
            event.preventDefault();
            main.current?.focus();
          }}
        >
          {t("app.skipToContent")}
        </a>
        <header className="app-header">
          <p className="brand">{t("app.brand")}</p>
          <ProjectSwitcher
            route={route}
            projects={projects.data}
            failure={projectsFailure === null ? null : apiErrorOf(projectsFailure).message}
            retrying={projects.isFetching}
            onRetry={retryProjects}
          />
          {navProject !== null && choice.workspace !== null && lens !== undefined && (
            <WorkspaceSwitcher workspaces={lens.workspaces} chosen={choice.workspace} onChoose={chooseWorkspace} />
          )}
          {navProject !== null && (
            <ConfigNotes
              key={navProject}
              notes={workspaces.data?.notes ?? []}
              failure={workspacesFailure === null ? null : apiErrorOf(workspacesFailure).message}
              kept={workspaces.data !== undefined}
              retrying={workspaces.isFetching}
              attempt={workspaces.errorUpdateCount}
              onRetry={retryWorkspaces}
            />
          )}
          <LanguageSwitcher />
          <ThemeSwitcher />
          <DataSource dataSource={dataSource} scenario={scenario} />
          <button
            type="button"
            className="button button-quiet jump-button"
            aria-haspopup="dialog"
            aria-keyshortcuts={JUMP_KEYSHORTCUTS}
            onClick={(event: MouseEvent<HTMLButtonElement>) => {
              openPalette(event.currentTarget);
            }}
          >
            <Icon name="search" />
            <span className="header-button-label">{t("app.jumpTo")}</span>
            <kbd className="jump-hint" aria-hidden="true">
              {t(CHORD_HINT)}
            </kbd>
          </button>
          <button type="button" className="button button-quiet shortcuts-button" onClick={openShortcuts}>
            <Icon name="keyboard" />
            <span className="header-button-label">{t("app.shortcutsButton")}</span>
          </button>
          <NotificationsButton project={routeProject} />
        </header>
        <div className="app-body">
          <nav ref={navRef} className="app-nav" aria-label={t("app.navLabel")} aria-busy={navPending ? true : undefined}>
            {navPending ? (
              <Skeleton label={t("workspace.navPending")} lines={6} />
            ) : (
              <ul>
                {navOf(navProject ?? "", navSections, t).map((entry) => {
                  // A section the nav does not list still renders at its hash; then no item is current.
                  const active =
                    entry.key === "overview" ? route.type === "project" : entry.key === "feed" || entry.key === "mentions" ? route.type === entry.key : route.type === "section" && route.section === entry.key;
                  return (
                    <li key={entry.key}>
                      <a href={navProject === null ? "#/" : entry.hash} aria-current={active ? "page" : undefined}>
                        {entry.label}
                        {entry.key === "mentions" && navProject !== null && (
                          <Suspense fallback={null}>
                            <MentionsBadge project={navProject} />
                          </Suspense>
                        )}
                      </a>
                    </li>
                  );
                })}
              </ul>
            )}
          </nav>
          <main id="main" ref={main} tabIndex={-1} className="app-main">
            {/* A hub's push status, above the view, no control (docs/features/hub-git.md "Status and the screen"). */}
            {shownProject !== null && <SyncLine key={shownProject} project={shownProject} />}
            {/* The module bar on the Spec tree alone, outside the view, so a root naming nothing leaves it (docs/features/workspaces.md "The UI"); Flow's is in its places pane. */}
            {shownProject !== null && <ModuleBar modules={routeModules} chosen={choice.module} onChoose={choice.chooseModule} />}
            <ErrorBoundary key={viewKey} fallback={(error, reset) => <ViewFailure error={error} onRetry={reset} />}>
              {view}
            </ErrorBoundary>
          </main>
        </div>
        {/* Outside the app's root beside the live regions: no dialog makes it inert (docs/features/ui-notifications.md "Description and interactions", 1). */}
        <ToastRegion project={routeProject} />
        {/* After the view, so it mounts over any dialog of the view in the same commit (DM-10). */}
        {docShown && (
          <DocModal key={`${routeProject}/${shownDoc}`} project={routeProject} docRef={shownDoc} pending={writing} insideOpen={insideOpen} onInside={setInsideOpen} historyOpen={historyOpen} onHistory={setHistoryOpen} onClose={closeDoc} />
        )}
        {shortcutsOpen && <ShortcutsDialog section={route.type === "section" ? route.section : null} onClose={closeShortcuts} />}
        {paletteOpen && (
          <Palette
            routeProject={projectOf(route)}
            projects={projects.data}
            projectsFailure={projectsFailure === null ? null : apiErrorOf(projectsFailure).message}
            inputRef={paletteInput}
            onJump={jump}
            onOpenDoc={jumpToDoc}
            onClose={closePalette}
          />
        )}
      </Announcer>
    </ShortcutsOpener>
  );
}
