use crate::helpers::*;
use crate::ids::PEAT_BOG;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Peat Bog: This land enters tapped with two depletion counters on it.
// {T}, Remove a depletion counter from this land: Add {B}{B}. If there are no depletion counters on this land, sacrifice it.
pub fn card() -> CardDefinition {
    depletion_land(PEAT_BOG, "Peat Bog", ManaType::Black)
}
