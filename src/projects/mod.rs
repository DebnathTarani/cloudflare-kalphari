//! Project showcase registry point.
//!
//! == HOT-SWAP CONTRACT ==
//! Adding/updating a showcase entry takes exactly two edits:
//!   1. Create or edit a self-contained module in `src/projects/` that
//!      implements [`crate::core::ShowcaseProject`].
//!   2. Add one line to `all_projects()` below.
//!
//! Setting `enabled: false` in the module's metadata removes it from all
//! listings and slug lookups without touching this file further.

use crate::core::ShowcaseProject;

mod cml_enterprise_lab;
mod local_ai_agents;
mod netbox_integrations;
mod network_automation_engine;

/// Returns every registered project module, in display order. The registry
/// layer (`crate::core::registry`) applies the `enabled` gate; nothing else
/// should filter here.
pub fn all_projects() -> Vec<Box<dyn ShowcaseProject>> {
    vec![
        Box::new(cml_enterprise_lab::CmlEnterpriseLab),
        Box::new(network_automation_engine::NetworkAutomationEngine),
        Box::new(netbox_integrations::NetBoxIntegrations),
        Box::new(local_ai_agents::LocalAISubagents),
    ]
}