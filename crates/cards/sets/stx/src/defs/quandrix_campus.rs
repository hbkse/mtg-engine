use crate::helpers::*;
use crate::ids::QUANDRIX_CAMPUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Quandrix Campus: This land enters tapped.
// {T}: Add {G} or {U}.
// {4}, {T}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    campus(
        QUANDRIX_CAMPUS,
        "Quandrix Campus",
        [ManaType::Green, ManaType::Blue],
    )
}
