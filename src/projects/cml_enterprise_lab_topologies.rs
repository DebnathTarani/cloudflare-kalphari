//! Multi-vendor simulation labs with CML and containerlab.

use crate::core::model::{Block, ProjectCategory, ProjectMeta, ProjectSection};
use crate::core::ShowcaseProject;

/// Reproducible pre-production lab topologies for automation testing.
pub struct CmlEnterpriseLabTopologies;

impl ShowcaseProject for CmlEnterpriseLabTopologies {
    fn meta(&self) -> ProjectMeta {
        ProjectMeta {
            slug: "cml-enterprise-lab-topologies",
            title: "Multi-Vendor Simulation Lab Topologies",
            tagline: "Version-controlled CML & containerlab rigs for pre-production testing",
            summary: "Enterprise network labs rebuilt as reproducible topologies: Cisco Modeling \
                        Labs environments mix IOS-XE, NX-OS and services nodes, containerlab rigs \
                        carry Arista vEOS and cEOS together with NAC/TACACS+ nodes, and every \
                        topology is version-controlled and brought up by script — so automation \
                        pipelines get rehearsed against realistic multi-vendor fabric before they \
                        ever touch production.",
            category: ProjectCategory::Simulation,
            status: "Active",
            year: 2026,
            tech_stack: vec!["Cisco CML", "containerlab", "IOS-XE", "NX-OS", "vEOS/cEOS", "TACACS+/NAC nodes"],
            highlights: vec![
                "Labs are code: topology files are versioned, reviewed and rebuilt identically on demand",
                "NAC and TACACS+ nodes make authentication paths testable end-to-end in simulation",
                "Automation regressions run against fresh fabric before every production rollout",
            ],
            sections: vec![ProjectSection {
                heading: "Lab-as-Code Workflow",
                blocks: vec![
                    Block::Paragraph(
                        "Both platforms accept declarative topology definitions, which is exactly \
                         why they work here: a lab is a reviewable artifact. Heavyweight \
                         enterprise images run in CML, lightweight containerized nodes run in \
                         containerlab, and the two connect through a shared bridge network for \
                         mixed-vendor paths that neither simulator covers alone.",
                    ),
                    Block::Bullets(vec![
                        "Bring-up is one script; teardown leaves zero residue on the host.",
                        "Credential and identity services are modeled, not stubbed.",
                    ]),
                ],
            }],
            repo_url: None,
            diagram_svg: Some("/diagrams/cml-lab.svg"),
            enabled: true,
        }
    }
}