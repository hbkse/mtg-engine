use crate::helpers::*;
use crate::ids::MERCADIAN_BAZAAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Mercadian Bazaar: This land enters tapped.
// {T}: Put a storage counter on this land.
// {T}, Remove any number of storage counters from this land: Add {R} for each storage counter removed this way.
pub fn card() -> CardDefinition {
    storage_counter_land(MERCADIAN_BAZAAR, "Mercadian Bazaar", ManaType::Red)
}
