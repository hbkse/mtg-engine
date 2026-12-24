use crate::helpers::*;
use crate::ids::SINISTER_HIDEOUT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Sinister Hideout: This land enters tapped.
// {T}: Add {U} or {B}.
// {4}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    surveil_land(SINISTER_HIDEOUT, "Sinister Hideout", [Blue, Black], "{4}")
}
