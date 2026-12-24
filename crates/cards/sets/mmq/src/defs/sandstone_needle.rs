use crate::helpers::*;
use crate::ids::SANDSTONE_NEEDLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Sandstone Needle: This land enters tapped with two depletion counters on it.
// {T}, Remove a depletion counter from this land: Add {R}{R}. If there are no depletion counters on this land, sacrifice it.
pub fn card() -> CardDefinition {
    depletion_land(SANDSTONE_NEEDLE, "Sandstone Needle", ManaType::Red)
}
