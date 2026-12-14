//! Dynamic enterprise network visibility synchronized with Armis.

use crate::core::model::{Block, ProjectCategory, ProjectMeta, ProjectSection};
use crate::core::ShowcaseProject;

/// Periodic topology/asset sync between network estate and Armis.
pub struct ArmisDynamicNetworkSync;

impl ShowcaseProject for ArmisDynamicNetworkSync {
    fn meta(&self) -> ProjectMeta {
        ProjectMeta {
            slug: "armis-dynamic-network-sync",
            title: "Dynamic Network Visibility & Armis Sync",
            tagline: "Continuous switch/wireless topology reconciliation into Armis asset posture",
            summary: "A reconciliation loop that keeps Armis asset and boundary data aligned \
                        with live network reality: switch-port and wireless-client topology is \
                         read from the infrastructure, ASQ queries pull matching asset posture, \
                         and dynamic boundary/site rules update on a schedule. Unmanaged devices \
                        surface as deltas between what the network sees and what Armis knows.",
            category: ProjectCategory::SecurityObservability,
            status: "Active",
            year: 2025,
            tech_stack: vec!["Armis REST API", "ASQ", "Python", "Scheduled sync", "Webhooks"],
            highlights: vec![
                "Boundary and site rule sets reconstructed from live port/vlan topology, not spreadsheets",
                "Asset-posture joins built with Armis Asset Search Queries against synced topology",
                "Segment-by-segment visibility drift reported whenever discovered and recorded sets diverge",
            ],
            sections: vec![ProjectSection {
                heading: "Sync Loop",
                blocks: vec![
                    Block::Paragraph(
                        "The pipeline is read-mostly: topology facts originate from the network \
                         estate and flow one way into rule construction, while posture data comes \
                         from Armis. A deterministic join key keeps the two datasets aligned \
                         across segmented networks, and divergences are reported rather than \
                         papered over.",
                    ),
                    Block::Bullets(vec![
                        "Rule updates are targeted by site boundary, never global rewrites.",
                        "Unmanaged-endpoint detection doubles as an inventory completeness check.",
                    ]),
                ],
            }],
            repo_url: None,
            diagram_svg: None,
            enabled: true,
        }
    }
}