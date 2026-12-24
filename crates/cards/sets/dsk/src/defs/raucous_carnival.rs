use crate::helpers::*;
use crate::ids::RAUCOUS_CARNIVAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Red, White};

// Raucous Carnival: This land enters tapped unless a player has 13 or less life.
// {T}: Add {R} or {W}.
pub fn card() -> CardDefinition {
    thirteen_life_land(RAUCOUS_CARNIVAL, "Raucous Carnival", [Red, White])
}
