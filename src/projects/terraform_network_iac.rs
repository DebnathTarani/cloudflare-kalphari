//! Declarative network infrastructure as code with Terraform.

use crate::core::model::{Block, ProjectCategory, ProjectMeta, ProjectSection};
use crate::core::ShowcaseProject;

/// Terraform-driven network infrastructure: IOS-XE, NX-OS and Meraki.
pub struct TerraformNetworkIAC;

impl ShowcaseProject for TerraformNetworkIAC {
    fn meta(&self) -> ProjectMeta {
        ProjectMeta {
            slug: "terraform-network-iac",
            title: "Declarative Network Infrastructure as Code",
            tagline: "Terraform-managed campus, data-center and cloud-edge networks",
            summary: "Network infrastructure expressed entirely in Terraform across three \
                        providers: Cisco IOS-XE, Cisco NX-OS and Cisco Meraki. Modular `for_each` \
                        device maps, strictly structured variable schemas and per-environment \
                        state isolation turn plan/apply into the single source of configuration \
                        truth, with drift detected and repaired on every run.",
            category: ProjectCategory::IaCCloud,
            status: "Active",
            year: 2025,
            tech_stack: vec!["Terraform", "IOS-XE provider", "NX-OS provider", "Meraki provider", "HCL"],
            highlights: vec![
                "Entire campus, data-center and Meraki estates converge to one declarative vocabulary",
                "Per-environment state files with remote backends and strict plan review gates",
                "Drift between live config and declared intent caught automatically in CI",
            ],
            sections: vec![
                ProjectSection {
                    heading: "Design Approach",
                    blocks: vec![
                        Block::Paragraph(
                            "One module family per device role, driven by a `for_each` map of \
                             devices so adding hardware means adding data, not code. Variable \
                             validation schemas reject malformed inputs at plan time, years \
                             before they could reach a production prompt.",
                        ),
                        Block::Bullets(vec![
                            "Campus distribution models via the IOS-XE provider.",
                            "Data-center fabric and overlay segments via the NX-OS provider.",
                            "Cloud-managed branch and AP config via the Meraki provider.",
                        ]),
                    ],
                },
                ProjectSection {
                    heading: "State & Drift Discipline",
                    blocks: vec![
                        Block::Code {
                            lang: "hcl",
                            source: "variable \"campus_switches\" {\n  type = map(object({\n    role    = string\n    mgmt_ip = string\n  }))\n  validation {\n    condition     = alltrue([for _, s in var.campus_switches : can(regex(\"^(access|dist|core)$\", s.role))])\n    error_message = \"role must be access, dist, or core.\"\n  }\n}",
                        },
                        Block::Paragraph(
                            "Each environment keeps an isolated, versioned state. A scheduled \
                             plan job diffs declared intent against live reality; any drift opens \
                             a reviewable change rather than silently rewriting the estate.",
                        ),
                    ],
                },
            ],
            repo_url: None,
            diagram_svg: Some("/diagrams/terraform-iac.svg"),
            enabled: true,
        }
    }
}