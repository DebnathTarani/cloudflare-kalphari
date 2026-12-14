//! CMDB asset & relationship synchronization for ServiceNow.

use crate::core::model::{Block, ProjectCategory, ProjectMeta, ProjectSection};
use crate::core::ShowcaseProject;

/// Idempotent ServiceNow CMDB reconciliation pipeline.
pub struct ServiceNowCmdbRelationshipSync;

impl ShowcaseProject for ServiceNowCmdbRelationshipSync {
    fn meta(&self) -> ProjectMeta {
        ProjectMeta {
            slug: "servicenow-cmdb-relationship-sync",
            title: "ServiceNow CMDB Relationship Sync",
            tagline: "Delta-driven CI reconciliation with deterministic identity matching",
            summary: "An idempotent Python pipeline that keeps ServiceNow CMDB Configuration \
                        Items accurate without spreadsheet imports: discovered hardware and \
                        stack attributes are matched deterministically to existing CIs, deltas \
                        are applied minimally, and upstream/downstream network relationships are \
                        rewritten as a graph transaction so referential integrity never breaks.",
            category: ProjectCategory::SourceOfTruth,
            status: "Active",
            year: 2025,
            tech_stack: vec!["ServiceNow Table API", "CMDB", "Python", "Idempotent reconcile", "Graph transactions"],
            highlights: vec![
                "Stable CI identity resolution keeps duplicate assets from ever accumulating",
                "Only true deltas are written — unchanged CIs stay untouched and unversioned",
                "Relationship edges move as atomic graph transactions, never as orphaned pointers",
            ],
            sections: vec![ProjectSection {
                heading: "Reconciliation Model",
                blocks: vec![
                    Block::Paragraph(
                        "Discovery facts are normalized into a canonical attribute set and \
                         matched against CIs by a deterministic key strategy — serial, location \
                         and port identity combined — so re-running the pipeline against unchanged \
                         input is a guaranteed no-op.",
                    ),
                    Block::Bullets(vec![
                        "Hardware and stack-member attributes update through a single atomic path.",
                        "Topology rewrites complete in one transaction or leave zero trace.",
                    ]),
                    Block::Code {
                        lang: "python",
                        source: "reconcile(\n    discovered=inventory.fleet(),\n    match_key=ci_identity_key,\n    transaction=True,\n)",
                    },
                ],
            }],
            repo_url: None,
            diagram_svg: None,
            enabled: true,
        }
    }
}