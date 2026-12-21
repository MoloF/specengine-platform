//! The router (docs/features/daemon-read.md "Data"): the fence around the
//! whole router (it runs before routing, so a route added later is fenced
//! too), the read endpoints (the round's sheet among them), the stage of a
//! choice and of the round's answers, the error bodies of an unknown route
//! (404) and another method on a route (405, its `Allow` what the route
//! serves: `GET` on a read, `POST, DELETE` on the stage, `POST` on the
//! round's answers; `HEAD` is no read here), `Cache-Control: no-store` on
//! every response and no `Access-Control-*` header on any. The web UI's two
//! read routes, `/` and `/assets/<file>`, are fenced like the API's
//! (docs/features/ui-embed.md, [`crate::ui`]). A card's routes
//! (docs/features/board-ui.md "Data"): `…/cards` a read and a write, its 405
//! `Allow: GET, POST`; `…/cards/<id>` a read; its seven writes `Allow: POST`,
//! `…/cards/<id>/items` among them
//! (`docs/canon/card-questions.md` "The rule"); `…/cards/split` a write,
//! `Allow: POST` (`docs/canon/card-split.md` "The rule"); `…/cards/counts`
//! a read, the counts, never a card, on a hub too, any login's (task spec
//! `department-overview` DO10).
//! `…/trace` a read, `…/trace/clear` a write (docs/features/card-trace.md);
//! `…/map` a read, the whole corpus as one map (task spec `corpus-map`
//! CM3);
//! `…/catalog` a read, its last changes cached per `HEAD` in [`App`]
//! (docs/features/direction-catalog.md); `…/rings` a read, the scope rings
//! (task spec `scope-rings` SR4); `…/library` a trusted read, every
//! document as a library, its last changes through the same cache (task
//! spec `doc-library`).
//! `…/feed` a read, the project's events and what needs the owner
//! ([`crate::feed`], task spec `auto-feed`). A comment's routes (task spec
//! `comments`, "HTTP"): `…/comments` a read and a write, its 405 `Allow:
//! GET, POST`; `…/comments/<id>` a DELETE alone, `…/comments/<id>/edit` and
//! `…/comments/<id>/items` a POST each, through the board's door, the
//! library's `comment_add`, `comment_edit`, `comment_delete` (its consent the
//! page's dialog; on a hub the author or a `[team]` `owner` judged in the
//! call) and `comment_raise`; `…/mentions` a read, a hub's login asked when
//! the query names none. No agent tool edits or deletes a comment.
//! A reference's routes (task spec `work-references`, "HTTP"):
//! `…/references` a trusted read and a write, its 405 `Allow: GET, POST`;
//! `…/references/<id>` a DELETE alone, through the board's door, the
//! library's `reference_add` (its files judged before the turn by
//! `reference_prepare`) and `reference_delete`; `…/blobs` the one binary
//! door, a PUT alone, and `…/blobs/<b3>` a read that takes no turn
//! ([`crate::blobs`]). No agent tool deletes a reference or uploads a file.
//! `…/references/<id>/promote` a POST (task spec `reference-promotion`
//! D11), through the board's door, the library's `promote_reference`: a
//! proposal stored, nothing written under the root; a person confirms it.
//! `/api/identity` a read of the request's login, no project, no turn
//! (docs/features/hub-identity.md); `/api/guide` and `/api/guide/<topic>`
//! SpecEngine's own guide as this build embedded it, no project, no turn,
//! locally and on a hub alike, any login's (task spec `specengine-guide`,
//! "The daemon"); `…/workspaces` a read of the config
//! alone, no turn, locally and on a hub alike
//! (docs/features/workspaces.md), a hub's adding its login's `default`
//! alone (task spec `hub-department` HD1); a hub has its own fence
//! ([`crate::hub`]),
//! and `…/team`, the asker's own row of a project's `[team]`, and
//! `…/proposals/<id>/confirm` ([`crate::confirm`]) are routes of a hub alone
//! (docs/features/hub-team.md, docs/features/hub-confirm.md): locally they are
//! no routes at all.
//!
//! One door (docs/features/daemon-read.md "Rules and edge cases", amended
//! by docs/features/ui-live.md "Data" and
//! `docs/canon/decision-staging.md` "Daemon"): no handler here decides,
//! exports, imports, creates or indexes, and it checks only as the plain
//! run (the working tree on disk:
//! no git mode, no client's file); a task is only listed or shown, never
//! moved (docs/features/ui-live-tasks.md "Description and interactions").
//! A proposal's queue write is a staged choice, through the CLI library's
//! `stage` and `unstage` (POST and DELETE on the stage route, past the
//! fence only from a same-origin page: `Sec-Fetch-Site: same-origin`, which
//! is not authentication, ADR-0034), and through its `round_stage_answers`
//! (POST on the round's answers, the same door: docs/features/ui-round.md
//! "Data"), confirmed on a terminal (ADR-0035, ADR-0038) or, on a hub alone,
//! by [`crate::confirm`], one item at a time, which takes a stage and never
//! a choice: no handler here walks a round or decides an item. A card's
//! writes are the library's `card_new`, `card_split`, `card_move`,
//! `card_edit`, `card_assign`, `card_cancel`,
//! `card_accept`, `card_clear`, `card_clear_group` and `card_raise`, through
//! the same door (docs/features/board-ui.md "Data",
//! docs/features/card-trace.md); they touch the queue alone, a departing
//! accept making its one proposal there inside the library's accept
//! (ADR-0057), a card's raise its one question or decision through the
//! library's intake (ADR-0077), and no agent tool reaches them. A stage's
//! body may name who answers (`as`): a trailing `as` on its event, bound to
//! the login on a hub.
//! The other writes are the reads' own, in the data directory.
//!
//! On a hub the stage, the round's answers and the three card acts taking a
//! consent open to the logins a project's `[team]` names, past
//! [`hub::member`], before their body is read and again once it is in, so an
//! outsider costs no body and a slow body outlives no entry; locally that
//! call reads nothing and every handler is as it was
//! (docs/features/hub-team.md).

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::{Request, State};
use axum::handler::Handler;
use axum::http::header::{ALLOW, CACHE_CONTROL, CONTENT_LENGTH, CONTENT_TYPE, HOST, ORIGIN};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::{MethodRouter, any, delete, get, post, put};
use futures_util::StreamExt as _;
use specengine_cli::{
    BundleRequest, CardAcceptBody, CardAcceptRequest, CardAssignBody, CardCancelBody,
    CardClearBody, CardClearGroupBody, CardClearGroupRequest, CardCountsRequest, CardEditBody,
    CardListRequest, CardMoveBody, CardNewBody, CardOutcome, CardRaiseBody, CardShowRequest,
    CardSplitBody, CatalogRequest, CheckRequest, CliError, CommentAddBody, CommentDeleteRequest,
    CommentEditBody, CommentListRequest, CommentMentionsRequest, CommentRaiseBody, DeliveryRequest,
    Exit, FlowRequest, GraphRequest, GuideRequest, HealthRequest, InboxRequest, IndexTrust,
    LastChangeCache, LibraryRequest, LockDiffRequest, Outcome, PromoteBody, ReferenceAddBody,
    ReferenceDeleteRequest, ReferenceListRequest, ReviewRequest, RoadmapRequest, RoundAnswersBody,
    RoundAnswersRequest, RoundNewRequest, SearchRequest, ShowRequest, StageBody, StageRequest,
    TaskListRequest, TaskShowRequest, TeamRow, TraceRequest, TreeRequest, UnstageRequest, View,
    WorkspaceRequest, comment_query_problem, process_git, project_entry, reference_query_problem,
    roadmap_flags, round_limit, team_read, utc_now,
};

use crate::answer::{self, Freshness, NO_STORE, Refusal, error, json, run, run_as, run_read};
use crate::args::{Args, percent_decode, project_path};
use crate::blobs::{self, Uploads};
use crate::hub::{Hub, Login};
use crate::mcp::{self, Mounts};
use crate::start::Project;
use crate::sync::{Push, RepoSync, Syncs};
use crate::{confirm, feed, hub, slow, tail, ui};

/// What every handler shares.
#[derive(Debug)]
pub(crate) struct App {
    /// In `--root` order.
    pub projects: Vec<Arc<Project>>,
    /// The bound port, which `Host` and `Origin` must name.
    pub port: u16,
    /// `--public-origin`: present, a hub, whose fence replaces [`fenced`].
    pub hub: Option<Hub>,
    /// `--push` (a hub's alone): each repository's sync
    /// (docs/features/hub-git.md); absent, nothing fetches or pushes.
    pub syncs: Option<Syncs>,
    /// A hub's `/mcp/<slug>` (docs/features/hub-mcp.md): one MCP service per
    /// project and the session table; absent on a local daemon.
    pub mcp: Option<Mounts>,
    /// A stream's maximum life: `Some(STREAM_LIFE)` on a hub, `None` locally,
    /// where no stream ends for its age ([`hub::lived`]).
    pub life: Option<Duration>,
    /// `…/catalog`'s and `…/library`'s last changes per (git common dir,
    /// `HEAD`), in memory alone, shared by every project served
    /// (`docs/features/direction-catalog.md` "Acceptance criteria", DC-8;
    /// task spec `doc-library` DL11): the daemon's one such cache.
    pub catalogs: LastChangeCache,
    /// The uploads running now, the daemon's and each login's
    /// ([`crate::blobs`], task spec `work-references`).
    pub uploads: Uploads,
}

pub(crate) type Shared = Arc<App>;

impl App {
    pub(crate) fn new(
        projects: Vec<Project>,
        port: u16,
        hub: Option<Hub>,
        push: Option<Push>,
    ) -> Self {
        // A hub's reads trust the index its writers keep; a local
        // daemon's walk (the `read-trust` spec, D6): `hub` is the switch.
        let projects: Vec<Arc<Project>> = projects
            .into_iter()
            .map(|mut project| {
                project.trust = hub
                    .as_ref()
                    .map(|_| Arc::new(IndexTrust::new(project.root.clone())));
                Arc::new(project)
            })
            .collect();
        let syncs = push.map(|push| Syncs::new(&projects, push));
        // `--public-origin` is the whole switch (S5): no flag of its own.
        let mcp = hub
            .as_ref()
            .map(|hub| Mounts::new(&projects, hub, syncs.as_ref()));
        // A hub's streams end at their life, a local daemon's never: the
        // switch is `hub` alone, no flag, key or variable
        // (`docs/canon/serve.md` "Live tail").
        let life = hub.as_ref().map(|_| hub::STREAM_LIFE);
        Self {
            projects,
            port,
            hub,
            syncs,
            mcp,
            life,
            catalogs: LastChangeCache::default(),
            uploads: Uploads::default(),
        }
    }

    /// The sync of `project`'s repository, on a hub with `--push`.
    pub(crate) fn sync_of(&self, project: &Project) -> Option<Arc<RepoSync>> {
        self.syncs
            .as_ref()
            .and_then(|syncs| syncs.of(&project.slug))
            .map(Arc::clone)
    }

    /// The project the path names (`/api/projects/<slug>/…`): an unknown
    /// slug is a 404, a slug that does not decode a 400.
    pub(crate) fn project_of(&self, uri: &Uri) -> Result<(Arc<Project>, String), Refusal> {
        let Some((raw, rest)) = project_path(uri.path()) else {
            return Err(unknown_route_of(uri));
        };
        Ok((self.project_named(raw)?, rest.to_owned()))
    }

    /// The project a raw path segment names, as [`Self::project_of`] judges
    /// it: an unknown slug is a 404, a slug that does not decode a 400.
    pub(crate) fn project_named(&self, raw: &str) -> Result<Arc<Project>, Refusal> {
        let slug = percent_decode(raw).map_err(Refusal::bad_request)?;
        let project = self
            .projects
            .iter()
            .find(|project| project.slug == slug)
            .ok_or_else(|| {
                let served: Vec<&str> = self.projects.iter().map(|p| p.slug.as_str()).collect();
                Refusal::new(
                    StatusCode::NOT_FOUND,
                    format!(
                        "no project `{slug}` is served here: served {}",
                        served.join(", ")
                    ),
                )
            })?;
        Ok(Arc::clone(project))
    }
}

