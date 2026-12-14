//! Multi-vendor network discovery, compliance and lifecycle automation.

use crate::core::model::{Block, ProjectCategory, ProjectMeta, ProjectSection};
use crate::core::ShowcaseProject;

/// Discovery / compliance / OS-lifecycle automation engine.
pub struct NetworkAutomationEngine;

impl ShowcaseProject for NetworkAutomationEngine {
    fn meta(&self) -> ProjectMeta {
        ProjectMeta {
            slug: "network-automation-engine",
            title: "Network Automation Engine",
            tagline: "Multi-vendor discovery, compliance auditing and staged OS upgrades",
            summary: "A crawl-then-audit pipeline: transceiver-aware discovery over SSH/Netconf, \
                        config compliance checks against golden templates, and orchestrated \
                        multi-vendor OS upgrades with pre-flight checks and automatic rollback \
                        on failure. Inventory deltas sync to NetBox after every run.",
            category: ProjectCategory::NetworkAutomation,
            status: "Active",
            year: 2025,
            tech_stack: vec!["Python", "Scrapli", "pyATS", "Netmiko", "NetBox API", "Jinja2"],
            highlights: vec![
                "Zero-downtime staged upgrade waves across mixed IOS-XE / NX-OS fleets",
                "Compliance diffs against golden configs surfaced per-device in CI reports",
                "Transceiver DIM data captured during discovery for optic lifecycle tracking",
            ],
            sections: vec![ProjectSection {
                heading: "Pipeline Design",
                blocks: vec![
                    Block::Paragraph(
                        "Every run starts with passive discovery: devices are ledgered, then \
                         probed concurrently. Configuration is normalised and diffed against \
                         golden templates; anything non-compliant is filed as a finding with a \
                         remediation snippet.",
                    ),
                    Block::Bullets(vec![
                        "Upgrade waves execute per-vendor with pre-flight health gates.",
                        "Any failed gate halts the wave and rolls the device back automatically.",
                        "Post-run, inventory deltas push to NetBox so the CMDB never drifts.",
                    ]),
                    Block::Code {
                        lang: "python",
                        source: "for wave in plan.upgrade_waves():\n    result = engine.execute(wave, gates=HEALTH_GATES)\n    netbox.sync(result.inventory_diff)",
                    },
                ],
            }],
            repo_url: None,
            diagram_svg: Some("/diagrams/automation-engine.svg"),
            enabled: true,
        }
    }
}