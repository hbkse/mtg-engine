use crate::helpers::*;
use crate::ids::SAVAGE_MANSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Savage Mansion: This land enters tapped.
// {T}: Add {R} or {G}.
// {4}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    surveil_land(SAVAGE_MANSION, "Savage Mansion", [Red, Green], "{4}")
}
