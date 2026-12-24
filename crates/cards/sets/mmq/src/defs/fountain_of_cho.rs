use crate::helpers::*;
use crate::ids::FOUNTAIN_OF_CHO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Fountain of Cho: This land enters tapped.
// {T}: Put a storage counter on this land.
// {T}, Remove any number of storage counters from this land: Add {W} for each storage counter removed this way.
pub fn card() -> CardDefinition {
    storage_counter_land(FOUNTAIN_OF_CHO, "Fountain of Cho", ManaType::White)
}
