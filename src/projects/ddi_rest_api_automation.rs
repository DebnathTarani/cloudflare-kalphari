//! IPAM & DNS lifecycle automation through DDI REST APIs.

use crate::core::model::{Block, ProjectCategory, ProjectMeta, ProjectSection};
use crate::core::ShowcaseProject;

/// Idempotent Infoblox / EfficientIP REST automation package.
pub struct DdiRestApiAutomation;

impl ShowcaseProject for DdiRestApiAutomation {
    fn meta(&self) -> ProjectMeta {
        ProjectMeta {
            slug: "ddi-rest-api-automation",
            title: "DDI REST API Lifecycle Automation",
            tagline: "Idempotent IPAM & DNS record management against Infoblox and EfficientIP",
            summary: "A typed Python client layer for Infoblox WAPI and EfficientIP DNSCP/DHCPCP \
                        REST APIs. Record lifecycle for A/PTR/CNAME entries, subnet allocation and \
                        IPAM moves run through one idempotent workflow engine: state is reconciled \
                        against the appliance, never blindly written, and every mutation passes a \
                        structured pre-flight validation gate first.",
            category: ProjectCategory::SourceOfTruth,
            status: "Active",
            year: 2025,
            tech_stack: vec!["Python", "Infoblox WAPI", "EfficientIP REST", "Pydantic", "WAPI pagination"],
            highlights: vec![
                "DNS and DHCP objects reconciled idempotently either way — no duplicate records, ever",
                "Subnet allocation workflows that reserve, extend and reclaim address space safely",
                "Schema-validated payloads rejected locally before a single API call is made",
            ],
            sections: vec![ProjectSection {
                heading: "Client Architecture",
                blocks: vec![
                    Block::Paragraph(
                        "Both REST dialects sit behind one abstract interface, so callers never \
                         branch on vendor. Sessions are pooled, pagination handled centrally, and \
                         every response normalized into validated dataclasses before it reaches \
                         workflow logic.",
                    ),
                    Block::Bullets(vec![
                        "Reconcile-then-write: current appliance state is read first and diffed.",
                        "Audit-safe pre-flight checks block overlapping or out-of-scope allocations.",
                        "Dry-run mode emits the exact REST payload that a real run would send.",
                    ]),
                    Block::Code {
                        lang: "python",
                        source: "client.upsert_record(\n    RecordSpec(name=f\"{host}.{zone}\", rdata=target, ttl=300, ptr=True)\n)",
                    },
                ],
            }],
            repo_url: None,
            diagram_svg: None,
            enabled: true,
        }
    }
}