use crate::helpers::*;
use crate::ids::WITHERBLOOM_CAMPUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Witherbloom Campus: This land enters tapped.
// {T}: Add {B} or {G}.
// {4}, {T}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    campus(
        WITHERBLOOM_CAMPUS,
        "Witherbloom Campus",
        [ManaType::Black, ManaType::Green],
    )
}
