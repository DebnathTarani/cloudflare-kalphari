//! Multi-vendor discovery & automation suite on Nornir, Scrapli and Netmiko.

use crate::core::model::{Block, ProjectCategory, ProjectMeta, ProjectSection};
use crate::core::ShowcaseProject;

/// High-concurrency Nornir/Scrapli/Netmiko automation framework.
pub struct NornirScrapliNetmikoSuite;

impl ShowcaseProject for NornirScrapliNetmikoSuite {
    fn meta(&self) -> ProjectMeta {
        ProjectMeta {
            slug: "nornir-scrapli-netmiko-suite",
            title: "Multi-Vendor Automation Framework",
            tagline: "Nornir + Scrapli + Netmiko discovery, compliance and safe change execution",
            summary: "A high-concurrency Python suite orchestrating IOS-XE and NX-OS fleets \
                        through Nornir, with Scrapli for structured channel handling and Netmiko \
                        for interactive fallback. Covers hardware, interface and transceiver \
                        inventory discovery, operational-state parsing, golden-configuration \
                        compliance and multi-threaded change runs guarded by platform checks.",
            category: ProjectCategory::NetworkAutomation,
            status: "Active",
            year: 2024,
            tech_stack: vec!["Python", "Nornir", "Scrapli", "Netmiko", "Nornir-Jinja2", "TextFSN"],
            highlights: vec![
                "Full hardware/interface/transceiver inventory extracted concurrently across mixed fleets",
                "Golden-config compliance diffs generated per device on a scheduled run",
                "Multi-threaded change batches that only proceed when every pre-check gate passes",
            ],
            sections: vec![ProjectSection {
                heading: "Inventory & Compliance Flow",
                blocks: vec![
                    Block::Paragraph(
                        "Tasks are defined once as Nornir plugins and reused across discovery, \
                         audit and change pipelines. Operating-system facts are normalized into \
                         structured records — including DOM/transceiver data — and diffed against \
                         the expected baseline wherever a golden config exists.",
                    ),
                    Block::Code {
                        lang: "python",
                        source: "result = runner.apply_multi_task(\n    [(\"inventory\", inv), (\"config_audit\", audit), (\"push\", change)],\n    parallel=32,\n)\nreport = summarize(result.failed_hosts)",
                    },
                    Block::Bullets(vec![
                        "Failed pre-checks quarantine the host and skip its change payload.",
                        "Every parser and audit rule is unit-tested against captured show-output.",
                    ]),
                ],
            }],
            repo_url: None,
            diagram_svg: Some("/diagrams/automation-engine.svg"),
            enabled: true,
        }
    }
}