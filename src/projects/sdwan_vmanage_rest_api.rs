//! Cisco SD-WAN lifecycle automation through the vManage REST API.

use crate::core::model::{Block, ProjectCategory, ProjectMeta, ProjectSection};
use crate::core::ShowcaseProject;

/// Programmatic vManage configuration and verification workflows.
pub struct SdwanVManageRestApi;

impl ShowcaseProject for SdwanVManageRestApi {
    fn meta(&self) -> ProjectMeta {
        ProjectMeta {
            slug: "sdwan-vmanage-rest-api",
            title: "SD-WAN Automation via vManage REST",
            tagline: "Session-managed configuration and control-plane verification for Cisco SD-WAN",
            summary: "A Python workflow layer over the Cisco vManage REST API for the full \
                        device lifecycle: authenticated session handling with token reuse, \
                        feature-template and device-template attachment, centralized-policy \
                        updates, and a mandatory post-change verification loop that reads control-plane \
                        state back over REST before declaring the change complete.",
            category: ProjectCategory::NetworkAutomation,
            status: "Maintained",
            year: 2024,
            tech_stack: vec!["Python", "vManage REST API", "Cisco SD-WAN", "httpx", "JWT sessions"],
            highlights: vec![
                "Template attach/detach flows executed as one auditable, reversible operation",
                "Policy edits applied through the REST API with staged device-group scoping",
                "Every change ends with a programmatic control-plane health read before release",
            ],
            sections: vec![ProjectSection {
                heading: "Workflow Shape",
                blocks: vec![
                    Block::Paragraph(
                        "All interactions share one authenticated client: sessions are reused \
                         where safe, refreshed on expiry, and every request carries an explicit \
                         change ticket reference. Template and device operations resolve through \
                         a dry-run diff before anything is pushed to edge devices.",
                    ),
                    Block::Bullets(vec![
                        "Feature templates attach to device templates deterministically by ID.",
                        "Post-change verification polls tunnel and control-state endpoints until settled.",
                    ]),
                    Block::Code {
                        lang: "python",
                        source: "plan = vmanage.templates.attach(plan, devices=target_ids, dry_run=True)\nvmanage.apply(plan, verify=True)",
                    },
                ],
            }],
            repo_url: None,
            diagram_svg: None,
            enabled: true,
        }
    }
}