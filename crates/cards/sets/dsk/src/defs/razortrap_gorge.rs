use crate::helpers::*;
use crate::ids::RAZORTRAP_GORGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Red};

// Razortrap Gorge: This land enters tapped unless a player has 13 or less life.
// {T}: Add {B} or {R}.
pub fn card() -> CardDefinition {
    thirteen_life_land(RAZORTRAP_GORGE, "Razortrap Gorge", [Black, Red])
}
