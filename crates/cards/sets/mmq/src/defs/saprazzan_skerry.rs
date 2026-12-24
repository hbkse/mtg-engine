use crate::helpers::*;
use crate::ids::SAPRAZZAN_SKERRY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Saprazzan Skerry: This land enters tapped with two depletion counters on it.
// {T}, Remove a depletion counter from this land: Add {U}{U}. If there are no depletion counters on this land, sacrifice it.
pub fn card() -> CardDefinition {
    depletion_land(SAPRAZZAN_SKERRY, "Saprazzan Skerry", ManaType::Blue)
}