/// The service served: every route, wrapped whole in the fence. The
/// routes are the one fallback service of an otherwise empty router whose
/// layer is the fence, so the fence sees every request before the routes'
/// router does (a `layer` on the routes' router itself would wrap each
/// route after routing, and miss a route added after it).
///
/// Each route's methods, its fallback too, end in `.noted(<its path>)`: the
/// template a slow line names (task spec `slow-requests`), given again since
/// axum's `MatchedPath` is off in the pinned build.
pub(crate) fn router(app: Shared) -> Router {
    let routes = Router::new()
        .route("/api/identity", read(identity).noted("/api/identity"))
        .route("/api/projects", read(projects).noted("/api/projects"))
        .route("/api/guide", read(guide).noted("/api/guide"))
        .route(
            "/api/guide/{topic}",
            read(guide).noted("/api/guide/{topic}"),
        )
        .route(
            "/api/projects/{p}/tree",
            read(tree).noted("/api/projects/{p}/tree"),
        )
        .route(
            "/api/projects/{p}/nodes/{*ref}",
            read(nodes).noted("/api/projects/{p}/nodes/{*ref}"),
        )
        .route(
            "/api/projects/{p}/search",
            read(search).noted("/api/projects/{p}/search"),
        )
        .route(
            "/api/projects/{p}/bundle",
            read(bundle).noted("/api/projects/{p}/bundle"),
        )
        .route(
            "/api/projects/{p}/flow",
            read(flow).noted("/api/projects/{p}/flow"),
        )
        .route(
            "/api/projects/{p}/trace",
            read(trace).noted("/api/projects/{p}/trace"),
        )
        .route(
            "/api/projects/{p}/trace/clear",
            post(clear_group)
                .fallback(only_post)
                .noted("/api/projects/{p}/trace/clear"),
        )
        .route(
            "/api/projects/{p}/graph",
            read(graph).noted("/api/projects/{p}/graph"),
        )
        .route(
            "/api/projects/{p}/map",
            read(map).noted("/api/projects/{p}/map"),
        )
        .route(
            "/api/projects/{p}/check",
            read(check).noted("/api/projects/{p}/check"),
        )
        .route(
            "/api/projects/{p}/health",
            read(health).noted("/api/projects/{p}/health"),
        )
        .route(
            "/api/projects/{p}/roadmap",
            read(roadmap).noted("/api/projects/{p}/roadmap"),
        )
        .route(
            "/api/projects/{p}/delivery",
            read(delivery).noted("/api/projects/{p}/delivery"),
        )
        .route(
            "/api/projects/{p}/catalog",
            read(catalog).noted("/api/projects/{p}/catalog"),
        )
        .route(
            "/api/projects/{p}/rings",
            read(rings).noted("/api/projects/{p}/rings"),
        )
        .route(
            "/api/projects/{p}/library",
            read(library).noted("/api/projects/{p}/library"),
        )
        .route(
            "/api/projects/{p}/feed",
            read(feed::feed).noted("/api/projects/{p}/feed"),
        )
        .route(
            "/api/projects/{p}/lock-diff",
            read(lock_diff).noted("/api/projects/{p}/lock-diff"),
        )
        .route(
            "/api/projects/{p}/inbox",
            read(inbox).noted("/api/projects/{p}/inbox"),
        )
        .route(
            "/api/projects/{p}/proposals/{id}",
            read(proposal).noted("/api/projects/{p}/proposals/{id}"),
        )
        .route(
            "/api/projects/{p}/tasks",
            read(tasks).noted("/api/projects/{p}/tasks"),
        )
        .route(
            "/api/projects/{p}/tasks/{id}",
            read(task).noted("/api/projects/{p}/tasks/{id}"),
        )
        .route(
            "/api/projects/{p}/cards",
            get(cards)
                .post(new_card)
                .head(only_cards)
                .fallback(only_cards)
                .noted("/api/projects/{p}/cards"),
        )
        .route(
            "/api/projects/{p}/cards/{id}",
            read(card).noted("/api/projects/{p}/cards/{id}"),
        )
        // A static segment beside `{id}`: the router matches it ahead of
        // `{id}` whatever the order the routes are added in, so the counts
        // are never read as a card (task spec `department-overview` DO10).
        .route(
            "/api/projects/{p}/cards/counts",
            read(counts).noted("/api/projects/{p}/cards/counts"),
        )
        // A static segment beside `{id}`, which no card ID spells
        // (`docs/features/department-split.md` "Acceptance criteria", S7).
        .route(
            "/api/projects/{p}/cards/split",
            post(split_card)
                .fallback(only_post)
                .noted("/api/projects/{p}/cards/split"),
        )
        .route(
            "/api/projects/{p}/cards/{id}/move",
            post(move_card)
                .fallback(only_post)
                .noted("/api/projects/{p}/cards/{id}/move"),
        )
        .route(
            "/api/projects/{p}/cards/{id}/edit",
            post(edit_card)
                .fallback(only_post)
                .noted("/api/projects/{p}/cards/{id}/edit"),
        )
        .route(
            "/api/projects/{p}/cards/{id}/assign",
            post(assign_card)
                .fallback(only_post)
                .noted("/api/projects/{p}/cards/{id}/assign"),
        )
        .route(
            "/api/projects/{p}/cards/{id}/cancel",
            post(cancel_card)
                .fallback(only_post)
                .noted("/api/projects/{p}/cards/{id}/cancel"),
        )
        .route(
            "/api/projects/{p}/cards/{id}/accept",
            post(accept_card)
                .fallback(only_post)
                .noted("/api/projects/{p}/cards/{id}/accept"),
        )
        .route(
            "/api/projects/{p}/cards/{id}/clear",
            post(clear_card)
                .fallback(only_post)
                .noted("/api/projects/{p}/cards/{id}/clear"),
        )
        .route(
            "/api/projects/{p}/cards/{id}/items",
            post(raise_on_card)
                .fallback(only_post)
                .noted("/api/projects/{p}/cards/{id}/items"),
        )
        // A comment's routes (task spec `comments`, "HTTP"): the list a read
        // and the add a write; an edit, a raise and a delete on one comment.
        .route(
            "/api/projects/{p}/comments",
            get(comments)
                .post(add_comment)
                .head(only_comments)
                .fallback(only_comments)
                .noted("/api/projects/{p}/comments"),
        )
        .route(
            "/api/projects/{p}/comments/{id}",
            delete(delete_comment)
                .fallback(only_delete)
                .noted("/api/projects/{p}/comments/{id}"),
        )
        .route(
            "/api/projects/{p}/comments/{id}/edit",
            post(edit_comment)
                .fallback(only_post)
                .noted("/api/projects/{p}/comments/{id}/edit"),
        )
        .route(
            "/api/projects/{p}/comments/{id}/items",
            post(raise_on_comment)
                .fallback(only_post)
                .noted("/api/projects/{p}/comments/{id}/items"),
        )
        .route(
            "/api/projects/{p}/mentions",
            read(mentions).noted("/api/projects/{p}/mentions"),
        )
        // A reference's routes (task spec `work-references`, "HTTP"): the
        // list a read and the attach a write; a delete on one reference; the
        // binary door, its one PUT; a stored file's read, no turn.
        .route(
            "/api/projects/{p}/references",
            get(references)
                .post(add_reference)
                .head(only_references)
                .fallback(only_references)
                .noted("/api/projects/{p}/references"),
        )
        .route(
            "/api/projects/{p}/references/{id}",
            delete(delete_reference)
                .fallback(only_delete)
                .noted("/api/projects/{p}/references/{id}"),
        )
        .route(
            "/api/projects/{p}/references/{id}/promote",
            post(promote_reference)
                .fallback(only_post)
                .noted("/api/projects/{p}/references/{id}/promote"),
        )
        .route(
            "/api/projects/{p}/blobs",
            put(blobs::put_blob)
                .fallback(only_put)
                .noted("/api/projects/{p}/blobs"),
        )
        .route(
            "/api/projects/{p}/blobs/{b3}",
            read(blobs::get_blob).noted("/api/projects/{p}/blobs/{b3}"),
        )
        .route(
            "/api/projects/{p}/proposals/{id}/decision",
            post(stage)
                .delete(unstage)
                .fallback(only_stage)
                .noted("/api/projects/{p}/proposals/{id}/decision"),
        )
        .route(
            "/api/projects/{p}/round",
            read(round).noted("/api/projects/{p}/round"),
        )
        .route(
            "/api/projects/{p}/round/answers",
            post(round_answers)
                .fallback(only_round_answers)
                .noted("/api/projects/{p}/round/answers"),
        )
        .route(
            "/api/projects/{p}/events",
            read(tail::events).noted("/api/projects/{p}/events"),
        )
        .route(
            "/api/projects/{p}/workspaces",
            read(workspaces).noted("/api/projects/{p}/workspaces"),
        )
        // The web UI (docs/features/ui-embed.md "Data"): reads like the
        // API's, no config, no turn.
        .route("/", read(ui::page).noted("/"))
        .route("/assets/{file}", read(ui::asset).noted("/assets/{file}"));
    // A hub's alone: a local daemon has no such route, on any method. MCP's
    // every method goes to its handler, past the fence's class `Mcp`
    // (docs/features/hub-mcp.md S3).
    let routes = if app.hub.is_some() {
        routes
            .route(
                "/api/projects/{p}/team",
                read(team).noted("/api/projects/{p}/team"),
            )
            .route(
                "/api/projects/{p}/proposals/{id}/confirm",
                get(confirm::read)
                    .post(confirm::write)
                    .noted("/api/projects/{p}/proposals/{id}/confirm"),
            )
            // Its template is `slow::MCP`: the path's one literal here stays
            // the one a hub's unit test moves (H12).
            .route("/mcp/{p}", any(mcp::serve).noted(slow::MCP))
    } else {
        routes
    };
    // A `--push` hub's alone (docs/features/hub-git.md): elsewhere no route.
    let routes = if app.syncs.is_some() {
        routes.route(
            "/api/projects/{p}/sync",
            read(sync_status).noted("/api/projects/{p}/sync"),
        )
    } else {
        routes
    };
    let routes = routes
        .fallback(unknown_route)
        // A route without its own 405 (none today): the error body, axum's
        // `Allow`.
        .method_not_allowed_fallback(method_not_allowed)
        .with_state(Arc::clone(&app));
    // The slow record outermost, before the fence: a request's `ms` from its
    // first sight.
    Router::new()
        .fallback_service(routes)
        .layer(middleware::from_fn_with_state(app, fence))
        .layer(middleware::from_fn(slow::watch))
}

