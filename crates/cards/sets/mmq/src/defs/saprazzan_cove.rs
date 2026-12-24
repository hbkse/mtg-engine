use crate::helpers::*;
use crate::ids::SAPRAZZAN_COVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Saprazzan Cove: This land enters tapped.
// {T}: Put a storage counter on this land.
// {T}, Remove any number of storage counters from this land: Add {U} for each storage counter removed this way.
pub fn card() -> CardDefinition {
    storage_counter_land(SAPRAZZAN_COVE, "Saprazzan Cove", ManaType::Blue)
}
