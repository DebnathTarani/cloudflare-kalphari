//! Cisco Modeling Labs enterprise simulation lab module.

use crate::core::model::{Block, ProjectCategory, ProjectMeta, ProjectSection};
use crate::core::ShowcaseProject;

/// Multi-vendor CML Enterprise lab environment.
pub struct CmlEnterpriseLab;

impl ShowcaseProject for CmlEnterpriseLab {
    fn meta(&self) -> ProjectMeta {
        ProjectMeta {
            slug: "cml-enterprise-lab",
            title: "CML Enterprise Network Simulation Lab",
            tagline: "Multi-vendor IOS-XE / NX-OS / vEOS topology lab with automated bring-up",
            summary: "A Cisco Modeling Labs Enterprise environment modeling a multi-vendor \
                        campus core: IOS-XE distribution, NX-OS data-center switches, vEOS \
                        spine nodes, and an ISE node for posture, all scripted for one-command \
                        lab bring-up and teardown.",
            category: ProjectCategory::CmlLabs,
            status: "Active",
            year: 2026,
            tech_stack: vec!["Cisco CML 2", "IOS-XE", "NX-OS", "Arista/vEOS", "Cisco ISE", "Python"],
            highlights: vec![
                "One-command scripted lab bring-up and rollback",
                "Single-image multi-vendor topology used for regression of network changes",
                "Bastion + automation node wired into the fabric for SSH/Netconf harnesses",
            ],
            sections: vec![ProjectSection {
                heading: "Lab Design",
                blocks: vec![
                    Block::Paragraph(
                        "The lab mirrors a production campus: an ISE edge for identity and \
                         posture, IOS-XE access/distribution, NX-OS data-center switching, and \
                         a vEOS fabric spine layer. Every node is defined in CML YAML so the \
                         whole topology is version-controlled.",
                    ),
                    Block::Bullets(vec![
                        "Node roles are separated: control, distribution, and experiment space.",
                        "Bring-up is scripted, so a fresh lab matches the committed topology bit-for-bit.",
                    ]),
                ],
            }],
            repo_url: None,
            diagram_svg: Some("/diagrams/cml-lab.svg"),
            enabled: true,
        }
    }
}