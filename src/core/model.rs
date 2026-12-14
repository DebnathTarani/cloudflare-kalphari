//! Domain model for the project showcase.
//!
//! Pure data types shared by every project module. Nothing in here depends on
//! `worker`, so unit tests run natively on the host toolchain.
use serde::{Deserialize, Serialize};

/// High-level categories used by the landing-page filter bar and the JSON API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProjectCategory {
    /// Nornir/Scrapli/Netmiko harnesses and model-driven OS lifecycles.
    NetworkAutomation,
    /// Terraform providers and declarative infrastructure definitions.
    IaCCloud,
    /// NetBox, DDI and ServiceNow pipelines that keep one truth.
    SourceOfTruth,
    /// SolarWinds telemetry, Armis visibility and firewall toolkits.
    SecurityObservability,
    /// CML and Containerlab simulation rigs used for pre-production.
    Simulation,
    /// Local inference, MCP tool servers and event-driven agents.
    AiAgents,
}

impl ProjectCategory {
    /// Every category in canonical display order, used to render the filter bar.
    pub const ALL: [ProjectCategory; 6] = [
        ProjectCategory::NetworkAutomation,
        ProjectCategory::IaCCloud,
        ProjectCategory::SourceOfTruth,
        ProjectCategory::SecurityObservability,
        ProjectCategory::Simulation,
        ProjectCategory::AiAgents,
    ];

    /// URL-safe slug used by `?category=<slug>` filters and anchor links.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            ProjectCategory::NetworkAutomation => "network-automation",
            ProjectCategory::IaCCloud => "iac-cloud",
            ProjectCategory::SourceOfTruth => "source-of-truth",
            ProjectCategory::SecurityObservability => "security-observability",
            ProjectCategory::Simulation => "simulation",
            ProjectCategory::AiAgents => "ai-agents",
        }
    }

    /// Human-readable label shown on filter pills and card badges.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            ProjectCategory::NetworkAutomation => "Network Automation",
            ProjectCategory::IaCCloud => "IaC & Cloud",
            ProjectCategory::SourceOfTruth => "Source of Truth & CMDB",
            ProjectCategory::SecurityObservability => "Security & Observability",
            ProjectCategory::Simulation => "CML & Simulation",
            ProjectCategory::AiAgents => "AI Agents",
        }
    }

    /// CSS utility class that tints the category badge on project cards.
    #[must_use]
    pub const fn badge_class(self) -> &'static str {
        match self {
            ProjectCategory::NetworkAutomation => "badge--automation",
            ProjectCategory::IaCCloud => "badge--iac",
            ProjectCategory::SourceOfTruth => "badge--source",
            ProjectCategory::SecurityObservability => "badge--security",
            ProjectCategory::Simulation => "badge--sim",
            ProjectCategory::AiAgents => "badge--ai",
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