/// A route's methods with their template noted on each request's slow
/// record ([`slow::routed`]), every method and the fallback alike.
trait Noted {
    fn noted(self, template: &'static str) -> Self;
}

impl Noted for MethodRouter<Shared> {
    fn noted(self, template: &'static str) -> Self {
        self.layer(middleware::from_fn(move |request: Request, next: Next| {
            slow::routed(template, request, next)
        }))
    }
}

/// A read route: `handler` on GET; any other method, `HEAD` included, a 405
/// with `Allow: GET`.
fn read<H, T>(handler: H) -> MethodRouter<Shared>
where
    H: Handler<T, Shared>,
    T: 'static,
{
    get(handler).head(only_get).fallback(only_get)
}

/// The fence, before routing (failing: 403, no `Allow`, nothing read):
/// `Host` exactly `127.0.0.1:<port>` or `localhost:<port>`; `Origin`
/// absent or `http://` and one of them; `Sec-Fetch-Site` absent,
/// `same-origin` or `none`, but for the [`landing`]
/// (docs/features/local-landing.md). A hub judges [`Hub::fenced`] instead
/// and hands the handlers its [`Login`]; a local daemon reads no login
/// header. Every response gets `Cache-Control: no-store` but a served
/// file's (the blob GET's 200, 206 and 304, marked [`blobs::ServedFile`]),
/// which keeps its own `private, no-cache`.
async fn fence(State(app): State<Shared>, mut request: Request, next: Next) -> Response {
    let passed = match &app.hub {
        Some(hub) => {
            let uri = request.uri();
            hub.fenced(request.method(), uri.path(), uri.query(), request.headers())
                .map(|login| {
                    request.extensions_mut().insert(login);
                })
        }
        None => fenced(
            app.port,
            request.method(),
            request.uri().path(),
            request.headers(),
        ),
    };
    let mut response = if let Err(reason) = passed {
        error(StatusCode::FORBIDDEN, &reason)
    } else {
        next.run(request).await
    };
    // Every response `no-store` (an event stream's and `/mcp`'s too), but a
    // served file's, tagged by its handler alone (`private, no-cache`: task
    // spec `work-references`, "Serving").
    if response.extensions().get::<blobs::ServedFile>().is_none() {
        response.headers_mut().insert(CACHE_CONTROL, NO_STORE);
    }
    response
}

/// Why the request is refused, if it is: `Host`, then `Origin`, then
/// `Sec-Fetch-Site` with the [`landing`]. `path` is the URI's, never
/// decoded or normalised.
fn fenced(port: u16, method: &Method, path: &str, headers: &HeaderMap) -> Result<(), String> {
    let own = [format!("127.0.0.1:{port}"), format!("localhost:{port}")];
    let host = single(headers, &HOST, "Host")?;
    if !host.is_some_and(|host| own.iter().any(|own| own.as_bytes() == host)) {
        return Err(format!(
            "refused: the Host header must be {} or {}: this server serves its own origin only",
            own[0], own[1]
        ));
    }
    if let Some(origin) = single(headers, &ORIGIN, "Origin")?
        && !own
            .iter()
            .any(|own| origin == format!("http://{own}").as_bytes())
    {
        return Err(format!(
            "refused: the Origin header, when sent, must be http://{} or http://{}",
            own[0], own[1]
        ));
    }
    if let Some(site) = single(headers, &SEC_FETCH_SITE, "Sec-Fetch-Site")?
        && site != b"same-origin"
        && site != b"none"
        && !landing(method, path, headers)?
    {
        return Err(
            "refused: Sec-Fetch-Site, when sent, must be `same-origin` or `none`".to_owned(),
        );
    }
    Ok(())
}

pub(crate) const SEC_FETCH_SITE: HeaderName = HeaderName::from_static("sec-fetch-site");
const SEC_FETCH_MODE: HeaderName = HeaderName::from_static("sec-fetch-mode");
const SEC_FETCH_DEST: HeaderName = HeaderName::from_static("sec-fetch-dest");

/// The one exception to `Sec-Fetch-Site`, a local daemon's as a hub's: a
/// top-level navigation to `/`, as the login door and a link from a chat or
/// another site arrive. Static bytes, never framed, and `/` still takes the
/// rest of the fence; an asset, a frame, any API route or method never
/// qualifies. Both fences call this one predicate, so they cannot drift
/// (docs/features/local-landing.md D1).
pub(crate) fn landing(method: &Method, path: &str, headers: &HeaderMap) -> Result<bool, String> {
    Ok(method == Method::GET
        && path == "/"
        && single(headers, &SEC_FETCH_MODE, "Sec-Fetch-Mode")? == Some(b"navigate".as_slice())
        && single(headers, &SEC_FETCH_DEST, "Sec-Fetch-Dest")? == Some(b"document".as_slice()))
}

/// The one value of a header, if sent; sent twice is refused.
pub(crate) fn single<'h>(
    headers: &'h HeaderMap,
    name: &HeaderName,
    label: &str,
) -> Result<Option<&'h [u8]>, String> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(format!(
            "refused: the {label} header is sent more than once"
        ));
    }
    Ok(first.map(|value| value.as_bytes()))
}

/// A 405 for `method` on `uri`'s route, `why` what the route takes, `allow`
/// its `Allow` (`None`: axum's, from the route's methods).
fn method_refused(method: &Method, uri: &Uri, why: &str, allow: Option<&'static str>) -> Response {
    let mut response = error(
        StatusCode::METHOD_NOT_ALLOWED,
        &format!("method {method} is not served on {}: {why}", uri.path()),
    );
    if let Some(allow) = allow {
        response
            .headers_mut()
            .insert(ALLOW, HeaderValue::from_static(allow));
    }
    response
}

/// 405 on a read route.
async fn only_get(method: Method, uri: Uri) -> Response {
    method_refused(&method, &uri, "only GET is served here", Some("GET"))
}

/// 405 on the stage route.
async fn only_stage(method: Method, uri: Uri) -> Response {
    method_refused(
        &method,
        &uri,
        "this path takes only POST (stage a choice) and DELETE (unstage it); a staged choice is \
         confirmed on a terminal",
        Some("POST, DELETE"),
    )
}

/// 405 on the round's answers.
async fn only_round_answers(method: Method, uri: Uri) -> Response {
    method_refused(
        &method,
        &uri,
        "this path takes only POST (stage each answer of the round); a staged choice is \
         confirmed on a terminal",
        Some("POST"),
    )
}

/// 405 on the board's route, `HEAD` included.
async fn only_cards(method: Method, uri: Uri) -> Response {
    method_refused(
        &method,
        &uri,
        "this path takes only GET (the board) and POST (a new card)",
        Some("GET, POST"),
    )
}

/// 405 on a card's write.
async fn only_post(method: Method, uri: Uri) -> Response {
    method_refused(&method, &uri, "only POST is served here", Some("POST"))
}

/// 405 on a comment's list, `HEAD` included.
async fn only_comments(method: Method, uri: Uri) -> Response {
    method_refused(
        &method,
        &uri,
        "this path takes only GET (the comments) and POST (a new comment)",
        Some("GET, POST"),
    )
}

/// 405 on a reference's list, `HEAD` included.
async fn only_references(method: Method, uri: Uri) -> Response {
    method_refused(
        &method,
        &uri,
        "this path takes only GET (the references) and POST (a new reference)",
        Some("GET, POST"),
    )
}

/// 405 on the binary door: a PUT of the bytes alone (no `Access-Control-*`
/// on any answer, `OPTIONS` included).
async fn only_put(method: Method, uri: Uri) -> Response {
    method_refused(
        &method,
        &uri,
        "this path takes only PUT (a file's bytes, application/octet-stream)",
        Some("PUT"),
    )
}

/// 405 on one comment's or reference's route.
async fn only_delete(method: Method, uri: Uri) -> Response {
    method_refused(&method, &uri, "only DELETE is served here", Some("DELETE"))
}

/// 405 on a route without its own.
async fn method_not_allowed(method: Method, uri: Uri) -> Response {
    method_refused(&method, &uri, "another method is served here", None)
}

/// 404: no route.
async fn unknown_route(uri: Uri) -> Refusal {
    unknown_route_of(&uri)
}

/// The 404 of `uri`: the API's routes, then the web UI's.
pub(crate) fn unknown_route_of(uri: &Uri) -> Refusal {
    Refusal::new(
        StatusCode::NOT_FOUND,
        format!(
            "no route {}: the routes are /api/projects and /api/projects/<slug>/{{tree, \
             nodes/<REF>, search, bundle, trace, flow, graph, check, health, roadmap, lock-diff, \
             inbox, proposals/<id>, tasks, tasks/<id>, cards, cards/<id>, cards/counts, round, \
             comments, mentions, references, references/<id>, blobs, blobs/<b3>, events, \
             delivery, catalog, map, rings, library, workspaces}}, \
             /api/identity, /api/guide and /api/guide/<topic>; the web UI: / and \
             /assets/<file>",
            uri.path()
        ),
    )
}

/// The endpoint's query (the raw query string of `uri`), decoded and its
/// names checked (400).
pub(crate) fn args(endpoint: &str, names: &[&str], uri: &Uri) -> Result<Args, Refusal> {
    Args::new(endpoint, names, uri.query()).map_err(Refusal::bad_request)
}

/// `GET /api/identity`: `{"login":"mira"}` on a hub, `{"login":null}` on a
/// local daemon, the UI's one way to learn the mode. No project, no turn.
async fn identity(request: Request) -> Result<Response, Refusal> {
    args("identity", &[], request.uri())?;
    let login = request
        .extensions()
        .get::<Login>()
        .map(|Login(login)| login.as_str());
    let body = serde_json::json!({ "login": login }).to_string();
    Ok(json(StatusCode::OK, body))
}

/// `GET /api/guide` and `GET /api/guide/<topic>` (task spec
/// `specengine-guide`, "The daemon"; ADR-0085): `spec guide [REF] --json`
/// less its final line end, SpecEngine's own guide as this build embedded
/// it. No project, no turn, no index, no write: the CLI library reads the
/// binary's static pages in place, so a guide read never waits behind a
/// project's writer, and holds nothing after it. `<topic>` is one raw path
/// segment, percent-decoded once (`<topic>%23<ID>` reads one rule). An
/// unknown topic or rule: a 404 with the CLI's line; a query, a bad percent
/// sequence, or a REF the CLI refuses (a space, a control character): a
/// 400 with its line. On a hub, past the fence, any login's.
async fn guide(uri: Uri) -> Result<Response, Refusal> {
    args("guide", &[], &uri)?;
    let reference = match uri.path().strip_prefix("/api/guide/") {
        Some(raw) => Some(percent_decode(raw).map_err(Refusal::bad_request)?),
        None => None,
    };
    match specengine_cli::guide(&GuideRequest { reference }) {
        Ok(outcome) => Ok(json(
            StatusCode::OK,
            answer::document(&Outcome::Guide(outcome)),
        )),
        Err(error) if error.exit == Exit::NotFound => {
            Err(Refusal::new(StatusCode::NOT_FOUND, error.message))
        }
        Err(error) => Err(Refusal::bad_request(error.message)),
    }
}

/// `GET …/team`, a hub's alone: the asker's own row of the `[team]` the root
/// reads now, `{login, name, allowed}`, no turn. Outside `[team]`, or with
/// none: a 200, `name` null, `allowed` empty; a bad `[team]` a 503. It tells a
/// page what to offer; the route's own 403 stays the truth.
async fn team(State(app): State<Shared>, request: Request) -> Result<Response, Refusal> {
    let uri = request.uri();
    let (project, _) = app.project_of(uri)?;
    args("team", &[], uri)?;
    let Some(Login(login)) = login_of(&request) else {
        return Err(unknown_route_of(uri));
    };
    let row = answer::read(project, move |env, globals, _| {
        team_read(env, globals).map(|team| TeamRow::of(team.as_ref(), login))
    })
    .await?;
    let body = serde_json::to_string(&row).map_err(|failure| {
        Refusal::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("internal error: cannot encode the row: {failure}"),
        )
    })?;
    Ok(json(StatusCode::OK, body))
}

/// `GET …/sync`, a `--push` hub's alone: `{ahead, behind, state, error, at}`
/// for the project's repository, `ahead` and `behind` from git now, no turn,
/// no query (docs/features/hub-git.md "Data").
async fn sync_status(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    args("sync", &[], &uri)?;
    let (Some(syncs), Some(sync)) = (&app.syncs, app.sync_of(&project)) else {
        return Err(unknown_route_of(&uri));
    };
    let internal = || {
        Refusal::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "internal error: cannot read the sync",
        )
    };
    let status = sync.status(syncs.deadline()).await.ok_or_else(internal)?;
    let body = serde_json::to_string(&status).map_err(|_| internal())?;
    Ok(json(StatusCode::OK, body))
}

