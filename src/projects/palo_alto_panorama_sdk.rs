//! Firewall & Panorama automation toolkit (REST, XML, SSH/CLI).

use crate::core::model::{Block, ProjectCategory, ProjectMeta, ProjectSection};
use crate::core::ShowcaseProject;

/// Typed Python toolkit over Palo Alto Networks / Panorama APIs.
pub struct PaloAltoPanoramaSdk;

impl ShowcaseProject for PaloAltoPanoramaSdk {
    fn meta(&self) -> ProjectMeta {
        ProjectMeta {
            slug: "palo-alto-panorama-sdk",
            title: "Firewall & Panorama Automation Toolkit",
            tagline: "Typed REST, XML and SSH/CLI automation for Palo Alto Networks & Panorama",
            summary: "A custom Python package unifying the Palo Alto Networks REST API, the \
                        XML API, and an SSH/CLI fallback channel for operations the APIs do not \
                        cover cleanly. Address and address-group objects, security-policy rules \
                        and commit/push orchestration all move through one typed surface with \
                        structured response parsing and rollback-aware batching.",
            category: ProjectCategory::SecurityObservability,
            status: "Active",
            year: 2025,
            tech_stack: vec!["Python", "PAN REST API", "PAN XML API", "Panorama", "netmiko/SSH", "dataclasses"],
            highlights: vec![
                "Object lifecycle managed as declarative rules — creates, updates and deletes stay idempotent",
                "Security-policy auditing that diffs live rulesets against an approved baseline",
                "Commit and device-group pushes orchestrated per change window with pre/post config snapshots",
            ],
            sections: vec![ProjectSection {
                heading: "Layered Transport Design",
                blocks: vec![
                    Block::Paragraph(
                        "The toolkit prefers the REST API, falls back to XML for endpoints that \
                         behave better there, and drops to a templated SSH/CLI session only when \
                         neither fits. Callers never see the transport: every channel returns the \
                         same parsed, typed result objects.",
                    ),
                    Block::Bullets(vec![
                        "Address objects and groups versioned alongside the rulebases that use them.",
                        "Rule audits export a machine-readable delta report before any commit.",
                        "Failures between commit stages halt the batch and snapshot the pre-change state.",
                    ]),
                    Block::Code {
                        lang: "python",
                        source: "with panorama.session() as pan:\n    pan.rules.ensure_group(\"edge-inbound\", rules=APPROVED_BASELINE)\n    pan.commit(description=\"quarterly rule sync\")",
                    },
                ],
            }],
            repo_url: None,
            diagram_svg: None,
            enabled: true,
        }
    }
}