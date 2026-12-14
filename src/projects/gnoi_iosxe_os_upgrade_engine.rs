//! Model-driven IOS-XE OS upgrade pipeline with gNOI, NETCONF & pyATS.

use crate::core::model::{Block, ProjectCategory, ProjectMeta, ProjectSection};
use crate::core::ShowcaseProject;

/// gNOI install-commit driven upgrade engine with pyATS validation.
pub struct GnoiIosxeOsUpgradeEngine;

impl ShowcaseProject for GnoiIosxeOsUpgradeEngine {
    fn meta(&self) -> ProjectMeta {
        ProjectMeta {
            slug: "gnoi-iosxe-os-upgrade-engine",
            title: "Model-Driven IOS-XE OS Upgrade Engine",
            tagline: "gNOI install-commit upgrades wrapped in NETCONF and pyATS validation",
            summary: "A software lifecycle pipeline where the upgrade itself is a model-driven \
                        transaction: gNOI (`gnoic`) delivers the image with a real commit/rollback \
                        contract, NETCONF (`scrapli_netconf`) carries the operational context, \
                        and pyATS captures structured pre/post snapshots around every device so \
                        success is measured, not assumed.",
            category: ProjectCategory::NetworkAutomation,
            status: "Active",
            year: 2025,
            tech_stack: vec!["gNOI / gnoic", "NETCONF", "scrapli_netconf", "pyATS", "Python", "IOS-XE"],
            highlights: vec![
                "Install-commit semantics make a failed upgrade a non-event, not an outage",
                "pyATS pre/post snapshots diff protocol state before the wave is released",
                "Rollback safeguards verified per device — an unverified device never proceeds",
            ],
            sections: vec![ProjectSection {
                heading: "Upgrade Transaction",
                blocks: vec![
                    Block::Paragraph(
                        "An upgrade is an explicit transaction: the image is loaded, keyed to a \
                         transaction ID, and only committed when every pre-check passes. The \
                         commit either activates the new version or is abandoned cleanly, and \
                         pyATS validates both sides of the window with structured snapshots.",
                    ),
                    Block::Bullets(vec![
                        "Transaction IDs isolate concurrent upgrades on shared controllers.",
                        "Post-commit validation failures trigger automatic rollback to the prior image.",
                    ]),
                    Block::Code {
                        lang: "bash",
                        source: "gnoic install --remote-path /images/version.bin --transid \"$TXN\" --timeout 600\ngnoic commit --transid \"$TXN\" || gnoic terminate --transid \"$TXN\"",
                    },
                ],
            }],
            repo_url: None,
            diagram_svg: None,
            enabled: true,
        }
    }
}