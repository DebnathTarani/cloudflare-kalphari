//! Local inference platform: open-weight models, MCP tools, event workflows.

use crate::core::model::{Block, ProjectCategory, ProjectMeta, ProjectSection};
use crate::core::ShowcaseProject;

/// Self-hosted inference, structured outputs and event-driven agents.
pub struct LocalAiAgentsInferencePlatform;

impl ShowcaseProject for LocalAiAgentsInferencePlatform {
    fn meta(&self) -> ProjectMeta {
        ProjectMeta {
            slug: "local-ai-agents-inference-platform",
            title: "Local AI Agents & Inference Platform",
            tagline: "Self-hosted open-weight inference with MCP tools and event-driven workflows",
            summary: "A self-hosted inference platform on local workstation and GPU hardware: \
                        open-weight LLM/VLM serving through llama.cpp, vLLM and Ollama behind one \
                        OpenAI-compatible surface, Model Context Protocol tool servers that give \
                        agents typed access to real systems, Pydantic-validated structured \
                        outputs, and n8n event workflows that close the loop — all on-premises.",
            category: ProjectCategory::AiAgents,
            status: "Active",
            year: 2026,
            tech_stack: vec!["llama.cpp", "vLLM", "Ollama", "MCP", "Pydantic", "n8n"],
            highlights: vec![
                "Every model runs on local hardware — zero data egress for inference workloads",
                "Agent tool calls are typed schemas, validated by Pydantic before execution",
                "Event-driven pipelines wire agent outputs into alerts and reports automatically",
            ],
            sections: vec![ProjectSection {
                heading: "Platform Layout",
                blocks: vec![
                    Block::Paragraph(
                        "Serving is deliberately boring: multiple open-weight runtimes sit behind \
                         one compatible endpoint so workflows never depend on a specific engine. \
                         Structure is enforced twice — at the tool-schema boundary via MCP and at \
                         the output boundary via Pydantic models — so agent failures are schema \
                         errors, not mystery prose.",
                    ),
                    Block::Bullets(vec![
                        "n8n orchestrates scheduled and event-triggered agent runs end to end.",
                        "Evaluation prompts double as smoke tests for every model swap.",
                    ]),
                    Block::Code {
                        lang: "json",
                        source: "{\n  \"server\": \"lab-tools\",\n  \"transport\": \"mcp\",\n  \"tools\": [\"device.query\", \"report.render\", \"alert.dispatch\"]\n}",
                    },
                ],
            }],
            repo_url: None,
            diagram_svg: Some("/diagrams/ai-agents.svg"),
            enabled: true,
        }
    }
}