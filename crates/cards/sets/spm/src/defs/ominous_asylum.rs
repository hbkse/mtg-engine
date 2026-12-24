use crate::helpers::*;
use crate::ids::OMINOUS_ASYLUM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Ominous Asylum: This land enters tapped.
// {T}: Add {B} or {R}.
// {4}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    surveil_land(OMINOUS_ASYLUM, "Ominous Asylum", [Black, Red], "{4}")
}