/// `GET /api/projects`: `[{slug, name, root, branch}]`, in `--root` order.
async fn projects(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    args("projects", &[], &uri)?;
    let mut entries = Vec::with_capacity(app.projects.len());
    for project in &app.projects {
        let entry = answer::read(Arc::clone(project), |env, globals, _| {
            project_entry(env, globals, &process_git(env))
        })
        .await?;
        entries.push(entry);
    }
    let body = serde_json::to_string(&entries).map_err(|failure| {
        Refusal::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("internal error: cannot encode the projects: {failure}"),
        )
    })?;
    Ok(json(StatusCode::OK, body))
}

/// `GET …/workspaces`: `spec workspace --json` byte for byte, the
/// project's workspaces and modules as its config reads now
/// (docs/features/workspaces.md "Data"); on a hub `spec workspace --json
/// --login <login>`, the request's login, so its `default` is that login's
/// alone and no other login is served (task spec `hub-department` HD1,
/// HD6). No query and no turn: it reads the config alone, as
/// `/api/projects` does, never `[team]` or the index, so `[team]` missing,
/// bad or silent on the login changes nothing (HD2). The tables never
/// refuse it; a config the discovery refuses is a 503.
async fn workspaces(State(app): State<Shared>, request: Request) -> Result<Response, Refusal> {
    let uri = request.uri();
    let (project, _) = app.project_of(uri)?;
    args("workspaces", &[], uri)?;
    let asked = WorkspaceRequest {
        login: login_of(&request).map(|Login(login)| login),
    };
    let outcome = answer::read(project, move |env, globals, _| {
        specengine_cli::workspace(env, globals, &asked)
    })
    .await?;
    let document = answer::document(&Outcome::Workspace(Box::new(outcome)));
    Ok(json(StatusCode::OK, document))
}

/// `GET …/tree`: `spec tree --json`, the browser view.
async fn tree(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    let args = args("tree", &["root", "depth", "kinds", "archive"], &uri)?;
    let request = (|| {
        Ok::<_, String>(TreeRequest {
            root: args.text("root")?,
            depth: args.integer("depth")?,
            kinds: args.texts("kinds"),
            archive: args.boolean("archive")?.unwrap_or(false),
        })
    })()
    .map_err(Refusal::bad_request)?;
    Ok(run_read(project, move |env, globals| {
        specengine_cli::tree_with_view(env, globals, &request, View::Browser).map(Outcome::Tree)
    })
    .await)
}

/// `GET …/nodes/<REF>`: `spec show REF --json`, the browser view; `REF`
/// the rest of the path, percent-decoded once.
async fn nodes(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, rest) = app.project_of(&uri)?;
    let raw = rest
        .strip_prefix("nodes/")
        .ok_or_else(|| unknown_route_of(&uri))?;
    let reference = percent_decode(raw).map_err(Refusal::bad_request)?;
    let args = args("nodes", &["with", "archive"], &uri)?;
    let (with, archive) =
        (|| Ok::<_, String>((args.with()?, args.boolean("archive")?.unwrap_or(false))))()
            .map_err(Refusal::bad_request)?;
    Ok(run_read(project, move |env, globals| {
        let request = ShowRequest {
            reference,
            links: with.links,
            archive,
            bindings: with.bindings,
            history: with.history,
            git: process_git(env),
        };
        specengine_cli::show_with_view(env, globals, &request, View::Browser).map(Outcome::Show)
    })
    .await)
}

/// `GET …/search`: `spec search --json`, the browser view.
async fn search(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    let args = args("search", &["query", "kinds", "limit", "archive"], &uri)?;
    let request = (|| {
        Ok::<_, String>(SearchRequest {
            // One shell word: `spec search "<query>"`.
            terms: vec![args.required_text("query")?],
            kinds: args.texts("kinds"),
            limit: args.integer("limit")?,
            archive: args.boolean("archive")?.unwrap_or(false),
        })
    })()
    .map_err(Refusal::bad_request)?;
    Ok(run_read(project, move |env, globals| {
        specengine_cli::search_with_view(env, globals, &request, View::Browser).map(Outcome::Search)
    })
    .await)
}

/// `GET …/bundle`: `spec bundle --json`.
async fn bundle(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    let args = args("bundle", &["node_ids", "budget"], &uri)?;
    let (references, budget) =
        (|| Ok::<_, String>((args.required_texts("node_ids")?, args.integer("budget")?)))()
            .map_err(Refusal::bad_request)?;
    Ok(run_read(project, move |env, globals| {
        let request = BundleRequest {
            references,
            budget,
            git: process_git(env),
            // The route takes no discipline: no practices layer.
            disciplines: Vec::new(),
        };
        specengine_cli::bundle(env, globals, &request).map(Outcome::Bundle)
    })
    .await)
}

/// `GET …/graph`: `spec graph (REF | --kind K…) --json`, the browser view
/// (every node and edge); `ref` or `kinds` (repeated), `types` repeated, in
/// order, `both=true` its `--both`; a link type or a kind is never judged
/// here. The CLI's usage refusal is a 400 with its line, nothing run (task
/// spec `corpus-map` CM4, CM5).
async fn graph(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    let args = args(
        "graph",
        &[
            "ref", "impact", "both", "types", "kinds", "depth", "archive",
        ],
        &uri,
    )?;
    let request = (|| {
        Ok::<_, String>(GraphRequest {
            reference: args.text("ref")?,
            impact: args.boolean("impact")?.unwrap_or(false),
            both: args.boolean("both")?.unwrap_or(false),
            types: args.texts("types"),
            kinds: args.texts("kinds"),
            depth: args.integer("depth")?,
            archive: args.boolean("archive")?.unwrap_or(false),
        })
    })()
    .map_err(Refusal::bad_request)?;
    if let Some(refusal) = request.refusal() {
        return Err(Refusal::bad_request(refusal));
    }
    Ok(run_read(project, move |env, globals| {
        specengine_cli::graph_with_view(env, globals, &request, View::Browser).map(Outcome::Graph)
    })
    .await)
}

/// `GET …/map`: `spec map [--archive] --json`, whole as the CLI's JSON
/// always is, in the project's turn as `tree` is served (task spec
/// `corpus-map` CM3); `archive` its one query name; the CLI's exit 2 a 503.
async fn map(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    let args = args("map", &["archive"], &uri)?;
    let request = specengine_cli::MapRequest {
        archive: args
            .boolean("archive")
            .map_err(Refusal::bad_request)?
            .unwrap_or(false),
    };
    Ok(run_read(project, move |env, globals| {
        specengine_cli::map(env, globals, &request).map(|outcome| Outcome::Map(Box::new(outcome)))
    })
    .await)
}

/// `GET …/flow`: `spec flow --json`, the browser view (every node, edge
/// and gap item, nothing cut); `root` naming nothing: the exit-1 document,
/// a 404. A gap row changes no status. `stage` is `--stage` (`-`: the
/// steps with none), once. `trace=true` is `--trace`: a queue that cannot
/// be read is a note, never a failed flow. `in_flow=true` is `--in-flow`;
/// freshness stays `trace`'s choice.
async fn flow(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    let args = args(
        "flow",
        &["root", "depth", "stage", "trace", "in_flow"],
        &uri,
    )?;
    let request = (|| {
        Ok::<_, String>(FlowRequest {
            root: args.text("root")?,
            depth: args.integer("depth")?,
            stage: args.text("stage")?,
            trace: args.boolean("trace")?.unwrap_or(false),
            in_flow: args.boolean("in_flow")?.unwrap_or(false),
        })
    })()
    .map_err(Refusal::bad_request)?;
    // `trace` shows the drift a person accepts a card on: it walks.
    let freshness = if request.trace {
        Freshness::Walk
    } else {
        Freshness::Trust
    };
    Ok(run_as(project, freshness, move |env, globals| {
        specengine_cli::flow_with_view(env, globals, &request, View::Browser)
            .map(|outcome| Outcome::Flow(Box::new(outcome)))
    })
    .await)
}

/// `GET …/check`: `spec check --json`, the plain run only (the working
/// tree on disk, the root's config and baseline, today's UTC date); no
/// query name. Every report is a 200 document (`answer.rs`).
async fn check(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    args("check", &[], &uri)?;
    Ok(run_read(project, |env, globals| {
        specengine_cli::check(env, globals, &CheckRequest::default()).map(Outcome::Check)
    })
    .await)
}

/// `GET …/health`: `spec health --json` (task specs `health-left`,
/// `health-code`, `health-drift`), in the project's turn; no query name.
/// Row 3 walks the working tree on disk as the plain check walks it; rows
/// 4-5 read the code index the call refreshes, as `refs` does (the data
/// directory's indexes written, nothing else); row 6 judges over that
/// handle as plain `spec verify` judges, git read-only through the
/// daemon's environment. Any row state is a 200 document; only the CLI's
/// exit 2, row 3's alone (a config that cannot be used, an incomplete
/// walk), is a 503. A hub holds no code (docs/features/claims-coverage.md):
/// there rows 4-6 are `off`, nothing of the code opened.
async fn health(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    args("health", &[], &uri)?;
    let hosted = app.hub.is_some();
    Ok(run_read(project, move |env, globals| {
        specengine_cli::health(
            env,
            globals,
            &HealthRequest {
                git: process_git(env),
                hosted,
            },
        )
        .map(|outcome| Outcome::Health(Box::new(outcome)))
    })
    .await)
}

/// `GET …/lock-diff`: `spec lock diff REF --json` (docs/features/lock-diff.md
/// "Route"), in the project's turn; `ref` required, one value. It reads the
/// root's working tree and repository objects, git read-only (`cat-file`,
/// `diff --no-index` over scratch files in the data directory) through the
/// daemon's environment; a REF naming nothing: the exit-1 document, a 404;
/// the CLI's exit 2: a 503. Nothing is cut.
async fn lock_diff(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    let args = args("lock-diff", &["ref"], &uri)?;
    let reference = args.required_text("ref").map_err(Refusal::bad_request)?;
    Ok(run_read(project, move |env, globals| {
        let request = LockDiffRequest {
            reference,
            git: process_git(env),
        };
        specengine_cli::lock_diff(env, globals, &request)
            .map(|outcome| Outcome::LockDiff(Box::new(outcome)))
    })
    .await)
}

/// `GET …/roadmap`: `spec roadmap [--release R | --pool] --json`, the
/// browser view (nothing cut: `truncated` false, `omitted` 0), in the
/// project's turn (it refreshes the index; the queue read as it is).
/// `release` with `pool=true`: a 400 with the CLI's line, nothing run; a
/// `release` naming none: the exit-1 document, a 404; no `[roadmap]` or a
/// bad one: the CLI's exit 2, a 503.
async fn roadmap(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    let args = args("roadmap", &["release", "pool"], &uri)?;
    let release = args.text("release").map_err(Refusal::bad_request)?;
    let pool = args
        .boolean("pool")
        .map_err(Refusal::bad_request)?
        .unwrap_or(false);
    roadmap_flags(release.as_deref(), pool).map_err(|error| Refusal::bad_request(error.message))?;
    Ok(run_read(project, move |env, globals| {
        let request = RoadmapRequest {
            release,
            pool,
            git: process_git(env),
        };
        specengine_cli::roadmap_with_view(env, globals, &request, View::Browser)
            .map(|outcome| Outcome::Roadmap(Box::new(outcome)))
    })
    .await)
}

