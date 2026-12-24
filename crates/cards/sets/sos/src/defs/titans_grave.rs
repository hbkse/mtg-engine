use crate::helpers::*;
use crate::ids::TITANS_GRAVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Titan's Grave: This land enters tapped.
// {T}: Add {B} or {G}.
// {2}{B}{G}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    surveil_land(TITANS_GRAVE, "Titan's Grave", [Black, Green], "{2}{B}{G}")
}
