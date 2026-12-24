use crate::helpers::*;
use crate::ids::SUBTERRANEAN_HANGAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Subterranean Hangar: This land enters tapped.
// {T}: Put a storage counter on this land.
// {T}, Remove any number of storage counters from this land: Add {B} for each storage counter removed this way.
pub fn card() -> CardDefinition {
    storage_counter_land(SUBTERRANEAN_HANGAR, "Subterranean Hangar", ManaType::Black)
}