/// `GET …/delivery`: `spec delivery [--as-of D] --json`, the browser view
/// (no late task cut: `truncated` false, `omitted` `null`), in the
/// project's turn as `roadmap`; `as_of` passed through as given, the
/// library's default without it (docs/features/delivery-analytics.md
/// "Acceptance criteria", DA-11). A bad `as_of` is a 400 naming it, nothing
/// run; a queue that cannot be read the CLI's exit 2, a 503. `timeline`,
/// `true` or `false`, is `--timeline`, and needs `as_of`: the daemon reads
/// no clock for a timeline, so without it a 400, nothing run
/// (docs/features/delivery-timeline.md "Acceptance criteria", DT5, DT6).
async fn delivery(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    let args = args("delivery", &["as_of", "timeline"], &uri)?;
    let as_of = args.date("as_of").map_err(Refusal::bad_request)?;
    let timeline = args
        .boolean("timeline")
        .map_err(Refusal::bad_request)?
        .unwrap_or(false);
    if timeline && as_of.is_none() {
        return Err(Refusal::bad_request(
            "`timeline` needs `as_of`: the daemon reads no clock for a timeline",
        ));
    }
    Ok(run_read(project, move |env, globals| {
        let request = DeliveryRequest { as_of, timeline };
        specengine_cli::delivery_with_view(env, globals, &request, View::Browser)
            .map(|outcome| Outcome::Delivery(Box::new(outcome)))
    })
    .await)
}

/// `GET …/catalog`: `spec catalog --kind K… [--archive] --json`, the
/// browser view (no row cut), with the daemon's last-change cache; in the
/// project's turn, walking as `trace` does, since its rows show the trace's
/// state (`docs/features/direction-catalog.md` "Acceptance criteria",
/// DC-8, DC-9). `kinds` repeats and is required: none is a 400 naming it,
/// nothing run, as is a name other than `kinds` and `archive`; an empty
/// value is a kind with no node, as the CLI reads it. An index or a queue
/// that cannot be read is the CLI's exit 2, a 503.
async fn catalog(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    let args = args("catalog", &["kinds", "archive"], &uri)?;
    let request = (|| {
        Ok::<_, String>(CatalogRequest {
            kinds: args.required_texts("kinds")?,
            archive: args.boolean("archive")?.unwrap_or(false),
        })
    })()
    .map_err(Refusal::bad_request)?;
    let shared = Arc::clone(&app);
    Ok(run(project, move |env, globals| {
        specengine_cli::catalog_with_view(
            env,
            globals,
            &request,
            View::Browser,
            Some(&shared.catalogs),
        )
        .map(|outcome| Outcome::Catalog(Box::new(outcome)))
    })
    .await)
}

/// `GET …/library`: `spec library [--archive] --json`, the browser view (no
/// row cut), with the daemon's last-change cache; in the project's turn as a
/// trusted read, as `map` and `tree` are, since it serves no trace data
/// (task spec `doc-library` "The route", DL10, DL11). `archive` is its one
/// query name: another name, or a value that is no boolean, is a 400 naming
/// it, nothing run; the CLI's exit 2 is a 503.
async fn library(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    let args = args("library", &["archive"], &uri)?;
    let request = LibraryRequest {
        archive: args
            .boolean("archive")
            .map_err(Refusal::bad_request)?
            .unwrap_or(false),
    };
    let shared = Arc::clone(&app);
    Ok(run_read(project, move |env, globals| {
        specengine_cli::library_with_view(
            env,
            globals,
            &request,
            View::Browser,
            Some(&shared.catalogs),
        )
        .map(|outcome| Outcome::Library(Box::new(outcome)))
    })
    .await)
}

/// `GET …/rings`: `spec rings --json`, the browser view (no line cut), in
/// the project's turn, walking as `catalog` does, since its sectors show the
/// trace's state (task spec `scope-rings` SR4). No query: any name is a
/// 400, nothing run. A bad `[map]` or a root naming no node is a note, never
/// a refusal; an index or a queue that cannot be read is the CLI's exit 2, a
/// 503.
async fn rings(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    args("rings", &[], &uri)?;
    Ok(run(project, |env, globals| {
        specengine_cli::rings_with_view(env, globals, View::Browser)
            .map(|outcome| Outcome::Rings(Box::new(outcome)))
    })
    .await)
}

/// `GET …/inbox`: `spec inbox --json` (the root's repository, every
/// worktree).
async fn inbox(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    args("inbox", &[], &uri)?;
    Ok(run_read(project, |env, globals| {
        let request = InboxRequest {
            all: false,
            git: process_git(env),
        };
        specengine_cli::inbox(env, globals, &request).map(Outcome::Inbox)
    })
    .await)
}

/// `GET …/proposals/<id>`: `spec review PR --json` (not `--brief`), its
/// preview in the proposal's recorded worktree.
async fn proposal(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, rest) = app.project_of(&uri)?;
    let raw = rest
        .strip_prefix("proposals/")
        .ok_or_else(|| unknown_route_of(&uri))?;
    let id = percent_decode(raw).map_err(Refusal::bad_request)?;
    args("proposals", &[], &uri)?;
    Ok(run_read(project, move |env, globals| {
        let request = ReviewRequest {
            id,
            git: process_git(env),
        };
        specengine_cli::review(env, globals, &request)
            .map(|outcome| Outcome::Proposal(Box::new(outcome)))
    })
    .await)
}

/// `GET …/tasks`: `spec task list [--status S]… --json` (the root's
/// repository); `status` repeated, in order, each a task state as the
/// model parses it.
async fn tasks(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    let args = args("tasks", &["status"], &uri)?;
    let statuses = args.statuses("status").map_err(Refusal::bad_request)?;
    Ok(run_read(project, move |env, globals| {
        let request = TaskListRequest {
            statuses,
            git: process_git(env),
        };
        specengine_cli::task_list(env, globals, &request).map(Outcome::TaskList)
    })
    .await)
}

/// `GET …/tasks/<id>`: `spec task show T --json`, the package uncut (no
/// `--next`, no query name); no such task: the CLI's exit-1 document, a
/// 404.
async fn task(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, rest) = app.project_of(&uri)?;
    let raw = rest
        .strip_prefix("tasks/")
        .ok_or_else(|| unknown_route_of(&uri))?;
    let id = percent_decode(raw).map_err(Refusal::bad_request)?;
    args("tasks/:id", &[], &uri)?;
    Ok(run_read(project, move |env, globals| {
        let request = TaskShowRequest {
            id: Some(id),
            next: false,
            git: process_git(env),
        };
        specengine_cli::task_show(env, globals, &request)
            .map(|outcome| Outcome::TaskShow(Box::new(outcome)))
    })
    .await)
}

/// `GET …/round`: `spec round new [--limit N] --json`, uncut; `limit`, its
/// only query name, judged as the CLI judges `--limit` (1 to 200: a 400
/// with the CLI's line, nothing run), the sheet read in the project's turn
/// (it refreshes the index).
async fn round(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    let args = args("round", &["limit"], &uri)?;
    let limit = args.integer("limit").map_err(Refusal::bad_request)?;
    round_limit(limit).map_err(|error| Refusal::bad_request(error.message))?;
    Ok(run(project, move |env, globals| {
        let request = RoundNewRequest {
            limit,
            git: process_git(env),
        };
        specengine_cli::round_new(env, globals, &request)
            .map(|sheet| Outcome::RoundSheet(Box::new(sheet)))
    })
    .await)
}

/// The most bytes of a stage's body
/// (`docs/features/decision-staging.md` "Data").
const STAGE_BODY_MAX: usize = 16_384;

/// The most bytes of the round's answers (docs/features/ui-round.md
/// "Data", W-6: 200 answers at their caps, escaped, fit).
const ROUND_BODY_MAX: usize = 4_194_304;

/// The most bytes of a card write's body
/// (docs/features/board-ui.md "Data").
const CARD_BODY_MAX: usize = 1_048_576;

/// Only a same-origin page writes (`Sec-Fetch-Site: same-origin`; absent or
/// `none`, which the fence lets a read through, is refused: 403). This is
/// no authentication (ADR-0034): any local process can send the header.
pub(crate) fn same_origin(headers: &HeaderMap) -> Result<(), Refusal> {
    let site = headers.get(HeaderName::from_static("sec-fetch-site"));
    if site.is_none_or(|site| site.as_bytes() != b"same-origin") {
        return Err(Refusal::new(
            StatusCode::FORBIDDEN,
            "a write needs a same-origin page (not authentication: ADR-0034)",
        ));
    }
    Ok(())
}

/// The project and the proposal ID (percent-decoded once, judged by the
/// CLI) of the stage route `uri`, from a same-origin page only
/// ([`same_origin`]).
fn stage_target(
    app: &App,
    uri: &Uri,
    headers: &HeaderMap,
) -> Result<(Arc<Project>, String), Refusal> {
    // The served slug first (an unknown one is a 404 on every route), then
    // the page's origin, before anything of the proposal is read.
    let (project, rest) = app.project_of(uri)?;
    same_origin(headers)?;
    let raw = rest
        .strip_prefix("proposals/")
        .and_then(|rest| rest.strip_suffix("/decision"))
        .ok_or_else(|| unknown_route_of(uri))?;
    let id = percent_decode(raw).map_err(Refusal::bad_request)?;
    Ok((project, id))
}

/// `POST …/proposals/<id>/decision`: the owner's choice staged through the
/// CLI library's `stage`, its body the CLI's `StageBody` (JSON only: 415
/// otherwise; at most [`STAGE_BODY_MAX`] bytes: 413; a body that does not
/// decode: 400 with the CLI's line); 200 the review document, 400 a usage
/// defect, 404 unknown, 409 refused (the refused review document), 503
/// cannot run (`answer.rs`). The body's `as` names who answers, a trailing
/// `as` on the event; absent, the event is as before. On a hub a `[team]`
/// login alone, past the page's origin and again past the body
/// ([`hub::member`]), named `as` in the event: a body's `as` naming another
/// is a 403 ([`hub::acting`]).
async fn stage(State(app): State<Shared>, request: Request) -> Result<Response, Refusal> {
    let (project, id) = stage_target(&app, request.uri(), request.headers())?;
    let login = login_of(&request);
    hub::member(&project, login.as_ref()).await?;
    json_typed(request.headers())?;
    let bytes = body(request, STAGE_BODY_MAX).await?;
    let mut body =
        StageBody::from_json(&bytes).map_err(|error| Refusal::bad_request(error.message))?;
    hub::member(&project, login.as_ref()).await?;
    hub::acting(login.as_ref(), body.actor_mut())?;
    Ok(run(project, move |env, globals| {
        let actor = body.actor().map(str::to_owned);
        let request = StageRequest {
            id,
            body,
            now: utc_now(),
            git: process_git(env),
            actor,
        };
        specengine_cli::stage(env, globals, &request)
            .map(|outcome| Outcome::Stage(Box::new(outcome)))
    })
    .await)
}

/// `DELETE …/proposals/<id>/decision`: the staged choice cleared through
/// the CLI library's `unstage` (nothing staged: the document, no event);
/// the body is never read. On a hub as [`stage`].
async fn unstage(State(app): State<Shared>, request: Request) -> Result<Response, Refusal> {
    let (project, id) = stage_target(&app, request.uri(), request.headers())?;
    let login = login_of(&request);
    hub::member(&project, login.as_ref()).await?;
    Ok(run(project, move |env, globals| {
        let request = UnstageRequest {
            id,
            now: utc_now(),
            git: process_git(env),
            actor: login.map(|Login(login)| login),
        };
        specengine_cli::unstage(env, globals, &request)
            .map(|outcome| Outcome::Stage(Box::new(outcome)))
    })
    .await)
}

