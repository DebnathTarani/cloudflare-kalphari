//! Kalahari — a modular Rust/WASM portfolio served as a Cloudflare Worker.
//!
//! Routing surface:
//! - `GET /`                    landing page (category filter via `?category=`)
//! - `GET /partials/projects`   filtered project-grid fragment (JSON-free partial)
//! - `GET /projects/:slug`      project case study (404 when unknown/disabled)
//! - `GET /api/projects`        JSON metadata for all enabled projects
//! - `GET /health`              liveness probe
//!
//! Project modules plug in through `crate::projects::all_projects()` and may
//! extend the router via `ShowcaseProject::register_routes`.

mod core;
mod projects;

use askama::Template;
use worker::*;

use crate::core::model::ProjectCategory;
use crate::core::registry;
use crate::core::templates::{HomePage, NotFoundTemplate, ProjectDetailTemplate, ProjectGridTemplate};
use crate::projects::all_projects;

const SITE_TITLE: &str = "Tarani Debnath — Network Engineering & Automation";
const SITE_TAGLINE: &str = "Case studies from the lab: CML simulations, multi-vendor \
                            automation, NetBox as source of truth, and local AI agents.";

/// Worker entrypoint. Builds the base router, then lets every registered
/// project module graft on its own routes before dispatch.
#[event(fetch, respond_with_errors)]
pub async fn main(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let router = Router::new()
        .get("/", home)
        .get("/partials/projects", partial_projects)
        .get("/projects/:slug", project_detail)
        .get("/projects/:slug/:action", project_action)
        .get("/api/projects", api_projects)
        .get("/health", health);

    // Each module may claim extra routes under /projects/<slug>/...; the
    // default hook is a no-op, so seeded modules change nothing here.
    let router = all_projects()
        .into_iter()
        .fold(router, |router, project| project.register_routes(router));

    router.run(req, env).await
}

/// Reads the `category` query parameter, if present.
fn requested_filter(req: &Request) -> Option<String> {
    req.url()
        .ok()
        .and_then(|url| {
            url.query_pairs()
                .find(|(key, _)| key == "category")
                .map(|(_, value)| value.into_owned())
        })
}

/// Metadata for the current filter: `Some(category)` → that category,
/// `None`/`"all"`/unknown → everything enabled.
fn filtered_meta(filter: &Option<String>) -> Vec<crate::core::model::ProjectMeta> {
    match filter.as_deref().and_then(ProjectCategory::from_slug) {
        Some(category) => registry::projects_in_category(category),
        None => registry::enabled_projects(),
    }
}

fn html(body: String, status: u16) -> Result<Response> {
    Ok(Response::builder()
        .with_status(status)
        .with_header("content-type", "text/html; charset=utf-8")?
        .fixed(body.into_bytes()))
}

fn render_html<T: Template>(template: &T, status: u16) -> Result<Response> {
    let body = template
        .render()
        .map_err(|error| Error::RustError(error.to_string()))?;
    html(body, status)
}

/// Slug of the currently valid filter; `""` when showing everything.
fn active_filter_slug(filter: &Option<String>) -> &'static str {
    filter
        .as_deref()
        .and_then(ProjectCategory::from_slug)
        .map_or("", |category| category.slug())
}

/// Landing page with the profile header, filter bar and project grid.
fn home(req: Request, _ctx: RouteContext<()>) -> Result<Response> {
    let filter = requested_filter(&req);
    let projects = filtered_meta(&filter);
    render_html(
        &HomePage {
            site_title: SITE_TITLE,
            site_tagline: SITE_TAGLINE,
            categories: &ProjectCategory::ALL,
            active_slug: active_filter_slug(&filter),
            projects,
        },
        200,
    )
}

/// Fragment endpoint powering the no-reload category filter.
fn partial_projects(req: Request, _ctx: RouteContext<()>) -> Result<Response> {
    let filter = requested_filter(&req);
    let projects = filtered_meta(&filter);
    render_html(
        &ProjectGridTemplate {
            active_slug: active_filter_slug(&filter),
            projects,
        },
        200,
    )
}

/// Case-study page for a single enabled project.
fn project_detail(_req: Request, ctx: RouteContext<()>) -> Result<Response> {
    match ctx.param("slug") {
        Some(slug) => match registry::project_by_slug(slug) {
            Some(project) => render_html(&ProjectDetailTemplate { project }, 200),
            None => not_found(slug),
        },
        None => not_found(""),
    }
}

/// Dispatches module-owned action routes (`/projects/<slug>/<action>`);
/// defaults to 404 until a module claims the action via `serve`.
fn project_action(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let (Some(slug), Some(_action)) = (ctx.param("slug"), ctx.param("action")) else {
        return not_found("");
    };
    let Some(project) = all_projects()
        .into_iter()
        .find(|candidate| candidate.meta().slug == slug && candidate.meta().enabled)
    else {
        return not_found(slug);
    };
    project.serve(req, ctx)
}

/// JSON API with every enabled project's metadata.
fn api_projects(_req: Request, _ctx: RouteContext<()>) -> Result<Response> {
    let metas = registry::enabled_projects();
    let body = serde_json::to_vec(&metas).map_err(|error| Error::RustError(error.to_string()))?;
    Ok(Response::builder()
        .with_header("content-type", "application/json; charset=utf-8")?
        .fixed(body))
}

/// Liveness probe for uptime checks.
fn health(_req: Request, _ctx: RouteContext<()>) -> Result<Response> {
    let body = serde_json::to_vec(&serde_json::json!({ "status": "ok" }))
        .map_err(|error| Error::RustError(error.to_string()))?;
    Ok(Response::builder()
        .with_header("content-type", "application/json; charset=utf-8")?
        .fixed(body))
}

/// Styled 404 page for unknown or disabled routes.
fn not_found(target: &str) -> Result<Response> {
    render_html(
        &NotFoundTemplate {
            target: target.to_string(),
        },
        404,
    )
}