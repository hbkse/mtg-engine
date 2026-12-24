use crate::helpers::*;
use crate::ids::RUSHWOOD_GROVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Rushwood Grove: This land enters tapped.
// {T}: Put a storage counter on this land.
// {T}, Remove any number of storage counters from this land: Add {G} for each storage counter removed this way.
pub fn card() -> CardDefinition {
    storage_counter_land(RUSHWOOD_GROVE, "Rushwood Grove", ManaType::Green)
}
