//! Core abstractions: the showcase trait, the project registry, and Askama
//! template wrappers shared by the Worker handlers.

pub mod model;
pub mod registry;
pub mod templates;

pub use model::ProjectMeta;

use worker::{Request, Response, Result, RouteContext, Router};

/// One showcase entry in the portfolio.
///
/// A project module lives in `src/projects/` and only needs to implement this
/// trait; registration happens with a single line in `src/projects/mod.rs`.
/// Advanced modules may override [`ShowcaseProject::register_routes`] to
/// expose additional interactive endpoints under `/projects/<slug>/...`.
pub trait ShowcaseProject: Send + Sync + 'static {
    /// Static metadata describing the project. Called once per request, always cheap.
    fn meta(&self) -> ProjectMeta;

    /// Optional hook for advanced modules that want to expose extra routes
    /// beneath their slug. The default implementation is a no-op.
    fn register_routes<'a>(&self, router: Router<'a, ()>) -> Router<'a, ()> {
        router
    }

    /// Handle a request destined for a module-owned route (only invoked when
    /// the module registered one). Defaults to a 404 so misconfigured
    /// overrides never panic.
    fn serve(&self, _req: Request, _ctx: RouteContext<()>) -> Result<Response> {
        Response::error("Not Found", 404)
    }
}
