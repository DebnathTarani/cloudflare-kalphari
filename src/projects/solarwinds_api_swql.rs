//! Network observability & telemetry sync via SolarWinds APIs and SWQL.

use crate::core::model::{Block, ProjectCategory, ProjectMeta, ProjectSection};
use crate::core::ShowcaseProject;

/// SWQL-driven polling, reconciliation and health-reporting pipeline.
pub struct SolarwindsApiSwql;

impl ShowcaseProject for SolarwindsApiSwql {
    fn meta(&self) -> ProjectMeta {
        ProjectMeta {
            slug: "solarwinds-api-swql",
            title: "SolarWinds Observability & Telemetry Sync",
            tagline: "SWQL-correlated health reporting, automated onboarding and telemetry export",
            summary: "An automation loop around the SolarWinds API surface: custom SWQL queries \
                        join node, interface and alert data into one correlated record per \
                        device, monitoring onboarding happens through the REST API rather than \
                        the console, and normalized telemetry is exported into the downstream \
                        inventory and reporting pipelines on a schedule.",
            category: ProjectCategory::SecurityObservability,
            status: "Active",
            year: 2024,
            tech_stack: vec!["SolarWinds API", "SWQL", "Python", "REST", "Scheduled polling"],
            highlights: vec![
                "Node/interface/alert correlation built as reusable SWQL views, not one-off queries",
                "Devices onboarded into monitoring automatically from inventory deltas",
                "Telemetry export keeps the external reporting store in lockstep with the poller",
            ],
            sections: vec![ProjectSection {
                heading: "Query & Export Design",
                blocks: vec![
                    Block::Paragraph(
                        "SWQL is treated as schema: the correlation views are versioned and reused \
                         across every report and exporter, so metric definitions can never drift \
                         between consumers. The export side writes idempotently — re-running a \
                         window never duplicates records.",
                    ),
                    Block::Code {
                        lang: "sql",
                        source: "SELECT n.ip_addr, i.ifName, i.inOctets, a.severity\nFROM Orion.Nodes n\nJOIN Orion.Interfaces i ON i.NodeID = n.NodeID\nLEFT JOIN Orion.AlertObjects a ON a.NodeID = n.NodeID\nWHERE i.ifAdminUp = 1 AND i.inErrors > 0",
                    },
                    Block::Bullets(vec![
                        "Onboarding reconciles monitored versus intended device sets nightly.",
                        "Export failures retry with backoff and never block the polling loop.",
                    ]),
                ],
            }],
            repo_url: None,
            diagram_svg: None,
            enabled: true,
        }
    }
}