//! NetBox source-of-truth ecosystem: GraphQL, Diode ingestion, plugins.

use crate::core::model::{Block, ProjectCategory, ProjectMeta, ProjectSection};
use crate::core::ShowcaseProject;

/// Full NetBox automation stack: query layer, ingestion and plugins.
pub struct NetboxSourceOfTruthEcosystem;

impl ShowcaseProject for NetboxSourceOfTruthEcosystem {
    fn meta(&self) -> ProjectMeta {
        ProjectMeta {
            slug: "netbox-source-of-truth-ecosystem",
            title: "NetBox Source-of-Truth Ecosystem",
            tagline: "GraphQL read layer, high-throughput Diode ingestion and custom plugins",
            summary: "An end-to-end NetBox stack treated as infrastructure: a GraphQL query \
                        layer for every consumer that needs estate data, a high-throughput \
                        Diode SDK ingestion pipeline for raw untrusted device state, and modular \
                        Django/REST plugins — including a software-image lifecycle extension — \
                        that grow the core schema where plugins fit cleanly.",
            category: ProjectCategory::SourceOfTruth,
            status: "Active",
            year: 2024,
            tech_stack: vec!["NetBox", "GraphQL", "Diode SDK", "Django", "Python", "REST plugins"],
            highlights: vec![
                "One-way Diode ingestion absorbs firehose device state without touching write paths",
                "Wireless-controller/AP and switch-stack inventory reconciled through the plugin layer",
                "Software-image lifecycle tracked as first-class, auditable objects",
            ],
            sections: vec![ProjectSection {
                heading: "Ecosystem Boundaries",
                blocks: vec![
                    Block::Paragraph(
                        "Reads and writes never share a path. Consumers query through scoped \
                         GraphQL endpoints; untrusted state lands in a staging schema via the \
                         Diode pipeline and is promoted only after validation. Everything custom \
                         lives in plugins, so core upgrades stay boring.",
                    ),
                    Block::Code {
                        lang: "graphql",
                        source: "query EstateSlice($site: String!) {\n  dcimDevices(site: $site) {\n    name\n    role\n    softwareVersion\n  }\n}",
                    },
                    Block::Bullets(vec![
                        "Diode keeps ingestion throughput independent of API write latency.",
                        "Plugin boundaries are reviewed like any API: additive, versioned, documented.",
                    ]),
                ],
            }],
            repo_url: None,
            diagram_svg: Some("/diagrams/netbox-sync.svg"),
            enabled: true,
        }
    }
}