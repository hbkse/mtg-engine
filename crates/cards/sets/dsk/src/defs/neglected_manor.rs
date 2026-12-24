use crate::helpers::*;
use crate::ids::NEGLECTED_MANOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, White};

// Neglected Manor: This land enters tapped unless a player has 13 or less life.
// {T}: Add {W} or {B}.
pub fn card() -> CardDefinition {
    thirteen_life_land(NEGLECTED_MANOR, "Neglected Manor", [White, Black])
}
