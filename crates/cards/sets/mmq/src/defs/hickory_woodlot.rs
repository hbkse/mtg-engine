use crate::helpers::*;
use crate::ids::HICKORY_WOODLOT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Hickory Woodlot: This land enters tapped with two depletion counters on it.
// {T}, Remove a depletion counter from this land: Add {G}{G}. If there are no depletion counters on this land, sacrifice it.
pub fn card() -> CardDefinition {
    depletion_land(HICKORY_WOODLOT, "Hickory Woodlot", ManaType::Green)
}
