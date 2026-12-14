//! NetBox source-of-truth / CMDB and security synchronization pipeline.

use crate::core::model::{Block, ProjectCategory, ProjectMeta, ProjectSection};
use crate::core::ShowcaseProject;

/// NetBox-as-source-of-truth synchronization pipeline.
pub struct NetBoxIntegrations;

impl ShowcaseProject for NetBoxIntegrations {
    fn meta(&self) -> ProjectMeta {
        ProjectMeta {
            slug: "netbox-integrations",
            title: "NetBox Integrations Pipeline",
            tagline: "Source-of-truth CMDB with bidirectional device and security sync",
            summary: "NetBox as the single source of truth for the estate: a diode-backed \
                        ingestion endpoint pulls raw device state while scheduled GraphQL jobs \
                        reconcile WLC client inventories, switch port mappings, and IPAM/DNS \
                        records. Security labels and zones propagate both ways with audit logs.",
            category: ProjectCategory::NetBox,
            status: "Maintained",
            year: 2024,
            tech_stack: vec!["NetBox", "GraphQL", "Python", "PostgreSQL", "Docker"],
            highlights: vec![
                "Unidirectional diode ingestion keeps write paths single-writer and auditable",
                "WLC + switch inventory reconciled nightly with drift reports",
                "IPAM/DNS cross-checks catch overlapping assignments before deploys",
            ],
            sections: vec![ProjectSection {
                heading: "Sync Topology",
                blocks: vec![
                    Block::Paragraph(
                        "Writes only ever originate from NetBox; everything else is ingestion \
                         or reconciliation. A network diode feeds raw state into a staging \
                         schema, and idempotent jobs promote verified deltas into the live \
                         database. Every promotion is logged with its source and operator.",
                    ),
                    Block::Bullets(vec![
                        "GraphQL extracts keep the reconciliation jobs payload-minimal.",
                        "IPAM conflicts block downstream automation until resolved.",
                    ]),
                    Block::Code {
                        lang: "sql",
                        source: "-- nightly reconciliation drift report\nSELECT device.name, count(*) AS drift\nFROM staging.device_state s\nJOIN dcim.device d ON d.name = s.name\nWHERE s.sha256 <> d.config_sha256\nGROUP BY device.name;",
                    },
                ],
            }],
            repo_url: None,
            diagram_svg: Some("/diagrams/netbox-sync.svg"),
            enabled: true,
        }
    }
}