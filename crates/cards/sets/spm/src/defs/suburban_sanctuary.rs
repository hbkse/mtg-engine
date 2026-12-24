use crate::helpers::*;
use crate::ids::SUBURBAN_SANCTUARY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Suburban Sanctuary: This land enters tapped.
// {T}: Add {G} or {W}.
// {4}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    surveil_land(
        SUBURBAN_SANCTUARY,
        "Suburban Sanctuary",
        [Green, White],
        "{4}",
    )
}