/// `POST …/round/answers`: the Questions screen's answers staged through
/// the CLI library's `round_stage_answers`, past the stage route's door, in
/// order, nothing read or stored on a refusal: the served slug (404), a
/// same-origin page (403), JSON (415), at most [`ROUND_BODY_MAX`] bytes
/// (413), a body the CLI decodes (`RoundAnswersBody`: for this project, at
/// most 200 answers; else a 400 with its line). Then one call in the
/// project's turn, one clock reading: 200 with the answers document
/// whatever became of each answer (`answer.rs`), 503 cannot run. An answer
/// only stages; nothing is decided here. Each stage's `as` as the stage
/// route's; on a hub as [`stage`], every stage's `as` bound to the login.
async fn round_answers(State(app): State<Shared>, request: Request) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(request.uri())?;
    same_origin(request.headers())?;
    let login = login_of(&request);
    hub::member(&project, login.as_ref()).await?;
    json_typed(request.headers())?;
    let bytes = body(request, ROUND_BODY_MAX).await?;
    let mut answers = RoundAnswersBody::from_json(&bytes, &project.slug)
        .map_err(|error| Refusal::bad_request(error.message))?;
    hub::member(&project, login.as_ref()).await?;
    for answer in &mut answers.answers {
        hub::acting(login.as_ref(), answer.stage.actor_mut())?;
    }
    Ok(run(project, move |env, globals| {
        let request = RoundAnswersRequest {
            body: answers,
            now: utc_now(),
            git: process_git(env),
            actor: login.map(|Login(login)| login),
        };
        specengine_cli::round_stage_answers(env, globals, &request)
            .map(|outcome| Outcome::RoundAnswers(Box::new(outcome)))
    })
    .await)
}

/// `GET …/trace?ref=&stage=&summary=`: `spec trace [REF] [--stage S]
/// [--summary] --json`, the browser view (every node kept, `truncated`
/// false). A read; it changes nothing but the index.
async fn trace(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    let args = args("trace", &["ref", "stage", "summary"], &uri)?;
    let request = (|| {
        Ok::<_, String>(TraceRequest {
            reference: args.text("ref")?,
            stage: args.text("stage")?,
            summary: args.boolean("summary")?.unwrap_or(false),
        })
    })()
    .map_err(Refusal::bad_request)?;
    Ok(run(project, move |env, globals| {
        specengine_cli::trace_with_view(env, globals, &request, View::Browser)
            .map(|outcome| Outcome::Trace(Box::new(outcome)))
    })
    .await)
}

/// `GET …/cards`: `spec card list --json`, the browser view (every row, in
/// the flows' order, nothing cut). Filters ANDed, exact; `with_cancelled`
/// is the flag `--with-cancelled`, `marks` `--marks`, `parent` `--parent`
/// (a card's children, one value), nothing here reading a card's state. No
/// index to read marks from: a 503, never a clean row.
async fn cards(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    let args = args(
        "cards",
        &[
            "flow",
            "column",
            "discipline",
            "assignee",
            "no_target",
            "with_cancelled",
            "marks",
            "parent",
        ],
        &uri,
    )?;
    let request = (|| {
        Ok::<_, String>(CardListRequest {
            flow: args.text("flow")?,
            column: args.text("column")?,
            discipline: args.text("discipline")?,
            assignee: args.text("assignee")?,
            no_target: args.boolean("no_target")?.unwrap_or(false),
            with_cancelled: args.boolean("with_cancelled")?.unwrap_or(false),
            marks: args.boolean("marks")?.unwrap_or(false),
            parent: args.text("parent")?,
        })
    })()
    .map_err(Refusal::bad_request)?;
    // `marks` show the drift a person accepts a card on: it walks.
    let freshness = if request.marks {
        Freshness::Walk
    } else {
        Freshness::Trust
    };
    Ok(run_as(project, freshness, move |env, globals| {
        specengine_cli::card_list(env, globals, &request)
            .map(|outcome| Outcome::CardList(Box::new(outcome.in_view(View::Browser))))
    })
    .await)
}

/// `GET …/cards/counts`: `spec card counts --json`, the browser view (every
/// row, nothing cut), in the project's turn as `GET …/cards` without marks
/// (task spec `department-overview` DO10). No query: any name is a 400,
/// nothing run. The agent tasks are read locally; a hub reads none and
/// serves `local_only`, every `review_agent_tasks` `null` (DO4). A bad
/// `[card]`, a newer schema or a corrupt queue is the CLI's exit 2, a 503.
async fn counts(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    args("cards/counts", &[], &uri)?;
    let tasks_here = app.hub.is_none();
    Ok(run_read(project, move |env, globals| {
        specengine_cli::card_counts(env, globals, &CardCountsRequest { tasks_here })
            .map(|outcome| Outcome::CardCounts(Box::new(outcome.in_view(View::Browser))))
    })
    .await)
}

/// `GET …/cards/<id>`: `spec card show C --history --json`, uncut, with
/// `upstream` asked and `mark` not; `practices=true` its `--practices` (task
/// spec `department-practices`: its discipline's practices and the IDs its
/// texts cite, from the index, in the same trusted read), any other value
/// a 400, nothing run; no such card: the CLI's exit-1 document, a 404. A
/// card's linked
/// tasks are read in the daemon's repository; a hub reads none and serves
/// their IDs without state (`docs/canon/card-tasks.md` "The rule").
async fn card(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, rest) = app.project_of(&uri)?;
    let raw = rest
        .strip_prefix("cards/")
        .ok_or_else(|| unknown_route_of(&uri))?;
    let id = percent_decode(raw).map_err(Refusal::bad_request)?;
    let args = args("cards/:id", &["practices"], &uri)?;
    let practices = args
        .boolean("practices")
        .map_err(Refusal::bad_request)?
        .unwrap_or(false);
    let tasks_here = app.hub.is_none();
    Ok(run_read(project, move |env, globals| {
        let request = CardShowRequest {
            id,
            history: true,
            marks: false,
            // What changed above an open subtask, its `mark` still `null`
            // (the panel's marks come from the list); a card with no parent,
            // or a closed one, reads no index for it, so only an open
            // subtask's read can be a 503
            // (`docs/features/upstream-signal.md` "Acceptance criteria",
            // US-12).
            upstream: true,
            // The daemon never asks a card's context: `context: null`
            // (task spec `card-context` CC10).
            context: false,
            practices,
            budget: None,
            git: process_git(env),
            tasks_here,
        };
        specengine_cli::card_show(env, globals, &request)
            .map(|outcome| Outcome::CardShow(Box::new(outcome)))
    })
    .await)
}

/// The project and the card ID (percent-decoded once, judged by the CLI) of
/// the card write `verb` at `uri`, from a same-origin page only
/// ([`same_origin`]), as [`stage_target`].
fn written_target(
    app: &App,
    uri: &Uri,
    headers: &HeaderMap,
    verb: &str,
) -> Result<(Arc<Project>, String), Refusal> {
    let (project, rest) = app.project_of(uri)?;
    same_origin(headers)?;
    let raw = rest
        .strip_prefix("cards/")
        .and_then(|rest| rest.strip_suffix(verb))
        .ok_or_else(|| unknown_route_of(uri))?;
    let id = percent_decode(raw).map_err(Refusal::bad_request)?;
    Ok((project, id))
}

/// A card write's body past the door's last three steps, in order: JSON
/// (415), at most [`CARD_BODY_MAX`] bytes (413), what `decode`, the CLI's
/// `Card*Body`, takes (400 with its line: a shape, or a person off the
/// card's grammar, which is someone's typing and no failure to run).
async fn written_body<T>(
    request: Request,
    decode: impl FnOnce(&[u8]) -> Result<T, CliError>,
) -> Result<T, Refusal> {
    json_typed(request.headers())?;
    let bytes = body(request, CARD_BODY_MAX).await?;
    decode(&bytes).map_err(|error| Refusal::bad_request(error.message))
}

/// What a card write answers.
fn written(outcome: CardOutcome) -> Outcome {
    Outcome::Card(Box::new(outcome))
}

/// The login the fence set on `request`: a hub's, never a local daemon's.
pub(crate) fn login_of(request: &Request) -> Option<Login> {
    request.extensions().get::<Login>().cloned()
}

/// `POST …/cards`: `card_new`, past `round_answers`' door in order, nothing
/// read on a refusal: the served slug (404), a same-origin page (403),
/// [`written_body`], on a hub the login as `as` ([`hub::acting`], 403). Then
/// one call in the project's turn, one clock reading: 200 the write
/// document, 400 usage, 404 `{id, reason}`, 409 refused (the write
/// document), 503 cannot run (`answer.rs`).
async fn new_card(State(app): State<Shared>, request: Request) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(request.uri())?;
    same_origin(request.headers())?;
    let login = login_of(&request);
    let mut body = written_body(request, CardNewBody::from_json).await?;
    hub::acting(login.as_ref(), &mut body.actor)?;
    Ok(run(project, move |env, globals| {
        specengine_cli::card_new(env, globals, &body.request(utc_now())).map(written)
    })
    .await)
}

/// `POST …/cards/split`: `card_split`, past [`new_card`]'s door
/// (`docs/canon/card-split.md` "The rule"; `docs/features/department-split.md`
/// "Acceptance criteria", S7): a parent and a subtask per `child`, all or
/// none, or the plan with `dry_run`. Then one call in the project's turn,
/// one clock reading: 200 the split document, written or planned, 400 a body,
/// a person or a usage rule, 409 refused (the document, its reason the last
/// note; a missing parent too, the path naming no card), 503 cannot run
/// (`answer.rs`). On a hub a plain write: any login, `as` its login
/// ([`hub::acting`]), a dry run too; `[team]` is not read.
async fn split_card(State(app): State<Shared>, request: Request) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(request.uri())?;
    same_origin(request.headers())?;
    let login = login_of(&request);
    let mut body = written_body(request, CardSplitBody::from_json).await?;
    hub::acting(login.as_ref(), &mut body.actor)?;
    Ok(run(project, move |env, globals| {
        specengine_cli::card_split(env, globals, &body.request(utc_now()))
            .map(|outcome| Outcome::CardSplit(Box::new(outcome)))
    })
    .await)
}

/// `POST …/cards/<id>/items`: `card_raise`, past [`new_card`]'s door
/// (`docs/canon/card-questions.md` "The rule"): a question or a decision
/// raised on the card, its body the CLI's `CardRaiseBody` (no
/// `proposed_patch`, `task_id` or author: a person raises it). Then one call
/// in the project's turn, one clock reading, its place the served root's: 200
/// the intake document (stored or not, `created`), 400 a body or a person
/// refused, 404 `{id, reason}` no such card (read before any intake rule),
/// 409 an intake rule's refusal (the intake document, its reason the last
/// note), 503 cannot run (`answer.rs`). On a hub a plain write: any login, `as`
/// its login ([`hub::acting`]), the author's `login` too; `[team]` is not
/// read.
async fn raise_on_card(State(app): State<Shared>, request: Request) -> Result<Response, Refusal> {
    let (project, id) = written_target(&app, request.uri(), request.headers(), "/items")?;
    let login = login_of(&request);
    let mut body = written_body(request, CardRaiseBody::from_json).await?;
    hub::acting(login.as_ref(), &mut body.actor)?;
    Ok(run(project, move |env, globals| {
        let request = body.request(
            id,
            utc_now(),
            process_git(env),
            login.map(|Login(login)| login),
        )?;
        specengine_cli::card_raise(env, globals, &request)
            .map(|outcome| Outcome::CardRaise(Box::new(outcome)))
    })
    .await)
}

/// `GET …/comments?on=X[&before=CM][&limit=N]`: `spec comment list --json`
/// (task spec `comments`, "HTTP"), a trusted read on a hub: 200 the page,
/// 404 `{id, reason}` no such target, 409 an alias; a query off its grammar
/// a 400 with the CLI's line, nothing run.
async fn comments(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    let args = args("comments", &["on", "before", "limit"], &uri)?;
    let (on, before, limit) = (|| {
        Ok::<_, String>((
            args.required_text("on")?,
            args.text("before")?,
            args.integer("limit")?,
        ))
    })()
    .map_err(Refusal::bad_request)?;
    if let Some(problem) = comment_query_problem(before.as_deref(), limit, None) {
        return Err(Refusal::bad_request(problem));
    }
    Ok(run_read(project, move |env, globals| {
        let request = CommentListRequest {
            on,
            before,
            limit: limit.and_then(|limit| u64::try_from(limit).ok()),
        };
        specengine_cli::comment_list(env, globals, &request)
            .map(|outcome| Outcome::CommentList(Box::new(outcome)))
    })
    .await)
}

