use crate::helpers::*;
use crate::ids::REMOTE_FARM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Remote Farm: This land enters tapped with two depletion counters on it.
// {T}, Remove a depletion counter from this land: Add {W}{W}. If there are no depletion counters on this land, sacrifice it.
pub fn card() -> CardDefinition {
    depletion_land(REMOTE_FARM, "Remote Farm", ManaType::White)
}
