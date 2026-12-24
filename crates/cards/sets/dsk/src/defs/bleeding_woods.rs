use crate::helpers::*;
use crate::ids::BLEEDING_WOODS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Green, Red};

// Bleeding Woods: This land enters tapped unless a player has 13 or less life.
// {T}: Add {R} or {G}.
pub fn card() -> CardDefinition {
    thirteen_life_land(BLEEDING_WOODS, "Bleeding Woods", [Red, Green])
}
