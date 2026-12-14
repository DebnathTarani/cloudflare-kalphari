//! Local AI agents, structured inference and automated workflows.

use crate::core::model::{Block, ProjectCategory, ProjectMeta, ProjectSection};
use crate::core::ShowcaseProject;

/// Local AI agent / structured inference workflow hub.
pub struct LocalAISubagents;

impl ShowcaseProject for LocalAISubagents {
    fn meta(&self) -> ProjectMeta {
        ProjectMeta {
            slug: "local-ai-agents",
            title: "Local AI Agents & Workflows",
            tagline: "Self-hosted LLM inference, MCP tool servers and automated pipelines",
            summary: "A rack of local GPUs serving quantised LLMs for private inference: MCP \
                        tool servers that let agents drive the network lab, structured-output \
                        pipelines for log triage, and cron-wired automation that files alerts \
                        and summarises run outcomes — all on-prem, no cloud token bills.",
            category: ProjectCategory::AiAgents,
            status: "Active",
            year: 2026,
            tech_stack: vec!["Ollama", "llama.cpp", "MCP", "Python", "FastAPI", "SQLite"],
            highlights: vec![
                "Entirely local inference: no data leaves the lab for triage or summarisation",
                "MCP tool bridge lets agents inspect and reconfigure CML lab devices",
                "Structured-output evals gate model swaps before they touch production prompts",
            ],
            sections: vec![ProjectSection {
                heading: "Agent Architecture",
                blocks: vec![
                    Block::Paragraph(
                        "Local models are served behind an OpenAI-compatible endpoint and wired \
                         to tool servers over MCP. Agents get typed tools — lab power control, \
                         device queries, ticket file — and every tool call is journalled to \
                         SQLite for replay.",
                    ),
                    Block::Bullets(vec![
                        "Nightly evals score structured-output validity across prompt variants.",
                        "Alert routing summarises failures into human-ready incident notes.",
                    ]),
                    Block::Code {
                        lang: "json",
                        source: "{\n  \"server\": \"lab-tools\",\n  \"transport\": \"mcp\",\n  \"tools\": [\"lab.power\", \"device.query\", \"ticket.create\"]\n}",
                    },
                ],
            }],
            repo_url: None,
            diagram_svg: Some("/diagrams/ai-agents.svg"),
            enabled: true,
        }
    }
}