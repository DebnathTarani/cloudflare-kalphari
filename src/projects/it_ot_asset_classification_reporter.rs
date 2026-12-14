//! Unified IT/OT asset classification & engineering reporting engine.

use crate::core::model::{Block, ProjectCategory, ProjectMeta, ProjectSection};
use crate::core::ShowcaseProject;

/// Multi-source correlation and rule/behavior-based IT-OT classification.
pub struct ItOtAssetClassificationReporter;

impl ShowcaseProject for ItOtAssetClassificationReporter {
    fn meta(&self) -> ProjectMeta {
        ProjectMeta {
            slug: "it-ot-asset-classification-reporter",
            title: "IT/OT Asset Classification & Reporting",
            tagline: "Deterministic multi-source correlation into auditable engineering reports",
            summary: "A correlation engine that ingests signals from visibility, DDI, CMDB and \
                        network/security telemetry sources and resolves every connected endpoint \
                       into a single profile. Classification is two-stage — deterministic \
                       rule matching first, behavioral grouping only for what rules leave \
                       undecided — and the output is a structured, repeatable engineering/audit \
                        report rather than a one-off export.",
            category: ProjectCategory::SecurityObservability,
            status: "Active",
            year: 2026,
            tech_stack: vec!["Python", "Rule engine", "REST correlation", "Armis", "Infoblox/EfficientIP", "ServiceNow"],
            highlights: vec![
                "One deterministic pipeline turns four unrelated data sources into one asset record",
                "Behavioral signals only resolve endpoints the rule base can't classify with certainty",
                "Every report is reproducible from its inputs — audit runs verify the same output twice",
            ],
            sections: vec![ProjectSection {
                heading: "Classification Pipeline",
                blocks: vec![
                    Block::Paragraph(
                        "Sources are normalized into one event schema before any logic runs. \
                         The rule engine applies the deterministic profile passes; residual \
                         endpoints fall into behavioral buckets that a reviewer confirms or \
                         rejects, and confirmed outcomes promote into new rules over time.",
                    ),
                    Block::Bullets(vec![
                        "Segmentation boundaries constrain which telemetry may satisfy a classification.",
                        "Confidence and evidence are attached to every classified asset line item.",
                    ]),
                    Block::Code {
                        lang: "python",
                        source: "profile = classifier.resolve(endpoint)\nassert profile.evidence, \"every classification must cite its sources\"",
                    },
                ],
            }],
            repo_url: None,
            diagram_svg: None,
            enabled: true,
        }
    }
}