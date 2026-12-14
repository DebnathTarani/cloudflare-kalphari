//! Domain model for the project showcase.
//!
//! Pure data types shared by every project module. Nothing in here depends on
//! `worker`, so unit tests run natively on the host toolchain.
use serde::{Deserialize, Serialize};

/// High-level categories used by the landing-page filter bar and the JSON API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProjectCategory {
    /// Cisco Modeling Labs simulation environments and multi-vendor labs.
    CmlLabs,
    /// Discovery, compliance and lifecycle automation across vendors.
    NetworkAutomation,
    /// Local AI agents, structured inference and automation workflows.
    AiAgents,
    /// NetBox as the source of truth and CMDB synchronization pipelines.
    NetBox,
    /// Everything else: edge infrastructure, tooling and plumbing.
    Infrastructure,
}

impl ProjectCategory {
    /// Every category in canonical display order, used to render the filter bar.
    pub const ALL: [ProjectCategory; 5] = [
        ProjectCategory::CmlLabs,
        ProjectCategory::NetworkAutomation,
        ProjectCategory::AiAgents,
        ProjectCategory::NetBox,
        ProjectCategory::Infrastructure,
    ];

    /// URL-safe slug used by `?category=<slug>` filters and anchor links.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            ProjectCategory::CmlLabs => "cml-labs",
            ProjectCategory::NetworkAutomation => "network-automation",
            ProjectCategory::AiAgents => "ai-agents",
            ProjectCategory::NetBox => "netbox",
            ProjectCategory::Infrastructure => "infrastructure",
        }
    }

    /// Human-readable label shown on filter pills and card badges.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            ProjectCategory::CmlLabs => "CML Labs",
            ProjectCategory::NetworkAutomation => "Network Automation",
            ProjectCategory::AiAgents => "AI Agents",
            ProjectCategory::NetBox => "NetBox",
            ProjectCategory::Infrastructure => "Infrastructure",
        }
    }

    /// CSS utility class that tints the category badge on project cards.
    #[must_use]
    pub const fn badge_class(self) -> &'static str {
        match self {
            ProjectCategory::CmlLabs => "badge--cml",
            ProjectCategory::NetworkAutomation => "badge--automation",
            ProjectCategory::AiAgents => "badge--ai",
            ProjectCategory::NetBox => "badge--netbox",
            ProjectCategory::Infrastructure => "badge--infra",
        }
    }

    /// Resolve a category from its URL slug. Returns `None` for unknown or
    /// unfiltered (`"all"`) values so callers can treat them uniformly.
    #[must_use]
    pub fn from_slug(slug: &str) -> Option<ProjectCategory> {
        if slug == "all" || slug.is_empty() {
            return None;
        }
        ProjectCategory::ALL
            .into_iter()
            .find(|category| category.slug() == slug)
    }
}

/// One structured block of a project case-study section.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Block {
    /// Prose paragraph.
    Paragraph(&'static str),
    /// A set of bullet points.
    Bullets(Vec<&'static str>),
    /// A fenced code snippet with its language hint.
    Code {
        /// Highlighting language for the code fence, e.g. `python`.
        lang: &'static str,
        /// The code itself.
        source: &'static str,
    },
}

/// A headed, multi-block part of a project case study.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectSection {
    /// Section heading rendered on the detail page.
    pub heading: &'static str,
    /// Ordered content blocks under the heading.
    pub blocks: Vec<Block>,
}

/// Stable metadata describing one showcased engineering project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectMeta {
    /// Unique URL slug, e.g. `cml-enterprise-lab`.
    pub slug: &'static str,
    /// Project title shown on cards and detail headers.
    pub title: &'static str,
    /// One-line hook under the title.
    pub tagline: &'static str,
    /// Longer summary used on the landing page card.
    pub summary: &'static str,
    /// Showcase category powering badges and filtering.
    pub category: ProjectCategory,
    /// Lifecycle status, e.g. `Active` or `Maintained`.
    pub status: &'static str,
    /// Year the project or its primary iteration started/is published.
    pub year: u16,
    /// Technologies involved, rendered as monospace chips.
    pub tech_stack: Vec<&'static str>,
    /// Key outcomes and headline achievements.
    pub highlights: Vec<&'static str>,
    /// Structured case-study sections for the detail page.
    pub sections: Vec<ProjectSection>,
    /// Optional public repository link.
    pub repo_url: Option<&'static str>,
    /// Path (relative to the `/` origin) of an inline SVG architecture diagram.
    pub diagram_svg: Option<&'static str>,
    /// Disabled projects are hidden from every listing and detail lookup.
    pub enabled: bool,
}