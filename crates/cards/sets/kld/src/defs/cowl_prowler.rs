use crate::ids::COWL_PROWLER;
use mtg_engine_core::card::CardDefinition;

// Cowl Prowler:
pub fn card() -> CardDefinition {
    CardDefinition::creature(COWL_PROWLER, "Cowl Prowler", "{4}{G}{G}", &["Wurm"], 6, 6)
}
