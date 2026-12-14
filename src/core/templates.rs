//! Askama template wrappers.
//!
//! Every template is compile-time checked (askama validates the template
//! against these struct fields during `cargo build`) and free of `worker`
//! types, so rendering is fully testable with plain `cargo test` on the host.

use askama::Template;

use crate::core::model::{ProjectCategory, ProjectMeta};

/// Landing page: profile header, category filter bar, filtered project grid.
#[derive(Template)]
#[template(path = "home.html")]
pub struct HomePage<'a> {
    /// Shown in the `<title>` tag and hero header.
    pub site_title: &'static str,
    /// Hero subtitle copy.
    pub site_tagline: &'static str,
    /// All categories in order, rendered as filter pills.
    pub categories: &'static [ProjectCategory],
    /// Slug of the active filter; `""` means "all projects".
    pub active_slug: &'a str,
    /// Projects shown in the grid (already filtered).
    pub projects: Vec<ProjectMeta>,
}

/// Filtered `partials/projects` fragment: just the grid (plus empty state).
#[derive(Template)]
#[template(path = "partials/project_grid.html")]
pub struct ProjectGridTemplate<'a> {
    /// Slug of the active filter; drives the empty-state message.
    pub active_slug: &'a str,
    /// Projects to render as cards.
    pub projects: Vec<ProjectMeta>,
}

/// Detailed project case-study page.
#[derive(Template)]
#[template(path = "project_detail.html")]
pub struct ProjectDetailTemplate {
    /// Everything the detail page shows, keyed off one metadata struct.
    pub project: ProjectMeta,
}

/// Styled 404 shown for unknown or disabled slugs and unmatched routes.
#[derive(Template)]
#[template(path = "not_found.html")]
pub struct NotFoundTemplate {
    /// The slug or path that could not be resolved, echoed to the user.
    pub target: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::registry::{enabled_projects, project_by_slug};
    use crate::core::model::ProjectCategory;

    fn home_for_active(active: &str) -> String {
        HomePage {
            site_title: "test site",
            site_tagline: "test tagline",
            categories: &ProjectCategory::ALL,
            active_slug: active,
            projects: enabled_projects(),
        }
        .render()
        .expect("home renders")
    }

    #[test]
    fn home_renders_all_seed_titles_and_filter_pills() {
        let html = home_for_active("");
        assert!(html.contains("Tarani Debnath"));
        assert!(html.contains("Declarative Network Infrastructure as Code"));
        assert!(html.contains("DDI REST API Lifecycle Automation"));
        assert!(html.contains("NetBox Source-of-Truth Ecosystem"));
        // askama escapes "&" as "&#38;" in Html output.
        assert!(html.contains("Local AI Agents &#38; Inference Platform"));
        // Filter bar covers every current category plus the All default.
        for category in ProjectCategory::ALL {
            assert!(html.contains(&format!("href=\"/?category={}\"", category.slug())));
        }
        assert!(html.contains("pill--active"));
    }

    #[test]
    fn grid_partial_renders_only_the_selected_category() {
        let html = ProjectGridTemplate {
            active_slug: "source-of-truth",
            projects: crate::core::registry::projects_in_category(ProjectCategory::SourceOfTruth),
        }
        .render()
        .expect("grid renders");

        assert!(html.contains("NetBox Source-of-Truth Ecosystem"));
        assert!(!html.contains("Declarative Network Infrastructure as Code"));
        assert!(!html.contains("<!doctype"), "partial must not be a full page");
    }

    #[test]
    fn project_detail_renders_case_study_for_enabled_project() {
        let project = project_by_slug("terraform-network-iac").expect("seed project");
        let html = ProjectDetailTemplate { project }.render().expect("detail renders");
        assert!(html.contains("Declarative Network Infrastructure as Code"));
        assert!(html.contains("/projects/terraform-network-iac"));
        assert!(html.contains("Design Approach"));
        assert!(html.contains("<h2"));
    }

    #[test]
    fn not_found_renders_styled_404() {
        let html = NotFoundTemplate {
            target: "does-not-exist".to_string(),
        }
        .render()
        .expect("404 renders");
        assert!(html.contains("404"));
        assert!(html.contains("does-not-exist"));
    }
}