/// `GET …/mentions[?login=L][&before=CM][&limit=N]`: `spec comment mentions
/// --json`, a trusted read on a hub: `login` the query's, else a hub's
/// login; a local daemon with none lists every mention. The server keeps no
/// reader state.
async fn mentions(State(app): State<Shared>, request: Request) -> Result<Response, Refusal> {
    let uri = request.uri();
    let (project, _) = app.project_of(uri)?;
    let args = args("mentions", &["login", "before", "limit"], uri)?;
    let (asked, before, limit) = (|| {
        Ok::<_, String>((
            args.text("login")?,
            args.text("before")?,
            args.integer("limit")?,
        ))
    })()
    .map_err(Refusal::bad_request)?;
    let login = asked.or_else(|| login_of(&request).map(|Login(login)| login));
    if let Some(problem) = comment_query_problem(before.as_deref(), limit, login.as_deref()) {
        return Err(Refusal::bad_request(problem));
    }
    Ok(run_read(project, move |env, globals| {
        let request = CommentMentionsRequest {
            login,
            before,
            limit: limit.and_then(|limit| u64::try_from(limit).ok()),
        };
        specengine_cli::comment_mentions(env, globals, &request)
            .map(|outcome| Outcome::Mentions(Box::new(outcome)))
    })
    .await)
}

/// The project and the comment ID (percent-decoded once, judged by the
/// CLI) of the comment route `uri`, `verb` its last segment (`""` for the
/// comment itself), from a same-origin page only ([`same_origin`]).
fn comment_target(
    app: &App,
    uri: &Uri,
    headers: &HeaderMap,
    verb: &str,
) -> Result<(Arc<Project>, String), Refusal> {
    let (project, rest) = app.project_of(uri)?;
    same_origin(headers)?;
    let raw = rest
        .strip_prefix("comments/")
        .and_then(|rest| rest.strip_suffix(verb))
        .filter(|raw| !raw.is_empty() && !raw.contains('/'))
        .ok_or_else(|| unknown_route_of(uri))?;
    let id = percent_decode(raw).map_err(Refusal::bad_request)?;
    Ok((project, id))
}

/// `POST …/comments` `{on, body, reply_to, as}`: `comment add` (task spec
/// `comments`, "HTTP"), past the board's door: the served slug (404), a
/// same-origin page (403), JSON (415), at most 1 MiB (413), the body (400);
/// on a hub `as` bound to the login ([`hub::acting`], 403) and the
/// author's `login` the login. One call in the project's turn: 200 the
/// comment, 400 a body cap, 404 no such target, 409 a reply rule or an
/// alias, 503 cannot run. A plain write: `[team]` is not read. Its scope
/// walks, as every write's, but a walk is a freshness step's alone, taken
/// when a read refreshes the index: a node's target resolves over it (and
/// walks); a card's or a proposal's, an edit and a delete read no corpus,
/// so nothing walks (the CLI library's freshness step).
async fn add_comment(State(app): State<Shared>, request: Request) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(request.uri())?;
    same_origin(request.headers())?;
    let login = login_of(&request);
    let mut body = written_body(request, CommentAddBody::from_json).await?;
    hub::acting(login.as_ref(), &mut body.actor)?;
    Ok(run(project, move |env, globals| {
        let request = body.request(utc_now(), login.map(|Login(login)| login));
        specengine_cli::comment_add(env, globals, &request)
            .map(|outcome| Outcome::Comment(Box::new(outcome)))
    })
    .await)
}

/// `POST …/comments/<id>/edit` `{body, version, as}`: `comment edit`, past
/// [`add_comment`]'s door, the author judged in the library (another's: a
/// 403 with its line; a stale `version`: a 409, nothing changed).
async fn edit_comment(State(app): State<Shared>, request: Request) -> Result<Response, Refusal> {
    let (project, id) = comment_target(&app, request.uri(), request.headers(), "/edit")?;
    let login = login_of(&request);
    let mut body = written_body(request, CommentEditBody::from_json).await?;
    hub::acting(login.as_ref(), &mut body.actor)?;
    Ok(run(project, move |env, globals| {
        let request = body.request(id, utc_now(), login.map(|Login(login)| login));
        specengine_cli::comment_edit(env, globals, &request)
            .map(|outcome| Outcome::Comment(Box::new(outcome)))
    })
    .await)
}

/// `POST …/comments/<id>/items` (`CommentRaiseBody`): the intake of its
/// kind with `comment_id` the comment, a card comment's item naming its card
/// too, past [`add_comment`]'s door: 200 the intake document (stored or
/// not), 400 a body, 404 `{id, reason}` no such comment, 409 an intake rule
/// (a deleted comment among them), 503 cannot run.
async fn raise_on_comment(
    State(app): State<Shared>,
    request: Request,
) -> Result<Response, Refusal> {
    let (project, id) = comment_target(&app, request.uri(), request.headers(), "/items")?;
    let login = login_of(&request);
    let mut body = written_body(request, CommentRaiseBody::from_json).await?;
    hub::acting(login.as_ref(), &mut body.actor)?;
    Ok(run(project, move |env, globals| {
        let request = body.request(
            id,
            utc_now(),
            process_git(env),
            login.map(|Login(login)| login),
        )?;
        specengine_cli::comment_raise(env, globals, &request)
            .map(|outcome| Outcome::CardRaise(Box::new(outcome)))
    })
    .await)
}

/// `DELETE …/comments/<id>`, no body: `comment delete`, its consent the
/// page's dialog. Nothing is read from a body: on a hub the library judges
/// the request's login, the comment's author or a `[team]` `owner` (`[team]`
/// absent or bad: the author alone), else a 403 with its line; locally
/// anyone, `deleted_by` `local`. Every version's text erased. A plain write
/// at the fence.
async fn delete_comment(State(app): State<Shared>, request: Request) -> Result<Response, Refusal> {
    let (project, id) = comment_target(&app, request.uri(), request.headers(), "")?;
    let login = login_of(&request);
    Ok(run(project, move |env, globals| {
        let request = CommentDeleteRequest {
            id,
            actor: None,
            login: login.map(|Login(login)| login),
            now: utc_now(),
        };
        specengine_cli::comment_delete(env, globals, &request, &mut |_| true)
            .map(|outcome| Outcome::Comment(Box::new(outcome)))
    })
    .await)
}

/// `GET …/references?on=X[&before=RF][&limit=N]`: `spec ref list --json`
/// (task spec `work-references`, "HTTP"), a trusted read on a hub: 200 the
/// page, 404 `{id, reason}` no such target, 409 an alias; a query off its
/// grammar a 400 with the CLI's line, nothing run.
async fn references(State(app): State<Shared>, uri: Uri) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(&uri)?;
    let args = args("references", &["on", "before", "limit"], &uri)?;
    let (on, before, limit) = (|| {
        Ok::<_, String>((
            args.required_text("on")?,
            args.text("before")?,
            args.integer("limit")?,
        ))
    })()
    .map_err(Refusal::bad_request)?;
    if let Some(problem) = reference_query_problem(before.as_deref(), limit) {
        return Err(Refusal::bad_request(problem));
    }
    Ok(run_read(project, move |env, globals| {
        let request = ReferenceListRequest {
            on,
            before,
            limit: limit.and_then(|limit| u64::try_from(limit).ok()),
        };
        specengine_cli::reference_list(env, globals, &request)
            .map(|outcome| Outcome::ReferenceList(Box::new(outcome)))
    })
    .await)
}

/// The project and the reference ID (percent-decoded once, judged by the
/// CLI) of `…/references/<id>`, from a same-origin page only.
fn reference_target(
    app: &App,
    uri: &Uri,
    headers: &HeaderMap,
) -> Result<(Arc<Project>, String), Refusal> {
    let (project, rest) = app.project_of(uri)?;
    same_origin(headers)?;
    let raw = rest
        .strip_prefix("references/")
        .filter(|raw| !raw.is_empty() && !raw.contains('/'))
        .ok_or_else(|| unknown_route_of(uri))?;
    let id = percent_decode(raw).map_err(Refusal::bad_request)?;
    Ok((project, id))
}

/// `POST …/references` `{on, b3, agent_b3, name, url, title, matters, as}`:
/// `ref add` (task spec `work-references`, "HTTP"), past the board's door:
/// the served slug (404), a same-origin page (403), JSON (415), at most 1
/// MiB (413), the body (400: an unknown key, a shape, a cap); on a hub `as`
/// bound to the login. Before the turn the named files are stat'ed, sniffed
/// and their facts read (`reference_prepare`); in the turn the library
/// checks them again and inserts the row: 200 the reference, 400 a missing
/// "what matters" or an `agent_b3` rule, 404 no such target or blob, 409 an
/// alias, 503 cannot run. A plain write: `[team]` is not read.
async fn add_reference(State(app): State<Shared>, request: Request) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(request.uri())?;
    same_origin(request.headers())?;
    let login = login_of(&request);
    let mut body = written_body(request, ReferenceAddBody::from_json).await?;
    hub::acting(login.as_ref(), &mut body.actor)?;
    let (b3, agent_b3) = (body.b3.clone(), body.agent_b3.clone());
    let prepared = if b3.is_some() {
        Some(
            answer::read(Arc::clone(&project), move |env, globals, _| {
                specengine_cli::reference_prepare(env, globals, b3.as_deref(), agent_b3.as_deref())
            })
            .await?,
        )
    } else {
        None
    };
    Ok(run(project, move |env, globals| {
        let mut request = body.request(utc_now(), login.map(|Login(login)| login));
        request.prepared = prepared;
        specengine_cli::reference_add(env, globals, &request)
            .map(|outcome| Outcome::Reference(Box::new(outcome)))
    })
    .await)
}

/// The most bytes of a promotion's body.
const PROMOTE_BODY_MAX: usize = 65_536;

/// `POST …/references/<id>/promote` `{to, name, matters, rationale, as}`:
/// `spec propose reference <id> --to … --brief` (task spec
/// `reference-promotion` D11), past the board's door: the served slug
/// (404), a same-origin page (403), JSON (415), at most 64 KiB (413), the
/// body (400: an unknown key, no `to` or `rationale`); on a hub `as` bound
/// to the login (403), the proposal authored by it as a comment's raise
/// authors its item. One call in the project's turn: 200 the brief review,
/// 404 `{id, reason}` an unknown reference or target, 409 `{id, reason}` a
/// refusal, 503 cannot run. Nothing under the root is written. A plain
/// write: `[team]` is not read.
async fn promote_reference(
    State(app): State<Shared>,
    request: Request,
) -> Result<Response, Refusal> {
    let (project, rest) = app.project_of(request.uri())?;
    same_origin(request.headers())?;
    let raw = rest
        .strip_prefix("references/")
        .and_then(|rest| rest.strip_suffix("/promote"))
        .filter(|raw| !raw.is_empty() && !raw.contains('/'))
        .ok_or_else(|| unknown_route_of(request.uri()))?;
    let id = percent_decode(raw).map_err(Refusal::bad_request)?;
    let login = login_of(&request);
    json_typed(request.headers())?;
    let bytes = body(request, PROMOTE_BODY_MAX).await?;
    let mut body =
        PromoteBody::from_json(&bytes).map_err(|error| Refusal::bad_request(error.message))?;
    hub::acting(login.as_ref(), &mut body.actor)?;
    Ok(run(project, move |env, globals| {
        let request = body.request(
            id,
            utc_now(),
            process_git(env),
            login.map(|Login(login)| login),
        )?;
        specengine_cli::promote_reference(env, globals, &request)
            .map(|outcome| Outcome::Promotion(Box::new(outcome)))
    })
    .await)
}

