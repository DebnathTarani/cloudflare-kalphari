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

mod armis_dynamic_network_sync;
mod cml_enterprise_lab_topologies;
mod ddi_rest_api_automation;
mod gnoi_iosxe_os_upgrade_engine;
mod it_ot_asset_classification_reporter;
mod local_ai_agents_inference_platform;
mod netbox_source_of_truth_ecosystem;
mod nornir_scrapli_netmiko_suite;
mod palo_alto_panorama_sdk;
mod sdwan_vmanage_rest_api;
mod servicenow_cmdb_relationship_sync;
mod solarwinds_api_swql;
mod terraform_network_iac;

/// Returns every registered project module, in display order. The registry
/// layer (`crate::core::registry`) applies the `enabled` gate; nothing else
/// should filter here.
pub fn all_projects() -> Vec<Box<dyn ShowcaseProject>> {
    vec![
        Box::new(terraform_network_iac::TerraformNetworkIAC),
        Box::new(ddi_rest_api_automation::DdiRestApiAutomation),
        Box::new(palo_alto_panorama_sdk::PaloAltoPanoramaSdk),
        Box::new(nornir_scrapli_netmiko_suite::NornirScrapliNetmikoSuite),
        Box::new(sdwan_vmanage_rest_api::SdwanVManageRestApi),
        Box::new(solarwinds_api_swql::SolarwindsApiSwql),
        Box::new(armis_dynamic_network_sync::ArmisDynamicNetworkSync),
        Box::new(servicenow_cmdb_relationship_sync::ServiceNowCmdbRelationshipSync),
        Box::new(it_ot_asset_classification_reporter::ItOtAssetClassificationReporter),
        Box::new(netbox_source_of_truth_ecosystem::NetboxSourceOfTruthEcosystem),
        Box::new(gnoi_iosxe_os_upgrade_engine::GnoiIosxeOsUpgradeEngine),
        Box::new(cml_enterprise_lab_topologies::CmlEnterpriseLabTopologies),
        Box::new(local_ai_agents_inference_platform::LocalAiAgentsInferencePlatform),
    ]
}