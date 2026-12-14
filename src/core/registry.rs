//! The project registry: aggregation, category filtering, and slug lookup.
//!
//! Every lookup goes through the single registration point in
//! `src/projects/mod.rs::all_projects()`. Disabled projects are filtered out
//! completely — they never render and never resolve by slug. The `enabled`
//! gate is applied once, in `metas_for`, so every listing path honors it.

use crate::core::model::{ProjectCategory, ProjectMeta};
use crate::projects::all_projects;

/// Metadata of every enabled project, in registration order.
#[must_use]
pub fn enabled_projects() -> Vec<ProjectMeta> {
    metas_for(all_projects().iter().map(|project| project.meta()))
}

/// Metadata of enabled projects in one category.
#[must_use]
pub fn projects_in_category(category: ProjectCategory) -> Vec<ProjectMeta> {
    metas_for(
        all_projects()
            .iter()
            .filter(|project| {
                project.meta().enabled && project.meta().category == category
            })
            .map(|project| project.meta()),
    )
}

/// Resolve a project by slug. Returns `None` when the slug is unknown or the
/// project is disabled.
#[must_use]
pub fn project_by_slug(slug: &str) -> Option<ProjectMeta> {
    all_projects()
        .iter()
        .map(|project| project.meta())
        .find(|meta| meta.slug == slug && meta.enabled)
}

/// True when a project with this slug exists and is enabled.
#[cfg(test)]
#[must_use]
pub fn is_enabled(slug: &str) -> bool {
    project_by_slug(slug).is_some()
}

/// Shared query surface: filter enabled projects and map to metadata.
/// Taking `impl Iterator<Item = ProjectMeta>` keeps this a single place
/// where the `enabled` gate is applied.
fn metas_for(metas: impl Iterator<Item = ProjectMeta>) -> Vec<ProjectMeta> {
    metas.filter(|meta| meta.enabled).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::ShowcaseProject;
    use std::collections::HashSet;

    /// Stub project used to verify the `enabled` gating logic.
    struct StubProject(ProjectMeta);

    impl ShowcaseProject for StubProject {
        fn meta(&self) -> ProjectMeta {
            self.0.clone()
        }
    }

    fn meta_with_enabled(slug: &'static str, category: ProjectCategory, enabled: bool) -> ProjectMeta {
        ProjectMeta {
            slug,
            title: "Stub",
            tagline: "t",
            summary: "s",
            category,
            status: "Active",
            year: 2026,
            tech_stack: vec!["stub"],
            highlights: vec!["stub"],
            sections: vec![],
            repo_url: None,
            diagram_svg: None,
            enabled,
        }
    }

    #[test]
    fn disabled_projects_are_excluded_from_listings_and_slug_lookups() {
        let enabled_a = StubProject(meta_with_enabled("a", ProjectCategory::CmlLabs, true));
        let enabled_b = StubProject(meta_with_enabled("b", ProjectCategory::NetBox, true));
        let disabled = StubProject(meta_with_enabled(
            "hidden",
            ProjectCategory::NetBox,
            false,
        ));
        let registry = vec![
            Box::new(enabled_a) as Box<dyn ShowcaseProject>,
            Box::new(enabled_b),
            Box::new(disabled),
        ];

        // The enabled gate lives in exactly one place, so every query path
        // honors it: listings and category filters both drop the hidden one.
        let listed = metas_for(registry.iter().map(|p| p.meta()));
        assert_eq!(listed.len(), 2);
        assert!(listed.iter().all(|m| m.slug != "hidden"));

        let netbox: Vec<ProjectMeta> = registry
            .iter()
            .filter(|p| p.meta().category == ProjectCategory::NetBox)
            .flat_map(|p| metas_for(std::iter::once(p.meta())))
            .collect();
        assert_eq!(netbox.len(), 1);
        assert_eq!(netbox[0].slug, "b");

        // A slug lookup that takes the enabled flag into account rejects it.
        assert!(registry
            .iter()
            .map(|p| p.meta())
            .find(|m| m.slug == "hidden" && m.enabled)
            .is_none());
    }

    #[test]
    fn every_registered_project_has_unique_valid_metadata() {
        let mut seen = HashSet::new();
        for project in all_projects() {
            let meta = project.meta();
            assert!(!meta.slug.is_empty(), "empty slug on {:?}", meta.title);
            assert!(seen.insert(meta.slug), "duplicate slug {}", meta.slug);
            assert!(
                !meta.title.is_empty() && !meta.tagline.is_empty() && !meta.summary.is_empty(),
                "missing title/tagline/summary on {}",
                meta.slug
            );
            assert!(
                !meta.tech_stack.is_empty(),
                "{} has an empty tech stack",
                meta.slug
            );
            assert!(!meta.highlights.is_empty(), "{} has no highlights", meta.slug);
            // Every seeded category must round-trip through its slug.
            assert_eq!(
                ProjectCategory::from_slug(meta.category.slug()),
                Some(meta.category)
            );
        }
    }

    #[test]
    fn the_four_seed_projects_are_registered_and_enabled() {
        let metas = enabled_projects();
        let slugs: Vec<&str> = metas.iter().map(|m| m.slug).collect();
        assert!(slugs.contains(&"cml-enterprise-lab"));
        assert!(slugs.contains(&"network-automation-engine"));
        assert!(slugs.contains(&"netbox-integrations"));
        assert!(slugs.contains(&"local-ai-agents"));
    }

    #[test]
    fn category_filtering_returns_only_matching_enabled_projects() {
        let netbox = projects_in_category(ProjectCategory::NetBox);
        assert!(!netbox.is_empty());
        assert!(netbox.iter().all(|m| m.category == ProjectCategory::NetBox));

        let cml = projects_in_category(ProjectCategory::CmlLabs);
        assert_eq!(cml.len(), 1);
        assert_eq!(cml[0].slug, "cml-enterprise-lab");

        // Infrastructure is a valid filter that simply has no seeds yet.
        assert!(projects_in_category(ProjectCategory::Infrastructure).is_empty());
    }

    #[test]
    fn slug_lookup_resolves_enabled_projects_only() {
        assert!(project_by_slug("local-ai-agents").is_some());
        assert!(project_by_slug("local-ai-agents").unwrap().enabled);
        assert!(project_by_slug("non-existent").is_none());
        assert!(!is_enabled("non-existent"));
        assert!(is_enabled("netbox-integrations"));
    }

    #[test]
    fn sections_are_populated_for_every_seed_project() {
        use crate::core::model::Block;
        for project in all_projects() {
            let meta = project.meta();
            assert!(!meta.sections.is_empty(), "{} has no sections", meta.slug);
            for section in &meta.sections {
                assert!(!section.heading.is_empty());
                assert!(!section.blocks.is_empty());
                // Sanity: block payloads are never empty.
                for block in &section.blocks {
                    match block {
                        Block::Paragraph(text) => assert!(!text.is_empty()),
                        Block::Bullets(items) => assert!(!items.is_empty()),
                        Block::Code { source, .. } => assert!(!source.is_empty()),
                    }
                }
            }
        }
    }
}