/// `DELETE …/references/<id>`, no body: `ref delete`, its consent the
/// page's dialog. On a hub the library judges the request's login, the
/// reference's author or a `[team]` `owner` (`[team]` absent or bad: the
/// author alone), else a 403 with its line; locally anyone, `deleted_by`
/// `local`. Its texts erased and its files, named by no other live
/// reference, collected in the same call, in the turn. A plain write.
async fn delete_reference(
    State(app): State<Shared>,
    request: Request,
) -> Result<Response, Refusal> {
    let (project, id) = reference_target(&app, request.uri(), request.headers())?;
    let login = login_of(&request);
    Ok(run(project, move |env, globals| {
        let request = ReferenceDeleteRequest {
            id,
            actor: None,
            login: login.map(|Login(login)| login),
            now: utc_now(),
        };
        specengine_cli::reference_delete(env, globals, &request, &mut |_| true)
            .map(|outcome| Outcome::Reference(Box::new(outcome)))
    })
    .await)
}

/// `POST …/cards/<id>/move`: `card_move`, past [`new_card`]'s door; a
/// lost compare-and-set, a move outside the flow, an `as` outside `by`: 409.
async fn move_card(State(app): State<Shared>, request: Request) -> Result<Response, Refusal> {
    let (project, id) = written_target(&app, request.uri(), request.headers(), "/move")?;
    let login = login_of(&request);
    let mut body = written_body(request, CardMoveBody::from_json).await?;
    hub::acting(login.as_ref(), &mut body.actor)?;
    Ok(run(project, move |env, globals| {
        specengine_cli::card_move(env, globals, &body.request(id, utc_now())).map(written)
    })
    .await)
}

/// `POST …/cards/<id>/edit`: `card_edit`, past [`new_card`]'s door; on a
/// hub a linked task's ID is kept as written, no task checked
/// (`docs/canon/card-tasks.md` "The rule").
async fn edit_card(State(app): State<Shared>, request: Request) -> Result<Response, Refusal> {
    let (project, id) = written_target(&app, request.uri(), request.headers(), "/edit")?;
    let tasks_here = app.hub.is_none();
    let login = login_of(&request);
    let mut body = written_body(request, CardEditBody::from_json).await?;
    hub::acting(login.as_ref(), &mut body.actor)?;
    Ok(run(project, move |env, globals| {
        specengine_cli::card_edit(env, globals, &body.request(id, utc_now(), tasks_here))
            .map(written)
    })
    .await)
}

/// `POST …/cards/<id>/assign`: `card_assign`, past [`new_card`]'s door.
async fn assign_card(State(app): State<Shared>, request: Request) -> Result<Response, Refusal> {
    let (project, id) = written_target(&app, request.uri(), request.headers(), "/assign")?;
    let login = login_of(&request);
    let mut body = written_body(request, CardAssignBody::from_json).await?;
    hub::acting(login.as_ref(), &mut body.actor)?;
    Ok(run(project, move |env, globals| {
        specengine_cli::card_assign(env, globals, &body.request(id, utc_now())).map(written)
    })
    .await)
}

/// `POST …/cards/<id>/cancel`: `card_cancel`, past [`new_card`]'s door.
async fn cancel_card(State(app): State<Shared>, request: Request) -> Result<Response, Refusal> {
    let (project, id) = written_target(&app, request.uri(), request.headers(), "/cancel")?;
    let login = login_of(&request);
    let mut body = written_body(request, CardCancelBody::from_json).await?;
    hub::acting(login.as_ref(), &mut body.actor)?;
    Ok(run(project, move |env, globals| {
        specengine_cli::card_cancel(env, globals, &body.request(id, utc_now())).map(written)
    })
    .await)
}

/// `POST …/cards/<id>/accept`: `card_accept`, past [`new_card`]'s door. Its
/// consent is the page's dialog, so the handler answers yes; the rules are
/// the CLI's (`accept.from`, the card's reviewer, never its assignee). The
/// name is self-declared, and no terminal asks here: a convention until
/// the hub's named login (ADR-0034). A departing accept makes its one
/// proposal inside that call (ADR-0057); no `propose` name is called here.
/// On a hub, past [`hub::member`], judged again once the body is in: the
/// login as `as` before `request()`, which would default it to `local`, and a
/// required `revision`, so a dialog answers for the card it showed; a
/// departing accept's proposal names the login.
async fn accept_card(State(app): State<Shared>, request: Request) -> Result<Response, Refusal> {
    let (project, id) = written_target(&app, request.uri(), request.headers(), "/accept")?;
    let login = login_of(&request);
    hub::member(&project, login.as_ref()).await?;
    let mut body = written_body(request, CardAcceptBody::from_json).await?;
    hub::member(&project, login.as_ref()).await?;
    hub::acting(login.as_ref(), &mut body.actor)?;
    hub::needs(login.as_ref(), "revision", body.revision.is_some())?;
    Ok(run(project, move |env, globals| {
        let request = CardAcceptRequest {
            login: login.map(|Login(login)| login),
            ..body.request(id, utc_now())
        };
        specengine_cli::card_accept(env, globals, &request, &mut |_| true).map(written)
    })
    .await)
}

/// `POST …/cards/<id>/clear`: `card_clear`, past [`new_card`]'s door. Its
/// consent is the page's dialog, the name typed as an accept's: a convention
/// until the hub's named login (ADR-0034). No agent tool reaches it. On a hub
/// as [`accept_card`].
async fn clear_card(State(app): State<Shared>, request: Request) -> Result<Response, Refusal> {
    let (project, id) = written_target(&app, request.uri(), request.headers(), "/clear")?;
    let login = login_of(&request);
    hub::member(&project, login.as_ref()).await?;
    let mut body = written_body(request, CardClearBody::from_json).await?;
    hub::member(&project, login.as_ref()).await?;
    hub::acting(login.as_ref(), &mut body.actor)?;
    hub::needs(login.as_ref(), "revision", body.revision.is_some())?;
    Ok(run(project, move |env, globals| {
        specengine_cli::card_clear(env, globals, &body.request(id, utc_now()), &mut |_| true)
            .map(written)
    })
    .await)
}

/// `POST …/trace/clear`: `card_clear_group`, past [`new_card`]'s door: one
/// transaction, one event per card, no effect only. On a hub as
/// [`accept_card`], a `member` refused before the body and after it
/// ([`hub::clears_groups`]) and a required `count`; the library judges the
/// entry read last, its cover, and the count with the set known, before its
/// consent.
async fn clear_group(State(app): State<Shared>, request: Request) -> Result<Response, Refusal> {
    let (project, _) = app.project_of(request.uri())?;
    same_origin(request.headers())?;
    let login = login_of(&request);
    let entry = hub::member(&project, login.as_ref()).await?;
    hub::clears_groups(entry.as_ref())?;
    let mut body = written_body(request, CardClearGroupBody::from_json).await?;
    let entry = hub::member(&project, login.as_ref()).await?;
    hub::clears_groups(entry.as_ref())?;
    hub::acting(login.as_ref(), &mut body.actor)?;
    hub::needs(login.as_ref(), "count", body.count.is_some())?;
    Ok(run(project, move |env, globals| {
        let request = CardClearGroupRequest {
            entry,
            ..body.request(utc_now())
        };
        specengine_cli::card_clear_group(env, globals, &request, &mut |_| true)
            .map(|outcome| Outcome::CardGroup(Box::new(outcome)))
    })
    .await)
}

/// The body is JSON: one `Content-Type` whose media type is
/// `application/json` (any parameter after it), else 415.
pub(crate) fn json_typed(headers: &HeaderMap) -> Result<(), Refusal> {
    let mut types = headers.get_all(CONTENT_TYPE).iter();
    let json = match (types.next(), types.next()) {
        (Some(value), None) => value.to_str().is_ok_and(|value| {
            value
                .split(';')
                .next()
                .is_some_and(|media| media.trim().eq_ignore_ascii_case("application/json"))
        }),
        _ => false,
    };
    if json {
        return Ok(());
    }
    Err(Refusal::new(
        StatusCode::UNSUPPORTED_MEDIA_TYPE,
        "the body is JSON: send it with Content-Type: application/json",
    ))
}

/// The request's body, at most `max` bytes (a longer one, or one declared
/// longer, is a 413 and is not read further).
pub(crate) async fn body(request: Request, max: usize) -> Result<Vec<u8>, Refusal> {
    let too_large = || {
        Refusal::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            format!("the body is over {max} bytes"),
        )
    };
    let declared = request
        .headers()
        .get(CONTENT_LENGTH)
        .and_then(|length| length.to_str().ok())
        .and_then(|length| length.trim().parse::<u64>().ok());
    if declared.is_some_and(|length| length > max as u64) {
        return Err(too_large());
    }
    let mut stream = request.into_body().into_data_stream();
    let mut bytes = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|_| Refusal::bad_request("the body cannot be read"))?;
        if bytes.len() + chunk.len() > max {
            return Err(too_large());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    fn headers(pairs: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in pairs {
            map.append(
                HeaderName::from_static(name),
                HeaderValue::from_static(value),
            );
        }
        map
    }

    #[test]
    fn the_fence_takes_only_its_own_origin() {
        assert!(fenced(7, &Method::GET, "/", &headers(&[("host", "127.0.0.1:7")])).is_ok());
        assert!(
            fenced(
                7,
                &Method::GET,
                "/",
                &headers(&[("host", "localhost:7"), ("origin", "http://localhost:7")])
            )
            .is_ok()
        );
        assert!(
            fenced(
                7,
                &Method::GET,
                "/",
                &headers(&[("host", "127.0.0.1:7"), ("sec-fetch-site", "none")])
            )
            .is_ok()
        );
        assert!(fenced(7, &Method::GET, "/", &headers(&[])).is_err());
        assert!(
            fenced(
                7,
                &Method::GET,
                "/",
                &headers(&[("host", "evil.example:7")])
            )
            .is_err()
        );
        assert!(fenced(7, &Method::GET, "/", &headers(&[("host", "127.0.0.1:8")])).is_err());
        assert!(
            fenced(
                7,
                &Method::GET,
                "/",
                &headers(&[("host", "127.0.0.1:7"), ("origin", "http://evil.example")])
            )
            .is_err()
        );
        assert!(
            fenced(
                7,
                &Method::GET,
                "/",
                &headers(&[("host", "127.0.0.1:7"), ("sec-fetch-site", "cross-site")])
            )
            .is_err()
        );
        assert!(
            fenced(
                7,
                &Method::GET,
                "/",
                &headers(&[("host", "127.0.0.1:7"), ("sec-fetch-site", "same-site")])
            )
            .is_err()
        );
        assert!(
            fenced(
                7,
                &Method::GET,
                "/",
                &headers(&[("host", "127.0.0.1:7"), ("host", "127.0.0.1:7")])
            )
            .is_err()
        );
    }

    /// SL2 of docs/features/stream-life.md: the choice of life. `STREAM_LIFE`
    /// is 300 s; a hub's `App` has it, and so do its mounts' GET streams; a
    /// local daemon's has none and no mounts. M: `None` on a hub; `Some`
    /// locally; 60 s.
    #[tokio::test]
    async fn sl2_a_hub_takes_the_stream_life_and_a_local_daemon_none() {
        assert_eq!(hub::STREAM_LIFE, Duration::from_secs(300));
        let origin = Hub::parse("https://hub.example.test").expect("an origin");
        let on_hub = App::new(vec![], 0, Some(origin), None);
        assert_eq!(on_hub.life, Some(hub::STREAM_LIFE), "a hub's life");
        let mounts = on_hub.mcp.as_ref().expect("a hub's mounts");
        assert_eq!(mounts.life(), hub::STREAM_LIFE, "its mounts' life");
        let local = App::new(vec![], 0, None, None);
        assert_eq!(local.life, None, "a local daemon's life");
        assert!(local.mcp.is_none(), "{:?}", local.mcp);
    }
}
