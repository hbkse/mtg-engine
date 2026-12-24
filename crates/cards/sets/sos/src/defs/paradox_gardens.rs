use crate::helpers::*;
use crate::ids::PARADOX_GARDENS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Paradox Gardens: This land enters tapped.
// {T}: Add {G} or {U}.
// {2}{G}{U}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    surveil_land(
        PARADOX_GARDENS,
        "Paradox Gardens",
        [Green, Blue],
        "{2}{G}{U}",
    )
}
